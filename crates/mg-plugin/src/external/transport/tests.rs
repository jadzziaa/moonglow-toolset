//! The transport against programs that behave and programs that don't.
//!
//! The programs are Python's, given whole on the command line. (The test
//! binary can't stand in for one: its harness writes to standard output
//! before a test runs.) They say "ready" on standard error where a test
//! acts on it, so no test counts on how fast a program starts.

use std::cell::Cell;
use std::process::Command;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use super::message::{self, Message};
use super::{END_WAIT, frame, run_within, stderr};

/// Past this a test's program is stopped: the transport hung.
const HUNG: Duration = Duration::from_secs(60);

/// The time a test that expects no wait at all is given, a busy machine's:
/// well under [`HUNG`] and the programs' own sleeps.
const PROMPT: Duration = Duration::from_secs(40);

/// What every program starts with.
const PRELUDE: &str = r#"
import json, os, signal, subprocess, sys, time
inp, out = sys.stdin.buffer, sys.stdout.buffer
def read():
    length = None
    while (line := inp.readline().strip()):
        length = int(line.split(b":")[1])
    return None if length is None else json.loads(inp.read(length))
def raw(data):
    out.write(data)
    out.flush()
def send(message):
    body = json.dumps(message).encode()
    raw(b"Content-Length: %d\r\n\r\n" % len(body) + body)
def request(method, *params):
    send({"jsonrpc": "2.0", "id": "a", "method": method, "params": params})
def call(method, *params):
    request(method, *params)
    return read()
def answer(result):
    send({"jsonrpc": "2.0", "id": 1, "result": result})
def say(text):
    print(text, file=sys.stderr, flush=True)
"#;

/// Python, or none: the test is skipped, or fails where skips are failures.
fn python() -> Option<&'static str> {
    static PYTHON: std::sync::OnceLock<Option<&str>> = std::sync::OnceLock::new();
    let found = *PYTHON.get_or_init(|| {
        ["python3", "python"].into_iter().find(|name| {
            Command::new(name)
                .args(["-c", "import sys; print(sys.version_info[0])"])
                .output()
                .is_ok_and(|o| o.status.success() && o.stdout.starts_with(b"3"))
        })
    });
    if found.is_none() {
        assert!(!mg_testkit::corpus_required(), "Python 3 not found");
        eprintln!("skipped: Python 3 not found");
    }
    found
}

/// What a job came to.
#[derive(Debug)]
struct Ran {
    result: Result<Value, String>,
    calls: Vec<(String, Value)>,
    log: Vec<String>,
    took: Duration,
}

impl Ran {
    fn error(&self) -> &str {
        self.result.as_ref().expect_err("the job should have failed")
    }
}

/// A job for the program `body`, canceled as soon as it says "ready" where
/// `cancel` is set.
fn job(body: &str, params: Value, cancel: bool, end_wait: Duration) -> Option<Ran> {
    let mut command = Command::new(python()?);
    command.args(["-I", "-c", &format!("{PRELUDE}{body}")]);
    let start = Instant::now();
    let ready = Cell::new(false);
    let mut calls = Vec::new();
    let mut log = Vec::new();
    let result = run_within(
        (super::FIRST_WAIT, end_wait),
        &mut command,
        params,
        || (),
        || match start.elapsed() {
            _ if cancel && ready.get() => Err("Canceled".into()),
            t if t > HUNG => Err("the test's time is over".into()),
            _ => Ok(()),
        },
        |method, params| {
            calls.push((method.to_string(), params.clone()));
            match method {
                "ctx.echo" => Ok(params),
                "ctx.big" => Ok(Value::String("x".repeat(frame::MOST_BODY))),
                _ => Err(format!("no {method} in the API")),
            }
        },
        |line| {
            ready.set(ready.get() || line == "ready");
            log.push(line.to_string());
        },
    );
    let took = start.elapsed();
    Some(Ran { result, calls, log, took })
}

