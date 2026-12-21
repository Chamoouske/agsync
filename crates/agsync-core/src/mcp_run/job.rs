//! Windows Job Object that kills the MCP child when `agsync mcp-run` goes away.

use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
use windows_sys::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation,
    SetInformationJobObject,
};
use windows_sys::Win32::System::Threading::GetCurrentProcess;

/// A job whose processes Windows kills when its last handle closes.
struct Job(HANDLE);

impl Drop for Job {
    fn drop(&mut self) {
        // SAFETY: `self.0` is the job handle this value owns; it is closed only here.
        unsafe { CloseHandle(self.0) };
    }
}

impl Job {
    fn kill_on_close() -> std::io::Result<Job> {
        // SAFETY: both arguments may be null: no security attributes and an unnamed job.
        let handle = unsafe { CreateJobObjectW(std::ptr::null(), std::ptr::null()) };
        if handle.is_null() {
            return Err(std::io::Error::last_os_error());
        }
        let job = Job(handle);
        // SAFETY: the struct is plain data, for which all-zero is a valid value.
        let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = unsafe { std::mem::zeroed() };
        info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        let size = std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32;
        let info_ptr = (&raw const info).cast();
        // SAFETY: `job.0` is a live job handle; `info_ptr` points to `info`, and `size` is its size,
        // as JobObjectExtendedLimitInformation requires.
        let set = unsafe {
            SetInformationJobObject(job.0, JobObjectExtendedLimitInformation, info_ptr, size)
        };
        if set == 0 {
            return Err(std::io::Error::last_os_error());
        }
        Ok(job)
    }

    fn assign(&self, process: HANDLE) -> std::io::Result<()> {
        // SAFETY: `self.0` is a live job handle and `process` is a process handle from the caller.
        if unsafe { AssignProcessToJobObject(self.0, process) } == 0 {
            return Err(std::io::Error::last_os_error());
        }
        Ok(())
    }
}

/// Puts this process in a new kill-on-close job, before any child starts: every child joins
/// it at birth, and when this process ends, however it ends, Windows kills them. The job
/// handle is kept open until then on purpose.
pub fn tie_children_to_this_process() -> std::io::Result<()> {
    let job = Job::kill_on_close()?;
    // SAFETY: GetCurrentProcess takes no arguments and has no preconditions.
    job.assign(unsafe { GetCurrentProcess() })?;
    std::mem::forget(job);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::windows::io::AsRawHandle;
    use std::process::Stdio;
    use std::time::{Duration, Instant};

    #[test]
    fn closing_the_job_kills_the_child() {
        let mut child = crate::process::command("ping")
            .args(["-n", "60", "127.0.0.1"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .spawn()
            .unwrap();
        let job = Job::kill_on_close().unwrap();
        job.assign(child.as_raw_handle()).unwrap();
        assert!(child.try_wait().unwrap().is_none());
        drop(job);
        let deadline = Instant::now() + Duration::from_secs(10);
        while child.try_wait().unwrap().is_none() {
            assert!(Instant::now() < deadline, "child still running");
            std::thread::sleep(Duration::from_millis(50));
        }
    }
}
