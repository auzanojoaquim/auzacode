//! Native primitives for AuzaCode.
//!
//! This crate currently provides a workspace-rooted filesystem facade.
//! It is a path-confinement layer, not an operating-system sandbox. Callers
//! must still apply process isolation and OS permissions at trust boundaries.


pub mod process;

use std::{
    fmt, fs, io,
    path::{Component, Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, SyncSender, TryRecvError, TrySendError},
        Arc, Condvar, Mutex,
    },
    time::Duration,
};

/// Errors returned by workspace filesystem operations.
#[derive(Debug)]
pub enum FsError {
    InvalidRelativePath,
    OutsideWorkspace,
    SymlinkNotAllowed,
    Io(io::Error),
}

impl fmt::Display for FsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidRelativePath => {
                f.write_str("path must be a non-empty relative path without traversal components")
            }
            Self::OutsideWorkspace => f.write_str("path resolves outside the workspace root"),
            Self::SymlinkNotAllowed => {
                f.write_str("symbolic links are not accepted by this operation")
            }
            Self::Io(error) => write!(f, "{error}"),
        }
    }
}

impl std::error::Error for FsError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            _ => None,
        }
    }
}

impl From<io::Error> for FsError {
    fn from(value: io::Error) -> Self {
        Self::Io(value)
    }
}

/// A clonable cancellation signal for long-running native operations.
///
/// Cancellation is cooperative: consumers must check the token or wait on it.
/// The wait methods block the calling thread and must not be called from an
/// async executor thread.
#[derive(Debug, Clone)]
pub struct CancellationToken {
    inner: Arc<CancellationState>,
}

#[derive(Debug)]
struct CancellationState {
    cancelled: AtomicBool,
    lock: Mutex<()>,
    wake: Condvar,
}

impl CancellationToken {
    /// Creates a token in the active (not cancelled) state.
    pub fn new() -> Self {
        Self {
            inner: Arc::new(CancellationState {
                cancelled: AtomicBool::new(false),
                lock: Mutex::new(()),
                wake: Condvar::new(),
            }),
        }
    }

    /// Cancels the operation and wakes all threads waiting on this token.
    /// Returns true only for the call that changed the state.
    pub fn cancel(&self) -> bool {
        let _guard = self
            .inner
            .lock
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        let was_active = !self.inner.cancelled.swap(true, Ordering::AcqRel);
        if was_active {
            self.inner.wake.notify_all();
        }
        was_active
    }

    /// Returns whether cancellation has been requested.
    pub fn is_cancelled(&self) -> bool {
        self.inner.cancelled.load(Ordering::Acquire)
    }

    /// Blocks until cancellation is requested.
    pub fn wait_cancelled(&self) {
        let guard = self
            .inner
            .lock
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        let _guard = self
            .inner
            .wake
            .wait_while(guard, |_| !self.is_cancelled())
            .unwrap_or_else(|error| error.into_inner());
    }

    /// Blocks up to the given timeout; returns true if cancellation was requested.
    pub fn wait_cancelled_timeout(&self, timeout: Duration) -> bool {
        let guard = self
            .inner
            .lock
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        let (_guard, _) = self
            .inner
            .wake
            .wait_timeout_while(guard, timeout, |_| !self.is_cancelled())
            .unwrap_or_else(|error| error.into_inner());
        self.is_cancelled()
    }
}

impl Default for CancellationToken {
    fn default() -> Self {
        Self::new()
    }
}

/// Result of reading from a cancellation-aware bounded channel.
#[derive(Debug, PartialEq, Eq)]
pub enum ChannelEvent<T> {
    Item(T),
    Cancelled,
    Disconnected,
}

/// Error returned when a cancellation-aware send cannot complete.
#[derive(Debug, PartialEq, Eq)]
pub enum ChannelSendError<T> {
    Cancelled(T),
    Disconnected(T),
}

/// Sender for a bounded channel that periodically checks cancellation.
#[derive(Debug)]
pub struct CancellableSender<T> {
    sender: SyncSender<T>,
}

