//! What a message says: the JSON-RPC 2.0 the job speaks, one request at a
//! time (no batches, and no notifications: every call is answered).

use serde_json::{Value, json};

use super::frame;

/// The id of the host's one request, `run`. (The program's calls have ids
/// of its own choosing, which may be the same.)
pub(super) const RUN_ID: u64 = 1;

/// JSON-RPC's range for a server's own errors: `call` gives text alone, so
/// a method it doesn't know is told by the text, not by a code.
const CALL_FAILED: i64 = -32000;

/// A message from the program.
#[derive(Debug, PartialEq)]
pub(super) enum Message {
    /// A call of the API; `params` is an array.
    Call { id: Value, method: String, params: Value },
    /// The answer to `run`: the job's result, or why the program failed.
    Answer(Result<Value, String>),
}

/// Reads a message's bytes. (serde_json refuses JSON nested deeper than
/// 128, so a hostile one can't run the stack out.)
pub(super) fn read(bytes: &[u8]) -> Result<Message, String> {
    let message: Value = serde_json::from_slice(bytes)
        .map_err(|e| format!("sent a message that is not valid JSON: {e}"))?;
    let Value::Object(mut message) = message else {
        return Err("sent a message that is not a JSON object".into());
    };
    if message.get("jsonrpc") != Some(&json!("2.0")) {
        return Err("sent a message without \"jsonrpc\": \"2.0\"".into());
    }
    let id = message.remove("id");
    let (result, error) = (message.remove("result"), message.remove("error"));
    if let Some(method) = message.remove("method") {
        let Value::String(method) = method else {
            return Err("sent a call whose method is not text".into());
        };
        if result.is_some() || error.is_some() {
            return Err(format!("sent a message that is both a call ({method}) and an answer"));
        }
        let Some(id @ (Value::String(_) | Value::Number(_))) = id else {
            return Err(format!("called {method} without an id (a number or text)"));
        };
        let params = message.remove("params").unwrap_or_else(|| json!([]));
        if !params.is_array() {
            return Err(format!("called {method} with params that are not an array"));
        }
        return Ok(Message::Call { id, method, params });
    }
    if id != Some(json!(RUN_ID)) {
        return Err(format!("sent an answer whose id is not the job's ({RUN_ID})"));
    }
    match (result, error) {
        (Some(result), None) => Ok(Message::Answer(Ok(result))),
        (None, Some(error)) => match error.get("message").and_then(Value::as_str) {
            Some(text) => Ok(Message::Answer(Err(text.to_string()))),
            None => Err("sent an error without a message".into()),
        },
        _ => Err("sent an answer that does not have one of result and error".into()),
    }
}

/// The framed request that starts the job.
pub(super) fn run(params: Value) -> Result<Vec<u8>, String> {
    let mut request = message(&json!(RUN_ID), "params", params);
    request["method"] = json!("run");
    frame::write(&request)
}

/// The framed reply to the call `id`. A result too big to send is an error
/// the program is told of, so it can ask for less.
pub(super) fn reply(id: &Value, result: Result<Value, String>) -> Result<Vec<u8>, String> {
    let failed =
        |text: String| message(id, "error", json!({ "code": CALL_FAILED, "message": text }));
    let reply = match result {
        Ok(value) => message(id, "result", value),
        Err(e) => failed(e),
    };
    frame::write(&reply)
        .or_else(|e| frame::write(&failed(format!("the result is too big to send: {e}"))))
}

/// A message with one member of its own. (Put in by itself: `json!` would
/// copy a big one.)
fn message(id: &Value, member: &str, value: Value) -> Value {
    let mut message = json!({ "jsonrpc": "2.0", "id": id });
    message[member] = value;
    message
}
