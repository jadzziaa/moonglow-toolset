//! One job of an external plugin: its program is started, sent `run` as a
//! JSON-RPC 2.0 request, has its calls of the API answered one at a time,
//! and gives the job's result.
//!
//! Messages are framed as the language server's are ([`frame`]), and what
//! the program says on its standard error goes to the log. The program is
//! never trusted to behave: the job's thread touches none of its pipes
//! ([`process`]), so `check` (cancel, the time allowed) is asked however
//! the program hangs, except while the host itself answers a call.
//!
//! A job succeeds only if the program answers `run`, says nothing more,
//! ends by itself with exit status 0, and `check` is content to the last.
//! Anything else is an error, and the caller must then drop the edits its
//! `call` gathered.

mod frame;
mod message;
mod process;
mod stderr;
#[cfg(test)]
mod tests;

use std::cell::Cell;
use std::process::Command;
use std::time::{Duration, Instant};

use serde_json::Value;

use message::Message;
use process::Program;

/// How long a program has to end once it has answered `run` or closed its
/// output.
const END_WAIT: Duration = Duration::from_secs(10);
#[cfg(test)]
const FIRST_WAIT: Duration = super::BATCH_BUDGET;

/// Runs `command` for one job and returns what it answers `run` with.
///
/// `params` are `run`'s. `check` is asked all along and its error, which
/// stops the program, is returned as it is. `call` answers one call of the
/// API: its error goes back to the program, which may go on. `log` gets
/// each line of the program's standard error.
///
/// The command's pipes, its process group (Unix) and its creation flags
/// (Windows) are set here; the rest is the caller's.
pub(super) fn run(
    command: &mut Command,
    params: Value,
    started: impl FnOnce(),
    check: impl FnMut() -> Result<(), String>,
    call: impl FnMut(&str, Value) -> Result<Value, String>,
    log: impl FnMut(&str),
) -> Result<Value, String> {
    // Batch jobs have a total budget. In the window a long computation
    // can be canceled, even before the first API call.
    run_within((Duration::MAX, END_WAIT), command, params, started, check, call, log)
}

/// [`run`], with the time to the first message and the time allowed to exit.
fn run_within(
    waits: (Duration, Duration),
    command: &mut Command,
    params: Value,
    started: impl FnOnce(),
    mut check: impl FnMut() -> Result<(), String>,
    mut call: impl FnMut(&str, Value) -> Result<Value, String>,
    mut log: impl FnMut(&str),
) -> Result<Value, String> {
    check()?;
    let name = command.get_program().to_string_lossy().into_owned();
    let request = message::run(params).map_err(|e| format!("{name}: the job is too big: {e}"))?;
    let mut program = Program::start(command).map_err(|e| format!("{name} did not start: {e}"))?;

    started();
    // Whether the error is `check`'s own, not the program's.
    let stopped = Cell::new(false);
    let said = program.said();
    let mut tick = || {
        for line in said.take_lines(false) {
            log(&line);
        }
        check().inspect_err(|_| stopped.set(true))
    };
    let result = talk(&mut program, request, waits, &mut tick, &mut call);
    // (Stopped before the last of its standard error is read: a program it
    // left running may hold that open.)
    program.stop();
    program.wait_said();
    for line in said.take_lines(true) {
        log(&line);
    }

    let result = result.and_then(|value| {
        check().inspect_err(|_| stopped.set(true))?;
        Ok(value)
    });
    result.map_err(|e| match said.last_line() {
        _ if stopped.get() => e,
        Some(last) => format!("{name}: {e} (it last said: {last})"),
        None => format!("{name}: {e}"),
    })
}

/// The job's talk with the program, to the program's end.
fn talk(
    program: &mut Program,
    request: Vec<u8>,
    (first_wait, end_wait): (Duration, Duration),
    tick: &mut dyn FnMut() -> Result<(), String>,
    call: &mut dyn FnMut(&str, Value) -> Result<Value, String>,
) -> Result<Value, String> {
    let mut message = {
        let mut start = within(first_wait, "gave no first message in time", tick);
        program.send(request, &mut start)?;
        program.next(&mut start)?
    };
    let answer = loop {
        let Some(bytes) = message else {
            let status = program.wait(&mut within(
                end_wait,
                "closed its output without answering the job, and did not end",
                tick,
            ))?;
            return Err(format!("ended before it answered the job ({status})"));
        };
        match message::read(&bytes)? {
            Message::Answer(answer) => break answer?,
            Message::Call { id, method, params } => {
                let reply = message::reply(&id, call(&method, params))?;
                program.send(reply, tick)?;
                message = program.next(tick)?;
            }
        }
    };
    program.close_input();
    let mut tick = within(end_wait, "answered the job, and did not end", tick);
    if program.next(&mut tick)?.is_some() {
        return Err("sent another message after its answer to the job".into());
    }
    let status = program.wait(&mut tick)?;
    if status.success() {
        Ok(answer)
    } else {
        Err(format!("answered the job, and then failed ({status})"))
    }
}

/// `tick`, failing with `late` once `limit` has passed.
fn within<'a>(
    limit: Duration,
    late: &'a str,
    tick: &'a mut dyn FnMut() -> Result<(), String>,
) -> impl FnMut() -> Result<(), String> + 'a {
    let start = Instant::now();
    move || {
        tick()?;
        if start.elapsed() < limit { Ok(()) } else { Err(late.to_string()) }
    }
}
