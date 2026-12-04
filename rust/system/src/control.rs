//! The local socket scripts drive waftty through: a Unix-domain socket in a
//! folder only the user can enter, one per waftty process. Connections carry
//! lines of text; the protocol on them is waftty's own.

use std::collections::HashMap;
use std::io::{self, Read, Write};
use std::net::Shutdown;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};

use parking_lot::Mutex;

#[cfg(unix)]
use std::os::unix::net::{UnixListener, UnixStream};
#[cfg(windows)]
use uds_windows::{UnixListener, UnixStream};

/// The longest line a connection reads, so a client cannot make waftty hold
/// unbounded memory.
const LINE_LIMIT: usize = 64 << 20;
const CHUNK: usize = 64 << 10;

struct Listener {
    socket: UnixListener,
    path: PathBuf,
    stopped: AtomicBool,
}

struct Conn {
    stream: UnixStream,
    /// The listener that accepted it, 0 for a connection made out.
    listener: i64,
    /// Bytes read past the last line answered.
    pending: Mutex<Vec<u8>>,
}

static NEXT: AtomicI64 = AtomicI64::new(1);
static LISTENERS: Mutex<Option<HashMap<i64, Arc<Listener>>>> = Mutex::new(None);
static CONNS: Mutex<Option<HashMap<i64, Arc<Conn>>>> = Mutex::new(None);

fn listener(id: i64) -> io::Result<Arc<Listener>> {
    LISTENERS
        .lock()
        .as_ref()
        .and_then(|all| all.get(&id).cloned())
        .ok_or_else(|| io::Error::other(format!("no control listener {id}")))
}

fn conn(id: i64) -> io::Result<Arc<Conn>> {
    CONNS
        .lock()
        .as_ref()
        .and_then(|all| all.get(&id).cloned())
        .ok_or_else(|| io::Error::other(format!("no control connection {id}")))
}

fn keep(stream: UnixStream, listener: i64) -> i64 {
    let id = NEXT.fetch_add(1, Ordering::Relaxed);
    let kept = Arc::new(Conn {
        stream,
        listener,
        pending: Mutex::new(Vec::new()),
    });
    CONNS
        .lock()
        .get_or_insert_with(HashMap::new)
        .insert(id, kept);
    id
}

/// The folder every waftty process of this user puts its socket in, made
/// when missing. On Unix only the user may enter it; one that someone else
/// owns or others may enter is refused.
pub fn folder() -> io::Result<PathBuf> {
    let dir = base()?;
    make_private(&dir)?;
    Ok(dir)
}

#[cfg(unix)]
fn base() -> io::Result<PathBuf> {
    // XDG_RUNTIME_DIR is the user's own and is emptied at logout; elsewhere,
    // as on macOS, the per-user temporary folder holds a folder named for
    // the user.
    if let Some(runtime) = std::env::var_os("XDG_RUNTIME_DIR").filter(|v| !v.is_empty()) {
        return Ok(PathBuf::from(runtime).join("waftty"));
    }
    // SAFETY: getuid has no preconditions and cannot fail.
    let uid = unsafe { libc::getuid() };
    Ok(std::env::temp_dir().join(format!("waftty-{uid}")))
}

// Windows keeps sockets beside the user's other per-machine data, which only
// the user can reach.
#[cfg(windows)]
fn base() -> io::Result<PathBuf> {
    let local = std::env::var_os("LOCALAPPDATA")
        .filter(|v| !v.is_empty())
        .ok_or_else(|| io::Error::other("LOCALAPPDATA is not set"))?;
    Ok(PathBuf::from(local).join("waftty").join("control"))
}

#[cfg(unix)]
fn make_private(dir: &Path) -> io::Result<()> {
    use std::os::unix::fs::{DirBuilderExt, MetadataExt};
    match std::fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(dir)
    {
        Ok(()) => {}
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
        Err(e) => return Err(e),
    }
    let meta = std::fs::symlink_metadata(dir)?;
    // SAFETY: getuid has no preconditions and cannot fail.
    let uid = unsafe { libc::getuid() };
    if !meta.is_dir() || meta.uid() != uid || meta.mode() & 0o077 != 0 {
        return Err(io::Error::other(format!(
            "{} must be a folder only you can enter",
            dir.display()
        )));
    }
    Ok(())
}

