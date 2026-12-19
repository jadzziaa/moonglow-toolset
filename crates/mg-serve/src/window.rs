//! The game's Windows server has a window of its own. Its standard
//! streams don't carry the console or its module-loaded message.

use super::Tail;
use std::io;
use std::net::{Ipv4Addr, UdpSocket};
use std::path::Path;
use std::time::{Duration, Instant};

pub(super) fn uses_window(server: &Path) -> bool {
    server
        .file_name()
        .is_some_and(|name| name.to_str().is_some_and(|s| s.eq_ignore_ascii_case("nwserver.exe")))
}

/// Ask just this window to close, giving it time to flush the logs
/// and database. Never let the helper block shutdown indefinitely.
#[cfg(windows)]
pub(super) fn ask_to_close(pid: u32, patience: Duration) -> bool {
    use std::os::windows::process::CommandExt;
    use std::process::Command;
    let Some(root) = std::env::var_os("SystemRoot") else { return false };
    if patience.is_zero() {
        return false;
    }
    let mut close = Command::new(Path::new(&root).join("System32").join("taskkill.exe"));
    // Without /F, taskkill asks the window to close.
    close.args(["/PID", &pid.to_string()]).creation_flags(0x0800_0000);
    mg_core::process::output_within(&mut close, patience).is_ok_and(|out| out.status.success())
}

#[cfg(not(windows))]
pub(super) fn ask_to_close(_pid: u32, _patience: Duration) -> bool {
    false
}

/// The game's server information reply to BNXI includes the module's
/// file stem. The earlier BNES reply can give the right session name
/// when loading failed. In that case BNXR reports "No Module".
fn running(reply: &[u8], port: u16, module: &str) -> bool {
    // BNXR, little-endian port, thirteen bytes of server options,
    // then the byte count and name. Ignore the version and build after it.
    !module.is_empty()
        && reply.starts_with(b"BNXR")
        && reply.get(4..6) == Some(port.to_le_bytes().as_slice())
        && reply.get(19).is_some_and(|&len| usize::from(len) == module.len())
        && reply
            .get(20..20 + module.len())
            .is_some_and(|m| m.eq_ignore_ascii_case(module.as_bytes()))
}

#[derive(Debug)]
pub(super) struct Startup {
    log: Tail,
    engine: Tail,
    module: String,
    private: bool,
    loading: bool,
    failed: bool,
    pub(super) asked_to_stop: bool,
    outcome: Option<Result<(), &'static str>>,
    query: UdpSocket,
    request: [u8; 6],
    port: u16,
    next: Instant,
}

