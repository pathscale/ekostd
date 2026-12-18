//! Subprocess spawning and process termination wrapping `eko::command` and `eko::proc`.

use alloc_crate::vec::Vec;
use core::fmt;

use crate::ffi::{OsStr, OsString};
use crate::io::{self, Error, ErrorKind, Read, Write};
use crate::path::{Path, PathBuf};

pub fn exit(code: i32) -> ! {
    eko::proc::exit(code)
}

pub fn abort() -> ! {
    eko::proc::abort()
}

pub fn id() -> u32 {
    eko::proc::id()
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct ExitCode(u8);

impl ExitCode {
    pub const SUCCESS: ExitCode = ExitCode(0);
    pub const FAILURE: ExitCode = ExitCode(1);
}

impl From<u8> for ExitCode {
    fn from(code: u8) -> ExitCode {
        ExitCode(code)
    }
}

/// Conversion of a normal main return value into a process status.
pub trait Termination {
    fn report(self) -> ExitCode;
}

impl Termination for () {
    fn report(self) -> ExitCode {
        ExitCode::SUCCESS
    }
}

impl Termination for ExitCode {
    fn report(self) -> ExitCode {
        self
    }
}

impl<T: Termination, E: fmt::Debug> Termination for Result<T, E> {
    fn report(self) -> ExitCode {
        match self {
            Ok(value) => value.report(),
            Err(error) => {
                crate::eprintln!("Error: {:?}", error);
                ExitCode::FAILURE
            }
        }
    }
}

impl ExitCode {
    pub fn exit_process(self) -> ! {
        #[cfg(all(target_arch = "aarch64", target_os = "none"))]
        {
            let _ = core::hint::black_box((
                crate::__eko_none_rt::__eko_std_none_init as usize,
                crate::__eko_none_rt::__eko_std_none_exit as usize,
                crate::__eko_none_rt::__eko_std_none_abort as usize,
                crate::__eko_none_rt::__eko_std_none_alloc as usize,
                crate::__eko_none_rt::__eko_std_none_dealloc as usize,
                crate::__eko_none_rt::__eko_std_none_realloc as usize,
                crate::__eko_none_rt::__eko_std_none_alloc_zeroed as usize,
            ));
        }
        exit(i32::from(self.0))
    }
}

/// Hosted GNU/Linux entry. ekod resolves this lang item (ekod/src/mono.rs
/// gnu_lang_start) and its CRT `main` shim passes `main`, argc, argv and the
/// SIGPIPE policy; the return value becomes the process status. Arguments
/// are read from the OS by `eko::env::args`, so nothing is captured here.
/// `sigpipe` follows std (`#[unix_sigpipe]`): 0, the default, and 2 ignore
/// `SIGPIPE` so a write to a closed pipe returns `EPIPE`; 3 restores
/// `SIG_DFL`; 1 inherits the parent's disposition.
#[lang = "start"]
fn lang_start<T: Termination>(
    main: fn() -> T,
    _argc: isize,
    _argv: *const *const u8,
    sigpipe: u8,
) -> isize {
    // sigaction with a valid signal and handler cannot fail.
    let _ = match sigpipe {
        0 | 2 => eko::signal::ignore_sigpipe(),
        3 => eko::signal::default_sigpipe(),
        _ => Ok(()),
    };
    isize::from(main().report().0)
}

/// Typed adapter for generated normal-entry code.
#[doc(hidden)]
pub fn __eko_main<T: Termination>(main: fn() -> T) -> ! {
    main().report().exit_process()
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct ExitStatus {
    pub(crate) raw: i32,
}

impl ExitStatus {
    pub(crate) const fn from_wait_status(raw: i32) -> ExitStatus {
        ExitStatus { raw }
    }

    pub(crate) const fn from_code_and_raw(code: i32, raw: Option<i32>) -> ExitStatus {
        if let Some(r) = raw {
            ExitStatus { raw: r }
        } else if code >= 0 && code < 128 {
            ExitStatus { raw: (code & 0xff) << 8 }
        } else if code >= 128 && code < 256 {
            ExitStatus { raw: (code - 128) & 0x7f }
        } else {
            ExitStatus { raw: -1 }
        }
    }

    pub fn success(&self) -> bool {
        self.raw == 0
    }

    pub fn code(&self) -> Option<i32> {
        if self.raw >= 0 && (self.raw & 0x7f) == 0 {
            Some((self.raw >> 8) & 0xff)
        } else {
            None
        }
    }
}

impl fmt::Display for ExitStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(code) = self.code() {
            write!(f, "exit status: {}", code)
        } else if self.raw >= 0 && ((self.raw & 0x7f) + 1) >> 1 > 0 {
            write!(f, "signal: {}", self.raw & 0x7f)
        } else {
            write!(f, "exit status: {}", self.raw)
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Output {
    pub status: ExitStatus,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
}

#[derive(Debug)]
enum StdioCfg {
    Inherit,
    Null,
    Piped,
    Owned(crate::os::fd::OwnedFd),
}

#[derive(Debug)]
pub struct Stdio(StdioCfg);

impl Stdio {
    pub fn inherit() -> Stdio {
        Stdio(StdioCfg::Inherit)
    }
    pub fn null() -> Stdio {
        Stdio(StdioCfg::Null)
    }
    pub fn piped() -> Stdio {
        Stdio(StdioCfg::Piped)
    }

    fn to_eko(&self) -> io::Result<eko::command::Stdio> {
        match &self.0 {
            StdioCfg::Inherit => Ok(eko::command::Stdio::inherit()),
            StdioCfg::Null => Ok(eko::command::Stdio::null()),
            StdioCfg::Piped => Ok(eko::command::Stdio::piped()),
            StdioCfg::Owned(fd) => {
                use crate::os::fd::{AsFd, IntoRawFd};
                let duped = fd.as_fd().try_clone_to_owned()?;
                Ok(unsafe { eko::command::Stdio::from_raw_fd(duped.into_raw_fd()) })
            }
        }
    }
}

impl From<crate::os::fd::OwnedFd> for Stdio {
    fn from(fd: crate::os::fd::OwnedFd) -> Stdio {
        Stdio(StdioCfg::Owned(fd))
    }
}

impl From<crate::fs::File> for Stdio {
    fn from(file: crate::fs::File) -> Stdio {
        Stdio(StdioCfg::Owned(crate::os::fd::OwnedFd::from(file)))
    }
}

impl From<ChildStdout> for Stdio {
    fn from(out: ChildStdout) -> Stdio {
        use crate::os::fd::{FromRawFd, IntoRawFd};
        Stdio(StdioCfg::Owned(unsafe {
            crate::os::fd::OwnedFd::from_raw_fd(out.into_raw_fd())
        }))
    }
}

impl From<ChildStderr> for Stdio {
    fn from(err: ChildStderr) -> Stdio {
        use crate::os::fd::{FromRawFd, IntoRawFd};
        Stdio(StdioCfg::Owned(unsafe {
            crate::os::fd::OwnedFd::from_raw_fd(err.into_raw_fd())
        }))
    }
}

impl crate::os::fd::FromRawFd for Stdio {
    unsafe fn from_raw_fd(fd: crate::os::fd::RawFd) -> Stdio {
        Stdio(StdioCfg::Owned(unsafe { crate::os::fd::OwnedFd::from_raw_fd(fd) }))
    }
}

pub struct ChildStdin {
    inner: eko::command::ChildStdin,
}

impl Write for ChildStdin {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.inner.write(buf).map_err(Error::from_eko)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.inner.flush().map_err(Error::from_eko)
    }
}

pub struct ChildStdout {
    inner: eko::command::ChildStdout,
}

impl Read for ChildStdout {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.inner.read(buf).map_err(Error::from_eko)
    }
}

pub struct ChildStderr {
    inner: eko::command::ChildStderr,
}

impl Read for ChildStderr {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.inner.read(buf).map_err(Error::from_eko)
    }
}

