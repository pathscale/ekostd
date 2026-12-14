#![allow(non_camel_case_types, non_snake_case, dead_code, clippy::missing_safety_doc)]

use alloc::vec::Vec;

pub use core::ffi::{c_char, c_int, c_long, c_short, c_uint, c_ulong, c_ushort, c_void};

pub type off_t = i64;
pub type uid_t = u32;
pub type gid_t = u32;
pub type mode_t = u32;
pub type pid_t = i32;
pub type nfds_t = u32;
pub type socklen_t = i32;
pub type size_t = usize;
pub type ssize_t = isize;
pub type time_t = i64;
pub type rlim_t = u64;
pub type sa_family_t = u16;
pub type in_addr_t = u32;
pub type in_port_t = u16;
pub type rlimit_resource_t = c_int;

pub const PATH_MAX: usize = 260;

// UCRT <errno.h> values
pub const EPERM: c_int = 1;
pub const ENOENT: c_int = 2;
pub const ESRCH: c_int = 3;
pub const EINTR: c_int = 4;
pub const EIO: c_int = 5;
pub const ENXIO: c_int = 6;
pub const E2BIG: c_int = 7;
pub const ENOEXEC: c_int = 8;
pub const EBADF: c_int = 9;
pub const ECHILD: c_int = 10;
pub const EAGAIN: c_int = 11;
pub const ENOMEM: c_int = 12;
pub const EACCES: c_int = 13;
pub const EFAULT: c_int = 14;
pub const EBUSY: c_int = 16;
pub const EEXIST: c_int = 17;
pub const EXDEV: c_int = 18;
pub const ENODEV: c_int = 19;
pub const ENOTDIR: c_int = 20;
pub const EISDIR: c_int = 21;
pub const EINVAL: c_int = 22;
pub const ENFILE: c_int = 23;
pub const EMFILE: c_int = 24;
pub const ENOTTY: c_int = 25;
pub const EFBIG: c_int = 27;
pub const ENOSPC: c_int = 28;
pub const ESPIPE: c_int = 29;
pub const EROFS: c_int = 30;
pub const EMLINK: c_int = 31;
pub const EPIPE: c_int = 32;
pub const EDOM: c_int = 33;
pub const ERANGE: c_int = 34;
pub const EDEADLK: c_int = 36;
pub const EDEADLOCK: c_int = EDEADLK;
pub const ENAMETOOLONG: c_int = 38;
pub const ENOLCK: c_int = 39;
pub const ENOSYS: c_int = 40;
pub const ENOTEMPTY: c_int = 41;
pub const EILSEQ: c_int = 42;
pub const EADDRINUSE: c_int = 100;
pub const EADDRNOTAVAIL: c_int = 101;
pub const EAFNOSUPPORT: c_int = 102;
pub const EALREADY: c_int = 103;
pub const EBADMSG: c_int = 104;
pub const ECANCELED: c_int = 105;
pub const ECONNABORTED: c_int = 106;
pub const ECONNREFUSED: c_int = 107;
pub const ECONNRESET: c_int = 108;
pub const EDESTADDRREQ: c_int = 109;
pub const EHOSTUNREACH: c_int = 110;
pub const EIDRM: c_int = 111;
pub const EINPROGRESS: c_int = 112;
pub const EISCONN: c_int = 113;
pub const ELOOP: c_int = 114;
pub const EMSGSIZE: c_int = 115;
pub const ENETDOWN: c_int = 116;
pub const ENETRESET: c_int = 117;
pub const ENETUNREACH: c_int = 118;
pub const ENOBUFS: c_int = 119;
pub const ENODATA: c_int = 120;
pub const ENOLINK: c_int = 121;
pub const ENOMSG: c_int = 122;
pub const ENOPROTOOPT: c_int = 123;
pub const ENOSR: c_int = 124;
pub const ENOSTR: c_int = 125;
pub const ENOTCONN: c_int = 126;
pub const ENOTRECOVERABLE: c_int = 127;
pub const ENOTSOCK: c_int = 128;
pub const ENOTSUP: c_int = 129;
pub const EOPNOTSUPP: c_int = 130;
pub const EOTHER: c_int = 131;
pub const EOVERFLOW: c_int = 132;
pub const EOWNERDEAD: c_int = 133;
pub const EPROTO: c_int = 134;
pub const EPROTONOSUPPORT: c_int = 135;
pub const EPROTOTYPE: c_int = 136;
pub const ETIME: c_int = 137;
pub const ETIMEDOUT: c_int = 138;
pub const ETXTBSY: c_int = 139;
pub const EWOULDBLOCK: c_int = 140;

// Seek / file mode / open flags
pub const SEEK_SET: c_int = 0;
pub const SEEK_CUR: c_int = 1;
pub const SEEK_END: c_int = 2;

pub const S_IFMT: u32 = 0xF000;
pub const S_IFDIR: u32 = 0x4000;
pub const S_IFREG: u32 = 0x8000;
pub const S_IFLNK: u32 = 0xA000;

