//! `poll(2)` wrapper with a backend-independent `PollFd` layout.

use crate::libc_lite as libc;

/// There is data to read.
pub const POLLIN: i16 = libc::POLLIN;
/// Writing now will not block.
#[cfg(target_os = "windows")]
pub const POLLOUT: i16 = libc::POLLOUT;
#[cfg(not(target_os = "windows"))]
pub const POLLOUT: i16 = 0x0004;
/// Error condition.
#[cfg(target_os = "windows")]
pub const POLLERR: i16 = libc::POLLERR;
#[cfg(not(target_os = "windows"))]
pub const POLLERR: i16 = 0x0008;
/// Hung up.
pub const POLLHUP: i16 = libc::POLLHUP;

/// A file descriptor and event mask for [`poll`].
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PollFd {
    /// File descriptor to poll.
    pub fd: i32,
    /// Requested events.
    pub events: i16,
    /// Returned events.
    pub revents: i16,
}

const _: () = {
    assert!(core::mem::size_of::<PollFd>() == core::mem::size_of::<libc::pollfd>());
    assert!(core::mem::align_of::<PollFd>() == core::mem::align_of::<libc::pollfd>());
};

/// Wait for events on `fds` up to `timeout_ms` milliseconds.
pub fn poll(fds: &mut [PollFd], timeout_ms: i32) -> Result<usize, crate::Errno> {
    #[cfg(target_os = "windows")]
    {
        libc::ensure_winsock();
        if fds.is_empty() {
            if timeout_ms > 0 {
                unsafe { libc::win32::Sleep(timeout_ms as u32) };
            }
            return Ok(0);
        }
        let mut wsa_fds = alloc::vec::Vec::with_capacity(fds.len());
        for f in fds.iter() {
            wsa_fds.push(libc::win32::WSAPOLLFD {
                fd: (f.fd as u32) as libc::win32::SOCKET,
                events: f.events & (POLLIN | POLLOUT),
                revents: 0,
            });
        }
        let rc = unsafe {
            libc::win32::WSAPoll(wsa_fds.as_mut_ptr(), wsa_fds.len() as u32, timeout_ms)
        };
        if rc == libc::win32::SOCKET_ERROR {
            return Err(crate::Errno(libc::wsa_err_to_errno(unsafe {
                libc::win32::WSAGetLastError()
            })));
        }
        for (dst, src) in fds.iter_mut().zip(wsa_fds.iter()) {
            dst.revents = src.revents;
        }
        Ok(rc as usize)
    }
    #[cfg(not(target_os = "windows"))]
    crate::checked(unsafe {
        libc::poll(fds.as_mut_ptr().cast::<libc::pollfd>(), fds.len() as libc::nfds_t, timeout_ms)
    })
    .map(|n| n as usize)
}
