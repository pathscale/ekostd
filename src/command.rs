//! Running another program and collecting what it said.
//!
//! [`Command::output`] runs one to completion. [`Command::spawn`] hands back a [`Child`] for a
//! caller that needs to decide when to stop waiting, because how long is too long is that
//! caller's question and not this crate's.
//!
//! Each standard stream is configurable (`inherit`, `/dev/null`, `piped`, or an open descriptor),
//! the working directory moves with `chdir` in the child, the environment can be cleared or
//! overridden, and [`Child::read_ready`] drains both output pipes at once with `poll`: draining
//! stdout to end of file and then stderr deadlocks whenever the child fills the stderr buffer
//! first, 16 KB on macOS.

use alloc::vec::Vec;
use core::fmt;
use core::time::Duration;

use crate::libc_lite as libc;
use crate::path::Path;

/// What a finished program left behind.
pub struct Output {
    /// The exit status: 0 is success.
    pub code: i32,
    /// Raw `waitpid` status word (`WIFEXITED`, `WTERMSIG`, `WCOREDUMP`, `WIFSTOPPED`, `WIFCONTINUED`).
    pub raw_status: i32,
    /// Everything it wrote to stdout.
    pub stdout: Vec<u8>,
    /// Everything it wrote to stderr.
    pub stderr: Vec<u8>,
}

impl Output {
    /// Whether it exited zero.
    pub fn success(&self) -> bool {
        self.code == 0
    }
}

enum StdioKind {
    Inherit,
    Null,
    Piped,
    Fd(libc::c_int),
    Owned(crate::file::File),
}

/// How one of a child's standard streams (`stdin`, `stdout`, `stderr`) is connected.
pub struct Stdio(StdioKind);

impl Stdio {
    /// Inherit the parent's descriptor unchanged.
    pub fn inherit() -> Stdio {
        Stdio(StdioKind::Inherit)
    }

    /// Connect the stream to `/dev/null`.
    pub fn null() -> Stdio {
        Stdio(StdioKind::Null)
    }

    /// Create a pipe between the parent and the child.
    pub fn piped() -> Stdio {
        Stdio(StdioKind::Piped)
    }

    /// Redirect the stream to an already open file descriptor without taking ownership.
    pub fn fd(fd: libc::c_int) -> Stdio {
        Stdio(StdioKind::Fd(fd))
    }

    /// Redirect the stream to an already open file descriptor, taking ownership of it.
    ///
    /// # Safety
    /// The caller must transfer ownership of an open file descriptor.
    pub unsafe fn from_raw_fd(fd: libc::c_int) -> Stdio {
        Stdio(StdioKind::Owned(unsafe { crate::file::File::from_raw_fd(fd) }))
    }
}

impl fmt::Debug for Stdio {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.0 {
            StdioKind::Inherit => f.write_str("Stdio::Inherit"),
            StdioKind::Null => f.write_str("Stdio::Null"),
            StdioKind::Piped => f.write_str("Stdio::Piped"),
            StdioKind::Fd(fd) => f.debug_tuple("Stdio::Fd").field(fd).finish(),
            StdioKind::Owned(file) => f.debug_tuple("Stdio::Owned").field(&file.as_raw_fd()).finish(),
        }
    }
}

impl From<crate::file::File> for Stdio {
    fn from(file: crate::file::File) -> Stdio {
        Stdio(StdioKind::Owned(file))
    }
}

impl From<ChildStdout> for Stdio {
    fn from(out: ChildStdout) -> Stdio {
        let fd = out.into_raw_fd();
        Stdio(StdioKind::Owned(unsafe { crate::file::File::from_raw_fd(fd) }))
    }
}

impl From<ChildStderr> for Stdio {
    fn from(err: ChildStderr) -> Stdio {
        let fd = err.into_raw_fd();
        Stdio(StdioKind::Owned(unsafe { crate::file::File::from_raw_fd(fd) }))
    }
}

/// The parent's write handle to a child's piped standard input.
pub struct ChildStdin {
    fd: libc::c_int,
}

impl ChildStdin {
    /// Write once from `bytes`, returning how many bytes were accepted.
    pub fn write(&mut self, bytes: &[u8]) -> crate::file::Result<usize> {
        if bytes.is_empty() {
            return Ok(0);
        }
        loop {
            let n = unsafe { libc::write(self.fd, bytes.as_ptr().cast(), bytes.len()) };
            if n < 0 {
                let e = crate::Errno::current();
                if e.0 == libc::EINTR {
                    continue;
                }
                return Err(crate::file::Error::from_errno(e, "write"));
            }
            return Ok(n as usize);
        }
    }

    /// Write all of `bytes`, looping over short writes.
    pub fn write_all(&mut self, mut bytes: &[u8]) -> crate::file::Result<()> {
        while !bytes.is_empty() {
            let n = self.write(bytes)?;
            if n == 0 {
                return Err(crate::file::Error::from_errno(crate::Errno(libc::EPIPE), "write"));
            }
            bytes = &bytes[n..];
        }
        Ok(())
    }

    /// A no-op: writes go straight to the pipe descriptor.
    pub fn flush(&mut self) -> crate::file::Result<()> {
        Ok(())
    }

    /// Borrow the underlying raw file descriptor.
    pub fn as_raw_fd(&self) -> i32 {
        self.fd
    }

    /// The raw descriptor.
    pub fn raw(&self) -> libc::c_int {
        self.fd
    }

    /// Consume this handle and return its raw file descriptor without closing it.
    pub fn into_raw_fd(self) -> i32 {
        let fd = self.fd;
        core::mem::forget(self);
        fd
    }
}

impl fmt::Write for ChildStdin {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.write_all(s.as_bytes()).map_err(|_| fmt::Error)
    }
}