pub const O_RDONLY: c_int = 0x0000;
pub const O_WRONLY: c_int = 0x0001;
pub const O_RDWR: c_int = 0x0002;
pub const O_APPEND: c_int = 0x0008;
pub const O_NOINHERIT: c_int = 0x0080;
pub const O_CREAT: c_int = 0x0100;
pub const O_TRUNC: c_int = 0x0200;
pub const O_EXCL: c_int = 0x0400;
pub const O_BINARY: c_int = 0x8000;
pub const O_CLOEXEC: c_int = O_NOINHERIT;

pub const F_OK: c_int = 0;
pub const X_OK: c_int = 1;
pub const W_OK: c_int = 2;
pub const R_OK: c_int = 4;

// Signals
pub const SIGHUP: c_int = 1;
pub const SIGINT: c_int = 2;
pub const SIGTERM: c_int = 15;
pub const SA_RESTART: c_int = 0;

// Limits / rusage
pub const RLIM_INFINITY: rlim_t = u64::MAX;
pub const RLIMIT_CPU: rlimit_resource_t = 0;
pub const RLIMIT_NOFILE: rlimit_resource_t = 7;
pub const RUSAGE_SELF: c_int = 0;

// Poll (WSAPoll values)
pub const POLLIN: c_short = 0x0300;
pub const POLLOUT: c_short = 0x0010;
pub const POLLERR: c_short = 0x0001;
pub const POLLHUP: c_short = 0x0002;
pub const POLLNVAL: c_short = 0x0004;

