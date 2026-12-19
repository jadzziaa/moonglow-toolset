//! The program's process and its three pipes, each on a thread of its own.
//!
//! The threads are never waited for without a limit: a program that puts a
//! child outside its process group can hold a pipe open for as long as it
//! likes, and its thread is then left to end with it.

use std::io::{BufReader, Write};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use super::frame;
use super::stderr::Said;

/// How often the job's thread looks up from waiting.
const TICK: Duration = Duration::from_millis(20);

/// How long the pipes are still read after the program has ended and what
/// it started was stopped.
const PIPE_WAIT: Duration = Duration::from_secs(1);

/// How long a stopped program has to end before it is killed.
#[cfg(unix)]
const TERM_WAIT: Duration = Duration::from_secs(2);

/// A running program; dropped, it is stopped with what it started.
#[derive(Debug)]
pub(super) struct Program {
    child: Child,
    /// Its exit status, once it was waited for.
    status: Option<ExitStatus>,
    /// Its messages. (No room in the channel: a program that floods is held
    /// by its own full pipe, one message waiting here.)
    incoming: Option<Receiver<Result<Vec<u8>, String>>>,
    /// Messages to its input, and word of each written.
    outgoing: Option<Sender<Vec<u8>>>,
    written: Option<Receiver<()>>,
    said: Arc<Said>,
    said_reader: Option<JoinHandle<()>>,
}

impl Program {
    pub(super) fn start(command: &mut Command) -> std::io::Result<Program> {
        command.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
        #[cfg(unix)]
        std::os::unix::process::CommandExt::process_group(command, 0);
        #[cfg(windows)]
        std::os::windows::process::CommandExt::creation_flags(command, NO_WINDOW);
        // On Unix a concurrent fork may still hold the staged executable
        // open for writing until exec closes its inherited descriptors.
        let mut tries = 0;
        let child = loop {
            match command.spawn() {
                Err(e) if e.kind() == std::io::ErrorKind::ExecutableFileBusy && tries < 50 => {
                    tries += 1;
                    std::thread::sleep(TICK);
                }
                result => break result?,
            }
        };
        // (Made before the threads: one that can't start stops the program.)
        let mut program = Program {
            child,
            status: None,
            incoming: None,
            outgoing: None,
            written: None,
            said: Arc::default(),
            said_reader: None,
        };

        if let Some(pipe) = program.child.stdout.take() {
            let (send, receive) = mpsc::sync_channel(0);
            thread("plugin program output", move || {
                let mut pipe = BufReader::new(pipe);
                while let Some(message) = frame::read(&mut pipe).transpose() {
                    let last = message.is_err();
                    if send.send(message).is_err() || last {
                        return;
                    }
                }
            })?;
            program.incoming = Some(receive);
        }
        if let Some(mut pipe) = program.child.stdin.take() {
            let (send, receive) = mpsc::channel::<Vec<u8>>();
            let (done, written) = mpsc::channel();
            thread("plugin program input", move || {
                for message in receive {
                    let sent = pipe.write_all(&message).and_then(|()| pipe.flush());
                    if sent.is_err() || done.send(()).is_err() {
                        return;
                    }
                }
            })?;
            program.outgoing = Some(send);
            program.written = Some(written);
        }
        if let Some(pipe) = program.child.stderr.take() {
            let said = program.said.clone();
            program.said_reader = Some(thread("plugin program errors", move || said.read(pipe))?);
        }
        Ok(program)
    }

    /// What it says on its standard error.
    pub(super) fn said(&self) -> Arc<Said> {
        self.said.clone()
    }

    /// Sends a message and waits until it is written, asking `tick`
    /// meanwhile. A program that has closed its input or ended is no error
    /// here: what it says next, or its exit status, tells more.
    pub(super) fn send(
        &mut self,
        message: Vec<u8>,
        tick: &mut dyn FnMut() -> Result<(), String>,
    ) -> Result<(), String> {
        if self.outgoing.as_ref().is_none_or(|outgoing| outgoing.send(message).is_err()) {
            return Ok(());
        }
        loop {
            let Some(written) = &self.written else { return Ok(()) };
            match written.recv_timeout(TICK) {
                Err(RecvTimeoutError::Timeout) => {}
                Ok(()) | Err(RecvTimeoutError::Disconnected) => return Ok(()),
            }
            tick()?;
            if self.ended()? {
                return Ok(());
            }
        }
    }

    /// Closes its input, so that a program reading it to the end ends.
    pub(super) fn close_input(&mut self) {
        self.outgoing = None;
    }