impl fmt::Debug for ChildStdin {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("ChildStdin").field(&self.fd).finish()
    }
}

impl Drop for ChildStdin {
    fn drop(&mut self) {
        if self.fd >= 0 {
            unsafe { libc::close(self.fd) };
        }
    }
}

fn read_pipe_once(fd: libc::c_int, out: &mut [u8]) -> crate::file::Result<usize> {
    loop {
        let n = unsafe { libc::read(fd, out.as_mut_ptr().cast(), out.len()) };
        if n < 0 {
            let e = crate::Errno::current();
            if e.0 == libc::EINTR {
                continue;
            }
            return Err(crate::file::Error::from_errno(e, "read"));
        }
        return Ok(n as usize);
    }
}

fn read_pipe_exact(fd: libc::c_int, mut out: &mut [u8]) -> crate::file::Result<()> {
    while !out.is_empty() {
        let n = read_pipe_once(fd, out)?;
        if n == 0 {
            return Err(crate::file::Error::from_errno(crate::Errno(libc::EIO), "read"));
        }
        out = &mut out[n..];
    }
    Ok(())
}

fn read_pipe_to_end(fd: libc::c_int, out: &mut Vec<u8>) -> crate::file::Result<usize> {
    let start = out.len();
    let mut chunk = [0u8; 8192];
    loop {
        let n = read_pipe_once(fd, &mut chunk)?;
        if n == 0 {
            return Ok(out.len() - start);
        }
        out.extend_from_slice(&chunk[..n]);
    }
}

/// The parent's read handle to a child's piped standard output.
pub struct ChildStdout {
    fd: libc::c_int,
}

impl ChildStdout {
    /// Read into `out`, returning how many bytes arrived. Zero means end of file.
    pub fn read(&mut self, out: &mut [u8]) -> crate::file::Result<usize> {
        read_pipe_once(self.fd, out)
    }

    /// Read until `out` is full, or fail if the pipe closes early.
    pub fn read_exact(&mut self, out: &mut [u8]) -> crate::file::Result<()> {
        read_pipe_exact(self.fd, out)
    }

    /// Read all remaining bytes until end of file.
    pub fn read_to_end(&mut self, out: &mut Vec<u8>) -> crate::file::Result<usize> {
        read_pipe_to_end(self.fd, out)
    }

    /// Borrow the underlying raw file descriptor.
    pub fn as_raw_fd(&self) -> i32 {
        self.fd
    }

    /// The raw descriptor.
    pub fn raw(&self) -> libc::c_int {
        self.fd
    }

    /// Consume this handle and return its raw file descriptor without closing it.
    pub fn into_raw_fd(self) -> i32 {
        let fd = self.fd;
        core::mem::forget(self);
        fd
    }
}

impl fmt::Debug for ChildStdout {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("ChildStdout").field(&self.fd).finish()
    }
}

impl Drop for ChildStdout {
    fn drop(&mut self) {
        if self.fd >= 0 {
            unsafe { libc::close(self.fd) };
        }
    }
}

/// The parent's read handle to a child's piped standard error.
pub struct ChildStderr {
    fd: libc::c_int,
}

impl ChildStderr {
    /// Read into `out`, returning how many bytes arrived. Zero means end of file.
    pub fn read(&mut self, out: &mut [u8]) -> crate::file::Result<usize> {
        read_pipe_once(self.fd, out)
    }

    /// Read until `out` is full, or fail if the pipe closes early.
    pub fn read_exact(&mut self, out: &mut [u8]) -> crate::file::Result<()> {
        read_pipe_exact(self.fd, out)
    }

    /// Read all remaining bytes until end of file.
    pub fn read_to_end(&mut self, out: &mut Vec<u8>) -> crate::file::Result<usize> {
        read_pipe_to_end(self.fd, out)
    }

    /// Borrow the underlying raw file descriptor.
    pub fn as_raw_fd(&self) -> i32 {
        self.fd
    }

    /// The raw descriptor.
    pub fn raw(&self) -> libc::c_int {
        self.fd
    }

    /// Consume this handle and return its raw file descriptor without closing it.
    pub fn into_raw_fd(self) -> i32 {
        let fd = self.fd;
        core::mem::forget(self);
        fd
    }
}

impl fmt::Debug for ChildStderr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("ChildStderr").field(&self.fd).finish()
    }
}

impl Drop for ChildStderr {
    fn drop(&mut self) {
        if self.fd >= 0 {
            unsafe { libc::close(self.fd) };
        }
    }
}

/// A program to run.
pub struct Command {
    #[allow(dead_code)]
    program: Vec<u8>,
    args_buf: Vec<u8>,
    args_offsets: Vec<usize>,
    /// Overrides on top of this process's environment, as NUL-terminated `KEY=VALUE\0`.
    overrides_buf: Vec<u8>,
    overrides_offsets: Vec<usize>,
    overrides_key_lens: Vec<usize>,
    env_cleared: bool,
    stdin_cfg: StdioKind,
    stdout_cfg: StdioKind,
    stderr_cfg: StdioKind,
    /// The child's working directory, NUL-terminated; empty means it inherits this process's.
    cwd: Vec<u8>,
    /// Optional explicit process group ID (`None` puts the child in its own group `setpgid(0, 0)`).
    pgroup: Option<libc::pid_t>,
    /// Optional explicit `argv[0]` override (`None` uses `self.program`).
    arg0: Vec<u8>,
    invalid_input: bool,
}

fn contains_byte(bytes: &[u8], needle: u8) -> bool {
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == needle {
            return true;
        }
        i += 1;
    }
    false
}

fn push_nul_entry(buf: &mut Vec<u8>, offsets: &mut Vec<usize>, bytes: &[u8]) {
    offsets.push(buf.len());
    buf.extend_from_slice(bytes);
    buf.push(0);
}

