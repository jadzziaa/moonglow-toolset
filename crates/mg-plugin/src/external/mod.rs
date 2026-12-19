//! Explicitly approved program plugins. A program runs as the user.
//! Its edits through the API are staged just like a Luau job's.
mod permission;
#[cfg(test)]
mod security_tests;
mod stage;
mod transport;
pub(crate) mod values;

pub(crate) use permission::Program;
pub use permission::{ANSWERS_FILE, answers_path, prune};

/// Names only a program handling a batch of resources sees.
/// A Luau handler runs separately for each resource.
pub const EVENT_NAMES: [&str; 3] = ["ctx.event.count", "ctx.event.index", "ctx.event:next"];

/// Time allowed to an external check in a build or to one external
/// plugin test. The window's commands and checks can be canceled.
pub const BATCH_BUDGET: std::time::Duration = std::time::Duration::from_secs(120);

mod bridge;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use crate::{
    Level, Plugin,
    runtime::{Shared, fail},
};
use mlua::{Function, Lua, Table, Value};
use serde_json::json;
use values::Values;

/// Set by [`interrupt`]; never cleared: the process is ending.
static INTERRUPTED: AtomicBool = AtomicBool::new(false);
/// The program jobs under way (a program staged or running).
static RUNNING: AtomicUsize = AtomicUsize::new(0);

/// A signal (Ctrl+C, TERM) came to the process that hosts the jobs. Every
/// program job under way stops at its next tick (its process group is
/// stopped and its staged folder removed, as for any stopped job), and no
/// program starts afterward. Whether a program job was under way: if not,
/// the caller may end the process at once, as the signal would have.
pub fn interrupt() -> bool {
    // (Set before RUNNING is read: a job that starts meanwhile sees the flag.)
    INTERRUPTED.store(true, Ordering::SeqCst);
    RUNNING.load(Ordering::SeqCst) > 0
}

/// Whether [`interrupt`] was called: what the host does not apply or save
/// after a job that was stopped by it.
pub fn interrupted() -> bool {
    INTERRUPTED.load(Ordering::SeqCst)
}

/// One more in [`RUNNING`] for as long as it lives.
struct Running;

impl Running {
    fn enter() -> Running {
        RUNNING.fetch_add(1, Ordering::SeqCst);
        Running
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        RUNNING.fetch_sub(1, Ordering::SeqCst);
    }
}

/// No registration code runs for a program. Its manifest supplies the
/// handler names. Creating a handler checks permission before any use of
/// the program, even if the host forgot to filter its list.
pub(crate) fn handler(
    lua: &Lua,
    plugin: &Plugin,
    sh: &Rc<Shared>,
    kind: &'static str,
    id: &str,
) -> mlua::Result<Function> {
    plugin.approved_program().or_else(fail)?;
    lua.set_app_data(values::ForProgram);
    let plugin = plugin.clone();
    let id = id.to_owned();
    let sh = sh.clone();
    lua.create_function(move |lua, ctx: Table| {
        // (First, so that it is dropped last: after the staged folder is removed.)
        let _running = Running::enter();
        let check = || {
            if interrupted() {
                Err("interrupted".to_owned())
            } else if sh.stopped() {
                Err("the job stopped".to_owned())
            } else {
                Ok(())
            }
        };
        check().or_else(fail)?;
        let mut data = Values::default();
        let params = params(&mut data, &plugin, &ctx, kind, &id)?;
        let mut job = stage::prepare(&plugin).or_else(fail)?;
        let reply = transport::run(
            &mut job.command,
            params,
            || sh.program_started(),
            check,
            |method, args| {
                bridge::call(lua, &ctx, &mut data, &sh, method, &args)
                    .map_err(crate::runtime::failure_message)
            },
            |s| sh.host.log(Level::Warning, s),
        )
        .or_else(fail)?;
        data.receive(lua, &reply)
    })
}

fn params(
    data: &mut Values,
    plugin: &Plugin,
    ctx: &Table,
    kind: &str,
    id: &str,
) -> mlua::Result<serde_json::Value> {
    let mut settings = serde_json::Map::new();
    let table = ctx.get::<Table>("settings")?;
    for s in &plugin.manifest.settings {
        settings.insert(s.id.clone(), data.send(table.get::<Value>(s.id.as_str())?)?);
    }
    // The event's old and new resources and the diff are lazy, through
    // ctx.event.old, ctx.event.new and ctx.event.changed. Its functions
    // take the event as receiver through ctx.event:warn and :refuse.
    let event = event_params(data, ctx.get("event")?)?;
    Ok(json!({
        "api":crate::API,"kind":kind,"id":id,"plugin":data.send(ctx.get("plugin")?)?,
        "settings":settings,"values":data.send_map(ctx.get("values")?)?,
        "selection":data.send(ctx.get("selection")?)?,"open":data.send(ctx.get("open")?)?,
        "event":event,
    }))
}

fn event_params(data: &mut Values, info: Option<Table>) -> mlua::Result<serde_json::Value> {
    let mut event = serde_json::Value::Null;
    if let Some(info) = info {
        let mut fields = serde_json::Map::new();
        for pair in info.pairs::<String, Value>() {
            let (k, v) = pair?;
            if !v.is_function() {
                fields.insert(k, data.send(v)?);
            }
        }
        event = fields.into();
    }
    Ok(event)
}
