# AuzaCode Process Supervision — Architecture Decision

**Status:** initial POSIX process-group and Windows Job Object backends implemented; cross-platform CI validation pending  
**Scope:** native task/build processes and the future PTY bridge  
**Owner:** AuzaCode native runtime

## Goals

- Give every managed process a stable supervisor-local handle independent of its OS PID.
- Model spawn, running, graceful termination, forced termination, exit and spawn failure explicitly.
- Make termination deadlines deterministic and testable with a monotonic clock.
- Prevent a child from executing before the platform backend has attached it to the required containment boundary.
- Preserve the upstream Code - OSS PTY lifecycle until a compatible adapter and IPC contract are proven.

## Current implementation

The file `native/auzacode-core/src/process.rs` contains the platform-neutral lifecycle registry. It is deliberately not an OS process launcher. It tracks a process before spawn, records the PID only after a successful spawn, allows graceful termination followed by one force-kill escalation, and rejects invalid state transitions.

The lifecycle contract is covered by Rust unit tests for normal exit, graceful-to-forced escalation, spawn failure, invalid transitions, unknown handles and deadline overflow. The POSIX backend in `native/auzacode-core/src/process/unix.rs` starts commands in a fresh process group before execution and exposes group-wide `SIGTERM`/`SIGKILL` plus direct-child wait/reap operations. Tests cover group termination and normal exit.

## Required backend contract

A platform backend must not report a process as `Running` until all required containment has been applied. The backend must retain the OS handles needed to wait for exit and terminate the complete managed process tree. PID-only bookkeeping is insufficient because PIDs can be reused and descendants can outlive the direct child.

### Windows

The implementation in `native/auzacode-core/src/process/windows.rs` follows this launch order:

1. Create the Job Object and configure its limits and `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` policy.
2. Create the child with `CreateProcessW` and `CREATE_SUSPENDED`.
3. Assign the suspended process handle to the Job Object.
4. If assignment fails, terminate the still-suspended child, close all acquired handles and report spawn failure.
5. Resume the primary thread only after successful assignment.
6. Retain the process and Job Object handles until exit/release.

`WindowsJobProcess` now implements this sequence with direct Win32 FFI, a kill-on-close Job Object, process wait/poll, explicit job termination, and RAII cleanup. If Job Object configuration, process creation, assignment or resume fails, the suspended child is terminated (where created), waited and all acquired handles are closed. The backend currently inherits the parent environment, does not inherit standard handles, does not expose a graceful console-control signal, and does not yet impose CPU/memory/I/O limits. Job assignment can fail under restrictive host/nested-job policies; the backend fails closed rather than starting outside the job.

Calling `AssignProcessToJobObject` after an ordinary `Command::spawn` is not an acceptable substitute: the child may already have executed and created descendants. Nested-job restrictions, host-job policy, breakaway flags, access rights and cleanup must be tested on supported Windows versions. A PTY/ConPTY launch must be integrated without bypassing the pre-execution containment sequence.

### Linux and macOS

**Implemented baseline:** `UnixProcessGroup::spawn` uses the standard library's `CommandExt::process_group(0)` so the child starts in a new process group. The backend can send `SIGTERM` or `SIGKILL` to the group and wait/reap the direct child. This is process-tree coordination for descendants that remain in the group; it is not a sandbox. A descendant can deliberately create a new session/process group, and process groups do not impose CPU, memory, filesystem or network limits. The current API does not automatically kill a group on `Drop`; the owner must explicitly signal and reap it.

Linux cgroups are not assumed available, and macOS does not provide an equivalent general-purpose Job Object. Future capability reporting must describe the actual enforcement level rather than imply parity.

## PTY integration constraints

The current upstream terminal uses `node-pty`, `onData`, `onExit`, IPC through `ptyHost`, and explicit character acknowledgements for flow control. A second asynchronous reader must not acknowledge bytes independently of the existing consumer, otherwise shared flow-control accounting can resume the PTY too early. An unbounded side queue is also unacceptable.

Before connecting the Rust channel to the PTY, define:
- one owner for each data acknowledgement;
- bounded buffering and an explicit overflow policy;
- cancellation semantics that detach a reader without killing the PTY;
- ordering and draining rules for data versus exit;
- protocol versioning, disconnect handling and backpressure across IPC.

`TerminalProcess.readData(AbortSignal)` is currently a TypeScript consumer API. It is not yet a Rust/PTY integration and must not be presented as one.

## Security and reliability invariants

- No child executes before its required containment boundary is established.
- A failed containment step fails closed: terminate the suspended/unreleased child and return an error.
- Every acquired OS handle has one clear owner and is closed on every success/failure path.
- Graceful termination is time-bounded; force escalation is idempotent.
- Exit notification is distinct from termination request.
- Cancellation of a reader is distinct from cancellation of the process.
- Platform capability differences are explicit and testable.

## Acceptance criteria

- Windows tests prove that the child cannot create descendants before Job Object assignment and that closing/terminating the managed job cleans up descendants.
- Linux/macOS tests prove process-group membership, graceful signal, forced escalation and child reaping. Initial tests for group signals and direct-child reaping exist; stronger descendant-lifecycle assertions remain pending.
- Failure-injection tests cover each step of the launch sequence and handle cleanup.
- PTY integration tests cover data ordering, acknowledgements, bounded queues, cancellation, exit and IPC disconnect.
- CI compiles and tests the native crate on Linux, Windows and macOS before the feature is considered cross-platform.

## Explicitly not complete

The POSIX backend spawns into a process group and signals that group, but does not enforce resource limits or prevent descendants from escaping the group. The Windows backend now provides suspended launch and Job Object containment, but still lacks graceful console control and resource limits. Neither backend is yet connected to the shared `ProcessSupervisor` registry or the upstream PTY/IPC lifecycle.