/// A raw pipe pair, closed on drop so a failure part-way through leaks no descriptors.
#[cfg(not(target_os = "windows"))]
struct RawPipe {
    read: libc::c_int,
    write: libc::c_int,
}

#[cfg(not(target_os = "windows"))]
impl RawPipe {
    fn new() -> Option<RawPipe> {
        let mut fds = [0 as libc::c_int; 2];
        // Close-on-exec, or two concurrent callers hang each other: a `fork` copies every
        // descriptor the process has, so another thread's child inherits these write ends and
        // never closes them, and this read never reaches end of file. `dup2` clears the flag on
        // the descriptor it creates, so our own child keeps 0, 1 and 2 across the exec.
        #[cfg(any(target_os = "none", target_os = "uefi", target_os = "linux"))]
        let made = unsafe { libc::pipe2(fds.as_mut_ptr(), libc::O_CLOEXEC) };
        #[cfg(not(any(target_os = "none", target_os = "uefi", target_os = "linux")))]
        let made = unsafe { libc::pipe(fds.as_mut_ptr()) };
        if made != 0 {
            return None;
        }
        // macOS has no `pipe2`, so the flag goes on afterwards, leaving a window two syscalls
        // wide rather than the lifetime of a child.
        #[cfg(not(any(target_os = "none", target_os = "uefi", target_os = "linux")))]
        unsafe {
            libc::fcntl3(fds[0], libc::F_SETFD, libc::FD_CLOEXEC);
            libc::fcntl3(fds[1], libc::F_SETFD, libc::FD_CLOEXEC);
        }
        Some(RawPipe { read: fds[0], write: fds[1] })
    }

    fn close_read(&mut self) {
        if self.read >= 0 {
            unsafe { libc::close(self.read) };
            self.read = -1;
        }
    }

    fn close_write(&mut self) {
        if self.write >= 0 {
            unsafe { libc::close(self.write) };
            self.write = -1;
        }
    }

    fn take_read(&mut self) -> libc::c_int {
        let fd = self.read;
        self.read = -1;
        fd
    }

    fn take_write(&mut self) -> libc::c_int {
        let fd = self.write;
        self.write = -1;
        fd
    }
}

#[cfg(not(target_os = "windows"))]
impl Drop for RawPipe {
    fn drop(&mut self) {
        if self.read >= 0 {
            unsafe { libc::close(self.read) };
        }
        if self.write >= 0 {
            unsafe { libc::close(self.write) };
        }
    }
}

#[cfg(not(target_os = "windows"))]
fn take_ready_fd(fd: libc::c_int, got: &mut Vec<u8>, done: &mut bool) {
    loop {
        let mut chunk = [0u8; 8192];
        let n = unsafe { libc::read(fd, chunk.as_mut_ptr().cast(), chunk.len()) };
        if n > 0 {
            got.extend_from_slice(&chunk[..n as usize]);
            let mut pfd = libc::pollfd { fd, events: libc::POLLIN, revents: 0 };
            if unsafe { libc::poll(&mut pfd, 1, 0) } > 0
                && (pfd.revents & (libc::POLLIN | libc::POLLHUP)) != 0
            {
                continue;
            }
            return;
        }
        if n == 0 {
            *done = true;
            return;
        }
        let e = crate::Errno::current().0;
        if e == libc::EINTR {
            continue;
        }
        if e != libc::EAGAIN && e != libc::EWOULDBLOCK {
            *done = true;
        }
        return;
    }
}

/// Where to look for a program named without a slash.
///
/// Built in the parent: `execvp` has no variant taking an environment on macOS, and the
/// alternative is `setenv` in the child, which allocates after a `fork` that may have left
/// another thread's locks held. Candidates computed first make the child's half `execve` alone.
#[cfg(not(target_os = "windows"))]
fn has_slash(bytes: &[u8]) -> bool {
    let len = bytes.len();
    let mut found = false;
    let mut i = 0;
    while i < len {
        if bytes[i] == b'/' {
            found = true;
        }
        i += 1;
    }
    found
}

#[cfg(not(target_os = "windows"))]
fn find_colon(bytes: &[u8], start: usize) -> usize {
    let len = bytes.len();
    let mut found = len;
    let mut i = start;
    while i < len {
        if found == len && bytes[i] == b':' {
            found = i;
        }
        i += 1;
    }
    found
}

#[cfg(not(target_os = "windows"))]
fn step_path_candidate(
    path: &[u8],
    pos: usize,
    program: &[u8],
    buf: &mut Vec<u8>,
    offsets: &mut Vec<usize>,
) -> usize {
    let end = find_colon(path, pos);
    let dir = &path[pos..end];
    if !dir.is_empty() {
        offsets.push(buf.len());
        buf.extend_from_slice(dir);
        if dir[dir.len() - 1] != b'/' {
            buf.push(b'/');
        }
        buf.extend_from_slice(program);
        buf.push(0);
    }
    if end < path.len() {
        end + 1
    } else {
        path.len()
    }
}

#[cfg(not(target_os = "windows"))]
fn candidates(
    program: &[u8],
    overridden_path: Option<&[u8]>,
    buf: &mut Vec<u8>,
    offsets: &mut Vec<usize>,
) {
    if has_slash(program) {
        push_nul_entry(buf, offsets, program);
        return;
    }
    if let Some(path) = overridden_path {
        let mut pos = 0usize;
        while pos < path.len() {
            pos = step_path_candidate(path, pos, program, buf, offsets);
        }
        return;
    }
    if let Some(path) = crate::env::var_os("PATH") {
        let len = path.len();
        let mut pos = 0usize;
        while pos < len {
            pos = step_path_candidate(&path, pos, program, buf, offsets);
        }
    }
}

