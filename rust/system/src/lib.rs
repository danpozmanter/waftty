//! What waftty reads from the system: the processes it runs, for its
//! Processes view and status bar, with signals to them, the local time
//! zone, for the dates it shows, and the local socket scripts drive it
//! through.

mod clock;
mod control;
mod sampler;

use gossamer_binding::{GosError, gos_module};

#[gos_module("waftty_system")]
mod bindings {
    use super::*;

    /// Process `root` and every process descended from it as JSON,
    /// `{"processes": [...]}`, `root` first and each ahead of its children:
    /// pid, parent, name, cpu_ns, memory, disk_read and disk_written.
    pub fn processes(root: i64) -> String {
        let root = u32::try_from(root).unwrap_or(0);
        serde_json::json!({ "processes": sampler::tree(root) }).to_string()
    }

    /// Sends signal `signum` to process `pid`; on Windows, ends it.
    pub fn signal(pid: i64, signum: i64) -> Result<(), GosError> {
        let pid =
            u32::try_from(pid).map_err(|_| GosError::from(format!("{pid} is not a process id")))?;
        let signum = i32::try_from(signum)
            .map_err(|_| GosError::from(format!("{signum} is not a signal")))?;
        Ok(sampler::signal(pid, signum)?)
    }

    /// Seconds local time is ahead of UTC at `unix_seconds`, by the
    /// system's zone rules for that moment.
    pub fn local_offset(unix_seconds: i64) -> i64 {
        clock::local_offset(unix_seconds)
    }

    /// The folder every waftty of this user keeps its control socket in,
    /// made when missing and refused unless only the user can enter it.
    pub fn control_folder() -> Result<String, GosError> {
        Ok(control::folder()?.to_string_lossy().into_owned())
    }

    /// Listens for scripts at the socket `path`, answering the listener.
    pub fn control_listen(path: String) -> Result<i64, GosError> {
        Ok(control::listen(&path)?)
    }

    /// The next connection to `listener`, waiting for one; None once it is
    /// stopped.
    #[gos_blocking]
    pub fn control_accept(listener: i64) -> Result<Option<i64>, GosError> {
        Ok(control::accept(listener)?)
    }

    /// Stops `listener`, ending its connections and removing its socket.
    pub fn control_stop(listener: i64) {
        control::stop(listener)
    }

    /// A connection to the waftty listening at `path`.
    #[gos_blocking]
    pub fn control_connect(path: String) -> Result<i64, GosError> {
        Ok(control::connect(&path)?)
    }

    /// The next line `conn` carries; None once the other end closed.
    #[gos_blocking]
    pub fn control_read_line(conn: i64) -> Result<Option<String>, GosError> {
        Ok(control::read_line(conn)?)
    }

    /// Sends `line` on `conn`.
    #[gos_blocking]
    pub fn control_write_line(conn: i64, line: String) -> Result<(), GosError> {
        Ok(control::write_line(conn, &line)?)
    }

    /// Closes `conn`.
    pub fn control_close(conn: i64) {
        control::close(conn)
    }
}
