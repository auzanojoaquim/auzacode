//! Platform-neutral process lifecycle tracking for the native supervisor.
//!
//! This module deliberately does not spawn or terminate operating-system
//! processes. It defines a deterministic lifecycle contract that platform
//! backends (including the Windows Job Object backend) can implement and test.

use std::collections::HashMap;

#[cfg(unix)]
pub mod unix;

#[cfg(windows)]
pub mod windows;

/// Stable identifier assigned by a supervisor to one managed process.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ProcessHandle(u64);

impl ProcessHandle {
    /// Returns the supervisor-local numeric identifier.
    pub fn get(self) -> u64 {
        self.0
    }
}

/// Observable lifecycle of a managed process.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProcessStatus {
    Starting,
    Running {
        pid: u32,
    },
    Terminating {
        pid: u32,
        graceful_deadline_ms: u64,
        force_sent: bool,
    },
    Exited {
        code: Option<i32>,
    },
    Failed {
        reason: String,
    },
}

/// Action a platform backend should perform for a process.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TerminationAction {
    /// Request graceful termination and wait until the grace deadline.
    RequestGraceful,
    /// Escalate to forceful termination after the grace deadline.
    ForceKill,
}

/// Errors returned for invalid process lifecycle operations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SupervisorError {
    UnknownProcess(ProcessHandle),
    InvalidTransition {
        handle: ProcessHandle,
        status: ProcessStatus,
        operation: &'static str,
    },
    HandleSpaceExhausted,
}

/// Deterministic lifecycle registry shared by platform-specific process backends.
///
/// Time values are monotonic milliseconds supplied by the caller. A backend
/// must use a monotonic clock and must not interpret these values as wall time.
#[derive(Debug, Default)]
pub struct ProcessSupervisor {
    next_handle: u64,
    processes: HashMap<ProcessHandle, ProcessStatus>,
}

impl ProcessSupervisor {
    /// Registers a process before the platform backend attempts to spawn it.
    pub fn register(&mut self) -> Result<ProcessHandle, SupervisorError> {
        let id = self
            .next_handle
            .checked_add(1)
            .ok_or(SupervisorError::HandleSpaceExhausted)?;
        self.next_handle = id;
        let handle = ProcessHandle(id);
        self.processes.insert(handle, ProcessStatus::Starting);
        Ok(handle)
    }

    /// Records the operating-system PID after a successful spawn.
    pub fn mark_started(&mut self, handle: ProcessHandle, pid: u32) -> Result<(), SupervisorError> {
        self.transition(handle, "mark_started", |status| match status {
            ProcessStatus::Starting => Some(ProcessStatus::Running { pid }),
            _ => None,
        })
    }

    /// Records a spawn failure. A failed process cannot later become running.
    pub fn mark_failed(
        &mut self,
        handle: ProcessHandle,
        reason: impl Into<String>,
    ) -> Result<(), SupervisorError> {
        let reason = reason.into();
        self.transition(handle, "mark_failed", |status| match status {
            ProcessStatus::Starting => Some(ProcessStatus::Failed {
                reason: reason.clone(),
            }),
            _ => None,
        })
    }

    /// Requests graceful termination and returns the action for the backend.
    ///
    /// The deadline is computed with saturating arithmetic to avoid overflow.
    pub fn request_termination(
        &mut self,
        handle: ProcessHandle,
        now_ms: u64,
        grace_period_ms: u64,
    ) -> Result<TerminationAction, SupervisorError> {
        self.transition(handle, "request_termination", |status| match status {
            ProcessStatus::Running { pid } => Some(ProcessStatus::Terminating {
                pid: *pid,
                graceful_deadline_ms: now_ms.saturating_add(grace_period_ms),
                force_sent: false,
            }),
            _ => None,
        })?;
        Ok(TerminationAction::RequestGraceful)
    }

    /// Escalates termination once the grace deadline has elapsed.
    ///
    /// Repeated calls never request more than one force-kill action.
    pub fn escalate_if_due(
        &mut self,
        handle: ProcessHandle,
        now_ms: u64,
    ) -> Result<Option<TerminationAction>, SupervisorError> {
        let status = self
            .processes
            .get_mut(&handle)
            .ok_or(SupervisorError::UnknownProcess(handle))?;
        match status {
            ProcessStatus::Terminating {
                graceful_deadline_ms,
                force_sent,
                ..
            } if !*force_sent && now_ms >= *graceful_deadline_ms => {
                *force_sent = true;
                Ok(Some(TerminationAction::ForceKill))
            }
            ProcessStatus::Terminating { .. } => Ok(None),
            other => Err(SupervisorError::InvalidTransition {
                handle,
                status: (*other).clone(),
                operation: "escalate_if_due",
            }),
        }
    }