#[cfg(not(target_os = "windows"))]
fn build_ptr_table(buf: &[u8], offsets: &[usize], table: &mut Vec<*const libc::c_char>) {
    let count = offsets.len();
    let base = buf.as_ptr();
    let mut i = 0usize;
    while i < count {
        table.push(unsafe { base.add(offsets[i]).cast() });
        i += 1;
    }
    table.push(core::ptr::null());
}

#[cfg(not(target_os = "windows"))]
unsafe fn exec_one_candidate(
    tries_buf: &[u8],
    offset: usize,
    argv: &[*const libc::c_char],
    envp: &[*const libc::c_char],
) {
    let try_ptr: *const libc::c_char = unsafe { tries_buf.as_ptr().add(offset).cast() };
    unsafe {
        libc::execve(try_ptr, argv.as_ptr(), envp.as_ptr());
    }
}

#[cfg(not(target_os = "windows"))]
#[derive(Clone, Copy)]
enum ChildStdio {
    Inherit,
    NullRead,
    NullWrite,
    Fd(libc::c_int),
}

#[cfg(not(target_os = "windows"))]
unsafe fn prepare_child_stdio(plan: ChildStdio) -> Option<ChildStdio> {
    match plan {
        ChildStdio::Fd(fd) => {
            let moved = unsafe { above_stdio(fd) };
            if moved < 0 {
                None
            } else {
                Some(ChildStdio::Fd(moved))
            }
        }
        other => Some(other),
    }
}

#[cfg(not(target_os = "windows"))]
unsafe fn apply_child_stdio(plan: ChildStdio, target: libc::c_int) -> bool {
    unsafe {
        match plan {
            ChildStdio::Inherit => true,
            ChildStdio::NullRead => {
                let null = libc::open2(c"/dev/null".as_ptr(), libc::O_RDONLY);
                if null < 0 {
                    return false;
                }
                if null != target {
                    let r = libc::dup2(null, target);
                    libc::close(null);
                    r >= 0
                } else {
                    true
                }
            }
            ChildStdio::NullWrite => {
                let null = libc::open2(c"/dev/null".as_ptr(), libc::O_WRONLY);
                if null < 0 {
                    return false;
                }
                if null != target {
                    let r = libc::dup2(null, target);
                    libc::close(null);
                    r >= 0
                } else {
                    true
                }
            }
            ChildStdio::Fd(src) => libc::dup2(src, target) >= 0,
        }
    }
}

#[cfg(not(target_os = "windows"))]
unsafe fn exec_child(
    in_plan: ChildStdio,
    out_plan: ChildStdio,
    err_plan: ChildStdio,
    tries_buf: &[u8],
    tries_offsets: &[usize],
    argv: &[*const libc::c_char],
    envp: &[*const libc::c_char],
    cwd: &[u8],
    pgroup: Option<libc::pid_t>,
) -> libc::c_int {
    unsafe {
        // Before the pipe ends move and before any candidate is tried, so a relative program
        // and a relative argument both resolve against the directory that was asked for.
        if !cwd.is_empty() && libc::chdir(cwd.as_ptr().cast()) != 0 {
            return 127;
        }
        // Its own process group by default (`pgid = 0`), or the caller's explicit process group
        // (`CommandExt::process_group`), so that killing it kills what it started.
        let pgid = pgroup.unwrap_or(0);
        if pgroup.is_some() {
            if libc::setpgid(0, pgid) != 0 {
                return 127;
            }
        } else {
            libc::setpgid(0, 0);
        }

        // **Move redirected descriptors clear of 0, 1 and 2 before anything is dup2'd onto
        // those.**
        let Some(in_src) = prepare_child_stdio(in_plan) else {
            return 127;
        };
        let Some(out_src) = prepare_child_stdio(out_plan) else {
            return 127;
        };
        let Some(err_src) = prepare_child_stdio(err_plan) else {
            return 127;
        };

        if !apply_child_stdio(in_src, 0) {
            return 127;
        }
        if !apply_child_stdio(out_src, 1) {
            return 127;
        }
        if !apply_child_stdio(err_src, 2) {
            return 127;
        }

        let count = tries_offsets.len();
        let mut i = 0usize;
        while i < count {
            exec_one_candidate(tries_buf, tries_offsets[i], argv, envp);
            i += 1;
        }
        127
    }
}

impl Command {
    /// Name a program.
    pub fn new(program: impl AsRef<Path>) -> Command {
        let prog_bytes = program.as_ref().as_bytes();
        Command {
            invalid_input: prog_bytes.is_empty() || contains_byte(prog_bytes, 0),
            program: prog_bytes.to_vec(),
            args_buf: Vec::new(),
            args_offsets: Vec::new(),
            overrides_buf: Vec::new(),
            overrides_offsets: Vec::new(),
            overrides_key_lens: Vec::new(),
            env_cleared: false,
            stdin_cfg: StdioKind::Null,
            stdout_cfg: StdioKind::Piped,
            stderr_cfg: StdioKind::Piped,
            cwd: Vec::new(),
            pgroup: None,
            arg0: Vec::new(),
        }
    }

    /// Set the process group ID (`setpgid(0, pgroup)`) the child joins before `execve`.
    pub fn process_group(&mut self, pgroup: i32) -> &mut Self {
        if pgroup < 0 {
            self.invalid_input = true;
        } else {
            self.pgroup = Some(pgroup);
        }
        self
    }

    /// Override `argv[0]` passed to `execve` without changing the program path searched.
    pub fn arg0(&mut self, arg: impl AsRef<[u8]>) -> &mut Self {
        let bytes = arg.as_ref();
        if bytes.is_empty() || contains_byte(bytes, 0) {
            self.invalid_input = true;
        } else {
            self.arg0.clear();
            self.arg0.extend_from_slice(bytes);
        }
        self
    }