#[cfg(windows)]
fn make_private(dir: &Path) -> io::Result<()> {
    std::fs::create_dir_all(dir)
}

/// Listens at `path`. A socket file left there by a process that ended is
/// replaced; one a running process answers on is refused.
pub fn listen(path: &str) -> io::Result<i64> {
    let at = PathBuf::from(path);
    if at.exists() {
        if UnixStream::connect(&at).is_ok() {
            return Err(io::Error::new(
                io::ErrorKind::AddrInUse,
                format!("another waftty listens at {path}"),
            ));
        }
        std::fs::remove_file(&at)?;
    }
    let socket = UnixListener::bind(&at)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&at, std::fs::Permissions::from_mode(0o600))?;
    }
    let id = NEXT.fetch_add(1, Ordering::Relaxed);
    let kept = Arc::new(Listener {
        socket,
        path: at,
        stopped: AtomicBool::new(false),
    });
    LISTENERS
        .lock()
        .get_or_insert_with(HashMap::new)
        .insert(id, kept);
    Ok(id)
}

/// The next connection to listener `id`, waiting for one; None once the
/// listener is stopped.
pub fn accept(id: i64) -> io::Result<Option<i64>> {
    let l = listener(id)?;
    loop {
        if l.stopped.load(Ordering::Acquire) {
            LISTENERS.lock().as_mut().map(|all| all.remove(&id));
            return Ok(None);
        }
        match l.socket.accept() {
            Ok((stream, _)) if !l.stopped.load(Ordering::Acquire) => {
                return Ok(Some(keep(stream, id)));
            }
            Ok(_) => {}
            // A client that gave up before its connection was taken leaves
            // nothing to answer.
            Err(e) if e.kind() == io::ErrorKind::ConnectionAborted => {}
            Err(e) => return Err(e),
        }
    }
}

/// Stops listener `id`: its `accept` answers None, every connection it took
/// reads its end, and its socket file goes. The connections stay open for
/// their owners to `close`.
pub fn stop(id: i64) {
    let Ok(l) = listener(id) else { return };
    if l.stopped.swap(true, Ordering::AcqRel) {
        return;
    }
    // A blocked accept wakes only for a connection, on every system alike.
    drop(UnixStream::connect(&l.path));
    let taken: Vec<Arc<Conn>> = CONNS
        .lock()
        .as_ref()
        .map(|all| all.values().filter(|c| c.listener == id).cloned().collect())
        .unwrap_or_default();
    for c in taken {
        let _ = c.stream.shutdown(Shutdown::Both);
    }
    let _ = std::fs::remove_file(&l.path);
}

/// A connection to the waftty listening at `path`.
pub fn connect(path: &str) -> io::Result<i64> {
    Ok(keep(UnixStream::connect(path)?, 0))
}

/// The next line connection `id` sends, without its line ending; None once
/// the other end has closed. A last line without an ending is answered too.
pub fn read_line(id: i64) -> io::Result<Option<String>> {
    let c = conn(id)?;
    let mut pending = c.pending.lock();
    let mut chunk = vec![0u8; CHUNK];
    let mut searched = 0;
    loop {
        if let Some(at) = pending[searched..].iter().position(|&b| b == b'\n') {
            let end = searched + at;
            let mut line: Vec<u8> = pending.drain(..=end).collect();
            line.pop();
            if line.last() == Some(&b'\r') {
                line.pop();
            }
            return text(line).map(Some);
        }
        searched = pending.len();
        if pending.len() > LINE_LIMIT {
            return Err(io::Error::other(
                "a control line is longer than waftty reads",
            ));
        }
        let n = match (&c.stream).read(&mut chunk) {
            Ok(n) => n,
            Err(e) if shut_down(&e) => 0,
            Err(e) => return Err(e),
        };
        if n == 0 {
            if pending.is_empty() {
                return Ok(None);
            }
            let line = std::mem::take(&mut *pending);
            return text(line).map(Some);
        }
        pending.extend_from_slice(&chunk[..n]);
    }
}