    /// Records process exit after the backend observes the operating-system event.
    pub fn mark_exited(
        &mut self,
        handle: ProcessHandle,
        code: Option<i32>,
    ) -> Result<(), SupervisorError> {
        self.transition(handle, "mark_exited", |status| match status {
            ProcessStatus::Running { .. } | ProcessStatus::Terminating { .. } => {
                Some(ProcessStatus::Exited { code })
            }
            _ => None,
        })
    }

    /// Returns the current status without changing the registry.
    pub fn status(&self, handle: ProcessHandle) -> Option<&ProcessStatus> {
        self.processes.get(&handle)
    }

    /// Returns the number of registered process records, including completed ones.
    pub fn len(&self) -> usize {
        self.processes.len()
    }

    /// Returns whether the registry contains no process records.
    pub fn is_empty(&self) -> bool {
        self.processes.is_empty()
    }

    fn transition(
        &mut self,
        handle: ProcessHandle,
        operation: &'static str,
        next: impl FnOnce(&ProcessStatus) -> Option<ProcessStatus>,
    ) -> Result<(), SupervisorError> {
        let status = self
            .processes
            .get_mut(&handle)
            .ok_or(SupervisorError::UnknownProcess(handle))?;
        let Some(next_status) = next(status) else {
            return Err(SupervisorError::InvalidTransition {
                handle,
                status: status.clone(),
                operation,
            });
        };
        *status = next_status;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tracks_spawn_and_normal_exit() {
        let mut supervisor = ProcessSupervisor::default();
        let handle = supervisor.register().expect("register process");

        assert_eq!(supervisor.status(handle), Some(&ProcessStatus::Starting));
        supervisor.mark_started(handle, 4242).expect("mark started");
        assert_eq!(
            supervisor.status(handle),
            Some(&ProcessStatus::Running { pid: 4242 })
        );
        supervisor
            .mark_exited(handle, Some(0))
            .expect("mark exited");
        assert_eq!(
            supervisor.status(handle),
            Some(&ProcessStatus::Exited { code: Some(0) })
        );
    }

    #[test]
    fn graceful_termination_escalates_once_after_deadline() {
        let mut supervisor = ProcessSupervisor::default();
        let handle = supervisor.register().expect("register process");
        supervisor.mark_started(handle, 4242).expect("mark started");

        assert_eq!(
            supervisor.request_termination(handle, 100, 250),
            Ok(TerminationAction::RequestGraceful)
        );
        assert_eq!(supervisor.escalate_if_due(handle, 349), Ok(None));
        assert_eq!(
            supervisor.escalate_if_due(handle, 350),
            Ok(Some(TerminationAction::ForceKill))
        );
        assert_eq!(supervisor.escalate_if_due(handle, 900), Ok(None));
        assert_eq!(
            supervisor.status(handle),
            Some(&ProcessStatus::Terminating {
                pid: 4242,
                graceful_deadline_ms: 350,
                force_sent: true,
            })
        );
    }

    #[test]
    fn spawn_failure_is_terminal() {
        let mut supervisor = ProcessSupervisor::default();
        let handle = supervisor.register().expect("register process");
        supervisor
            .mark_failed(handle, "executable not found")
            .expect("mark failed");

        assert_eq!(
            supervisor.status(handle),
            Some(&ProcessStatus::Failed {
                reason: "executable not found".to_owned()
            })
        );
        assert!(matches!(
            supervisor.mark_started(handle, 4242),
            Err(SupervisorError::InvalidTransition {
                operation: "mark_started",
                ..
            })
        ));
    }

    #[test]
    fn rejects_invalid_transitions_and_unknown_handles() {
        let mut supervisor = ProcessSupervisor::default();
        let handle = supervisor.register().expect("register process");

        assert!(matches!(
            supervisor.request_termination(handle, 0, 100),
            Err(SupervisorError::InvalidTransition {
                operation: "request_termination",
                ..
            })
        ));
        assert_eq!(supervisor.len(), 1);
        assert!(supervisor.status(ProcessHandle(999)).is_none());
        assert!(matches!(
            supervisor.mark_exited(ProcessHandle(999), Some(0)),
            Err(SupervisorError::UnknownProcess(_))
        ));
    }

    #[test]
    fn zero_grace_period_allows_immediate_escalation() {
        let mut supervisor = ProcessSupervisor::default();
        let handle = supervisor.register().expect("register process");
        supervisor.mark_started(handle, 7).expect("mark started");
        supervisor
            .request_termination(handle, u64::MAX, 1)
            .expect("request termination");

        assert_eq!(
            supervisor.escalate_if_due(handle, u64::MAX),
            Ok(Some(TerminationAction::ForceKill))
        );
    }
}
