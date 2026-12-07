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

/// Typed adapter for generated normal-entry code.
#[doc(hidden)]
pub fn __eko_main<T: Termination>(main: fn() -> T) -> ! {
    main().report().exit_process()
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct ExitStatus {
    code: i32,
}

impl ExitStatus {
    pub fn success(&self) -> bool {
        self.code == 0
    }

    pub fn code(&self) -> Option<i32> {
        if self.code >= 0 && self.code < 128 {
            Some(self.code)
        } else {
            None
        }
    }
}

impl fmt::Display for ExitStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "exit status: {}", self.code)
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Output {
    pub status: ExitStatus,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
}

#[derive(Copy, Clone, Debug)]
enum StdioCfg {
    Inherit,
    Null,
    Piped,
}

#[derive(Copy, Clone, Debug)]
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

    fn to_eko(self) -> eko::command::Stdio {
        match self.0 {
            StdioCfg::Inherit => eko::command::Stdio::inherit(),
            StdioCfg::Null => eko::command::Stdio::null(),
            StdioCfg::Piped => eko::command::Stdio::piped(),
        }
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
    pub fn wait(&mut self) -> io::Result<ExitStatus> {
        let code = self.inner.wait();
        Ok(ExitStatus { code })
    }

    pub fn try_wait(&mut self) -> io::Result<Option<ExitStatus>> {
        Ok(self.inner.try_wait().map(|code| ExitStatus { code }))
    }

    pub fn kill(&mut self) -> io::Result<()> {
        self.inner.kill();
        Ok(())
    }

    pub fn wait_with_output(mut self) -> io::Result<Output> {
        drop(self.stdin.take());
        let mut stdout = Vec::new();
        let mut stderr = Vec::new();
        if let Some(mut out) = self.stdout.take() {
            out.read_to_end(&mut stdout)?;
        }
        if let Some(mut err) = self.stderr.take() {
            err.read_to_end(&mut stderr)?;
        }
        let status = self.wait()?;
        Ok(Output { status, stdout, stderr })
    }
}

#[derive(Debug)]
pub struct Command {
    program: OsString,
    args: Vec<OsString>,
    envs: Vec<(OsString, Option<OsString>)>,
    env_clear: bool,
    cwd: Option<PathBuf>,
    stdin: Option<Stdio>,
    stdout: Option<Stdio>,
    stderr: Option<Stdio>,
}

impl Command {
    pub fn new<S: AsRef<OsStr>>(program: S) -> Command {
        Command {
            program: program.as_ref().to_os_string(),
            args: Vec::new(),
            envs: Vec::new(),
            env_clear: false,
            cwd: None,
            stdin: None,
            stdout: None,
            stderr: None,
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
    ) -> eko::command::Command {
        let mut cmd = eko::command::Command::new(eko::path::Path::new(
            self.program.as_encoded_bytes(),
        ));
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
        cmd.stdin(self.stdin.unwrap_or(default_stdin).to_eko());
        cmd.stdout(self.stdout.unwrap_or(default_stdout).to_eko());
        cmd.stderr(self.stderr.unwrap_or(default_stderr).to_eko());
        cmd
    }

    pub fn spawn(&mut self) -> io::Result<Child> {
        let cmd = self.build_eko(Stdio::inherit(), Stdio::inherit(), Stdio::inherit());
        let mut inner = cmd.spawn().ok_or_else(|| Error::from(ErrorKind::Other))?;
        let stdin = inner.stdin.take().map(|inner| ChildStdin { inner });
        let stdout = inner.stdout.take().map(|inner| ChildStdout { inner });
        let stderr = inner.stderr.take().map(|inner| ChildStderr { inner });
        Ok(Child { inner, stdin, stdout, stderr })
    }

    pub fn output(&mut self) -> io::Result<Output> {
        let cmd = self.build_eko(Stdio::null(), Stdio::piped(), Stdio::piped());
        let out = cmd.output().ok_or_else(|| Error::from(ErrorKind::Other))?;
        Ok(Output {
            status: ExitStatus { code: out.code },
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