// Windows answers a read on a connection `stop` shut down with WSAESHUTDOWN,
// where Unix answers the end of the stream.
#[cfg(windows)]
fn shut_down(e: &io::Error) -> bool {
    e.raw_os_error() == Some(windows_sys::Win32::Networking::WinSock::WSAESHUTDOWN)
}

#[cfg(not(windows))]
fn shut_down(_: &io::Error) -> bool {
    false
}

fn text(bytes: Vec<u8>) -> io::Result<String> {
    String::from_utf8(bytes).map_err(|_| io::Error::other("a control line is not UTF-8"))
}

/// Sends `line` and a line ending on connection `id`.
pub fn write_line(id: i64, line: &str) -> io::Result<()> {
    let c = conn(id)?;
    let mut out = &c.stream;
    out.write_all(line.as_bytes())?;
    out.write_all(b"\n")?;
    out.flush()
}

/// Closes connection `id`; the other end reads its end.
pub fn close(id: i64) {
    if let Some(c) = CONNS.lock().as_mut().and_then(|all| all.remove(&id)) {
        let _ = c.stream.shutdown(Shutdown::Both);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn socket_path(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("waftty-control-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        dir.join(name)
    }

    #[test]
    fn a_connection_carries_lines_both_ways() {
        let path = socket_path("lines.sock");
        let l = listen(path.to_str().unwrap()).unwrap();
        let server = std::thread::spawn(move || {
            let c = accept(l).unwrap().unwrap();
            let got = read_line(c).unwrap();
            write_line(c, "answer").unwrap();
            close(c);
            got
        });
        let c = connect(path.to_str().unwrap()).unwrap();
        write_line(c, "{\"op\":\"list\"}").unwrap();
        assert_eq!(read_line(c).unwrap().as_deref(), Some("answer"));
        assert_eq!(read_line(c).unwrap(), None);
        assert_eq!(server.join().unwrap().as_deref(), Some("{\"op\":\"list\"}"));
        close(c);
        stop(l);
        assert!(!path.exists());
    }

    #[test]
    fn stopping_wakes_a_blocked_accept_and_its_connections() {
        let path = socket_path("stop.sock");
        let l = listen(path.to_str().unwrap()).unwrap();
        let c = connect(path.to_str().unwrap()).unwrap();
        let served = accept(l).unwrap().unwrap();
        let reader = std::thread::spawn(move || read_line(served).unwrap());
        let acceptor = std::thread::spawn(move || accept(l).unwrap());
        // Whether each thread is blocked yet or not, the stop ends its wait.
        stop(l);
        assert_eq!(acceptor.join().unwrap(), None);
        assert_eq!(reader.join().unwrap(), None);
        close(served);
        close(c);
    }

    #[test]
    fn a_socket_left_by_an_ended_process_is_replaced_and_a_live_one_refused() {
        let path = socket_path("stale.sock");
        let first = listen(path.to_str().unwrap()).unwrap();
        assert_eq!(
            listen(path.to_str().unwrap()).unwrap_err().kind(),
            io::ErrorKind::AddrInUse
        );
        // A listener gone without removing its file, as a crash leaves it.
        drop(LISTENERS.lock().as_mut().and_then(|all| all.remove(&first)));
        assert!(path.exists());
        let second = listen(path.to_str().unwrap()).unwrap();
        stop(second);
    }

    #[test]
    fn a_last_line_without_an_ending_is_read_and_crlf_is_trimmed() {
        let path = socket_path("ending.sock");
        let l = listen(path.to_str().unwrap()).unwrap();
        let c = connect(path.to_str().unwrap()).unwrap();
        let served = accept(l).unwrap().unwrap();
        {
            let out = conn(c).unwrap();
            (&out.stream).write_all(b"one\r\ntwo").unwrap();
        }
        close(c);
        assert_eq!(read_line(served).unwrap().as_deref(), Some("one"));
        assert_eq!(read_line(served).unwrap().as_deref(), Some("two"));
        assert_eq!(read_line(served).unwrap(), None);
        stop(l);
    }
}