    /// Its next message; none once its output is closed, or once it has
    /// ended and its output says no more.
    pub(super) fn next(
        &mut self,
        tick: &mut dyn FnMut() -> Result<(), String>,
    ) -> Result<Option<Vec<u8>>, String> {
        let mut ended_at: Option<Instant> = None;
        loop {
            tick()?;
            let Some(incoming) = &self.incoming else { return Ok(None) };
            match incoming.recv_timeout(TICK) {
                Ok(message) => return message.map(Some),
                Err(RecvTimeoutError::Disconnected) => return Ok(None),
                Err(RecvTimeoutError::Timeout) => {}
            }
            match ended_at {
                None if self.ended()? => {
                    // (What it left running may hold the output open.)
                    self.stop();
                    ended_at = Some(Instant::now());
                }
                Some(at) if at.elapsed() >= PIPE_WAIT => return Ok(None),
                _ => {}
            }
        }
    }

    /// Waits for it to end by itself, then stops what it left running.
    pub(super) fn wait(
        &mut self,
        tick: &mut dyn FnMut() -> Result<(), String>,
    ) -> Result<ExitStatus, String> {
        while !self.ended()? {
            tick()?;
            std::thread::sleep(TICK);
        }
        self.stop();
        self.status.ok_or_else(|| "its exit status can't be read".into())
    }

    /// Waits a moment for the last of its standard error.
    pub(super) fn wait_said(&self) {
        let start = Instant::now();
        while self.said_reader.as_ref().is_some_and(|r| !r.is_finished())
            && start.elapsed() < PIPE_WAIT
        {
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    /// Whether it has ended by itself or been stopped. On Unix it is not
    /// yet waited for then: until it is, no other process can be given its
    /// PID, which is also the group's that [`stop`](Self::stop) signals.
    fn ended(&mut self) -> Result<bool, String> {
        if self.status.is_some() {
            return Ok(true);
        }
        #[cfg(unix)]
        let ended = {
            use rustix::process::{Pid, WaitId, WaitIdOptions, waitid};
            let options = WaitIdOptions::EXITED | WaitIdOptions::NOHANG | WaitIdOptions::NOWAIT;
            match waitid(WaitId::Pid(Pid::from_child(&self.child)), options) {
                Ok(status) => Ok(status.is_some()),
                Err(rustix::io::Errno::INTR) => Ok(false),
                Err(e) => Err(e.to_string()),
            }
        };
        #[cfg(not(unix))]
        let ended = self.child.try_wait().map(|s| s.is_some()).map_err(|e| e.to_string());
        ended.map_err(|e| format!("whether it has ended can't be told: {e}"))
    }

    /// Stops it and what it started, and waits for it: on Unix its process
    /// group, asked to end and killed past [`TERM_WAIT`]; on Windows its
    /// tree of processes, which can only be found while it runs. (As
    /// mg-ui's `project_commands::stop` does for a project's command.)
    pub(super) fn stop(&mut self) {
        if self.status.is_some() {
            return;
        }
        #[cfg(unix)]
        self.stop_group();
        #[cfg(windows)]
        if matches!(self.child.try_wait(), Ok(None)) {
            let mut kill = Command::new("taskkill");
            kill.args(["/PID", &self.child.id().to_string(), "/T", "/F"]);
            std::os::windows::process::CommandExt::creation_flags(&mut kill, NO_WINDOW);
            let _ = mg_core::process::output_within(&mut kill, Duration::from_secs(10));
        }
        // (One already waited for is not signaled again.)
        let _ = self.child.kill();
        self.status = self.child.wait().ok();
    }

    #[cfg(unix)]
    fn stop_group(&mut self) {
        use rustix::process::{Pid, Signal, kill_process_group, test_kill_process_group};
        let group = Pid::from_child(&self.child);
        let _ = kill_process_group(group, Signal::TERM);
        let start = Instant::now();
        loop {
            // (The group is there until its leader is waited for.)
            let _ = self.child.try_wait();
            if test_kill_process_group(group).is_err() {
                return;
            }
            if start.elapsed() >= TERM_WAIT {
                let _ = kill_process_group(group, Signal::KILL);
                return;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
    }
}

impl Drop for Program {
    fn drop(&mut self) {
        self.stop();
    }
}

/// `CREATE_NO_WINDOW`: no console window flashes up.
#[cfg(windows)]
const NO_WINDOW: u32 = 0x0800_0000;

fn thread(name: &str, body: impl FnOnce() + Send + 'static) -> std::io::Result<JoinHandle<()>> {
    std::thread::Builder::new().name(name.into()).spawn(body)
}