/// Receiver for a bounded channel that periodically checks cancellation.
#[derive(Debug)]
pub struct CancellableReceiver<T> {
    receiver: Receiver<T>,
}

/// Creates a bounded channel suitable for bridging native event streams.
///
/// A bounded queue provides backpressure. Both send and receive operations
/// periodically observe the supplied cancellation token.
pub fn cancellable_channel<T>(capacity: usize) -> (CancellableSender<T>, CancellableReceiver<T>) {
    let (sender, receiver) = mpsc::sync_channel(capacity.max(1));
    (
        CancellableSender { sender },
        CancellableReceiver { receiver },
    )
}

impl<T> CancellableSender<T> {
    /// Sends an item unless cancellation or receiver disconnection occurs.
    pub fn send(
        &self,
        mut item: T,
        cancellation: &CancellationToken,
    ) -> Result<(), ChannelSendError<T>> {
        loop {
            if cancellation.is_cancelled() {
                return Err(ChannelSendError::Cancelled(item));
            }
            match self.sender.try_send(item) {
                Ok(()) => return Ok(()),
                Err(TrySendError::Disconnected(value)) => {
                    return Err(ChannelSendError::Disconnected(value));
                }
                Err(TrySendError::Full(value)) => {
                    item = value;
                    cancellation.wait_cancelled_timeout(Duration::from_millis(10));
                }
            }
        }
    }
}

impl<T> CancellableReceiver<T> {
    /// Receives an item, cancellation, or channel disconnection.
    pub fn recv(&self, cancellation: &CancellationToken) -> ChannelEvent<T> {
        loop {
            if cancellation.is_cancelled() {
                return ChannelEvent::Cancelled;
            }
            match self.receiver.try_recv() {
                Ok(value) => return ChannelEvent::Item(value),
                Err(TryRecvError::Disconnected) => return ChannelEvent::Disconnected,
                Err(TryRecvError::Empty) => {
                    cancellation.wait_cancelled_timeout(Duration::from_millis(10));
                }
            }
        }
    }
}

/// Filesystem operations constrained to one canonical workspace directory.
#[derive(Debug, Clone)]
pub struct WorkspaceFs {
    root: PathBuf,
}

impl WorkspaceFs {
    /// Opens an existing directory and stores its canonical path.
    pub fn open(root: impl AsRef<Path>) -> Result<Self, FsError> {
        let root = fs::canonicalize(root)?;
        if !root.is_dir() {
            return Err(FsError::InvalidRelativePath);
        }
        Ok(Self { root })
    }

    /// Returns the canonical workspace root.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Reads a regular file below the workspace root.
    pub fn read_file(&self, relative: impl AsRef<Path>) -> Result<Vec<u8>, FsError> {
        let path = self.resolve_existing(relative.as_ref())?;
        let metadata = fs::symlink_metadata(&path)?;
        if metadata.file_type().is_symlink() || !metadata.is_file() {
            return Err(FsError::SymlinkNotAllowed);
        }
        Ok(fs::read(path)?)
    }

    /// Writes a file below the workspace root, creating or truncating it.
    ///
    /// The parent directory must already exist. This method rejects a
    /// symlink at the final path and verifies the canonical parent is inside
    /// the workspace. It is not race-free against a hostile concurrent
    /// process replacing path components; use OS-level directory handles
    /// and sandboxing for adversarial multi-user environments.
    pub fn write_file(&self, relative: impl AsRef<Path>, contents: &[u8]) -> Result<(), FsError> {
        let path = self.resolve_for_write(relative.as_ref())?;
        if let Ok(metadata) = fs::symlink_metadata(&path) {
            if metadata.file_type().is_symlink() || !metadata.is_file() {
                return Err(FsError::SymlinkNotAllowed);
            }
        }
        fs::write(path, contents)?;
        Ok(())
    }

