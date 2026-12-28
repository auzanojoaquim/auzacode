//! Windows Job Object backend for supervised native processes.
//!
//! A child is created suspended, assigned to a Job Object configured with
//! KILL_ON_JOB_CLOSE, and resumed only after assignment succeeds. Any failure
//! before resume terminates the suspended child and closes acquired handles.

use std::{
    ffi::{c_void, OsStr, OsString},
    io,
    mem::{size_of, zeroed},
    os::windows::ffi::OsStrExt,
    path::Path,
    ptr::{null, null_mut},
};

type Handle = *mut c_void;
type Bool = i32;
type Dword = u32;

const CREATE_SUSPENDED: Dword = 0x0000_0004;
const JOB_OBJECT_EXTENDED_LIMIT_INFORMATION_CLASS: i32 = 9;
const JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE: Dword = 0x0000_2000;
const WAIT_OBJECT_0: Dword = 0;
const WAIT_TIMEOUT: Dword = 258;
const WAIT_FAILED: Dword = 0xFFFF_FFFF;
const INFINITE: Dword = 0xFFFF_FFFF;

#[repr(C)]
struct StartupInfoW {
    cb: Dword,
    lp_reserved: *mut u16,
    lp_desktop: *mut u16,
    lp_title: *mut u16,
    dw_x: Dword,
    dw_y: Dword,
    dw_x_size: Dword,
    dw_y_size: Dword,
    dw_x_count_chars: Dword,
    dw_y_count_chars: Dword,
    dw_fill_attribute: Dword,
    dw_flags: Dword,
    w_show_window: u16,
    cb_reserved2: u16,
    lp_reserved2: *mut u8,
    h_std_input: Handle,
    h_std_output: Handle,
    h_std_error: Handle,
}

#[repr(C)]
struct ProcessInformation {
    h_process: Handle,
    h_thread: Handle,
    dw_process_id: Dword,
    dw_thread_id: Dword,
}

#[repr(C)]
struct JobObjectBasicLimitInformation {
    per_process_user_time_limit: i64,
    per_job_user_time_limit: i64,
    limit_flags: Dword,
    minimum_working_set_size: usize,
    maximum_working_set_size: usize,
    active_process_limit: Dword,
    affinity: usize,
    priority_class: Dword,
    scheduling_class: Dword,
}

#[repr(C)]
struct IoCounters {
    read_operation_count: u64,
    write_operation_count: u64,
    other_operation_count: u64,
    read_transfer_count: u64,
    write_transfer_count: u64,
    other_transfer_count: u64,
}

#[repr(C)]
struct JobObjectExtendedLimitInformation {
    basic_limit_information: JobObjectBasicLimitInformation,
    io_info: IoCounters,
    process_memory_limit: usize,
    job_memory_limit: usize,
    peak_process_memory_used: usize,
    peak_job_memory_used: usize,
}

#[link(name = "kernel32")]
extern "system" {
    fn CreateJobObjectW(attributes: *const c_void, name: *const u16) -> Handle;
    fn SetInformationJobObject(
        job: Handle,
        information_class: i32,
        information: *const c_void,
        information_length: Dword,
    ) -> Bool;
    fn CreateProcessW(
        application_name: *const u16,
        command_line: *mut u16,
        process_attributes: *mut c_void,
        thread_attributes: *mut c_void,
        inherit_handles: Bool,
        creation_flags: Dword,
        environment: *const c_void,
        current_directory: *const u16,
        startup_info: *const StartupInfoW,
        process_information: *mut ProcessInformation,
    ) -> Bool;
    fn AssignProcessToJobObject(job: Handle, process: Handle) -> Bool;
    fn ResumeThread(thread: Handle) -> Dword;
    fn TerminateProcess(process: Handle, exit_code: Dword) -> Bool;
    fn TerminateJobObject(job: Handle, exit_code: Dword) -> Bool;
    fn WaitForSingleObject(handle: Handle, milliseconds: Dword) -> Dword;
    fn GetExitCodeProcess(process: Handle, exit_code: *mut Dword) -> Bool;
    fn CloseHandle(handle: Handle) -> Bool;
}

/// A process whose complete descendant tree is contained by a Windows Job Object.
///
/// Closing this value closes the Job Object, which requests termination of all
/// remaining members because KILL_ON_JOB_CLOSE is enabled.
#[derive(Debug)]
pub struct WindowsJobProcess {
    job: Handle,
    process: Handle,
    process_id: Dword,
}