    /// Replace the current process image directly (`execve`) without forking.
    ///
    /// Always returns an [`crate::Errno`] because a successful `execve` never returns.
    #[cfg(not(target_os = "windows"))]
    pub fn exec(&mut self) -> crate::Errno {
        if self.invalid_input {
            return crate::Errno(libc::EINVAL);
        }
        let Some(image) = self.exec_image() else {
            return crate::Errno(libc::ENOENT);
        };
        unsafe {
            if !self.cwd.is_empty() && libc::chdir(self.cwd.as_ptr().cast()) != 0 {
                return crate::Errno::current();
            }
            if let Some(pgid) = self.pgroup {
                if libc::setpgid(0, pgid) != 0 {
                    return crate::Errno::current();
                }
            }
            let count = image.tries_offsets.len();
            let mut i = 0usize;
            while i < count {
                exec_one_candidate(&image.tries_buf, image.tries_offsets[i], &image.argv, &image.envp);
                i += 1;
            }
            crate::Errno::current()
        }
    }

    /// Run it in a directory. `chdir` happens in the child after the fork and before `execve`; a
    /// directory that cannot be entered ends the child with status 127, like a program that is
    /// not found.
    pub fn current_dir(mut self, dir: impl AsRef<Path>) -> Command {
        let bytes = dir.as_ref().as_bytes();
        if bytes.is_empty() || contains_byte(bytes, 0) {
            self.invalid_input = true;
            return self;
        }
        self.cwd.clear();
        self.cwd.extend_from_slice(bytes);
        self.cwd.push(0);
        self
    }

    /// Add one argument.
    pub fn arg(mut self, arg: impl AsRef<[u8]>) -> Command {
        let bytes = arg.as_ref();
        if contains_byte(bytes, 0) {
            self.invalid_input = true;
        } else {
            push_nul_entry(&mut self.args_buf, &mut self.args_offsets, bytes);
        }
        self
    }

    /// Add several arguments, in order.
    pub fn args<I, A>(mut self, args: I) -> Command
    where
        I: IntoIterator<Item = A>,
        A: AsRef<[u8]>,
    {
        for arg in args {
            self = self.arg(arg);
        }
        self
    }

    /// Set a variable in the child's environment, on top of this process's own.
    ///
    /// Inherit-and-override rather than replace, because the callers that need this are setting
    /// one or two things for a toolchain that reads a dozen more. Setting the same key twice
    /// keeps the last, as a shell would.
    pub fn env(mut self, key: impl AsRef<[u8]>, value: impl AsRef<[u8]>) -> Command {
        let key_bytes = key.as_ref();
        let val_bytes = value.as_ref();
        if key_bytes.is_empty()
            || contains_byte(key_bytes, 0)
            || contains_byte(key_bytes, b'=')
            || contains_byte(val_bytes, 0)
        {
            self.invalid_input = true;
            return self;
        }
        self.overrides_offsets.push(self.overrides_buf.len());
        self.overrides_key_lens.push(key_bytes.len() + 1);
        self.overrides_buf.extend_from_slice(key_bytes);
        self.overrides_buf.push(b'=');
        self.overrides_buf.extend_from_slice(val_bytes);
        self.overrides_buf.push(0);
        self
    }

    /// Clear the inherited environment and any variables previously set with [`Command::env`].
    pub fn env_clear(&mut self) -> &mut Self {
        self.env_cleared = true;
        self.overrides_buf.clear();
        self.overrides_offsets.clear();
        self.overrides_key_lens.clear();
        self
    }

    /// Configure the child's standard input (`fd 0`).
    pub fn stdin(&mut self, cfg: impl Into<Stdio>) -> &mut Self {
        let kind = cfg.into().0;
        if matches!(&kind, StdioKind::Fd(fd) if *fd < 0)
            || matches!(&kind, StdioKind::Owned(f) if f.as_raw_fd() < 0)
        {
            self.invalid_input = true;
        }
        self.stdin_cfg = kind;
        self
    }

    /// Configure the child's standard output (`fd 1`).
    pub fn stdout(&mut self, cfg: impl Into<Stdio>) -> &mut Self {
        let kind = cfg.into().0;
        if matches!(&kind, StdioKind::Fd(fd) if *fd < 0)
            || matches!(&kind, StdioKind::Owned(f) if f.as_raw_fd() < 0)
        {
            self.invalid_input = true;
        }
        self.stdout_cfg = kind;
        self
    }

    /// Configure the child's standard error (`fd 2`).
    pub fn stderr(&mut self, cfg: impl Into<Stdio>) -> &mut Self {
        let kind = cfg.into().0;
        if matches!(&kind, StdioKind::Fd(fd) if *fd < 0)
            || matches!(&kind, StdioKind::Owned(f) if f.as_raw_fd() < 0)
        {
            self.invalid_input = true;
        }
        self.stderr_cfg = kind;
        self
    }

    #[cfg(not(target_os = "windows"))]
    fn overridden_value(&self, wanted_key: &[u8]) -> Option<&[u8]> {
        let mut idx = self.overrides_offsets.len();
        while idx > 0 {
            idx -= 1;
            let start = self.overrides_offsets[idx];
            let key_len = self.overrides_key_lens[idx];
            if key_len == wanted_key.len() + 1
                && crate::path::bytes_equal(
                    &self.overrides_buf[start..start + wanted_key.len()],
                    wanted_key,
                )
            {
                let end = if idx + 1 < self.overrides_offsets.len() {
                    self.overrides_offsets[idx + 1]
                } else {
                    self.overrides_buf.len()
                };
                return Some(&self.overrides_buf[start + key_len..end - 1]);
            }
        }
        None
    }