pub struct Child {
    inner: eko::command::Child,
    pub stdin: Option<ChildStdin>,
    pub stdout: Option<ChildStdout>,
    pub stderr: Option<ChildStderr>,
}

impl Child {
    pub fn id(&self) -> u32 {
        self.inner.id()
    }

    pub fn wait(&mut self) -> io::Result<ExitStatus> {
        drop(self.stdin.take());
        let code = self.inner.wait();
        Ok(ExitStatus::from_code_and_raw(code, self.inner.raw_wait_status()))
    }

    pub fn try_wait(&mut self) -> io::Result<Option<ExitStatus>> {
        Ok(self
            .inner
            .try_wait()
            .map(|code| ExitStatus::from_code_and_raw(code, self.inner.raw_wait_status())))
    }

    pub fn kill(&mut self) -> io::Result<()> {
        self.inner.kill();
        Ok(())
    }

    pub fn wait_with_output(mut self) -> io::Result<Output> {
        drop(self.stdin.take());
        let mut stdout = Vec::new();
        let mut stderr = Vec::new();
        match (self.stdout.take(), self.stderr.take()) {
            (Some(mut out), Some(mut err)) => {
                #[cfg(not(target_os = "windows"))]
                {
                    use eko::libc_lite as libc;
                    let mut fds = [
                        libc::pollfd { fd: out.inner.as_raw_fd(), events: libc::POLLIN, revents: 0 },
                        libc::pollfd { fd: err.inner.as_raw_fd(), events: libc::POLLIN, revents: 0 },
                    ];
                    let readers: [&mut dyn Read; 2] = [&mut out, &mut err];
                    let mut streams = [(&mut fds[0..], readers, [&mut stdout, &mut stderr])];
                    let (fds, readers, buffers) = &mut streams[0];
                    let mut chunk = [0u8; 8192];
                    while fds.iter().any(|fd| fd.fd >= 0) {
                        if unsafe { libc::poll(fds.as_mut_ptr(), 2, -1) } < 0 {
                            let errno = eko::Errno::current();
                            if errno.0 == libc::EINTR {
                                continue;
                            }
                            return Err(Error::from_errno(errno));
                        }
                        for ((fd, reader), buffer) in fds.iter_mut().zip(readers.iter_mut()).zip(buffers.iter_mut()) {
                            if fd.revents != 0 {
                                let n = reader.read(&mut chunk)?;
                                if n == 0 {
                                    fd.fd = -1;
                                } else {
                                    buffer.extend_from_slice(&chunk[..n]);
                                }
                            }
                        }
                    }
                }
                #[cfg(target_os = "windows")]
                {
                    out.read_to_end(&mut stdout)?;
                    err.read_to_end(&mut stderr)?;
                }
            }
            (Some(mut out), None) => { out.read_to_end(&mut stdout)?; }
            (None, Some(mut err)) => { err.read_to_end(&mut stderr)?; }
            (None, None) => {}
        }
        let status = self.wait()?;
        Ok(Output { status, stdout, stderr })
    }
}