impl WindowsJobProcess {
    /// Creates a process suspended, assigns it to a kill-on-close Job Object,
    /// and resumes it only after assignment has succeeded.
    ///
    /// The child inherits the current environment. Standard handles are not
    /// inherited. The executable must be resolvable by CreateProcessW.
    pub fn spawn(
        executable: impl AsRef<OsStr>,
        arguments: &[OsString],
        current_directory: Option<&Path>,
    ) -> io::Result<Self> {
        let executable = wide_null(executable.as_ref())?;
        if executable.len() <= 1 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "executable path must not be empty",
            ));
        }

        let mut command_line = Vec::new();
        append_quoted_argument(&mut command_line, &executable[..executable.len() - 1])?;
        for argument in arguments {
            command_line.push(b' ' as u16);
            let argument = wide_null(argument.as_os_str())?;
            append_quoted_argument(&mut command_line, &argument[..argument.len() - 1])?;
        }
        if command_line.len() >= 32_767 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Windows command line exceeds the 32767 UTF-16 code-unit limit",
            ));
        }
        command_line.push(0);

        let current_directory = current_directory
            .map(|path| wide_null(path.as_os_str()))
            .transpose()?;

        let job = unsafe { CreateJobObjectW(null(), null()) };
        if job.is_null() {
            return Err(io::Error::last_os_error());
        }

        let mut limits: JobObjectExtendedLimitInformation =
            unsafe { zeroed::<JobObjectExtendedLimitInformation>() };
        limits.basic_limit_information.limit_flags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;

        let configured = unsafe {
            SetInformationJobObject(
                job,
                JOB_OBJECT_EXTENDED_LIMIT_INFORMATION_CLASS,
                &limits as *const _ as *const c_void,
                size_of::<JobObjectExtendedLimitInformation>() as Dword,
            )
        };
        if configured == 0 {
            let error = io::Error::last_os_error();
            unsafe {
                CloseHandle(job);
            }
            return Err(error);
        }

        let mut startup: StartupInfoW = unsafe { zeroed() };
        startup.cb = size_of::<StartupInfoW>() as Dword;
        let mut process_info: ProcessInformation = unsafe { zeroed() };

        let created = unsafe {
            CreateProcessW(
                executable.as_ptr(),
                command_line.as_mut_ptr(),
                null_mut(),
                null_mut(),
                0,
                CREATE_SUSPENDED,
                null(),
                current_directory
                    .as_ref()
                    .map_or(null(), |value| value.as_ptr()),
                &startup,
                &mut process_info,
            )
        };
        if created == 0 {
            let error = io::Error::last_os_error();
            unsafe {
                CloseHandle(job);
            }
            return Err(error);
        }

        let assigned = unsafe { AssignProcessToJobObject(job, process_info.h_process) };
        if assigned == 0 {
            let error = io::Error::last_os_error();
            unsafe {
                TerminateProcess(process_info.h_process, 1);
                WaitForSingleObject(process_info.h_process, INFINITE);
                CloseHandle(process_info.h_thread);
                CloseHandle(process_info.h_process);
                CloseHandle(job);
            }
            return Err(error);
        }

        let resumed = unsafe { ResumeThread(process_info.h_thread) };
        if resumed == u32::MAX {
            let error = io::Error::last_os_error();
            unsafe {
                TerminateJobObject(job, 1);
                WaitForSingleObject(process_info.h_process, INFINITE);
                CloseHandle(process_info.h_thread);
                CloseHandle(process_info.h_process);
                CloseHandle(job);
            }
            return Err(error);
        }

        unsafe {
            CloseHandle(process_info.h_thread);
        }

        Ok(Self {
            job,
            process: process_info.h_process,
            process_id: process_info.dw_process_id,
        })
    }

    /// Returns the operating-system process identifier.
    pub fn id(&self) -> u32 {
        self.process_id
    }

    /// Polls for direct-child exit and returns its exit code when available.
    pub fn try_wait(&self) -> io::Result<Option<u32>> {
        match unsafe { WaitForSingleObject(self.process, 0) } {
            WAIT_OBJECT_0 => self.exit_code().map(Some),
            WAIT_TIMEOUT => Ok(None),
            WAIT_FAILED => Err(io::Error::last_os_error()),
            _ => Err(io::Error::other("unexpected WaitForSingleObject result")),
        }
    }

    /// Waits for direct-child exit and returns its exit code.
    pub fn wait(&self) -> io::Result<u32> {
        match unsafe { WaitForSingleObject(self.process, INFINITE) } {
            WAIT_OBJECT_0 => self.exit_code(),
            WAIT_FAILED => Err(io::Error::last_os_error()),
            _ => Err(io::Error::other("unexpected WaitForSingleObject result")),
        }
    }

    /// Terminates every process in the Job Object and waits for the direct child.
    pub fn terminate(&self, exit_code: u32) -> io::Result<u32> {
        if unsafe { TerminateJobObject(self.job, exit_code) } == 0 {
            return Err(io::Error::last_os_error());
        }
        self.wait()
    }

    fn exit_code(&self) -> io::Result<u32> {
        let mut code = 0;
        if unsafe { GetExitCodeProcess(self.process, &mut code) } == 0 {
            Err(io::Error::last_os_error())
        } else {
            Ok(code)
        }
    }
}