    #[cfg(not(target_os = "windows"))]
    fn build_argv_buf(&self, buf: &mut Vec<u8>, offsets: &mut Vec<usize>) {
        let first = if self.arg0.is_empty() { &self.program } else { &self.arg0 };
        push_nul_entry(buf, offsets, first);
        let base = buf.len();
        buf.extend_from_slice(&self.args_buf);
        let count = self.args_offsets.len();
        let mut i = 0usize;
        while i < count {
            offsets.push(base + self.args_offsets[i]);
            i += 1;
        }
    }

    /// Start the configured child and hand back its handle.
    ///
    /// `None` only if the fork or a pipe failed. A program that cannot be found is not that
    /// case: the child starts, every candidate `execve` fails, and it exits 127.
    pub fn spawn(self) -> Option<Child> {
        #[cfg(target_os = "windows")]
        {
            None
        }
        #[cfg(not(target_os = "windows"))]
        {
            if self.invalid_input {
                return None;
            }
            let (in_pipe, in_plan) = plan_stdio(&self.stdin_cfg, true)?;
            let (out_pipe, out_plan) = plan_stdio(&self.stdout_cfg, false)?;
            let (err_pipe, err_plan) = plan_stdio(&self.stderr_cfg, false)?;
            let image = self.exec_image()?;

            let pid = unsafe { libc::fork() };
            if pid < 0 {
                return None;
            }
            if pid == 0 {
                // Child. Nothing here may allocate or unwind: after `fork` in a process that may
                // have had threads, only async-signal-safe calls are defined. Every buffer this
                // touches was built above, before the fork.
                unsafe {
                    let code = exec_child(
                        in_plan,
                        out_plan,
                        err_plan,
                        &image.tries_buf,
                        &image.tries_offsets,
                        &image.argv,
                        &image.envp,
                        &self.cwd,
                        self.pgroup,
                    );
                    libc::_exit(code);
                }
            }
            Some(parent_side(pid, in_pipe, out_pipe, err_pipe))
        }
    }

    /// Everything `execve` needs, built before the fork so the child never allocates.
    #[cfg(not(target_os = "windows"))]
    fn exec_image(&self) -> Option<ExecImage> {
        let mut tries_buf = Vec::new();
        let mut tries_offsets = Vec::new();
        candidates(
            &self.program,
            self.overridden_value(b"PATH"),
            &mut tries_buf,
            &mut tries_offsets,
        );
        if tries_offsets.is_empty() {
            return None;
        }
        // argv[0] is the program name by convention.
        let mut argv_buf = Vec::new();
        let mut argv_offsets = Vec::new();
        self.build_argv_buf(&mut argv_buf, &mut argv_offsets);
        let mut argv = Vec::new();
        build_ptr_table(&argv_buf, &argv_offsets, &mut argv);

        let mut envp_buf = Vec::new();
        let mut envp_offsets = Vec::new();
        self.environment(&mut envp_buf, &mut envp_offsets);
        let mut envp = Vec::new();
        build_ptr_table(&envp_buf, &envp_offsets, &mut envp);
        Some(ExecImage { tries_buf, tries_offsets, _argv_buf: argv_buf, argv, _envp_buf: envp_buf, envp })
    }

    /// Run it to completion and collect both streams.
    ///
    /// Returns `None` if the spawn itself failed. A program that ran and exited non-zero is an
    /// `Output` with a non-zero `code`, not a `None` - the caller distinguishes those, and
    /// collapsing them would lose the child's stderr, which is the useful part.
    ///
    /// Unbounded. A caller that needs a deadline spawns and keeps its own.
    pub fn output(self) -> Option<Output> {
        let mut child = self.spawn()?;
        drop(child.stdin.take());
        while !child.drained() {
            child.read_ready(None);
        }
        let code = child.wait();
        Some(child.into_output(code))
    }

    #[cfg(not(target_os = "windows"))]
    fn key_matches_at(&self, entry: &[u8], idx: usize) -> bool {
        let start = self.overrides_offsets[idx];
        let key_len = self.overrides_key_lens[idx];
        let key = &self.overrides_buf[start..start + key_len];
        entry.len() >= key_len && crate::path::bytes_equal(&entry[..key_len], key)
    }

    #[cfg(not(target_os = "windows"))]
    fn is_key_overridden(&self, entry: &[u8], from_idx: usize) -> bool {
        let count = self.overrides_offsets.len();
        let mut matched = false;
        let mut idx = from_idx;
        while idx < count {
            if self.key_matches_at(entry, idx) {
                matched = true;
            }
            idx += 1;
        }
        matched
    }

    #[cfg(not(target_os = "windows"))]
    fn append_override_if_active(&self, idx: usize, buf: &mut Vec<u8>, offsets: &mut Vec<usize>) {
        let start = self.overrides_offsets[idx];
        let end = if idx + 1 < self.overrides_offsets.len() {
            self.overrides_offsets[idx + 1]
        } else {
            self.overrides_buf.len()
        };
        let entry_with_nul = &self.overrides_buf[start..end];
        if !self.is_key_overridden(entry_with_nul, idx + 1) {
            offsets.push(buf.len());
            buf.extend_from_slice(entry_with_nul);
        }
    }

    #[cfg(not(target_os = "windows"))]
    fn environment(&self, buf: &mut Vec<u8>, offsets: &mut Vec<usize>) {
        if !self.env_cleared {
            for existing in crate::env::environ() {
                if !self.is_key_overridden(&existing, 0) {
                    push_nul_entry(buf, offsets, &existing);
                }
            }
        }
        let count = self.overrides_offsets.len();
        let mut idx = 0usize;
        while idx < count {
            self.append_override_if_active(idx, buf, offsets);
            idx += 1;
        }
    }
}