// Sockets (Winsock2)
pub const AF_UNIX: c_int = 1;
pub const AF_INET: c_int = 2;
pub const AF_INET6: c_int = 23;
pub const SOCK_STREAM: c_int = 1;
pub const SOCK_DGRAM: c_int = 2;
pub const SOL_SOCKET: c_int = 0xFFFF;
pub const SO_REUSEADDR: c_int = 0x0004;
pub const SO_REUSEPORT: c_int = 0x0004;
pub const SO_SNDBUF: c_int = 0x1001;
pub const SO_RCVBUF: c_int = 0x1002;
pub const SO_ERROR: c_int = 0x1007;
pub const SO_RCVTIMEO: c_int = 0x1006;
pub const SO_SNDTIMEO: c_int = 0x1005;
pub const IPPROTO_TCP: c_int = 6;
pub const IPPROTO_UDP: c_int = 17;
pub const IPPROTO_IPV6: c_int = 41;
pub const TCP_NODELAY: c_int = 1;
pub const IPV6_V6ONLY: c_int = 27;
pub const FIONREAD: c_int = 0x4004_667f;
pub const FIONBIO: c_int = 0x8004_667e_u32 as c_int;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct timespec {
    pub tv_sec: i64,
    pub tv_nsec: i64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct timeval {
    pub tv_sec: c_long,
    pub tv_usec: c_long,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct pollfd {
    pub fd: c_int,
    pub events: c_short,
    pub revents: c_short,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct stat {
    pub st_dev: u64,
    pub st_ino: u64,
    pub st_nlink: u64,
    pub st_mode: u32,
    pub st_uid: u32,
    pub st_gid: u32,
    pub st_rdev: u64,
    pub st_size: i64,
    pub st_atime: i64,
    pub st_atime_nsec: i64,
    pub st_mtime: i64,
    pub st_mtime_nsec: i64,
    pub st_ctime: i64,
    pub st_ctime_nsec: i64,
    pub st_blksize: i64,
    pub st_blocks: i64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct rlimit {
    pub rlim_cur: rlim_t,
    pub rlim_max: rlim_t,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct rusage {
    pub ru_utime: timeval,
    pub ru_stime: timeval,
    pub ru_maxrss: i64,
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
    pub sa_family: sa_family_t,
    pub sa_data: [c_char; 14],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct sockaddr_un {
    pub sun_family: sa_family_t,
    pub sun_path: [c_char; 108],
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct in_addr {
    pub s_addr: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct sockaddr_in {
    pub sin_family: sa_family_t,
    pub sin_port: u16,
    pub sin_addr: in_addr,
    pub sin_zero: [c_char; 8],
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct in6_addr {
    pub s6_addr: [u8; 16],
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct sockaddr_in6 {
    pub sin6_family: sa_family_t,
    pub sin6_port: u16,
    pub sin6_flowinfo: u32,
    pub sin6_addr: in6_addr,
    pub sin6_scope_id: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct sockaddr_storage {
    pub ss_family: sa_family_t,
    pub __ss_pad1: [u8; 6],
    pub __ss_align: i64,
    pub __ss_pad2: [u8; 112],
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct linger {
    pub l_onoff: c_int,
    pub l_linger: c_int,
}

#[repr(C)]
struct UcrtStat64 {
    st_dev: u32,
    st_ino: u16,
    st_mode: u16,
    st_nlink: i16,
    st_uid: i16,
    st_gid: i16,
    st_rdev: u32,
    st_size: i64,
    st_atime: i64,
    st_mtime: i64,
    st_ctime: i64,
}

impl UcrtStat64 {
    fn to_stat(&self) -> stat {
        stat {
            st_dev: u64::from(self.st_dev),
            st_ino: u64::from(self.st_ino),
            st_nlink: self.st_nlink.max(0) as u64,
            st_mode: u32::from(self.st_mode),
            st_uid: self.st_uid.max(0) as u32,
            st_gid: self.st_gid.max(0) as u32,
            st_rdev: u64::from(self.st_rdev),
            st_size: self.st_size,
            st_atime: self.st_atime,
            st_atime_nsec: 0,
            st_mtime: self.st_mtime,
            st_mtime_nsec: 0,
            st_ctime: self.st_ctime,
            st_ctime_nsec: 0,
            st_blksize: 4096,
            st_blocks: (self.st_size.max(0) + 511) / 512,
        }
    }
}

pub mod win32 {
    use core::ffi::c_void;

    pub type HANDLE = *mut c_void;
    pub type BOOL = i32;
    pub type DWORD = u32;
    pub type WORD = u16;
    pub type SOCKET = usize;

    pub const INVALID_HANDLE_VALUE: HANDLE = (-1isize) as HANDLE;
    pub const INVALID_SOCKET: SOCKET = usize::MAX;
    pub const SOCKET_ERROR: i32 = -1;
    pub const INFINITE: DWORD = 0xFFFF_FFFF;
    pub const ERROR_TIMEOUT: DWORD = 1460;
    pub const ERROR_FILE_NOT_FOUND: DWORD = 2;
    pub const ERROR_PATH_NOT_FOUND: DWORD = 3;
    pub const ERROR_ACCESS_DENIED: DWORD = 5;
    pub const ERROR_INVALID_HANDLE: DWORD = 6;
    pub const ERROR_NOT_ENOUGH_MEMORY: DWORD = 8;
    pub const ERROR_SHARING_VIOLATION: DWORD = 32;
    pub const ERROR_LOCK_VIOLATION: DWORD = 33;
    pub const ERROR_FILE_EXISTS: DWORD = 80;
    pub const ERROR_INVALID_PARAMETER: DWORD = 87;
    pub const ERROR_BROKEN_PIPE: DWORD = 109;
    pub const ERROR_DISK_FULL: DWORD = 112;
    pub const ERROR_DIR_NOT_EMPTY: DWORD = 145;
    pub const ERROR_ALREADY_EXISTS: DWORD = 183;
    pub const ERROR_NO_MORE_FILES: DWORD = 18;

    pub const TLS_OUT_OF_INDEXES: DWORD = 0xFFFF_FFFF;
    pub const FLS_OUT_OF_INDEXES: DWORD = 0xFFFF_FFFF;
    pub const HANDLE_FLAG_INHERIT: DWORD = 0x0000_0001;
    pub const FILE_ATTRIBUTE_DIRECTORY: DWORD = 0x0000_0010;
    pub const FILE_ATTRIBUTE_REPARSE_POINT: DWORD = 0x0000_0400;
    pub const FILE_ATTRIBUTE_READONLY: DWORD = 0x0000_0001;

    pub const MEM_COMMIT: DWORD = 0x1000;
    pub const MEM_RESERVE: DWORD = 0x2000;
    pub const MEM_RELEASE: DWORD = 0x8000;
    pub const PAGE_READONLY: DWORD = 0x02;
    pub const PAGE_READWRITE: DWORD = 0x04;
    pub const FILE_MAP_READ: DWORD = 0x0004;

    pub const LOCKFILE_FAIL_IMMEDIATELY: DWORD = 0x0000_0001;
    pub const LOCKFILE_EXCLUSIVE_LOCK: DWORD = 0x0000_0002;

    pub const FIONBIO: i32 = 0x8004_667E_u32 as i32;

    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct FILETIME {
        pub dwLowDateTime: DWORD,
        pub dwHighDateTime: DWORD,
    }

    #[repr(C)]
    pub struct SRWLOCK {
        pub ptr: *mut c_void,
    }
    impl SRWLOCK {
        pub const INIT: Self = Self { ptr: core::ptr::null_mut() };
    }

    #[repr(C)]
    pub struct CONDITION_VARIABLE {
        pub ptr: *mut c_void,
    }
    impl CONDITION_VARIABLE {
        pub const INIT: Self = Self { ptr: core::ptr::null_mut() };
    }

    #[repr(C)]
    pub struct SYSTEM_INFO {
        pub dwOemId: DWORD,
        pub dwPageSize: DWORD,
        pub lpMinimumApplicationAddress: *mut c_void,
        pub lpMaximumApplicationAddress: *mut c_void,
        pub dwActiveProcessorMask: usize,
        pub dwNumberOfProcessors: DWORD,
        pub dwProcessorType: DWORD,
        pub dwAllocationGranularity: DWORD,
        pub wProcessorLevel: WORD,
        pub wProcessorRevision: WORD,
    }

    #[repr(C)]
    pub struct WIN32_FIND_DATAW {
        pub dwFileAttributes: DWORD,
        pub ftCreationTime: FILETIME,
        pub ftLastAccessTime: FILETIME,
        pub ftLastWriteTime: FILETIME,
        pub nFileSizeHigh: DWORD,
        pub nFileSizeLow: DWORD,
        pub dwReserved0: DWORD,
        pub dwReserved1: DWORD,
        pub cFileName: [u16; 260],
        pub cAlternateFileName: [u16; 14],
    }

    #[repr(C)]
    pub struct WIN32_FILE_ATTRIBUTE_DATA {
        pub dwFileAttributes: DWORD,
        pub ftCreationTime: FILETIME,
        pub ftLastAccessTime: FILETIME,
        pub ftLastWriteTime: FILETIME,
        pub nFileSizeHigh: DWORD,
        pub nFileSizeLow: DWORD,
    }

    #[repr(C)]
    pub struct OVERLAPPED {
        pub Internal: usize,
        pub InternalHigh: usize,
        pub Offset: DWORD,
        pub OffsetHigh: DWORD,
        pub hEvent: HANDLE,
    }

    #[repr(C)]
    pub struct WSADATA {
        pub wVersion: WORD,
        pub wHighVersion: WORD,
        pub iMaxSockets: u16,
        pub iMaxUdpDg: u16,
        pub lpVendorInfo: *mut i8,
        pub szDescription: [i8; 257],
        pub szSystemStatus: [i8; 129],
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct WSAPOLLFD {
        pub fd: SOCKET,
        pub events: i16,
        pub revents: i16,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct WSABUF {
        pub len: u32,
        pub buf: *mut i8,
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        pub fn GetLastError() -> DWORD;
        pub fn SetLastError(dwErrCode: DWORD);
        pub fn GetCurrentProcessId() -> DWORD;
        pub fn GetCurrentThreadId() -> DWORD;
        pub fn GetCurrentThread() -> HANDLE;
        pub fn GetThreadTimes(
            hThread: HANDLE,
            lpCreationTime: *mut FILETIME,
            lpExitTime: *mut FILETIME,
            lpKernelTime: *mut FILETIME,
            lpUserTime: *mut FILETIME,
        ) -> BOOL;
        pub fn QueryPerformanceCounter(lpPerformanceCount: *mut i64) -> BOOL;
        pub fn QueryPerformanceFrequency(lpFrequency: *mut i64) -> BOOL;
        pub fn GetSystemTimeAsFileTime(lpSystemTimeAsFileTime: *mut FILETIME);
        pub fn GetSystemInfo(lpSystemInfo: *mut SYSTEM_INFO);
        pub fn Sleep(dwMilliseconds: DWORD);
        pub fn SwitchToThread() -> BOOL;
        pub fn CloseHandle(hObject: HANDLE) -> BOOL;
        pub fn SetHandleInformation(hObject: HANDLE, dwMask: DWORD, dwFlags: DWORD) -> BOOL;
        pub fn CreateThread(
            lpThreadAttributes: *mut c_void,
            dwStackSize: usize,
            lpStartAddress: Option<unsafe extern "system" fn(*mut c_void) -> DWORD>,
            lpParameter: *mut c_void,
            dwCreationFlags: DWORD,
            lpThreadId: *mut DWORD,
        ) -> HANDLE;
        pub fn WaitForSingleObject(hHandle: HANDLE, dwMilliseconds: DWORD) -> DWORD;

        pub fn AcquireSRWLockExclusive(SRWLock: *mut SRWLOCK);
        pub fn TryAcquireSRWLockExclusive(SRWLock: *mut SRWLOCK) -> u8;
        pub fn ReleaseSRWLockExclusive(SRWLock: *mut SRWLOCK);
        pub fn SleepConditionVariableSRW(
            ConditionVariable: *mut CONDITION_VARIABLE,
            SRWLock: *mut SRWLOCK,
            dwMilliseconds: DWORD,
            Flags: DWORD,
        ) -> BOOL;
        pub fn WakeConditionVariable(ConditionVariable: *mut CONDITION_VARIABLE);
        pub fn WakeAllConditionVariable(ConditionVariable: *mut CONDITION_VARIABLE);

        pub fn FlsAlloc(
            lpCallback: Option<unsafe extern "system" fn(*mut c_void)>,
        ) -> DWORD;
        pub fn FlsFree(dwFlsIndex: DWORD) -> BOOL;
        pub fn FlsGetValue(dwFlsIndex: DWORD) -> *mut c_void;
        pub fn FlsSetValue(dwFlsIndex: DWORD, lpFlsData: *mut c_void) -> BOOL;

        pub fn TlsAlloc() -> DWORD;
        pub fn TlsFree(dwTlsIndex: DWORD) -> BOOL;
        pub fn TlsGetValue(dwTlsIndex: DWORD) -> *mut c_void;
        pub fn TlsSetValue(dwTlsIndex: DWORD, lpTlsValue: *mut c_void) -> BOOL;

        pub fn GetCommandLineW() -> *const u16;
        pub fn GetEnvironmentStringsW() -> *mut u16;
        pub fn FreeEnvironmentStringsW(penv: *mut u16) -> BOOL;
        pub fn GetEnvironmentVariableW(
            lpName: *const u16,
            lpBuffer: *mut u16,
            nSize: DWORD,
        ) -> DWORD;
        pub fn GetCurrentDirectoryW(nBufferLength: DWORD, lpBuffer: *mut u16) -> DWORD;
        pub fn GetModuleFileNameW(
            hModule: HANDLE,
            lpFilename: *mut u16,
            nSize: DWORD,
        ) -> DWORD;
        pub fn GetTempPathW(nBufferLength: DWORD, lpBuffer: *mut u16) -> DWORD;
        pub fn GetFullPathNameW(
            lpFileName: *const u16,
            nBufferLength: DWORD,
            lpBuffer: *mut u16,
            lpFilePart: *mut *mut u16,
        ) -> DWORD;
        pub fn GetFileAttributesExW(
            lpFileName: *const u16,
            fInfoLevelId: i32,
            lpFileInformation: *mut WIN32_FILE_ATTRIBUTE_DATA,
        ) -> BOOL;
        pub fn CreateHardLinkW(
            lpFileName: *const u16,
            lpExistingFileName: *const u16,
            lpSecurityAttributes: *mut c_void,
        ) -> BOOL;
        pub fn FindFirstFileW(
            lpFileName: *const u16,
            lpFindFileData: *mut WIN32_FIND_DATAW,
        ) -> HANDLE;
        pub fn FindNextFileW(
            hFindFile: HANDLE,
            lpFindFileData: *mut WIN32_FIND_DATAW,
        ) -> BOOL;
        pub fn FindClose(hFindFile: HANDLE) -> BOOL;

        pub fn VirtualAlloc(
            lpAddress: *mut c_void,
            dwSize: usize,
            flAllocationType: DWORD,
            flProtect: DWORD,
        ) -> *mut c_void;
        pub fn VirtualFree(lpAddress: *mut c_void, dwSize: usize, dwFreeType: DWORD) -> BOOL;
        pub fn VirtualProtect(
            lpAddress: *mut c_void,
            dwSize: usize,
            flNewProtect: DWORD,
            lpflOldProtect: *mut DWORD,
        ) -> BOOL;
        pub fn CreateFileMappingW(
            hFile: HANDLE,
            lpFileMappingAttributes: *mut c_void,
            flProtect: DWORD,
            dwMaximumSizeHigh: DWORD,
            dwMaximumSizeLow: DWORD,
            lpName: *const u16,
        ) -> HANDLE;
        pub fn MapViewOfFile(
            hFileMappingObject: HANDLE,
            dwDesiredAccess: DWORD,
            dwFileOffsetHigh: DWORD,
            dwFileOffsetLow: DWORD,
            dwNumberOfBytesToMap: usize,
        ) -> *mut c_void;
        pub fn UnmapViewOfFile(lpBaseAddress: *const c_void) -> BOOL;

        pub fn LockFileEx(
            hFile: HANDLE,
            dwFlags: DWORD,
            dwReserved: DWORD,
            nNumberOfBytesToLockLow: DWORD,
            nNumberOfBytesToLockHigh: DWORD,
            lpOverlapped: *mut OVERLAPPED,
        ) -> BOOL;
        pub fn UnlockFileEx(
            hFile: HANDLE,
            dwReserved: DWORD,
            nNumberOfBytesToUnlockLow: DWORD,
            nNumberOfBytesToUnlockHigh: DWORD,
            lpOverlapped: *mut OVERLAPPED,
        ) -> BOOL;
    }

    #[link(name = "ws2_32")]
    unsafe extern "system" {
        pub fn WSAStartup(wVersionRequested: WORD, lpWSAData: *mut WSADATA) -> i32;
        pub fn WSAGetLastError() -> i32;
        pub fn WSAPoll(fdArray: *mut WSAPOLLFD, fds: u32, timeout: i32) -> i32;
        pub fn socket(af: i32, ty: i32, protocol: i32) -> SOCKET;
        pub fn closesocket(s: SOCKET) -> i32;
        pub fn ioctlsocket(s: SOCKET, cmd: i32, argp: *mut u32) -> i32;
        pub fn bind(s: SOCKET, name: *const c_void, namelen: i32) -> i32;
        pub fn listen(s: SOCKET, backlog: i32) -> i32;
        pub fn accept(s: SOCKET, addr: *mut c_void, addrlen: *mut i32) -> SOCKET;
        pub fn connect(s: SOCKET, name: *const c_void, namelen: i32) -> i32;
        pub fn send(s: SOCKET, buf: *const c_void, len: i32, flags: i32) -> i32;
        pub fn sendto(
            s: SOCKET,
            buf: *const c_void,
            len: i32,
            flags: i32,
            to: *const c_void,
            tolen: i32,
        ) -> i32;
        pub fn recv(s: SOCKET, buf: *mut c_void, len: i32, flags: i32) -> i32;
        pub fn recvfrom(
            s: SOCKET,
            buf: *mut c_void,
            len: i32,
            flags: i32,
            from: *mut c_void,
            fromlen: *mut i32,
        ) -> i32;
        pub fn setsockopt(
            s: SOCKET,
            level: i32,
            optname: i32,
            optval: *const c_void,
            optlen: i32,
        ) -> i32;
        pub fn getsockopt(
            s: SOCKET,
            level: i32,
            optname: i32,
            optval: *mut c_void,
            optlen: *mut i32,
        ) -> i32;
        pub fn getsockname(s: SOCKET, name: *mut c_void, namelen: *mut i32) -> i32;
        pub fn getpeername(s: SOCKET, name: *mut c_void, namelen: *mut i32) -> i32;
        pub fn shutdown(s: SOCKET, how: i32) -> i32;
        pub fn WSASend(
            s: SOCKET,
            lpBuffers: *const WSABUF,
            dwBufferCount: u32,
            lpNumberOfBytesSent: *mut u32,
            dwFlags: u32,
            lpOverlapped: *mut OVERLAPPED,
            lpCompletionRoutine: *const c_void,
        ) -> i32;
    }
}

#[link(name = "ucrt")]
unsafe extern "C" {
    pub fn malloc(size: usize) -> *mut c_void;
    pub fn calloc(num: usize, size: usize) -> *mut c_void;
    pub fn realloc(ptr: *mut c_void, size: usize) -> *mut c_void;
    pub fn free(ptr: *mut c_void);
    pub fn _aligned_malloc(size: usize, alignment: usize) -> *mut c_void;
    pub fn _aligned_realloc(ptr: *mut c_void, size: usize, alignment: usize) -> *mut c_void;
    pub fn _aligned_free(ptr: *mut c_void);
    pub fn _errno() -> *mut c_int;
    pub fn strerror_s(buf: *mut c_char, sizeInBytes: usize, errnum: c_int) -> c_int;
    pub fn _getpid() -> c_int;
    pub fn exit(status: c_int) -> !;
    pub fn abort() -> !;
    pub fn getenv(name: *const c_char) -> *mut c_char;
    pub fn _open(filename: *const c_char, oflag: c_int, ...) -> c_int;
    pub fn _wopen(filename: *const u16, oflag: c_int, ...) -> c_int;
    pub fn _close(fd: c_int) -> c_int;
    pub fn _read(fd: c_int, dst: *mut c_void, max_char_count: c_uint) -> c_int;
    pub fn _write(fd: c_int, buf: *const c_void, max_char_count: c_uint) -> c_int;
    pub fn _lseeki64(fd: c_int, offset: i64, origin: c_int) -> i64;
    pub fn _chsize_s(fd: c_int, size: i64) -> c_int;
    pub fn _commit(fd: c_int) -> c_int;
    pub fn _dup(fd: c_int) -> c_int;
    pub fn _isatty(fd: c_int) -> c_int;
    pub fn _get_osfhandle(fd: c_int) -> isize;
    fn _fstat64(fd: c_int, stat_buf: *mut UcrtStat64) -> c_int;
    fn _wstat64(path: *const u16, stat_buf: *mut UcrtStat64) -> c_int;
    fn _wunlink(path: *const u16) -> c_int;
    fn _wmkdir(path: *const u16) -> c_int;
    fn _wrmdir(path: *const u16) -> c_int;
    fn _wchmod(path: *const u16, pmode: c_int) -> c_int;
    fn _wrename(old: *const u16, new: *const u16) -> c_int;
}

pub fn set_errno(err: c_int) {
    unsafe { *_errno() = err };
}

pub fn win32_err_to_errno(err: u32) -> c_int {
    match err {
        win32::ERROR_FILE_NOT_FOUND | win32::ERROR_PATH_NOT_FOUND => ENOENT,
        win32::ERROR_ACCESS_DENIED
        | win32::ERROR_SHARING_VIOLATION
        | win32::ERROR_LOCK_VIOLATION => EACCES,
        win32::ERROR_INVALID_HANDLE => EBADF,
        win32::ERROR_NOT_ENOUGH_MEMORY => ENOMEM,
        win32::ERROR_FILE_EXISTS | win32::ERROR_ALREADY_EXISTS => EEXIST,
        win32::ERROR_INVALID_PARAMETER => EINVAL,
        win32::ERROR_BROKEN_PIPE => EPIPE,
        win32::ERROR_DISK_FULL => ENOSPC,
        win32::ERROR_DIR_NOT_EMPTY => ENOTEMPTY,
        _ => EIO,
    }
}

pub fn wsa_err_to_errno(err: i32) -> c_int {
    match err {
        10004 => EINTR,        // WSAEINTR
        10009 => EBADF,        // WSAEBADF
        10013 => EACCES,       // WSAEACCES
        10014 => EFAULT,       // WSAEFAULT
        10022 => EINVAL,       // WSAEINVAL
        10024 => EMFILE,       // WSAEMFILE
        10035 => EWOULDBLOCK,  // WSAEWOULDBLOCK
        10036 => EINPROGRESS,  // WSAEINPROGRESS
        10037 => EALREADY,     // WSAEALREADY
        10040 => EMSGSIZE,     // WSAEMSGSIZE
        10047 => EAFNOSUPPORT, // WSAEAFNOSUPPORT
        10048 => EADDRINUSE,   // WSAEADDRINUSE
        10049 => EADDRNOTAVAIL,// WSAEADDRNOTAVAIL
        10051 => ENETUNREACH,  // WSAENETUNREACH
        10053 => ECONNABORTED, // WSAECONNABORTED
        10054 => ECONNRESET,   // WSAECONNRESET
        10055 => ENOBUFS,      // WSAENOBUFS
        10056 => EISCONN,      // WSAEISCONN
        10057 => ENOTCONN,     // WSAENOTCONN
        10060 => ETIMEDOUT,    // WSAETIMEDOUT
        10061 => ECONNREFUSED, // WSAECONNREFUSED
        10065 => EHOSTUNREACH, // WSAEHOSTUNREACH
        _ => err,
    }
}

pub(crate) fn utf8_c_to_wide(path: *const c_char) -> Option<Vec<u16>> {
    if path.is_null() {
        return None;
    }
    let mut bytes = Vec::new();
    let mut i = 0isize;
    loop {
        let b = unsafe { *path.offset(i) } as u8;
        if b == 0 {
            break;
        }
        bytes.push(b);
        i += 1;
    }
    let s = core::str::from_utf8(&bytes).ok()?;
    Some(str_to_wide_nul(s))
}

pub(crate) fn str_to_wide_nul(s: &str) -> Vec<u16> {
    let mut out: Vec<u16> = s.encode_utf16().collect();
    out.push(0);
    out
}

pub(crate) fn wide_to_utf8(wide: &[u16]) -> Vec<u8> {
    let mut out = Vec::new();
    for r in core::char::decode_utf16(wide.iter().copied()) {
        let c = r.unwrap_or('\u{FFFD}');
        let mut buf = [0u8; 4];
        out.extend_from_slice(c.encode_utf8(&mut buf).as_bytes());
    }
    out
}

pub fn ensure_winsock() {
    static WSA_ONCE: crate::thread::Once = crate::thread::Once::new();
    WSA_ONCE.call_once(|| {
        let mut data: win32::WSADATA = unsafe { core::mem::zeroed() };
        unsafe {
            let _ = win32::WSAStartup(0x0202, &mut data);
        }
    });
}

#[inline]
pub unsafe fn getpid() -> pid_t {
    unsafe { _getpid() }
}

#[inline]
pub unsafe fn strerror_r(errnum: c_int, buf: *mut c_char, buflen: usize) -> c_int {
    unsafe { strerror_s(buf, buflen, errnum) }
}

#[inline]
pub unsafe fn sched_yield() -> c_int {
    unsafe { win32::SwitchToThread() };
    0
}

#[inline]
pub unsafe fn nanosleep(req: *const timespec, _rem: *mut timespec) -> c_int {
    if req.is_null() {
        return -1;
    }
    let ts = unsafe { &*req };
    if ts.tv_sec < 0 || ts.tv_nsec < 0 {
        set_errno(EINVAL);
        return -1;
    }
    let ms = (ts.tv_sec as u64)
        .saturating_mul(1000)
        .saturating_add(((ts.tv_nsec as u64) + 999_999) / 1_000_000);
    unsafe { win32::Sleep(ms.min(u32::MAX as u64) as u32) };
    0
}

#[inline]
pub unsafe fn open2(path: *const c_char, oflag: c_int) -> c_int {
    let Some(w) = utf8_c_to_wide(path) else {
        set_errno(EINVAL);
        return -1;
    };
    unsafe { _wopen(w.as_ptr(), oflag | O_BINARY, 0) }
}

#[inline]
pub unsafe fn open3(path: *const c_char, oflag: c_int, mode: mode_t) -> c_int {
    let Some(w) = utf8_c_to_wide(path) else {
        set_errno(EINVAL);
        return -1;
    };
    let pmode = if (mode & 0o200) != 0 { 0o600 } else { 0o400 };
    unsafe { _wopen(w.as_ptr(), oflag | O_BINARY, pmode) }
}

#[inline]
pub unsafe fn close(fd: c_int) -> c_int {
    unsafe { _close(fd) }
}

#[inline]
pub unsafe fn read(fd: c_int, buf: *mut c_void, count: usize) -> ssize_t {
    let n = unsafe { _read(fd, buf, count.min(i32::MAX as usize) as c_uint) };
    n as ssize_t
}

#[inline]
pub unsafe fn write(fd: c_int, buf: *const c_void, count: usize) -> ssize_t {
    let n = unsafe { _write(fd, buf, count.min(i32::MAX as usize) as c_uint) };
    n as ssize_t
}

#[inline]
pub unsafe fn lseek(fd: c_int, offset: off_t, whence: c_int) -> off_t {
    unsafe { _lseeki64(fd, offset, whence) }
}

#[inline]
pub unsafe fn ftruncate(fd: c_int, length: off_t) -> c_int {
    let rc = unsafe { _chsize_s(fd, length) };
    if rc != 0 {
        set_errno(rc);
        -1
    } else {
        0
    }
}

#[inline]
pub unsafe fn fsync(fd: c_int) -> c_int {
    unsafe { _commit(fd) }
}

#[inline]
pub unsafe fn dup(fd: c_int) -> c_int {
    unsafe { _dup(fd) }
}

#[inline]
pub unsafe fn isatty(fd: c_int) -> c_int {
    unsafe { _isatty(fd) }
}

#[inline]
pub unsafe fn fstat(fd: c_int, buf: *mut stat) -> c_int {
    if buf.is_null() {
        set_errno(EINVAL);
        return -1;
    }
    let mut raw: UcrtStat64 = unsafe { core::mem::zeroed() };
    let rc = unsafe { _fstat64(fd, &mut raw) };
    if rc == 0 {
        unsafe { *buf = raw.to_stat() };
    }
    rc
}

#[inline]
pub unsafe fn stat(path: *const c_char, buf: *mut stat) -> c_int {
    if buf.is_null() {
        set_errno(EINVAL);
        return -1;
    }
    let Some(w) = utf8_c_to_wide(path) else {
        set_errno(EINVAL);
        return -1;
    };
    let mut raw: UcrtStat64 = unsafe { core::mem::zeroed() };
    let rc = unsafe { _wstat64(w.as_ptr(), &mut raw) };
    if rc == 0 {
        unsafe { *buf = raw.to_stat() };
    }
    rc
}

#[inline]
pub unsafe fn lstat(path: *const c_char, buf: *mut stat) -> c_int {
    if buf.is_null() {
        set_errno(EINVAL);
        return -1;
    }
    let Some(w) = utf8_c_to_wide(path) else {
        set_errno(EINVAL);
        return -1;
    };
    let mut attrs: win32::WIN32_FILE_ATTRIBUTE_DATA = unsafe { core::mem::zeroed() };
    if unsafe { win32::GetFileAttributesExW(w.as_ptr(), 0, &mut attrs) } != 0
        && (attrs.dwFileAttributes & win32::FILE_ATTRIBUTE_REPARSE_POINT) != 0
    {
        let mut s = stat::default();
        s.st_mode = S_IFLNK | 0o777;
        s.st_size = ((i64::from(attrs.nFileSizeHigh)) << 32) | i64::from(attrs.nFileSizeLow);
        unsafe { *buf = s };
        return 0;
    }
    unsafe { stat(path, buf) }
}

#[inline]
pub unsafe fn unlink(path: *const c_char) -> c_int {
    let Some(w) = utf8_c_to_wide(path) else {
        set_errno(EINVAL);
        return -1;
    };
    unsafe { _wunlink(w.as_ptr()) }
}

#[inline]
pub unsafe fn mkdir(path: *const c_char, _mode: mode_t) -> c_int {
    let Some(w) = utf8_c_to_wide(path) else {
        set_errno(EINVAL);
        return -1;
    };
    unsafe { _wmkdir(w.as_ptr()) }
}

#[inline]
pub unsafe fn rmdir(path: *const c_char) -> c_int {
    let Some(w) = utf8_c_to_wide(path) else {
        set_errno(EINVAL);
        return -1;
    };
    unsafe { _wrmdir(w.as_ptr()) }
}

#[inline]
pub unsafe fn chmod(path: *const c_char, mode: mode_t) -> c_int {
    let Some(w) = utf8_c_to_wide(path) else {
        set_errno(EINVAL);
        return -1;
    };
    let pmode = if (mode & 0o200) != 0 { 0o600 } else { 0o400 };
    unsafe { _wchmod(w.as_ptr(), pmode) }
}

#[inline]
pub unsafe fn fchmod(_fd: c_int, _mode: mode_t) -> c_int {
    set_errno(ENOSYS);
    -1
}

#[inline]
pub unsafe fn rename(old: *const c_char, new: *const c_char) -> c_int {
    let (Some(wo), Some(wn)) = (utf8_c_to_wide(old), utf8_c_to_wide(new)) else {
        set_errno(EINVAL);
        return -1;
    };
    // Replace existing target if present, matching POSIX rename semantics.
    let mut raw: UcrtStat64 = unsafe { core::mem::zeroed() };
    if unsafe { _wstat64(wn.as_ptr(), &mut raw) } == 0
        && (u32::from(raw.st_mode) & S_IFMT) != S_IFDIR
    {
        let _ = unsafe { _wunlink(wn.as_ptr()) };
    }
    unsafe { _wrename(wo.as_ptr(), wn.as_ptr()) }
}