    /// Creates one directory below the workspace root.
    pub fn create_dir(&self, relative: impl AsRef<Path>) -> Result<(), FsError> {
        let path = self.resolve_for_write(relative.as_ref())?;
        fs::create_dir(path)?;
        Ok(())
    }

    /// Lists names of direct children of a workspace directory.
    pub fn list_dir(&self, relative: impl AsRef<Path>) -> Result<Vec<PathBuf>, FsError> {
        let path = if relative.as_ref().as_os_str().is_empty() {
            self.root.clone()
        } else {
            self.resolve_existing(relative.as_ref())?
        };
        let mut entries = fs::read_dir(path)?
            .map(|entry| entry.map(|entry| entry.file_name()).map(PathBuf::from))
            .collect::<Result<Vec<_>, _>>()?;
        entries.sort();
        Ok(entries)
    }

    /// Removes a regular file below the workspace root.
    pub fn remove_file(&self, relative: impl AsRef<Path>) -> Result<(), FsError> {
        let path = self.resolve_existing(relative.as_ref())?;
        let metadata = fs::symlink_metadata(&path)?;
        if metadata.file_type().is_symlink() || !metadata.is_file() {
            return Err(FsError::SymlinkNotAllowed);
        }
        fs::remove_file(path)?;
        Ok(())
    }

    fn validate_relative(path: &Path) -> Result<(), FsError> {
        if path.as_os_str().is_empty() || path.is_absolute() {
            return Err(FsError::InvalidRelativePath);
        }
        for component in path.components() {
            if !matches!(component, Component::Normal(_)) {
                return Err(FsError::InvalidRelativePath);
            }
        }
        Ok(())
    }

    fn resolve_existing(&self, relative: &Path) -> Result<PathBuf, FsError> {
        Self::validate_relative(relative)?;
        let mut candidate = self.root.clone();
        for component in relative.components() {
            let Component::Normal(name) = component else {
                return Err(FsError::InvalidRelativePath);
            };
            candidate.push(name);
            if fs::symlink_metadata(&candidate)?.file_type().is_symlink() {
                return Err(FsError::SymlinkNotAllowed);
            }
        }
        let resolved = fs::canonicalize(candidate)?;
        if !resolved.starts_with(&self.root) {
            return Err(FsError::OutsideWorkspace);
        }
        Ok(resolved)
    }

    fn resolve_for_write(&self, relative: &Path) -> Result<PathBuf, FsError> {
        Self::validate_relative(relative)?;
        let relative_parent = relative
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty());
        let mut parent = self.root.clone();
        if let Some(relative_parent) = relative_parent {
            for component in relative_parent.components() {
                let Component::Normal(name) = component else {
                    return Err(FsError::InvalidRelativePath);
                };
                parent.push(name);
                if fs::symlink_metadata(&parent)?.file_type().is_symlink() {
                    return Err(FsError::SymlinkNotAllowed);
                }
            }
        }
        let parent = fs::canonicalize(parent)?;
        if !parent.starts_with(&self.root) {
            return Err(FsError::OutsideWorkspace);
        }
        let file_name = relative.file_name().ok_or(FsError::InvalidRelativePath)?;
        Ok(parent.join(file_name))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT_ID: AtomicU64 = AtomicU64::new(0);

    struct TestDir(PathBuf);

    impl TestDir {
        fn new() -> Self {
            let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
            let path =
                std::env::temp_dir().join(format!("auzacode-fs-test-{}-{id}", std::process::id()));
            fs::create_dir_all(&path).expect("create test directory");
            Self(path)
        }
    }

    impl Drop for TestDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn reads_writes_lists_and_removes_files() {
        let dir = TestDir::new();
        let workspace = WorkspaceFs::open(&dir.0).expect("open workspace");

        workspace
            .write_file("hello.txt", b"auzacode")
            .expect("write");
        assert_eq!(workspace.read_file("hello.txt").expect("read"), b"auzacode");
        assert_eq!(
            workspace.list_dir("").expect("list"),
            vec![PathBuf::from("hello.txt")]
        );
        workspace.remove_file("hello.txt").expect("remove");
        assert!(workspace.read_file("hello.txt").is_err());
    }