/// A running child and its piped handles.
///
/// The parts a caller needs to impose its own policy: read what is there, ask whether it has
/// exited, kill it, wait for it. A deadline is one such policy and is not one of these, because
/// what counts as too long is the caller's question and not this crate's.
pub struct Child {
    #[allow(dead_code)]
    pid: libc::pid_t,
    /// Present when `stdin` was configured with [`Stdio::piped`].
    pub stdin: Option<ChildStdin>,
    /// Present when `stdout` was configured with [`Stdio::piped`].
    pub stdout: Option<ChildStdout>,
    /// Present when `stderr` was configured with [`Stdio::piped`].
    pub stderr: Option<ChildStderr>,
    out_buf: Vec<u8>,
    err_buf: Vec<u8>,
    out_done: bool,
    err_done: bool,
    /// Kept once it has been waited on, because `waitpid` answers only once.
    status: Option<i32>,
    /// Raw `waitpid` status word recorded alongside `status`.
    raw_status: Option<i32>,
}

impl Child {
    /// The OS-assigned process identifier.
    pub fn id(&self) -> u32 {
        self.pid as u32
    }

    /// The raw `waitpid` status word once the child has been reaped by [`Child::wait`] or [`Child::try_wait`].
    pub fn raw_wait_status(&self) -> Option<i32> {
        self.raw_status
    }
    /// Whether both output pipes have reached end of file (or were not piped).
    ///
    /// **Not the same as having exited.** A program can close its output and keep running, which
    /// is why a caller with a deadline still has to watch the clock after this turns true.
    pub fn drained(&self) -> bool {
        (self.out_done || self.stdout.is_none()) && (self.err_done || self.stderr.is_none())
    }

    /// Wait until either pipe has something or `timeout` passes, and read whatever arrived.
    ///
    /// **Both at once, which is the whole point.** Reading one to end of file and then the other
    /// deadlocks whenever the child fills the second buffer first.
    pub fn read_ready(&mut self, timeout: Option<Duration>) {
        #[cfg(target_os = "windows")]
        {
            let _ = timeout;
            self.out_done = true;
            self.err_done = true;
        }
        #[cfg(not(target_os = "windows"))]
        {
            // **Only the pipes still open.** A descriptor at end of file reports `POLLHUP` every
            // time it is polled, so leaving a finished one in the set makes this return instantly
            // and the caller spin at full speed until the other one closes. A compiler that writes
            // nothing to stdout and takes five minutes over stderr is that case exactly.
            let out_fd = match &self.stdout {
                Some(s) if !self.out_done => Some(s.fd),
                _ => None,
            };
            let err_fd = match &self.stderr {
                Some(s) if !self.err_done => Some(s.fd),
                _ => None,
            };
            let mut fds = [libc::pollfd { fd: 0, events: libc::POLLIN, revents: 0 }; 2];
            let mut watched: [bool; 2] = [false, false];
            let mut n = 0;
            if let Some(fd) = out_fd {
                fds[n].fd = fd;
                watched[0] = true;
                n += 1;
            }
            if let Some(fd) = err_fd {
                fds[n].fd = fd;
                watched[1] = true;
                n += 1;
            }
            if n == 0 {
                return;
            }

            // Rounded up, never down: `as_millis` of anything under a millisecond is zero, and a
            // zero timeout is a busy wait rather than a short one.
            let ms = match timeout {
                None => -1,
                Some(t) => {
                    let total_ms =
                        t.as_secs().saturating_mul(1000).saturating_add(t.subsec_millis() as u64);
                    let whole =
                        if total_ms > i32::MAX as u64 { i32::MAX } else { total_ms as libc::c_int };
                    if whole == 0 && !t.is_zero() {
                        1
                    } else {
                        whole
                    }
                }
            };
            let ready = unsafe { libc::poll(fds.as_mut_ptr(), n as libc::nfds_t, ms) };
            if ready == 0 {
                return;
            }
            if ready < 0 {
                if crate::Errno::current().0 == libc::EINTR {
                    return;
                }
                // **Say the pipes are finished rather than leaving the caller to spin.** Nothing
                // will become readable after a `poll` that failed for a reason other than a signal,
                // and a caller looping on `drained` would never stop.
                self.out_done = true;
                self.err_done = true;
                return;
            }
            let mut slot = 0;
            if watched[0] {
                if fds[slot].revents != 0 {
                    if let Some(fd) = out_fd {
                        take_ready_fd(fd, &mut self.out_buf, &mut self.out_done);
                    }
                }
                slot += 1;
            }
            if watched[1] && fds[slot].revents != 0 {
                if let Some(fd) = err_fd {
                    take_ready_fd(fd, &mut self.err_buf, &mut self.err_done);
                }
            }
        }
    }

    /// The exit code if it has exited, `None` while it is still running.
    pub fn try_wait(&mut self) -> Option<i32> {
        #[cfg(target_os = "windows")]
        {
            self.status
        }
        #[cfg(not(target_os = "windows"))]
        self.collect(libc::WNOHANG)
    }

    /// Block until it exits.
    pub fn wait(&mut self) -> i32 {
        #[cfg(target_os = "windows")]
        {
            self.status.unwrap_or(-1)
        }
        #[cfg(not(target_os = "windows"))]
        // `waitpid` with no flags does not return until the child has exited, so the `None` arm
        // is unreachable here and the fallback is only there so this returns a number.
        self.collect(0).unwrap_or(-1)
    }

    #[cfg(not(target_os = "windows"))]
    fn collect(&mut self, flags: libc::c_int) -> Option<i32> {
        if let Some(code) = self.status {
            return Some(code);
        }
        let mut status: libc::c_int = 0;
        loop {
            let r = unsafe { libc::waitpid(self.pid, &mut status, flags) };
            if r == 0 {
                return None;
            }
            if r < 0 && crate::Errno::current().0 == libc::EINTR {
                continue;
            }
            // A negative return here is `ECHILD` or a bad pid: there is no status to report and
            // nothing further to wait for, so -1 is recorded and the caller stops asking.
            let (code, raw) = if r < 0 { (-1, -1) } else { (exit_code(status), status) };
            self.status = Some(code);
            self.raw_status = Some(raw);
            return Some(code);
        }
    }