impl Startup {
    pub(super) fn new(
        port: u16,
        module: &str,
        private: bool,
        log: Tail,
        engine: Tail,
    ) -> io::Result<Self> {
        let query = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0))?;
        query.connect((Ipv4Addr::LOCALHOST, port))?;
        query.set_nonblocking(true)?;
        let mut request = *b"BNXI\0\0";
        request[4..].copy_from_slice(&query.local_addr()?.port().to_le_bytes());
        Ok(Self {
            log,
            engine,
            module: module.to_owned(),
            private,
            loading: false,
            failed: false,
            asked_to_stop: false,
            outcome: None,
            query,
            request,
            port,
            next: Instant::now(),
        })
    }

    /// Check both the fresh log and the module on the requested port.
    /// Never block the caller's loop waiting for a reply.
    pub(super) fn poll(&mut self, ended: bool) -> Option<Result<(), &'static str>> {
        if self.outcome.is_some() {
            return self.outcome;
        }
        for line in self.log.more() {
            if line
                .split_once("Loading Module: ")
                .is_some_and(|(_, name)| name.trim().eq_ignore_ascii_case(&self.module))
            {
                self.loading = true;
            }
            // This belongs to the server options at startup. Once the
            // module has loaded its scripts can log arbitrary text.
            if self.private && line.ends_with("] Post Game To Internet: YES") {
                self.outcome =
                    Some(Err("the Windows server reported public listing on a private start"));
                return self.outcome;
            }
        }
        self.failed |= self.engine.more().iter().any(|line| line.contains("LoadModule() Failed:"));
        if !self.loading {
            return None;
        }
        let mut bytes = [0; 1024];
        if let Ok(n) = self.query.recv(&mut bytes) {
            if !ended && running(&bytes[..n], self.port, &self.module) {
                self.outcome = Some(Ok(()));
            } else if self.failed && running(&bytes[..n], self.port, "No Module") {
                self.outcome = Some(Err("the Windows server could not load the module"));
            }
        }
        // The game can share this log. An exit we requested is no
        // evidence that a load error there came from our server.
        if self.failed && ended && !self.asked_to_stop {
            self.outcome = Some(Err("the Windows server ended while loading the module"));
        }
        if !ended && self.outcome.is_none() && Instant::now() >= self.next {
            let _ = self.query.send(&self.request);
            self.next = Instant::now() + Duration::from_millis(250);
        }
        self.outcome
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reply(port: u16, name: &str) -> Vec<u8> {
        let mut packet = b"BNXR".to_vec();
        packet.extend_from_slice(&port.to_le_bytes());
        packet.extend([0; 13]);
        packet.push(name.len() as u8);
        packet.extend_from_slice(name.as_bytes());
        packet
    }

    #[test]
    fn a_reply_has_to_name_the_module_on_this_port() {
        let p = reply(5121, "Test");
        for length in 0..p.len() {
            assert!(!running(&p[..length], 5121, "test"));
        }
        assert!(running(&p, 5121, "test"));
        assert!(!running(&p, 5121, "tes"));
        assert!(!running(&p, 5122, "test"));
        assert!(!running(&reply(5121, "No Module"), 5121, "test"));
        let mut name = p;
        name[2] = b'E';
        assert!(!running(&name, 5121, "test"));
    }

    #[test]
    fn both_the_new_start_and_the_running_module_must_be_seen() {
        let dir = mg_testkit::scratch_dir("server-window-ready");
        let file = dir.join("log");
        std::fs::write(&file, "[old] Loading Module: test\n").unwrap();
        let mock = UdpSocket::bind("127.0.0.1:0").unwrap();
        let port = mock.local_addr().unwrap().port();
        let mut startup = Startup::new(
            port,
            "test",
            true,
            Tail::before_start(file.clone()).unwrap(),
            Tail::new(dir.join("engine")),
        )
        .unwrap();
        assert_eq!(startup.poll(false), None);
        assert!(!startup.loading);
        std::fs::write(&file, "[now] Loading Module: other\r\n").unwrap();
        assert_eq!(startup.poll(false), None);
        assert!(!startup.loading);
        std::fs::write(&file, "[now] Loading Module: other\r\n[now] Loading Module: test\r\n")
            .unwrap();
        assert_eq!(startup.poll(false), None);
        let mut got = [0; 32];
        mock.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        let (n, from) = mock.recv_from(&mut got).unwrap();
        assert_eq!(n, 6);
        assert_eq!(&got[..4], b"BNXI");
        assert_eq!(got[4..6], from.port().to_le_bytes());
        mock.send_to(&reply(port, "other"), from).unwrap();
        assert_eq!(startup.poll(false), None);
        mock.send_to(&reply(port, "test"), from).unwrap();
        let until = Instant::now() + Duration::from_secs(5);
        while startup.poll(false).is_none() {
            assert!(Instant::now() < until);
            std::thread::sleep(Duration::from_millis(10));
        }
        std::fs::write(dir.join("engine"), "LoadModule() Failed: later change\n").unwrap();
        assert_eq!(startup.poll(false), Some(Ok(())));
    }

    #[test]
    fn an_error_in_the_shared_log_alone_does_not_mean_the_server_failed() {
        let dir = mg_testkit::scratch_dir("server-window-failure");
        let mock = UdpSocket::bind("127.0.0.1:0").unwrap();
        let port = mock.local_addr().unwrap().port();
        let mut server = Startup::new(
            port,
            "test",
            true,
            Tail::new(dir.join("log")),
            Tail::new(dir.join("engine")),
        )
        .unwrap();
        std::fs::write(dir.join("engine"), "E LoadModule() Failed: unrecognized file\r\n").unwrap();
        std::fs::write(dir.join("log"), "[now] Loading Module: test\n").unwrap();
        assert_eq!(server.poll(false), None);
        let from = server.query.local_addr().unwrap();
        mock.send_to(&reply(port, "No Module"), from).unwrap();
        let until = Instant::now() + Duration::from_secs(5);
        while server.poll(false).is_none() {
            assert!(Instant::now() < until);
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(matches!(server.poll(false), Some(Err(_))));
    }

    #[test]
    fn the_listing_message_is_checked_only_for_a_private_start() {
        let dir = mg_testkit::scratch_dir("server-window-listing");
        let mock = UdpSocket::bind("127.0.0.1:0").unwrap();
        let port = mock.local_addr().unwrap().port();
        std::fs::write(dir.join("log"), "[now] Post Game To Internet: YES\r\n").unwrap();
        for private in [true, false] {
            let mut server = Startup::new(
                port,
                "test",
                private,
                Tail::new(dir.join("log")),
                Tail::new(dir.join("engine")),
            )
            .unwrap();
            assert_eq!(matches!(server.poll(false), Some(Err(_))), private);
        }
    }
}