    #[test]
    fn rejects_absolute_and_parent_traversal_paths() {
        let dir = TestDir::new();
        let workspace = WorkspaceFs::open(&dir.0).expect("open workspace");

        assert!(matches!(
            workspace.read_file("../outside"),
            Err(FsError::InvalidRelativePath)
        ));
        assert!(matches!(
            workspace.write_file("/tmp/outside", b"x"),
            Err(FsError::InvalidRelativePath)
        ));
    }

    #[test]
    fn cancellable_channel_transfers_items_and_reports_disconnect() {
        let (sender, receiver) = cancellable_channel(2);
        let token = CancellationToken::new();

        sender.send(42, &token).expect("send item");
        assert_eq!(receiver.recv(&token), ChannelEvent::Item(42));

        drop(sender);
        assert_eq!(receiver.recv(&token), ChannelEvent::Disconnected);
    }

    #[test]
    fn cancellable_channel_stops_a_blocked_sender() {
        let (sender, receiver) = cancellable_channel(1);
        let token = CancellationToken::new();
        sender.send(1, &token).expect("fill bounded channel");

        let send_token = token.clone();
        let thread = std::thread::spawn(move || sender.send(2, &send_token));
        token.cancel();

        assert_eq!(
            thread.join().expect("sender thread exits"),
            Err(ChannelSendError::Cancelled(2))
        );
        assert_eq!(
            receiver.recv(&CancellationToken::new()),
            ChannelEvent::Item(1)
        );
    }

    #[test]
    fn cancellable_channel_receiver_observes_cancellation() {
        let (_sender, receiver) = cancellable_channel::<u8>(1);
        let token = CancellationToken::new();
        token.cancel();
        assert_eq!(receiver.recv(&token), ChannelEvent::Cancelled);
    }

    #[test]
    fn cancellation_is_shared_and_wakes_waiters() {
        let token = CancellationToken::new();
        let waiter = token.clone();
        let thread = std::thread::spawn(move || waiter.wait_cancelled());

        assert!(token.cancel());
        assert!(!token.cancel());
        thread.join().expect("waiter exits");
        assert!(token.is_cancelled());
    }

    #[test]
    fn cancellation_timeout_reports_elapsed_wait() {
        let token = CancellationToken::new();
        assert!(!token.wait_cancelled_timeout(Duration::from_millis(1)));
        token.cancel();
        assert!(token.wait_cancelled_timeout(Duration::from_secs(1)));
    }

    #[cfg(unix)]
    #[test]
    fn rejects_symlink_escape_for_reads_and_writes() {
        use std::os::unix::fs::symlink;

        let dir = TestDir::new();
        let outside = TestDir::new();
        fs::write(outside.0.join("secret"), b"outside").expect("create outside file");
        symlink(&outside.0, dir.0.join("escape")).expect("create symlink");
        let workspace = WorkspaceFs::open(&dir.0).expect("open workspace");

        assert!(matches!(
            workspace.read_file("escape/secret"),
            Err(FsError::SymlinkNotAllowed)
        ));
        assert!(matches!(
            workspace.write_file("escape/new-file", b"blocked"),
            Err(FsError::SymlinkNotAllowed)
        ));
    }

    #[cfg(unix)]
    #[test]
    fn rejects_symlinks_even_when_the_target_is_inside_workspace() {
        use std::os::unix::fs::symlink;

        let dir = TestDir::new();
        fs::write(dir.0.join("target.txt"), b"target").expect("create target");
        symlink("target.txt", dir.0.join("link.txt")).expect("create symlink");
        let workspace = WorkspaceFs::open(&dir.0).expect("open workspace");

        assert!(matches!(
            workspace.read_file("link.txt"),
            Err(FsError::SymlinkNotAllowed)
        ));
    }
}