#[derive(Debug)]
pub struct Command {
    program: OsString,
    arg0: Option<OsString>,
    args: Vec<OsString>,
    envs: Vec<(OsString, Option<OsString>)>,
    env_clear: bool,
    cwd: Option<PathBuf>,
    pgroup: Option<i32>,
    stdin: Option<Stdio>,
    stdout: Option<Stdio>,
    stderr: Option<Stdio>,
}

impl Command {
    pub fn new<S: AsRef<OsStr>>(program: S) -> Command {
        Command {
            program: program.as_ref().to_os_string(),
            arg0: None,
            args: Vec::new(),
            envs: Vec::new(),
            env_clear: false,
            cwd: None,
            pgroup: None,
            stdin: None,
            stdout: None,
            stderr: None,
        }
    }

    pub(crate) fn set_process_group(&mut self, pgroup: i32) {
        self.pgroup = Some(pgroup);
    }

    pub(crate) fn set_arg0(&mut self, arg: OsString) {
        self.arg0 = Some(arg);
    }

    pub(crate) fn exec_replace(&mut self) -> io::Error {
        match self.build_eko(Stdio::inherit(), Stdio::inherit(), Stdio::inherit()) {
            Ok(mut cmd) => Error::from_errno(cmd.exec()),
            Err(err) => err,
        }
    }

    pub fn get_program(&self) -> &OsStr {
        self.program.as_os_str()
    }

    pub fn get_args(&self) -> impl ExactSizeIterator<Item = &OsStr> + DoubleEndedIterator {
        self.args.iter().map(OsString::as_os_str)
    }

    pub fn get_current_dir(&self) -> Option<&Path> {
        self.cwd.as_deref()
    }

    pub fn arg<S: AsRef<OsStr>>(&mut self, arg: S) -> &mut Command {
        self.args.push(arg.as_ref().to_os_string());
        self
    }

    pub fn args<I, S>(&mut self, args: I) -> &mut Command
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
    {
        for a in args {
            self.arg(a);
        }
        self
    }

    pub fn env<K, V>(&mut self, key: K, val: V) -> &mut Command
    where
        K: AsRef<OsStr>,
        V: AsRef<OsStr>,
    {
        self.envs.push((key.as_ref().to_os_string(), Some(val.as_ref().to_os_string())));
        self
    }

    pub fn envs<I, K, V>(&mut self, vars: I) -> &mut Command
    where
        I: IntoIterator<Item = (K, V)>,
        K: AsRef<OsStr>,
        V: AsRef<OsStr>,
    {
        for (k, v) in vars {
            self.env(k, v);
        }
        self
    }

    pub fn env_remove<K: AsRef<OsStr>>(&mut self, key: K) -> &mut Command {
        self.envs.push((key.as_ref().to_os_string(), None));
        self
    }

