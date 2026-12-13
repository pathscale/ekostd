#![allow(non_camel_case_types, non_snake_case, dead_code, clippy::missing_safety_doc)]

use core::sync::atomic::{AtomicI32, Ordering};

pub use core::ffi::{c_char, c_int, c_long, c_short, c_ulong, c_void};

pub type off_t = i64;
pub type uid_t = u32;
pub type gid_t = u32;
pub type mode_t = u32;
pub type pid_t = i32;
pub type nfds_t = usize;
pub type socklen_t = u32;
pub type size_t = usize;
pub type time_t = i64;
pub type rlim_t = u64;
pub type sa_family_t = u16;
pub type in_addr_t = u32;
pub type in_port_t = u16;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct stat {
    pub st_dev: u64,
    pub st_ino: u64,
    pub st_nlink: u64,
    pub st_mode: u32,
    pub st_uid: u32,
    pub st_gid: u32,
    pub pad0: u32,
    pub st_rdev: u64,
    pub st_size: i64,
    pub st_blksize: i64,
    pub st_blocks: i64,
    pub st_atime: i64,
    pub st_atime_nsec: i64,
    pub st_mtime: i64,
    pub st_mtime_nsec: i64,
    pub st_ctime: i64,
    pub st_ctime_nsec: i64,
    pub unused: [i64; 3],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct timespec {
    pub tv_sec: i64,
    pub tv_nsec: i64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct timeval {
    pub tv_sec: i64,
    pub tv_usec: i64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct pollfd {
    pub fd: i32,
    pub events: i16,
    pub revents: i16,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct rlimit {
    pub rlim_cur: u64,
    pub rlim_max: u64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct rusage {
    pub ru_utime: timeval,
    pub ru_stime: timeval,
    pub ru_maxrss: i64,
    pub ru_ixrss: i64,
    pub ru_idrss: i64,
    pub ru_isrss: i64,
    pub ru_minflt: i64,
    pub ru_majflt: i64,
    pub ru_nswap: i64,
    pub ru_inblock: i64,
    pub ru_oublock: i64,
    pub ru_msgsnd: i64,
    pub ru_msgrcv: i64,
    pub ru_nsignals: i64,
    pub ru_nvcsw: i64,
    pub ru_nivcsw: i64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct flock {
    pub l_type: i16,
    pub l_whence: i16,
    pub l_start: i64,
    pub l_len: i64,
    pub l_pid: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct sigset_t {
    pub bits: [u64; 1],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct sockaddr {
    pub sa_family: u16,
    pub sa_data: [c_char; 14],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct sockaddr_un {
    pub sun_family: u16,
    pub sun_path: [c_char; 108],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct in_addr {
    pub s_addr: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct sockaddr_in {
    pub sin_family: u16,
    pub sin_port: u16,
    pub sin_addr: in_addr,
    pub sin_zero: [u8; 8],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct in6_addr {
    pub s6_addr: [u8; 16],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct sockaddr_in6 {
    pub sin6_family: u16,
    pub sin6_port: u16,
    pub sin6_flowinfo: u32,
    pub sin6_addr: in6_addr,
    pub sin6_scope_id: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct sockaddr_vm {
    pub svm_family: u16,
    pub svm_reserved1: u16,
    pub svm_port: u32,
    pub svm_cid: u32,
    pub svm_flags: u8,
    pub svm_zero: [u8; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct sockaddr_storage {
    pub ss_family: sa_family_t,
    pub __ss_padding: [u8; 118],
    pub __ss_align: usize,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct epoll_event {
    pub events: u32,
    pub _pad: u32,
    pub u64: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct sigaction {
    pub sa_sigaction: usize,
    pub sa_mask: sigset_t,
    pub sa_flags: c_int,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Dl_info {
    pub dli_fname: *const c_char,
    pub dli_fbase: *mut c_void,
    pub dli_sname: *const c_char,
    pub dli_saddr: *mut c_void,
}

pub const EPERM: i32 = 1;
pub const ENOENT: i32 = 2;
pub const ESRCH: i32 = 3;
pub const EINTR: i32 = 4;
pub const EIO: i32 = 5;
pub const ENXIO: i32 = 6;
pub const E2BIG: i32 = 7;
pub const ENOEXEC: i32 = 8;
pub const EBADF: i32 = 9;
pub const ECHILD: i32 = 10;
pub const EAGAIN: i32 = 11;
pub const EWOULDBLOCK: i32 = 11;
pub const ENOMEM: i32 = 12;
pub const EACCES: i32 = 13;
pub const EFAULT: i32 = 14;
pub const EBUSY: i32 = 16;
pub const EEXIST: i32 = 17;
pub const EXDEV: i32 = 18;
pub const ENODEV: i32 = 19;
pub const ENOTDIR: i32 = 20;
pub const EISDIR: i32 = 21;
pub const EINVAL: i32 = 22;
pub const ENFILE: i32 = 23;
pub const EMFILE: i32 = 24;
pub const ENOTTY: i32 = 25;
pub const ETXTBSY: i32 = 26;
pub const EFBIG: i32 = 27;
pub const ENOSPC: i32 = 28;
pub const ESPIPE: i32 = 29;
pub const EROFS: i32 = 30;
pub const EMLINK: i32 = 31;
pub const EPIPE: i32 = 32;
pub const EDOM: i32 = 33;
pub const ERANGE: i32 = 34;
pub const EDEADLK: i32 = 35;
pub const ENAMETOOLONG: i32 = 36;
pub const ENOLCK: i32 = 37;
pub const ENOSYS: i32 = 38;
pub const ENOTEMPTY: i32 = 39;
pub const ELOOP: i32 = 40;
pub const EPROTO: i32 = 71;
pub const EOVERFLOW: i32 = 75;
pub const EILSEQ: i32 = 84;
pub const ENOTSOCK: i32 = 88;
pub const EDESTADDRREQ: i32 = 89;
pub const EMSGSIZE: i32 = 90;
pub const EPROTOTYPE: i32 = 91;
pub const ENOPROTOOPT: i32 = 92;
pub const EPROTONOSUPPORT: i32 = 93;
pub const EOPNOTSUPP: i32 = 95;
pub const ENOTSUP: i32 = 95;
pub const EAFNOSUPPORT: i32 = 97;
pub const EADDRINUSE: i32 = 98;
pub const EADDRNOTAVAIL: i32 = 99;
pub const ENETDOWN: i32 = 100;
pub const ENETUNREACH: i32 = 101;
pub const ENETRESET: i32 = 102;
pub const ECONNABORTED: i32 = 103;
pub const ECONNRESET: i32 = 104;
pub const ENOBUFS: i32 = 105;
pub const EISCONN: i32 = 106;
pub const ENOTCONN: i32 = 107;
pub const ESHUTDOWN: i32 = 108;
pub const ETIMEDOUT: i32 = 110;
pub const ECONNREFUSED: i32 = 111;
pub const EHOSTUNREACH: i32 = 113;
pub const EALREADY: i32 = 114;
pub const EINPROGRESS: i32 = 115;
pub const ECANCELED: i32 = 125;

pub const AT_FDCWD: i32 = -100;
pub const AT_SYMLINK_NOFOLLOW: i32 = 0x100;
pub const AT_REMOVEDIR: i32 = 0x200;

pub const PATH_MAX: c_int = 4096;
pub const O_RDONLY: i32 = 0;
pub const O_WRONLY: i32 = 1;
pub const O_RDWR: i32 = 2;
pub const O_CREAT: i32 = 0x40;
pub const O_EXCL: i32 = 0x80;
pub const O_TRUNC: i32 = 0x200;
pub const O_APPEND: i32 = 0x400;
pub const O_NONBLOCK: i32 = 0x800;
pub const O_DIRECTORY: i32 = 0x10000;
pub const O_NOFOLLOW: i32 = 0x20000;
pub const O_CLOEXEC: i32 = 0x80000;

pub const SEEK_SET: i32 = 0;
pub const SEEK_CUR: i32 = 1;
pub const SEEK_END: i32 = 2;

pub const F_OK: i32 = 0;

pub const S_IFMT: u32 = 0o17_0000;
pub const S_IFLNK: u32 = 0o12_0000;
pub const S_IFREG: u32 = 0o10_0000;
pub const S_IFDIR: u32 = 0o04_0000;

pub const LOCK_SH: i32 = 1;
pub const LOCK_EX: i32 = 2;
pub const LOCK_NB: i32 = 4;
pub const LOCK_UN: i32 = 8;

pub const MS_RDONLY: u64 = 1;
pub const MS_NOSUID: u64 = 2;
pub const MS_NODEV: u64 = 4;
pub const MS_NOEXEC: u64 = 8;
pub const MS_SYNCHRONOUS: u64 = 16;
pub const MS_REMOUNT: u64 = 32;
pub const MS_NOATIME: u64 = 1024;
pub const MS_BIND: u64 = 4096;
pub const MS_MOVE: u64 = 8192;
pub const MS_REC: u64 = 16384;

pub const MNT_FORCE: i32 = 1;
pub const MNT_DETACH: i32 = 2;
pub const MNT_EXPIRE: i32 = 4;
pub const UMOUNT_NOFOLLOW: i32 = 8;

pub const STDIN_FILENO: i32 = 0;
pub const STDOUT_FILENO: i32 = 1;
pub const STDERR_FILENO: i32 = 2;

pub const F_DUPFD: i32 = 0;
pub const F_GETFD: i32 = 1;
pub const F_SETFD: i32 = 2;
pub const F_GETFL: i32 = 3;
pub const F_SETFL: i32 = 4;
pub const F_SETLK: i32 = 6;
pub const F_SETLKW: i32 = 7;
pub const F_DUPFD_CLOEXEC: i32 = 1030;
pub const FD_CLOEXEC: i32 = 1;
pub const F_RDLCK: i16 = 0;
pub const F_WRLCK: i16 = 1;
pub const F_UNLCK: i16 = 2;
pub const TCGETS: u64 = 0x5401;
pub const FIONBIO: u64 = 0x5421;

pub const PROT_NONE: i32 = 0;
pub const PROT_READ: i32 = 1;
pub const PROT_WRITE: i32 = 2;
pub const PROT_EXEC: i32 = 4;
pub const MAP_SHARED: i32 = 0x01;
pub const MAP_PRIVATE: i32 = 0x02;
pub const MAP_FIXED: i32 = 0x10;
pub const MAP_ANON: i32 = 0x20;
pub const MAP_NORESERVE: i32 = 0x4000;
pub const MADV_DONTNEED: i32 = 4;
pub const MADV_FREE: i32 = 8;
pub const MS_INVALIDATE: i32 = 2;
pub const MAP_FAILED: *mut c_void = !0 as *mut c_void;

pub const AF_UNSPEC: i32 = 0;
pub const AF_UNIX: i32 = 1;
pub const AF_INET: i32 = 2;
pub const AF_INET6: i32 = 10;
pub const AF_VSOCK: i32 = 40;

pub const IPPROTO_IP: i32 = 0;
pub const IPPROTO_ICMP: i32 = 1;
pub const IPPROTO_TCP: i32 = 6;
pub const IPPROTO_UDP: i32 = 17;
pub const IPPROTO_IPV6: i32 = 41;

pub const SOCK_STREAM: i32 = 1;
pub const SOCK_DGRAM: i32 = 2;
pub const SOCK_NONBLOCK: i32 = 0x800;
pub const SOCK_CLOEXEC: i32 = 0x80000;

pub const TCP_NODELAY: i32 = 1;
pub const TCP_KEEPIDLE: i32 = 4;
pub const TCP_KEEPINTVL: i32 = 5;
pub const TCP_KEEPCNT: i32 = 6;

pub const SOL_SOCKET: i32 = 1;
pub const SO_REUSEADDR: i32 = 2;
pub const SO_ERROR: i32 = 4;
pub const SO_SNDBUF: i32 = 7;
pub const SO_RCVBUF: i32 = 8;
pub const SO_KEEPALIVE: i32 = 9;
pub const SO_REUSEPORT: i32 = 15;
pub const SO_RCVTIMEO: i32 = 20;
pub const SO_SNDTIMEO: i32 = 21;
pub const IPV6_V6ONLY: i32 = 26;

pub const MSG_DONTWAIT: i32 = 0x40;
pub const MSG_WAITALL: i32 = 0x100;
pub const MSG_NOSIGNAL: i32 = 0x4000;

pub const SHUT_RD: i32 = 0;
pub const SHUT_WR: i32 = 1;
pub const SHUT_RDWR: i32 = 2;

pub const VMADDR_CID_ANY: u32 = u32::MAX;
pub const VMADDR_CID_LOCAL: u32 = 1;
pub const VMADDR_CID_HOST: u32 = 2;

pub const POLLIN: i16 = 0x001;
pub const POLLPRI: i16 = 0x002;
pub const POLLOUT: i16 = 0x004;
pub const POLLERR: i16 = 0x008;
pub const POLLHUP: i16 = 0x010;
pub const POLLNVAL: i16 = 0x020;
pub const POLLRDHUP: i16 = 0x2000;

pub const EPOLLIN: u32 = 0x001;
pub const EPOLLOUT: u32 = 0x004;
pub const EPOLLERR: u32 = 0x008;
pub const EPOLLHUP: u32 = 0x010;
pub const EPOLLRDHUP: u32 = 0x2000;
pub const EPOLLONESHOT: u32 = 1 << 30;
pub const EPOLLET: u32 = 1 << 31;
pub const EPOLL_CLOEXEC: i32 = 0x80000;
pub const EPOLL_CTL_ADD: i32 = 1;
pub const EPOLL_CTL_DEL: i32 = 2;
pub const EPOLL_CTL_MOD: i32 = 3;
pub const EFD_SEMAPHORE: i32 = 1;
pub const EFD_NONBLOCK: i32 = 0x800;
pub const EFD_CLOEXEC: i32 = 0x80000;

pub const SIGHUP: i32 = 1;
pub const SIGINT: i32 = 2;
pub const SIGKILL: i32 = 9;
pub const SIGPIPE: i32 = 13;
pub const SIGTERM: i32 = 15;
pub const SIG_DFL: usize = 0;
pub const SIG_IGN: usize = 1;
pub const WNOHANG: i32 = 1;
pub const RLIM_INFINITY: u64 = u64::MAX;
pub const RUSAGE_SELF: i32 = 0;

pub type rlimit_resource_t = c_int;
pub const RLIMIT_CPU: rlimit_resource_t = 0;
pub const RLIMIT_NOFILE: rlimit_resource_t = 7;
pub const SA_RESTART: c_int = 0x1000_0000;

pub const CLOCK_REALTIME: i32 = 0;
pub const CLOCK_MONOTONIC: i32 = 1;

pub const _SC_PAGESIZE: c_int = 30;
pub const _SC_NPROCESSORS_ONLN: c_int = 84;
pub const AT_SECURE: c_ulong = 23;
pub const RTLD_NOW: c_int = 2;
pub const RTLD_LOCAL: c_int = 0;
pub const POSIX_SPAWN_SETPGROUP: c_int = 0x02;

pub const fn WTERMSIG(status: c_int) -> c_int {
    status & 0x7f
}

pub const fn WIFEXITED(status: c_int) -> bool {
    (status & 0x7f) == 0
}

pub const fn WEXITSTATUS(status: c_int) -> c_int {
    (status >> 8) & 0xff
}

static ERRNO_CELL: AtomicI32 = AtomicI32::new(0);

#[inline]
pub unsafe fn __errno_location() -> *mut c_int {
    ERRNO_CELL.as_ptr()
}

#[inline]
fn set_errno(code: c_int) {
    ERRNO_CELL.store(code, Ordering::Relaxed);
}

#[inline]
fn fail_enosys() -> c_int {
    set_errno(ENOSYS);
    -1
}

#[inline]
fn fail_enosys_isize() -> isize {
    set_errno(ENOSYS);
    -1
}

pub unsafe fn strerror_r(errnum: c_int, buf: *mut c_char, buflen: usize) -> c_int {
    if buf.is_null() || buflen == 0 {
        return EINVAL;
    }
    let msg: &[u8] = match errnum {
        0 => b"Success",
        EPERM => b"Operation not permitted",
        ENOENT => b"No such file or directory",
        EINTR => b"Interrupted system call",
        EIO => b"Input/output error",
        EBADF => b"Bad file descriptor",
        EAGAIN => b"Resource temporarily unavailable",
        ENOMEM => b"Cannot allocate memory",
        EACCES => b"Permission denied",
        EFAULT => b"Bad address",
        EBUSY => b"Device or resource busy",
        EEXIST => b"File exists",
        EINVAL => b"Invalid argument",
        ENOSPC => b"No space left on device",
        EPIPE => b"Broken pipe",
        ENOSYS => b"Function not implemented",
        ETIMEDOUT => b"Connection timed out",
        ECANCELED => b"Operation canceled",
        _ => b"Unknown error",
    };
    let copy_len = msg.len().min(buflen - 1);
    unsafe {
        core::ptr::copy_nonoverlapping(msg.as_ptr(), buf.cast::<u8>(), copy_len);
        *buf.cast::<u8>().add(copy_len) = 0;
    }
    0
}

pub unsafe fn open2(_path: *const c_char, _oflag: c_int) -> c_int {
    fail_enosys()
}

pub unsafe fn open3(_path: *const c_char, _oflag: c_int, _mode: mode_t) -> c_int {
    fail_enosys()
}

pub unsafe fn fcntl2(_fd: c_int, _cmd: c_int) -> c_int {
    fail_enosys()
}

pub unsafe fn fcntl3(_fd: c_int, _cmd: c_int, _arg: c_int) -> c_int {
    fail_enosys()
}

pub unsafe fn fcntl_flock(_fd: c_int, _cmd: c_int, _lock: *const flock) -> c_int {
    fail_enosys()
}

pub unsafe fn ioctl(_fd: c_int, _request: c_ulong, _arg: usize) -> c_int {
    fail_enosys()
}

pub unsafe fn ioctl_ptr(_fd: c_int, _request: u64, _arg: usize) -> c_int {
    fail_enosys()
}

pub unsafe fn close(_fd: c_int) -> c_int {
    fail_enosys()
}

pub unsafe fn read(_fd: c_int, _buf: *mut c_void, _count: usize) -> isize {
    fail_enosys_isize()
}

pub unsafe fn write(_fd: c_int, _buf: *const c_void, _count: usize) -> isize {
    fail_enosys_isize()
}

pub unsafe fn lseek(_fd: c_int, _offset: off_t, _whence: c_int) -> off_t {
    set_errno(ENOSYS);
    -1
}

pub unsafe fn fsync(_fd: c_int) -> c_int {
    fail_enosys()
}

pub unsafe fn chmod(_path: *const c_char, _mode: mode_t) -> c_int {
    fail_enosys()
}

pub unsafe fn fchmod(_fd: c_int, _mode: mode_t) -> c_int {
    fail_enosys()
}

pub unsafe fn ftruncate(_fd: c_int, _length: i64) -> c_int {
    fail_enosys()
}

pub unsafe fn stat(_path: *const c_char, buf: *mut stat) -> c_int {
    if buf.is_null() {
        set_errno(EFAULT);
        return -1;
    }
    fail_enosys()
}

pub unsafe fn lstat(_path: *const c_char, buf: *mut stat) -> c_int {
    if buf.is_null() {
        set_errno(EFAULT);
        return -1;
    }
    fail_enosys()
}

pub unsafe fn fstat(_fd: c_int, buf: *mut stat) -> c_int {
    if buf.is_null() {
        set_errno(EFAULT);
        return -1;
    }
    fail_enosys()
}

pub unsafe fn mkdir(_path: *const c_char, _mode: mode_t) -> c_int {
    fail_enosys()
}

pub unsafe fn rmdir(_path: *const c_char) -> c_int {
    fail_enosys()
}

pub unsafe fn unlink(_path: *const c_char) -> c_int {
    fail_enosys()
}

pub unsafe fn rename(_oldname: *const c_char, _newname: *const c_char) -> c_int {
    fail_enosys()
}

pub unsafe fn link(_src: *const c_char, _dst: *const c_char) -> c_int {
    fail_enosys()
}

pub unsafe fn readlink(_path: *const c_char, buf: *mut c_char, _bufsz: usize) -> isize {
    if buf.is_null() {
        set_errno(EFAULT);
        return -1;
    }
    fail_enosys_isize()
}

pub unsafe fn access(_path: *const c_char, _amode: c_int) -> c_int {
    fail_enosys()
}

pub unsafe fn getcwd(buf: *mut c_char, size: usize) -> *mut c_char {
    if buf.is_null() || size == 0 {
        set_errno(EINVAL);
        return core::ptr::null_mut();
    }
    set_errno(ENOSYS);
    core::ptr::null_mut()
}

pub unsafe fn chdir(_dir: *const c_char) -> c_int {
    fail_enosys()
}

pub unsafe fn chroot(_path: *const c_char) -> c_int {
    fail_enosys()
}

pub unsafe fn mount(
    _src: *const c_char,
    _target: *const c_char,
    _fstype: *const c_char,
    _flags: c_ulong,
    _data: *const c_void,
) -> c_int {
    fail_enosys()
}

pub unsafe fn umount2(_target: *const c_char, _flags: c_int) -> c_int {
    fail_enosys()
}

pub unsafe fn sync() {}

pub unsafe fn isatty(_fd: c_int) -> c_int {
    set_errno(ENOTTY);
    0
}

pub unsafe fn flock(_fd: c_int, _operation: c_int) -> c_int {
    fail_enosys()
}

pub unsafe fn dup(_fd: c_int) -> c_int {
    fail_enosys()
}

pub unsafe fn dup2(_src: c_int, _dst: c_int) -> c_int {
    fail_enosys()
}

pub unsafe fn pipe(fds: *mut c_int) -> c_int {
    unsafe { pipe2(fds, 0) }
}

pub unsafe fn pipe2(fds: *mut c_int, _flags: c_int) -> c_int {
    if fds.is_null() {
        set_errno(EFAULT);
        return -1;
    }
    fail_enosys()
}

pub unsafe fn poll(_fds: *mut pollfd, _nfds: nfds_t, _timeout: c_int) -> c_int {
    fail_enosys()
}

pub unsafe fn mmap(
    _addr: *mut c_void,
    _len: usize,
    _prot: c_int,
    _flags: c_int,
    _fd: c_int,
    _offset: i64,
) -> *mut c_void {
    set_errno(ENOSYS);
    MAP_FAILED
}

pub unsafe fn munmap(_addr: *mut c_void, _len: usize) -> c_int {
    fail_enosys()
}

pub unsafe fn msync(_addr: *mut c_void, _len: usize, _flags: c_int) -> c_int {
    fail_enosys()
}

pub unsafe fn mprotect(_addr: *mut c_void, _len: usize, _prot: c_int) -> c_int {
    fail_enosys()
}

pub unsafe fn madvise(_addr: *mut c_void, _len: usize, _advice: c_int) -> c_int {
    fail_enosys()
}

pub unsafe fn mincore(_addr: *mut c_void, _len: usize, _vec: *mut u8) -> c_int {
    fail_enosys()
}

pub unsafe fn malloc(_size: usize) -> *mut c_void {
    set_errno(ENOMEM);
    core::ptr::null_mut()
}

pub unsafe fn calloc(_nobj: usize, _size: usize) -> *mut c_void {
    set_errno(ENOMEM);
    core::ptr::null_mut()
}

pub unsafe fn realloc(_p: *mut c_void, _size: usize) -> *mut c_void {
    set_errno(ENOMEM);
    core::ptr::null_mut()
}

pub unsafe fn free(_p: *mut c_void) {}

pub unsafe fn posix_memalign(memptr: *mut *mut c_void, align: usize, _size: usize) -> c_int {
    if memptr.is_null() || !align.is_power_of_two() || align < core::mem::size_of::<usize>() {
        return EINVAL;
    }
    ENOMEM
}

pub unsafe fn socket(_domain: c_int, _ty: c_int, _protocol: c_int) -> c_int {
    fail_enosys()
}

pub unsafe fn socketpair(
    _domain: c_int,
    _ty: c_int,
    _protocol: c_int,
    socket_vector: *mut c_int,
) -> c_int {
    if socket_vector.is_null() {
        set_errno(EFAULT);
        return -1;
    }
    fail_enosys()
}

pub unsafe fn bind(_socket: c_int, _address: *const sockaddr, _address_len: socklen_t) -> c_int {
    fail_enosys()
}

pub unsafe fn connect(_socket: c_int, _address: *const sockaddr, _len: socklen_t) -> c_int {
    fail_enosys()
}

pub unsafe fn listen(_socket: c_int, _backlog: c_int) -> c_int {
    fail_enosys()
}

pub unsafe fn accept(
    _socket: c_int,
    _address: *mut sockaddr,
    _address_len: *mut socklen_t,
) -> c_int {
    fail_enosys()
}

pub unsafe fn accept4(
    _socket: c_int,
    _address: *mut sockaddr,
    _address_len: *mut socklen_t,
    _flags: c_int,
) -> c_int {
    fail_enosys()
}

pub unsafe fn getsockopt(
    _socket: c_int,
    _level: c_int,
    _name: c_int,
    _value: *mut c_void,
    _option_len: *mut socklen_t,
) -> c_int {
    fail_enosys()
}

pub unsafe fn setsockopt(
    _socket: c_int,
    _level: c_int,
    _name: c_int,
    _value: *const c_void,
    _option_len: socklen_t,
) -> c_int {
    fail_enosys()
}

pub unsafe fn getsockname(
    _socket: c_int,
    _address: *mut sockaddr,
    _address_len: *mut socklen_t,
) -> c_int {
    fail_enosys()
}

pub unsafe fn getpeername(
    _socket: c_int,
    _address: *mut sockaddr,
    _address_len: *mut socklen_t,
) -> c_int {
    fail_enosys()
}

pub unsafe fn shutdown(_socket: c_int, _how: c_int) -> c_int {
    fail_enosys()
}

pub unsafe fn send(_socket: c_int, _buf: *const c_void, _len: usize, _flags: c_int) -> isize {
    fail_enosys_isize()
}

pub unsafe fn recv(_socket: c_int, _buf: *mut c_void, _len: usize, _flags: c_int) -> isize {
    fail_enosys_isize()
}

pub unsafe fn sendto(
    _socket: c_int,
    _buf: *const c_void,
    _len: usize,
    _flags: c_int,
    _addr: *const sockaddr,
    _addrlen: socklen_t,
) -> isize {
    fail_enosys_isize()
}

pub unsafe fn recvfrom(
    _socket: c_int,
    _buf: *mut c_void,
    _len: usize,
    _flags: c_int,
    _addr: *mut sockaddr,
    _addrlen: *mut socklen_t,
) -> isize {
    fail_enosys_isize()
}

pub unsafe fn epoll_create1(_flags: c_int) -> c_int {
    fail_enosys()
}

pub unsafe fn epoll_ctl(_epfd: c_int, _op: c_int, _fd: c_int, _event: *mut epoll_event) -> c_int {
    fail_enosys()
}

pub unsafe fn epoll_wait(
    epfd: c_int,
    events: *mut epoll_event,
    maxevents: c_int,
    timeout: c_int,
) -> c_int {
    unsafe { epoll_pwait(epfd, events, maxevents, timeout, core::ptr::null()) }
}

pub unsafe fn epoll_pwait(
    _epfd: c_int,
    events: *mut epoll_event,
    maxevents: c_int,
    _timeout: c_int,
    _sigmask: *const sigset_t,
) -> c_int {
    if events.is_null() || maxevents <= 0 {
        set_errno(EINVAL);
        return -1;
    }
    fail_enosys()
}

pub unsafe fn eventfd(_initval: core::ffi::c_uint, _flags: c_int) -> c_int {
    fail_enosys()
}

pub unsafe fn clock_gettime(_clk_id: c_int, tp: *mut timespec) -> c_int {
    if tp.is_null() {
        set_errno(EFAULT);
        return -1;
    }
    unsafe {
        *tp = timespec { tv_sec: 0, tv_nsec: 0 };
    }
    0
}

pub unsafe fn nanosleep(rqtp: *const timespec, rmtp: *mut timespec) -> c_int {
    if rqtp.is_null() {
        set_errno(EFAULT);
        return -1;
    }
    if !rmtp.is_null() {
        unsafe {
            *rmtp = timespec { tv_sec: 0, tv_nsec: 0 };
        }
    }
    0
}

pub unsafe fn sched_yield() -> c_int {
    core::hint::spin_loop();
    0
}

pub unsafe fn getpid() -> i32 {
    1
}

pub unsafe fn getppid() -> i32 {
    1
}

pub unsafe fn getuid() -> uid_t {
    0
}

pub unsafe fn geteuid() -> uid_t {
    0
}

pub unsafe fn getgid() -> gid_t {
    0
}

pub unsafe fn getegid() -> gid_t {
    0
}

pub unsafe fn setpgid(_pid: pid_t, _pgid: pid_t) -> c_int {
    fail_enosys()
}

pub unsafe fn setsid() -> pid_t {
    fail_enosys()
}

pub unsafe fn umask(_mask: mode_t) -> mode_t {
    0o022
}

pub unsafe fn getrlimit(_resource: c_int, rlim: *mut rlimit) -> c_int {
    if rlim.is_null() {
        set_errno(EFAULT);
        return -1;
    }
    unsafe {
        *rlim = rlimit { rlim_cur: RLIM_INFINITY, rlim_max: RLIM_INFINITY };
    }
    0
}

pub unsafe fn setrlimit(_resource: c_int, rlim: *const rlimit) -> c_int {
    if rlim.is_null() {
        set_errno(EFAULT);
        return -1;
    }
    fail_enosys()
}

pub unsafe fn getrusage(_resource: c_int, usage: *mut rusage) -> c_int {
    if usage.is_null() {
        set_errno(EFAULT);
        return -1;
    }
    unsafe {
        *usage = rusage::default();
    }
    0
}

pub unsafe fn sigemptyset(set: *mut sigset_t) -> c_int {
    if set.is_null() {
        set_errno(EFAULT);
        return -1;
    }
    unsafe {
        (*set).bits = [0; 1];
    }
    0
}

pub unsafe fn sigaction(_signum: c_int, _act: *const sigaction, _oldact: *mut sigaction) -> c_int {
    fail_enosys()
}

pub unsafe fn kill(_pid: pid_t, _sig: c_int) -> c_int {
    fail_enosys()
}

pub unsafe fn fork() -> pid_t {
    fail_enosys()
}

pub unsafe fn execve(
    _prog: *const c_char,
    _argv: *const *const c_char,
    _envp: *const *const c_char,
) -> c_int {
    fail_enosys()
}

pub unsafe fn waitpid(_pid: pid_t, _status: *mut c_int, _options: c_int) -> pid_t {
    fail_enosys()
}

#[cfg(not(target_os = "solana"))]
#[inline(never)]
fn spin_halt() -> ! {
    loop {
        // SAFETY: `pause` is a register-free baseline SSE2 spin-wait hint instruction.
        unsafe {
            core::arch::asm!("pause", options(nomem, nostack, preserves_flags));
        }
    }
}

pub unsafe fn exit(_status: c_int) -> ! {
    #[cfg(target_os = "solana")]
    {
        crate::solana::abort()
    }
    #[cfg(not(target_os = "solana"))]
    {
        spin_halt()
    }
}

pub unsafe fn _exit(_status: c_int) -> ! {
    #[cfg(target_os = "solana")]
    {
        crate::solana::abort()
    }
    #[cfg(not(target_os = "solana"))]
    {
        spin_halt()
    }
}

pub unsafe fn abort() -> ! {
    #[cfg(target_os = "solana")]
    {
        crate::solana::abort()
    }
    #[cfg(not(target_os = "solana"))]
    {
        spin_halt()
    }
}

#[cfg(target_os = "solana")]
pub unsafe fn memcpy(dst: *mut c_void, src: *const c_void, n: size_t) -> *mut c_void {
    unsafe {
        crate::solana::syscalls::sol_memcpy_(dst.cast::<u8>(), src.cast::<u8>(), n as u64);
    }
    dst
}

#[cfg(target_os = "solana")]
pub unsafe fn memmove(dst: *mut c_void, src: *const c_void, n: size_t) -> *mut c_void {
    unsafe {
        crate::solana::syscalls::sol_memmove_(dst.cast::<u8>(), src.cast::<u8>(), n as u64);
    }
    dst
}

#[cfg(target_os = "solana")]
pub unsafe fn memset(s: *mut c_void, c: c_int, n: size_t) -> *mut c_void {
    unsafe {
        crate::solana::syscalls::sol_memset_(s.cast::<u8>(), c as u8, n as u64);
    }
    s
}

#[cfg(target_os = "solana")]
pub unsafe fn memcmp(s1: *const c_void, s2: *const c_void, n: size_t) -> c_int {
    let mut result: i32 = 0;
    unsafe {
        crate::solana::syscalls::sol_memcmp_(
            s1.cast::<u8>(),
            s2.cast::<u8>(),
            n as u64,
            &mut result,
        );
    }
    result
}

#[cfg(target_os = "solana")]
pub unsafe fn bcmp(s1: *const c_void, s2: *const c_void, n: size_t) -> c_int {
    unsafe { memcmp(s1, s2, n) }
}

pub unsafe fn sysconf(name: c_int) -> c_long {
    match name {
        _SC_PAGESIZE => 4096,
        _SC_NPROCESSORS_ONLN => 1,
        _ => {
            set_errno(EINVAL);
            -1
        }
    }
}

pub unsafe fn getauxval(_type_: c_ulong) -> c_ulong {
    0
}

pub unsafe fn dladdr(_addr: *const c_void, _info: *mut Dl_info) -> c_int {
    0
}

#[derive(Clone, Copy)]
enum SpawnFileAction {
    Close(c_int),
    Dup2(c_int, c_int),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct posix_spawn_file_actions_t {
    inner: *mut alloc::vec::Vec<SpawnFileAction>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct posix_spawnattr_t {
    flags: c_short,
    pgroup: pid_t,
}

pub unsafe fn posix_spawn_file_actions_init(
    file_actions: *mut posix_spawn_file_actions_t,
) -> c_int {
    if file_actions.is_null() {
        return EINVAL;
    }
    let actions = alloc::boxed::Box::new(alloc::vec::Vec::new());
    unsafe { (*file_actions).inner = alloc::boxed::Box::into_raw(actions) };
    0
}

pub unsafe fn posix_spawn_file_actions_destroy(
    file_actions: *mut posix_spawn_file_actions_t,
) -> c_int {
    if file_actions.is_null() {
        return EINVAL;
    }
    let ptr = unsafe { (*file_actions).inner };
    if !ptr.is_null() {
        unsafe {
            drop(alloc::boxed::Box::from_raw(ptr));
            (*file_actions).inner = core::ptr::null_mut();
        }
    }
    0
}

pub unsafe fn posix_spawn_file_actions_addclose(
    file_actions: *mut posix_spawn_file_actions_t,
    fd: c_int,
) -> c_int {
    if file_actions.is_null() || unsafe { (*file_actions).inner.is_null() } {
        return EINVAL;
    }
    if fd < 0 {
        return EBADF;
    }
    unsafe { (*(*file_actions).inner).push(SpawnFileAction::Close(fd)) };
    0
}

pub unsafe fn posix_spawn_file_actions_adddup2(
    file_actions: *mut posix_spawn_file_actions_t,
    fd: c_int,
    newfd: c_int,
) -> c_int {
    if file_actions.is_null() || unsafe { (*file_actions).inner.is_null() } {
        return EINVAL;
    }
    if fd < 0 || newfd < 0 {
        return EBADF;
    }
    unsafe { (*(*file_actions).inner).push(SpawnFileAction::Dup2(fd, newfd)) };
    0
}

pub unsafe fn posix_spawnattr_init(attr: *mut posix_spawnattr_t) -> c_int {
    if attr.is_null() {
        return EINVAL;
    }
    unsafe {
        (*attr).flags = 0;
        (*attr).pgroup = 0;
    }
    0
}

pub unsafe fn posix_spawnattr_destroy(_attr: *mut posix_spawnattr_t) -> c_int {
    0
}

pub unsafe fn posix_spawnattr_setflags(attr: *mut posix_spawnattr_t, flags: c_short) -> c_int {
    if attr.is_null() {
        return EINVAL;
    }
    unsafe { (*attr).flags = flags };
    0
}

pub unsafe fn posix_spawnattr_setpgroup(attr: *mut posix_spawnattr_t, pgroup: pid_t) -> c_int {
    if attr.is_null() {
        return EINVAL;
    }
    unsafe { (*attr).pgroup = pgroup };
    0
}

pub unsafe fn posix_spawn(
    pid: *mut pid_t,
    path: *const c_char,
    _file_actions: *const posix_spawn_file_actions_t,
    _attrp: *const posix_spawnattr_t,
    argv: *const *mut c_char,
    _envp: *const *mut c_char,
) -> c_int {
    if pid.is_null() || path.is_null() || argv.is_null() {
        return EINVAL;
    }
    ENOSYS
}

pub unsafe fn posix_spawnp(
    pid: *mut pid_t,
    file: *const c_char,
    _file_actions: *const posix_spawn_file_actions_t,
    _attrp: *const posix_spawnattr_t,
    argv: *const *mut c_char,
    _envp: *const *mut c_char,
) -> c_int {
    if pid.is_null() || file.is_null() || argv.is_null() {
        return EINVAL;
    }
    ENOSYS
}

pub unsafe fn setenv(_name: *const c_char, _value: *const c_char, _overwrite: c_int) -> c_int {
    fail_enosys()
}

pub unsafe fn atexit(_func: extern "C" fn()) -> c_int {
    0
}

pub unsafe fn dlopen(_filename: *const c_char, _flag: c_int) -> *mut c_void {
    core::ptr::null_mut()
}

pub unsafe fn dlsym(_handle: *mut c_void, _symbol: *const c_char) -> *mut c_void {
    core::ptr::null_mut()
}

pub unsafe fn dlclose(_handle: *mut c_void) -> c_int {
    0
}