/// [`job`], left to end by itself.
fn ran(body: &str) -> Option<Ran> {
    job(body, json!({ "api": "0.9" }), false, END_WAIT)
}

/// [`job`], canceled when the program is ready.
fn canceled(body: &str, params: Value) -> Option<Ran> {
    let ran = job(body, params, true, END_WAIT)?;
    assert_eq!(ran.result, Err("Canceled".to_string()), "check's own error, as it is");
    assert!(ran.took < PROMPT, "{:?}", ran.took);
    Some(ran)
}

/// Whether the process of PID `pid` ends (one no parent has waited for yet
/// counts as ended).
#[cfg(unix)]
fn ends(pid: &str) -> bool {
    let process = rustix::process::Pid::from_raw(pid.parse().unwrap()).unwrap();
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(10) {
        let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).unwrap_or_default();
        let zombie = stat.rsplit(')').next().is_some_and(|s| s.trim_start().starts_with('Z'));
        if zombie || rustix::process::test_kill_process(process).is_err() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    false
}

/// The PID a program said ("pid 123").
#[cfg(unix)]
fn pid(ran: &Ran) -> &str {
    ran.log.iter().find_map(|l| l.strip_prefix("pid ")).expect("no PID said")
}

#[test]
fn a_program_is_run_and_its_calls_are_answered() {
    let Some(ran) = ran(r#"
job = read()
say("starting")
first = call("ctx.echo", "guard.utc", {"deep": [1, None]})
second = call("ctx.echo")
answer([job, first, second])
assert read() is None, "the input is closed after the answer"
"#)
    else {
        return;
    };
    let params = json!(["guard.utc", { "deep": [1, null] }]);
    assert_eq!(
        ran.result,
        Ok(json!([
            { "jsonrpc": "2.0", "id": 1, "method": "run", "params": { "api": "0.9" } },
            { "jsonrpc": "2.0", "id": "a", "result": params },
            { "jsonrpc": "2.0", "id": "a", "result": [] },
        ]))
    );
    let echo = |params: &Value| ("ctx.echo".to_string(), params.clone());
    assert_eq!(ran.calls, [echo(&params), echo(&json!([]))]);
    assert_eq!(ran.log, ["starting"]);
}

/// Both kinds of error reach the program. It can still make another call.
#[test]
fn a_program_can_continue_after_an_unknown_method_or_oversize_result() {
    let body = r#"
read()
unknown = call("ctx.nope")["error"]["message"]
big = call("ctx.big")["error"]["message"]
answer([unknown, big, call("ctx.echo", "ok")["result"]])
"#;
    let Some(ran) = ran(body) else { return };
    let result = ran.result.unwrap();
    assert_eq!(result[0], "no ctx.nope in the API");
    assert!(result[1].as_str().unwrap().starts_with("the result is too big"), "{result}");
    assert_eq!(result[2], json!(["ok"]));
}

/// Output that is not the protocol's fails the job at once, though the
/// program would go on.
#[test]
fn malformed_output_fails_the_job() {
    for (body, why) in [
        (r#"print("Loading the tool", flush=True)"#, r#"wrote "Loading the tool""#),
        (r#"raw(b"Content-Length: 33554433\r\n\r\n")"#, "over the 33554432 allowed"),
        (r#"raw(b"Content-Length: 3\r\n\r\n{x}")"#, "not valid JSON"),
        (r#"send([{"jsonrpc": "2.0"}])"#, "not a JSON object"),
        (r#"send({"jsonrpc": "2.0", "method": "ctx.echo"})"#, "without an id"),
        (r#"send({"jsonrpc": "2.0", "id": 2, "result": 1})"#, "not the job's"),
    ] {
        let Some(ran) = ran(&format!("read()\n{body}\ntime.sleep(120)")) else { return };
        assert!(ran.error().contains(why), "{body}: {}", ran.error());
        assert!(ran.took < PROMPT, "{body}: {:?}", ran.took);
        assert!(ran.calls.is_empty(), "{body}");
    }
}

#[test]
fn output_that_ends_inside_a_message_fails_the_job() {
    let body = r#"
read()
raw(b'Content-Length: 50\r\n\r\n{"jsonrpc"')
"#;
    let Some(ran) = ran(body) else { return };
    assert!(ran.error().contains("ended inside a message (10 of 50 bytes)"), "{}", ran.error());
}

#[test]
fn the_program_s_own_error_fails_the_job() {
    let body = r#"
read()
send({"jsonrpc": "2.0", "id": 1, "error": {"code": 7, "message": "nothing is selected"}})
"#;
    let Some(ran) = ran(body) else { return };
    assert!(ran.error().ends_with(": nothing is selected"), "{}", ran.error());
}

/// The last line of a traceback says why.
#[test]
fn a_program_that_crashes_fails_the_job() {
    let body = r#"
read()
call("ctx.echo", "an edit")
raise ValueError("no such guard")
"#;
    let Some(ran) = ran(body) else { return };
    assert_eq!(ran.calls.len(), 1);
    let error = ran.error();
    assert!(error.contains("ended before it answered the job"), "{error}");
    assert!(error.contains("(it last said: ValueError: no such guard)"), "{error}");
}

#[test]
fn an_answer_does_not_count_where_the_program_then_fails() {
    let Some(ran) = ran("read()\nanswer(1)\nsys.exit(3)") else { return };
    let error = ran.error();
    assert!(error.contains("answered the job, and then failed (exit "), "{error}");
    assert!(error.contains(": 3)"), "{error}");
}

/// Calls after the answer are not made: the job was over.
#[test]
fn a_program_that_calls_after_its_answer_fails_the_job() {
    let body = r#"
read()
answer(1)
while True:
    request("ctx.echo", "a late edit")
"#;
    let Some(ran) = ran(body) else { return };
    assert!(ran.error().contains("sent another message after its answer"), "{}", ran.error());
    assert!(ran.calls.is_empty());
}

#[test]
fn a_program_that_does_not_end_fails_the_job() {
    for (body, why) in [
        ("answer(1)", "answered the job, and did not end"),
        ("os.close(1)", "closed its output without answering the job, and did not end"),
    ] {
        let body = format!("read()\n{body}\ntime.sleep(120)");
        let Some(ran) = job(&body, json!({}), false, Duration::from_millis(200)) else { return };
        assert!(ran.error().contains(why), "{}", ran.error());
        assert!(ran.took < PROMPT, "{:?}", ran.took);
    }
}

/// Cancel (or the time running out, which is the same to the transport)
/// is heard whatever the program is stuck at.
#[test]
fn a_job_is_canceled_whatever_its_program_does() {
    for body in [
        // Working.
        r#"read(); say("ready"); time.sleep(120)"#,
        // Halfway into a message.
        r#"read(); raw(b"Content-Length: 100\r\n\r\n{"); say("ready"); time.sleep(120)"#,
        // Answered, and not ending.
        r#"read(); answer(1); say("ready"); time.sleep(120)"#,
    ] {
        if canceled(body, json!({})).is_none() {
            return;
        }
    }
}

/// A job too big for the pipe, and a program that never reads it.
#[test]
fn a_program_that_does_not_read_its_input_is_canceled() {
    let params = json!({ "selection": "x".repeat(4 * 1024 * 1024) });
    canceled("say(\"ready\")\ntime.sleep(120)", params);
}

/// Calls without end, whose replies are never read.
#[test]
fn a_program_that_floods_its_output_is_canceled() {
    let body = r#"
say("ready")
while True:
    request("ctx.echo", "x" * 1000)
"#;
    canceled(body, json!({}));
}

#[test]
fn a_flood_of_errors_is_read_and_the_log_bounded() {
    let body = r#"
read()
sys.stderr.write(("x" * 1023 + "\n") * 8192)
sys.stderr.flush()
answer(1)
"#;
    let Some(ran) = ran(body) else { return };
    assert_eq!(ran.result, Ok(json!(1)));
    let (last, lines) = ran.log.split_last().unwrap();
    assert!(last.ends_with("more bytes were not logged)"), "{last}");
    assert!(lines.iter().map(String::len).sum::<usize>() <= stderr::MOST_KEPT);
}

/// A process the program leaves running, its pipes open, is stopped and
/// does not hold the job up.
#[cfg(unix)]
#[test]
fn what_a_program_leaves_running_is_stopped() {
    let body = r#"
read()
left = subprocess.Popen([sys.executable, "-c", "import time; time.sleep(120)"])
say("pid %d" % left.pid)
answer(1)
"#;
    let Some(ran) = ran(body) else { return };
    assert_eq!(ran.result, Ok(json!(1)));
    assert!(ran.took < PROMPT, "{:?}", ran.took);
    assert!(ends(pid(&ran)), "still running");
}

/// One in a session of its own is out of reach (as documented), and still
/// does not hold the job up.
#[cfg(unix)]
#[test]
fn a_process_out_of_reach_does_not_hold_the_job_up() {
    let body = r#"
read()
left = subprocess.Popen(
    [sys.executable, "-c", "import time; time.sleep(120)"], start_new_session=True
)
say("pid %d" % left.pid)
answer(1)
"#;
    let Some(ran) = ran(body) else { return };
    let left = rustix::process::Pid::from_raw(pid(&ran).parse().unwrap()).unwrap();
    let _ = rustix::process::kill_process(left, rustix::process::Signal::KILL);
    assert_eq!(ran.result, Ok(json!(1)));
    assert!(ran.took < PROMPT, "{:?}", ran.took);
}

/// A program and its child that refuse to end when asked are killed.
#[cfg(unix)]
#[test]
fn a_program_that_ignores_the_signal_is_killed_with_its_children() {
    let body = r#"
signal.signal(signal.SIGTERM, signal.SIG_IGN)
left = subprocess.Popen([sys.executable, "-c", "import time; time.sleep(120)"])
say("pid %d" % left.pid)
say("ready")
time.sleep(120)
"#;
    let Some(ran) = canceled(body, json!({})) else { return };
    assert!(ends(pid(&ran)), "still running");
}

#[test]
fn a_program_that_is_not_there_is_named() {
    let mut command = Command::new("moonglow-test-no-such-program");
    let never = |_: &str, _: Value| -> Result<Value, String> { panic!("no program to call") };
    let e = run_within(
        (super::FIRST_WAIT, END_WAIT),
        &mut command,
        json!({}),
        || (),
        || Ok(()),
        never,
        |_| (),
    )
    .unwrap_err();
    assert!(e.starts_with("moonglow-test-no-such-program did not start: "), "{e}");
    // (Canceled before it starts, it is not started.)
    let canceled = || Err("Canceled".to_string());
    let e = run_within(
        (super::FIRST_WAIT, END_WAIT),
        &mut command,
        json!({}),
        || (),
        canceled,
        never,
        |_| (),
    )
    .unwrap_err();
    assert_eq!(e, "Canceled");
}

#[test]
fn a_frame_is_read_back_and_a_cut_one_refused() {
    let message = json!({ "text": "an ogre\r\n\r\nand \u{e9}" });
    let bytes = frame::write(&message).unwrap();
    let two = [bytes.as_slice(), bytes.as_slice()].concat();
    let mut input = two.as_slice();
    for _ in 0..2 {
        let body = frame::read(&mut input).unwrap().unwrap();
        assert_eq!(serde_json::from_slice::<Value>(&body).unwrap(), message);
    }
    assert_eq!(frame::read(&mut input), Ok(None));
    for cut in 1..bytes.len() {
        let e = frame::read(&mut &bytes[..cut]).unwrap_err();
        assert!(e.contains("ended inside a message"), "cut at {cut}: {e}");
    }
}

#[test]
fn a_header_is_held_to_the_protocol() {
    let read = |text: &str| frame::read(&mut text.as_bytes());
    let body = Ok(Some(b"{}".to_vec()));
    let long = "x".repeat(frame::MOST_HEADER + 1);
    assert_eq!(read("content-length:2\n\n{}"), body);
    assert_eq!(read("Content-Type: application/json\r\nContent-Length: 2\r\n\r\n{}"), body);
    for (text, why) in [
        ("\r\n{}", "without a Content-Length"),
        ("Content-Length: 2\r\nContent-Length: 2\r\n\r\n{}", "two Content-Lengths"),
        ("Content-Length: -2\r\n\r\n{}", "no number"),
        ("Content-Length: +2\r\n\r\n{}", "no number"),
        ("Content-Length:\r\n\r\n{}", "no number"),
        ("Content-Length: 99999999999999999999999\r\n\r\n{}", "allowed"),
        ("Warning: old Python\nContent-Length: 2\r\n\r\n{}", "Warning: old Python"),
        (long.as_str(), "header is over"),
    ] {
        let e = read(text).unwrap_err();
        assert!(e.contains(why), "{text:.60}: {e}");
    }
}

#[test]
fn a_message_too_big_is_not_framed() {
    let e = frame::write(&Value::String("x".repeat(frame::MOST_BODY))).unwrap_err();
    assert!(e.contains("allowed"), "{e}");
}

#[test]
fn a_message_is_a_call_or_the_answer() {
    let read = |message: Value| message::read(&serde_json::to_vec(&message).unwrap());
    let call =
        |id: Value, params: Value| Ok(Message::Call { id, method: "ctx.log".to_string(), params });
    let bare = json!({ "jsonrpc": "2.0", "id": 1, "method": "ctx.log" });
    assert_eq!(read(bare), call(json!(1), json!([])));
    let full = json!({ "jsonrpc": "2.0", "id": "b", "method": "ctx.log", "params": [1] });
    assert_eq!(read(full), call(json!("b"), json!([1])));
    let nothing = json!({ "jsonrpc": "2.0", "id": 1, "result": null });
    assert_eq!(read(nothing), Ok(Message::Answer(Ok(Value::Null))));

    for (message, why) in [
        (json!({ "id": 1, "result": 1 }), "jsonrpc"),
        (json!({ "jsonrpc": "2.0", "id": null, "method": "m" }), "without an id"),
        (json!({ "jsonrpc": "2.0", "id": 1, "method": 5 }), "not text"),
        (json!({ "jsonrpc": "2.0", "id": 1, "method": "m", "params": {} }), "not an array"),
        (json!({ "jsonrpc": "2.0", "id": 1, "method": "m", "result": 1 }), "both a call"),
        (json!({ "jsonrpc": "2.0", "id": 1 }), "one of result and error"),
        (json!({ "jsonrpc": "2.0", "id": 1, "result": 1, "error": {} }), "one of result"),
        (json!({ "jsonrpc": "2.0", "id": 1, "error": "no" }), "error without a message"),
    ] {
        let text = message.to_string();
        let e = read(message).unwrap_err();
        assert!(e.contains(why), "{text}: {e}");
    }
    let deep = "[".repeat(100_000);
    assert!(message::read(deep.as_bytes()).unwrap_err().contains("not valid JSON"));
}

#[test]
fn a_program_must_start_talking_or_finish() {
    let Some(py) = python() else { return };
    for params in [json!({}), json!({"selection":"x".repeat(2*1024*1024)})] {
        let mut command = Command::new(py);
        command.args(["-I", "-c", "import time; time.sleep(90)"]);
        let error = run_within(
            (Duration::from_millis(250), END_WAIT),
            &mut command,
            params,
            || (),
            || Ok(()),
            |_, _| unreachable!(),
            |_| (),
        )
        .unwrap_err();
        assert!(error.contains("gave no first message"), "{error}");
    }
}
