"""A Moonglow program plugin. Use stdout only for replies and API calls."""
import json
import sys


def read():
    stream = sys.stdin.buffer
    length = None
    for header in stream:
        if not header.strip():
            break
        name, _, value = header.partition(b":")
        if name.lower() == b"content-length":
            length = int(value)
    if length is None or not 0 < length <= 32 * 1024 * 1024:
        raise ValueError("expected a Moonglow request or response")
    return json.loads(stream.read(length))


def send(message):
    body = json.dumps({"jsonrpc": "2.0", **message}, allow_nan=False).encode()
    sys.stdout.buffer.write(b"Content-Length: %d\r\n\r\n" % len(body) + body)
    sys.stdout.buffer.flush()


def call(method, *params):
    # Only one call is outstanding at a time.
    send({"method": method, "id": "call", "params": params})
    reply = read()
    if "error" in reply:
        raise ValueError(reply["error"]["message"])
    return reply["result"]


def run(job):
    findings = []
    changed = 0
    for name in call("ctx.module:resources", "utc"):
        tag = call("ctx.module:gff", name).get("Tag", "")
        if tag == tag.upper():
            continue
        if job["kind"] == "command":
            call("ctx.edit:set", name, "Tag", tag.upper())
            changed += 1
        else:
            fix = call("ctx.fix", "Upper-case this tag")
            call("fix:set", fix, name, "Tag", tag.upper())
            findings.append({
                "resource": name,
                "at": "Tag",
                "message": 'tag "%s" is not upper case' % tag,
                "fix": fix,
            })
    if job["kind"] == "check":
        return findings
    call("ctx.log:info", "%d creature tags changed" % changed)
    return {"label": "Upper-case creature tags"}


if __name__ == "__main__":
    request = read()
    result = run(request["params"])
    send({"id": request["id"], "result": result})