impl Drop for WindowsJobProcess {
    fn drop(&mut self) {
        unsafe {
            // Closing the job triggers KILL_ON_JOB_CLOSE for all remaining
            // members. Keep the process handle open until the direct child exits.
            if !self.job.is_null() {
                CloseHandle(self.job);
                self.job = null_mut();
            }
            if !self.process.is_null() {
                WaitForSingleObject(self.process, INFINITE);
                CloseHandle(self.process);
                self.process = null_mut();
            }
        }
    }
}

fn wide_null(value: &OsStr) -> io::Result<Vec<u16>> {
    let wide: Vec<u16> = value.encode_wide().collect();
    if wide.contains(&0) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Windows process arguments cannot contain NUL",
        ));
    }
    let mut terminated = wide;
    terminated.push(0);
    Ok(terminated)
}

fn append_quoted_argument(output: &mut Vec<u16>, argument: &[u16]) -> io::Result<()> {
    if argument.contains(&0) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Windows process arguments cannot contain NUL",
        ));
    }

    let needs_quotes = argument.is_empty()
        || argument
            .iter()
            .any(|unit| *unit == b' ' as u16 || *unit == b'\t' as u16 || *unit == b'"' as u16);

    if !needs_quotes {
        output.extend_from_slice(argument);
        return Ok(());
    }

    output.push(b'"' as u16);
    let mut backslashes = 0usize;
    for unit in argument {
        if *unit == b'\\' as u16 {
            backslashes += 1;
        } else if *unit == b'"' as u16 {
            output.extend(std::iter::repeat(b'\\' as u16).take(backslashes * 2 + 1));
            output.push(*unit);
            backslashes = 0;
        } else {
            output.extend(std::iter::repeat(b'\\' as u16).take(backslashes));
            output.push(*unit);
            backslashes = 0;
        }
    }
    output.extend(std::iter::repeat(b'\\' as u16).take(backslashes * 2));
    output.push(b'"' as u16);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn command_processor() -> OsString {
        let system_root = std::env::var_os("SystemRoot").expect("SystemRoot is set");
        Path::new(&system_root)
            .join("System32")
            .join("cmd.exe")
            .into_os_string()
    }

    #[test]
    fn starts_a_suspended_child_only_after_job_assignment() {
        let process = WindowsJobProcess::spawn(
            command_processor(),
            &[OsString::from("/C"), OsString::from("exit 23")],
            None,
        )
        .expect("spawn process in job");
        assert!(process.id() > 0);
        assert_eq!(process.wait().expect("wait for process"), 23);
    }

    #[test]
    fn job_termination_stops_the_managed_command_tree() {
        let process = WindowsJobProcess::spawn(
            command_processor(),
            &[
                OsString::from("/C"),
                OsString::from("ping -n 30 127.0.0.1 >NUL"),
            ],
            None,
        )
        .expect("spawn long-running command in job");
        let code = process.terminate(91).expect("terminate job");
        assert_eq!(code, 91);
    }

    #[test]
    fn quotes_windows_arguments_with_spaces_and_trailing_slashes() {
        let mut output = Vec::new();
        append_quoted_argument(
            &mut output,
            &"folder with space\\".encode_utf16().collect::<Vec<_>>(),
        )
        .expect("quote argument");
        assert_eq!(
            String::from_utf16(&output).expect("valid UTF-16"),
            "\"folder with space\\\\\""
        );
    }
}
