//! One worker for all the window's material previews. Only the immutable
//! snapshot crosses into it. Each invocation has its own Luau state.

use std::borrow::Cow;
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, mpsc};

use mg_core::{ResRef, ResType};
use mg_image::mtr::MaterialValue;
use mg_plugin::{Answer, Host, Level, PREVIEW_LIMIT, PreviewInput, Question};
use mg_resman::ResKey;
use mg_rules::GameData;

use super::{JobKey, Provider};

/// The module's tables, shared between jobs. Other resources are not exposed.
pub(super) type Tables = HashMap<ResRef, Arc<[u8]>>;

/// A ticket belongs to one pending answer. Replacing the answer cancels
/// even a request still in the queue. The worker holds the flag, not the ticket.
pub(super) struct Ticket(pub Arc<AtomicBool>);

impl Drop for Ticket {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Relaxed);
    }
}

struct Stop(Arc<AtomicBool>);

impl Host for Stop {
    fn log(&self, _: Level, _: &str) {}
    fn ask(&self, _: &Question) -> Option<Answer> {
        None
    }
    fn cancelled(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }
}

pub(super) struct Work {
    pub key: JobKey,
    pub revision: u64,
    pub provider: Provider,
    pub selected: bool,
    pub fields: Arc<mg_gff::Struct>,
    pub size: usize,
    pub game: Arc<GameData>,
    pub tables: Arc<Tables>,
    pub stop: Arc<AtomicBool>,
}

pub(super) struct Reply {
    pub key: JobKey,
    pub revision: u64,
    pub size: usize,
    pub stop: Arc<AtomicBool>,
    pub reads: Vec<ResRef>,
    pub result: Result<Vec<MaterialValue>, String>,
}

/// Read the module's current bytes at the module's place in the search
/// order, below haks. A missing table matters too if the plugin handles it.
fn table(game: &GameData, tables: &Tables, name: ResRef) -> Result<Option<Arc<[u8]>>, String> {
    let key = ResKey::new(name, ResType::TWODA);
    let own = || tables.get(&name);
    let Some((bytes, origin)) =
        game.resman.get_over(&key, |_| own().map(|data| Cow::Borrowed(data.as_ref())))
    else {
        return Ok(None);
    };
    if bytes.len() > PREVIEW_LIMIT {
        return Err(format!("{key} is too large for a material preview"));
    }
    Ok(if origin == mg_resman::MODULE_LABEL {
        own().cloned()
    } else {
        Some(Arc::from(bytes.as_ref()))
    })
}

impl Work {
    fn run(self) -> Reply {
        let Self { key, revision, provider, selected, fields, size, game, tables, stop } = self;
        let reads = Rc::new(RefCell::new(HashSet::new()));
        let seen = reads.clone();
        let host = Rc::new(Stop(stop.clone()));
        let result = if host.cancelled() {
            Ok(Vec::new())
        } else {
            let input = PreviewInput {
                kind: key.target.kind(),
                resource: key.target.resource(),
                area: key.target.area(),
                selected,
                fields,
                settings: (*provider.settings).clone(),
                codepage: game.codepage(),
                table: Rc::new(move |name| {
                    seen.borrow_mut().insert(name);
                    table(&game, &tables, name)
                }),
            };
            // The editor supplies the target (including the placement).
            // Bound the detail before it can collect in the reply queue.
            mg_plugin::run_preview(&provider.plugin, input, host).map_err(|e| {
                let detail = match e {
                    mg_plugin::PluginError::Script { message, .. } => message,
                    other => other.to_string(),
                };
                detail.chars().take(512).collect()
            })
        };
        let reads = reads.borrow_mut().drain().collect();
        Reply { key, revision, size, stop, reads, result }
    }
}

/// Count send through receipt, including discarded replies. This bounds
/// both channels even if the editor replaces its whole queue every frame.
pub(super) const QUEUE: usize = 256;

pub(super) struct Worker {
    pub send: mpsc::SyncSender<Work>,
    pub receive: mpsc::Receiver<Reply>,
    pub count: usize,
    pub bytes: usize,
}

impl Worker {
    pub(super) fn start(ctx: &egui::Context) -> Result<Self, String> {
        let (send, pending) = mpsc::sync_channel::<Work>(QUEUE);
        let (done, receive) = mpsc::channel();
        let repaint = ctx.clone();
        std::thread::Builder::new()
            .name("moonglow material previews".into())
            .spawn(move || {
                for work in pending {
                    if done.send(work.run()).is_err() {
                        break;
                    }
                    repaint.request_repaint();
                }
            })
            .map_err(|e| format!("Could not start material previews ({e})"))?;
        Ok(Self { send, receive, count: 0, bytes: 0 })
    }
}
