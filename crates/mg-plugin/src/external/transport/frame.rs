//! A message's frame: `Content-Length: N`, an empty line and N bytes of
//! JSON, as the language server protocol has it.

use std::io::{BufRead, Read};

use serde_json::Value;

/// The most bytes a message may have, either way.
pub(super) const MOST_BODY: usize = 32 * 1024 * 1024;

/// The most bytes a message's header may have.
pub(super) const MOST_HEADER: usize = 4 * 1024;

/// A message with its header, or why it can't be sent.
pub(super) fn write(message: &Value) -> Result<Vec<u8>, String> {
    let body = serde_json::to_vec(message).map_err(|e| e.to_string())?;
    if body.len() > MOST_BODY {
        return Err(format!("a message of {} bytes, over the {MOST_BODY} allowed", body.len()));
    }
    let mut out = format!("Content-Length: {}\r\n\r\n", body.len()).into_bytes();
    out.extend_from_slice(&body);
    Ok(out)
}

/// The next message's bytes; none where the output ends between messages.
pub(super) fn read(input: &mut impl BufRead) -> Result<Option<Vec<u8>>, String> {
    let Some(length) = read_header(input)? else { return Ok(None) };
    // (The room is made as the bytes come, not on the header's word.)
    let mut body = Vec::new();
    input.by_ref().take(length as u64).read_to_end(&mut body).map_err(unreadable)?;
    if body.len() < length {
        return Err(format!(
            "its output ended inside a message ({} of {length} bytes)",
            body.len()
        ));
    }
    Ok(Some(body))
}

/// The length a header gives, the header read past its empty line.
fn read_header(input: &mut impl BufRead) -> Result<Option<usize>, String> {
    let mut length = None;
    let mut left = MOST_HEADER;
    loop {
        let mut line = Vec::new();
        input.by_ref().take(left as u64).read_until(b'\n', &mut line).map_err(unreadable)?;
        if line.is_empty() && left == MOST_HEADER {
            return Ok(None);
        }
        left -= line.len();
        if line.pop_if(|b| *b == b'\n').is_none() {
            return Err(if left == 0 {
                format!("a message's header is over {MOST_HEADER} bytes ({})", shown(&line))
            } else {
                format!("its output ended inside a message's header ({})", shown(&line))
            });
        }
        line.pop_if(|b| *b == b'\r');
        if line.is_empty() {
            return length.map(Some).ok_or_else(|| "a message without a Content-Length".into());
        }
        match header(&line) {
            Some(("content-length", value)) => {
                if length.is_some() {
                    return Err("a message with two Content-Lengths".into());
                }
                length = Some(body_length(value)?);
            }
            Some(("content-type", _)) => {}
            _ => {
                return Err(format!(
                    "wrote {} to its standard output, where only messages go (text for the log \
                     goes to standard error)",
                    shown(&line)
                ));
            }
        }
    }
}

/// A header line this protocol has: its name in small letters and its value.
fn header(line: &[u8]) -> Option<(&'static str, &str)> {
    let (name, value) = std::str::from_utf8(line).ok()?.split_once(':')?;
    let known = ["content-length", "content-type"];
    let name = known.into_iter().find(|k| k.eq_ignore_ascii_case(name))?;
    Some((name, value.trim()))
}

fn body_length(value: &str) -> Result<usize, String> {
    if value.is_empty() || !value.bytes().all(|b| b.is_ascii_digit()) {
        return Err(format!("a Content-Length that is no number ({})", shown(value.as_bytes())));
    }
    // (All digits: one that does not parse is too big for the type.)
    match value.parse::<usize>() {
        Ok(n) if n <= MOST_BODY => Ok(n),
        _ => Err(format!(
            "a message of {} bytes, over the {MOST_BODY} allowed",
            value.chars().take(24).collect::<String>()
        )),
    }
}

/// The start of what the program wrote, quoted for an error.
fn shown(bytes: &[u8]) -> String {
    let text = String::from_utf8_lossy(&bytes[..bytes.len().min(80)]).into_owned();
    format!("{text:?}")
}

fn unreadable(e: std::io::Error) -> String {
    format!("its output can't be read: {e}")
}