    pub fn env_clear(&mut self) -> &mut Command {
        self.env_clear = true;
        self.envs.clear();
        self
    }

    pub fn current_dir<P: AsRef<Path>>(&mut self, dir: P) -> &mut Command {
        self.cwd = Some(dir.as_ref().to_path_buf());
        self
    }

    pub fn stdin<T: Into<Stdio>>(&mut self, cfg: T) -> &mut Command {
        self.stdin = Some(cfg.into());
        self
    }

    pub fn stdout<T: Into<Stdio>>(&mut self, cfg: T) -> &mut Command {
        self.stdout = Some(cfg.into());
        self
    }

    pub fn stderr<T: Into<Stdio>>(&mut self, cfg: T) -> &mut Command {
        self.stderr = Some(cfg.into());
        self
    }

    fn build_eko(
        &self,
        default_stdin: Stdio,
        default_stdout: Stdio,
        default_stderr: Stdio,
    ) -> io::Result<eko::command::Command> {
        let mut cmd = eko::command::Command::new(eko::path::Path::new(
            self.program.as_encoded_bytes(),
        ));
        if let Some(ref a0) = self.arg0 {
            cmd.arg0(a0.as_encoded_bytes());
        }
        if let Some(pg) = self.pgroup {
            cmd.process_group(pg);
        }
        for a in &self.args {
            cmd = cmd.arg(a.as_encoded_bytes());
        }
        if let Some(ref cwd) = self.cwd {
            cmd = cmd.current_dir(cwd.as_eko());
        }
        let has_remove = self.envs.iter().any(|(_, v)| v.is_none());
        if self.env_clear || has_remove {
            cmd.env_clear();
            if !self.env_clear {
                for entry in eko::env::environ() {
                    if let Some(eq) = entry.iter().position(|&b| b == b'=') {
                        let k = &entry[..eq];
                        let v = &entry[eq + 1..];
                        // Keep base entry if not later removed; later overrides will win.
                        let removed = self.envs.iter().rev().find_map(|(ek, ev)| {
                            if ek.as_encoded_bytes() == k {
                                Some(ev.is_none())
                            } else {
                                None
                            }
                        });
                        if removed != Some(true) {
                            cmd = cmd.env(k, v);
                        }
                    }
                }
            }
            for (k, v) in &self.envs {
                if let Some(val) = v {
                    cmd = cmd.env(k.as_encoded_bytes(), val.as_encoded_bytes());
                }
            }
        } else {
            for (k, v) in &self.envs {
                if let Some(val) = v {
                    cmd = cmd.env(k.as_encoded_bytes(), val.as_encoded_bytes());
                }
            }
        }
        cmd.stdin(self.stdin.as_ref().unwrap_or(&default_stdin).to_eko()?);
        cmd.stdout(self.stdout.as_ref().unwrap_or(&default_stdout).to_eko()?);
        cmd.stderr(self.stderr.as_ref().unwrap_or(&default_stderr).to_eko()?);
        Ok(cmd)
    }

    pub fn spawn(&mut self) -> io::Result<Child> {
        let cmd = self.build_eko(Stdio::inherit(), Stdio::inherit(), Stdio::inherit())?;
        let mut inner = cmd.spawn().ok_or_else(|| Error::from(ErrorKind::Other))?;
        let stdin = inner.stdin.take().map(|inner| ChildStdin { inner });
        let stdout = inner.stdout.take().map(|inner| ChildStdout { inner });
        let stderr = inner.stderr.take().map(|inner| ChildStderr { inner });
        Ok(Child { inner, stdin, stdout, stderr })
    }

    pub fn output(&mut self) -> io::Result<Output> {
        let cmd = self.build_eko(Stdio::null(), Stdio::piped(), Stdio::piped())?;
        let out = cmd.output().ok_or_else(|| Error::from(ErrorKind::Other))?;
        Ok(Output {
            status: ExitStatus::from_wait_status(out.raw_status),
            stdout: out.stdout,
            stderr: out.stderr,
        })
    }

    pub fn status(&mut self) -> io::Result<ExitStatus> {
        let mut child = self.spawn()?;
        child.wait()
    }
}

macro_rules! child_fd {
    ($ty:ty) => {
        impl crate::os::fd::AsRawFd for $ty {
            fn as_raw_fd(&self) -> crate::os::fd::RawFd {
                self.inner.as_raw_fd()
            }
        }

        impl crate::os::fd::IntoRawFd for $ty {
            fn into_raw_fd(self) -> crate::os::fd::RawFd {
                self.inner.into_raw_fd()
            }
        }
    };
}

child_fd!(ChildStdin);
child_fd!(ChildStdout);
child_fd!(ChildStderr);