    /// `SIGTERM` to the child **and everything it started**: asks it to stop.
    ///
    /// **The half to try first.** A build tool that receives this removes its lock file and its
    /// half-written output; the same tool receiving `SIGKILL` cannot, and the next run finds a
    /// directory it has to recover before it can do anything. A program is free to ignore
    /// `SIGTERM` or to be wedged past noticing it, which is why [`Child::kill`] exists and why a
    /// caller that has asked should be prepared to insist.
    pub fn terminate(&self) {
        #[cfg(not(target_os = "windows"))]
        self.signal(libc::SIGTERM);
    }

    /// `SIGKILL` to the child **and everything it started**, which cannot be caught.
    pub fn kill(&self) {
        #[cfg(not(target_os = "windows"))]
        self.signal(libc::SIGKILL);
    }

    #[cfg(not(target_os = "windows"))]
    fn signal(&self, sig: libc::c_int) {
        unsafe {
            libc::kill(-self.pid, sig);
            libc::kill(self.pid, sig);
        }
    }

    /// What has arrived on stdout so far, for a caller that needs it before the child is done.
    pub fn stdout_so_far(&self) -> &[u8] {
        &self.out_buf
    }

    /// What it said, with the code the caller got from `wait`.
    pub fn into_output(&self, code: i32) -> Output {
        let raw_status = self.raw_status.unwrap_or_else(|| {
            if code >= 0 && code < 128 {
                (code & 0xff) << 8
            } else if code >= 128 && code < 256 {
                (code - 128) & 0x7f
            } else {
                -1
            }
        });
        Output { code, raw_status, stdout: self.out_buf.clone(), stderr: self.err_buf.clone() }
    }
}

/// `WEXITSTATUS` and `WTERMSIG`, spelled out: libc exposes these as macros the crate does not.
#[cfg(not(target_os = "windows"))]
fn exit_code(status: libc::c_int) -> i32 {
    if status & 0x7f == 0 {
        (status >> 8) & 0xff
    } else {
        128 + (status & 0x7f)
    }
}

/// A copy of `fd` above the three standard descriptors, or `fd` with `FD_CLOEXEC` set if it is
/// already clear of them.
///
/// `F_DUPFD_CLOEXEC` rather than `F_DUPFD`, because the copy has to carry close-on-exec like the
/// original: this runs in a child that relies on the flag to close everything it is not handing
/// to the program it is about to become.
///
/// Returns negative if the duplication or flag update failed, which the caller treats as fatal.
#[cfg(not(target_os = "windows"))]
unsafe fn above_stdio(fd: libc::c_int) -> libc::c_int {
    if fd > 2 {
        let flags = unsafe { libc::fcntl2(fd, libc::F_GETFD) };
        if flags < 0 || unsafe { libc::fcntl3(fd, libc::F_SETFD, flags | libc::FD_CLOEXEC) } < 0 {
            return -1;
        }
        return fd;
    }
    unsafe { libc::fcntl3(fd, libc::F_DUPFD_CLOEXEC, 3) }
}

/// The candidate paths, argument table and environment table of one `execve`. The pointer tables
/// point into the byte buffers held beside them, whose heap storage does not move with the struct.
#[cfg(not(target_os = "windows"))]
struct ExecImage {
    tries_buf: Vec<u8>,
    tries_offsets: Vec<usize>,
    _argv_buf: Vec<u8>,
    argv: Vec<*const libc::c_char>,
    _envp_buf: Vec<u8>,
    envp: Vec<*const libc::c_char>,
}

/// Decide how the child gets one standard stream, creating the pipe when one was asked for.
/// `child_reads` is true for stdin, where the child holds the read end.
#[cfg(not(target_os = "windows"))]
fn plan_stdio(cfg: &StdioKind, child_reads: bool) -> Option<(Option<RawPipe>, ChildStdio)> {
    Some(match cfg {
        StdioKind::Inherit => (None, ChildStdio::Inherit),
        StdioKind::Null => (None, if child_reads { ChildStdio::NullRead } else { ChildStdio::NullWrite }),
        StdioKind::Piped => {
            let p = RawPipe::new()?;
            let fd = if child_reads { p.read } else { p.write };
            (Some(p), ChildStdio::Fd(fd))
        }
        StdioKind::Fd(fd) => (None, ChildStdio::Fd(*fd)),
        StdioKind::Owned(f) => (None, ChildStdio::Fd(f.as_raw_fd())),
    })
}

/// The parent's half after `fork`: close the child's pipe ends first, or reads never see EOF.
#[cfg(not(target_os = "windows"))]
fn parent_side(pid: libc::pid_t, in_pipe: Option<RawPipe>, out_pipe: Option<RawPipe>, err_pipe: Option<RawPipe>) -> Child {
    let stdin = match in_pipe {
        Some(mut p) => {
            p.close_read();
            Some(ChildStdin { fd: p.take_write() })
        }
        None => None,
    };
    let (stdout, out_done) = match out_pipe {
        Some(mut p) => {
            p.close_write();
            (Some(ChildStdout { fd: p.take_read() }), false)
        }
        None => (None, true),
    };
    let (stderr, err_done) = match err_pipe {
        Some(mut p) => {
            p.close_write();
            (Some(ChildStderr { fd: p.take_read() }), false)
        }
        None => (None, true),
    };
    Child {
        pid,
        stdin,
        stdout,
        stderr,
        out_buf: Vec::new(),
        err_buf: Vec::new(),
        out_done,
        err_done,
        status: None,
        raw_status: None,
    }
}
