//! POSIX process-group backend for managed task and build processes.
//!
//! Each child is placed in a new process group before it executes. Signals sent
//! to the negative process-group ID therefore target the direct child and its
//! descendants that remain in that group. This is process-tree coordination,
//! not a security sandbox or resource-control boundary.

use std::{
    io,
    os::unix::process::CommandExt,
    process::{Child, Command, ExitStatus},
};

const SIGTERM: i32 = 15;
const SIGKILL: i32 = 9;

extern "C" {
    fn kill(pid: i32, signal: i32) -> i32;
    fn getpgid(pid: i32) -> i32;
}

/// A child process isolated into its own POSIX process group.
///
/// The owner is responsible for signalling and reaping the child. Dropping
/// this value alone does not terminate the process group.
#[derive(Debug)]
pub struct UnixProcessGroup {
    child: Child,
    process_group_id: i32,
}

impl UnixProcessGroup {
    /// Spawns a command in a new process group before the command can execute.
    pub fn spawn(command: &mut Command) -> io::Result<Self> {
        command.process_group(0);
        let child = command.spawn()?;
        // POSIX process identifiers and process-group identifiers use pid_t,
        // a positive signed integer. Child::id() exposes the same value as u32.
        let process_group_id = child.id() as i32;
        Ok(Self {
            child,
            process_group_id,
        })
    }

    /// Returns the direct child's process identifier.
    pub fn id(&self) -> u32 {
        self.child.id()
    }

    /// Sends SIGTERM to every process still in this managed process group.
    pub fn terminate_gracefully(&self) -> io::Result<()> {
        self.signal_group(SIGTERM)
    }

    /// Sends SIGKILL to every process still in this managed process group.
    pub fn kill_group(&self) -> io::Result<()> {
        self.signal_group(SIGKILL)
    }

    /// Polls the direct child without blocking.
    ///
    /// Reaping the direct child does not imply that every descendant has exited.
    pub fn try_wait(&mut self) -> io::Result<Option<ExitStatus>> {
        self.child.try_wait()
    }

    /// Waits for and reaps the direct child.
    ///
    /// Callers that manage commands which may create descendants should signal
    /// the process group as needed before or after waiting for the direct child.
    pub fn wait(&mut self) -> io::Result<ExitStatus> {
        self.child.wait()
    }

    fn signal_group(&self, signal: i32) -> io::Result<()> {
        let result = unsafe { kill(-self.process_group_id, signal) };
        if result == 0 {
            Ok(())
        } else {
            Err(io::Error::last_os_error())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spawns_child_in_a_dedicated_process_group() {
        let mut command = Command::new("sh");
        command.args(["-c", "sleep 30 & wait"]);
        let mut process = UnixProcessGroup::spawn(&mut command).expect("spawn process group");

        assert!(process.id() > 0);
        let actual_group = unsafe { getpgid(process.id() as i32) };
        assert_eq!(actual_group, process.id() as i32);
        process.kill_group().expect("kill managed process group");
        let status = process.wait().expect("reap direct child");
        assert!(!status.success());
    }

    #[test]
    fn graceful_signal_reaches_the_managed_group() {
        let mut command = Command::new("sh");
        command.args(["-c", "sleep 30 & wait"]);
        let mut process = UnixProcessGroup::spawn(&mut command).expect("spawn process group");

        process
            .terminate_gracefully()
            .expect("send SIGTERM to process group");
        let status = process.wait().expect("reap direct child");
        assert!(!status.success());
    }

    #[test]
    fn can_observe_a_normally_exited_child() {
        let mut command = Command::new("sh");
        command.args(["-c", "exit 0"]);
        let mut process = UnixProcessGroup::spawn(&mut command).expect("spawn process group");

        let status = process.wait().expect("wait for child");
        assert!(status.success());
    }
}
