//! Targeted process messages on connected Unix-domain stream sockets.
//!
//! The embedder supplies each connection. The provider duplicates the descriptor with
//! close-on-exec and owns that duplicate until the target closes or the host is destroyed. The
//! embedder may close its original after attachment. If it keeps the original, it must reserve
//! the write side for the provider while the target is live. Attach each connected stream once.
//!
//! Each message is a JSON array containing the channel and ordered argument array, followed by
//! one newline. Sends use the socket's configured blocking mode and never wait for a reply. A
//! write error retires the duplicate. The peer should discard an incomplete trailing frame.
//! The provider is available only on Unix targets.

#![cfg(unix)]

use std::io::{self, Write};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd, RawFd};
use std::os::unix::net::UnixStream;
use std::sync::{Arc, Mutex, OnceLock, Weak};

use flight_host::ProviderRef;
use flight_ipc::contract::{
    HostIpcTargetedSendCapability, IpcArguments, create_host_ipc_targeted_send_capability,
    send_ipc_message_to,
};
use serde_json::Value;

pub struct UnixIpcHost {
    provider: ProviderRef,
    targets: Mutex<HostTargets>,
    capability: HostIpcTargetedSendCapability<SendRequest>,
}

pub struct UnixIpcTarget {
    provider: ProviderRef,
    stream: Mutex<Option<UnixStream>>,
}

#[derive(Default)]
struct HostTargets {
    closed: bool,
    endpoints: Vec<Weak<UnixIpcTarget>>,
}

// The IPC contract reports no result. Carry the write outcome on this one synchronous request
// while retaining the exact provider-issued target. Parallel sends share no result cell.
struct SendRequest {
    target: Arc<UnixIpcTarget>,
    outcome: OnceLock<io::Result<()>>,
}

/// Closes the target's duplicate. The embedder's original socket descriptor is left open.
pub fn close_unix_ipc_target(target: &UnixIpcTarget) -> bool {
    target
        .stream
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .take()
        .is_some()
}

/// Creates a distinct provider with no sockets.
pub fn create_unix_ipc_host() -> UnixIpcHost {
    let provider: ProviderRef = Arc::new(());
    let send_provider = provider.clone();
    let capability = create_host_ipc_targeted_send_capability(Arc::new(
        move |request: &SendRequest, channel, arguments| {
            let outcome = write_message(&send_provider, &request.target, channel, arguments);
            let _ = request.outcome.set(outcome);
        },
    ));
    UnixIpcHost {
        provider,
        targets: Mutex::default(),
        capability,
    }
}

/// Closes all issued targets and prevents further attachments. Returns whether the host was live.
pub fn destroy_unix_ipc_host(host: &UnixIpcHost) -> bool {
    let endpoints = {
        let mut targets = host
            .targets
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if targets.closed {
            return false;
        }
        targets.closed = true;
        std::mem::take(&mut targets.endpoints)
    };
    for endpoint in endpoints.into_iter().filter_map(|target| target.upgrade()) {
        close_unix_ipc_target(&endpoint);
    }
    true
}

impl Drop for UnixIpcHost {
    fn drop(&mut self) {
        destroy_unix_ipc_host(self);
    }
}

/// Duplicates a connected Unix stream descriptor. The caller retains its original descriptor.
pub fn duplicate_unix_ipc_target(
    host: &UnixIpcHost,
    descriptor: RawFd,
) -> io::Result<Arc<UnixIpcTarget>> {
    // SAFETY: F_DUPFD_CLOEXEC takes an integer argument and rejects invalid descriptors.
    let duplicate = unsafe { libc::fcntl(descriptor, libc::F_DUPFD_CLOEXEC, 0) };
    if duplicate < 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: successful F_DUPFD_CLOEXEC returns an independently owned descriptor.
    let duplicate = unsafe { OwnedFd::from_raw_fd(duplicate) };
    let stream = connected_unix_stream(duplicate)?;
    let mut targets = host
        .targets
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if targets.closed {
        return Err(io::ErrorKind::NotConnected.into());
    }
    let target = Arc::new(UnixIpcTarget {
        provider: host.provider.clone(),
        stream: Mutex::new(Some(stream)),
    });
    targets.endpoints.retain(|endpoint| endpoint.strong_count() != 0);
    targets.endpoints.push(Arc::downgrade(&target));
    Ok(target)
}

/// Sends ordered JSON arguments through the target's issuing provider.
pub fn send_unix_ipc_message_to(
    host: &UnixIpcHost,
    target: &Arc<UnixIpcTarget>,
    channel: &str,
    arguments: IpcArguments,
) -> io::Result<()> {
    let request = SendRequest {
        target: target.clone(),
        outcome: OnceLock::new(),
    };
    send_ipc_message_to(&host.capability, &request, channel, arguments);
    request
        .outcome
        .into_inner()
        .expect("the synchronous Unix IPC provider records the write")
}

fn connected_unix_stream(descriptor: OwnedFd) -> io::Result<UnixStream> {
    let fd = descriptor.as_raw_fd();
    let mut socket_type: libc::c_int = 0;
    let mut type_len = std::mem::size_of_val(&socket_type) as libc::socklen_t;
    // SAFETY: both outputs live for the call and type_len gives the buffer size.
    if unsafe {
        libc::getsockopt(
            fd,
            libc::SOL_SOCKET,
            libc::SO_TYPE,
            std::ptr::from_mut(&mut socket_type).cast(),
            &mut type_len,
        )
    } != 0
    {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: a zeroed sockaddr_storage is valid scratch storage for the kernel to fill.
    let mut peer: libc::sockaddr_storage = unsafe { std::mem::zeroed() };
    let mut peer_len = std::mem::size_of_val(&peer) as libc::socklen_t;
    // SAFETY: both outputs live for the call and peer_len gives the buffer size.
    if unsafe { libc::getpeername(fd, std::ptr::from_mut(&mut peer).cast(), &mut peer_len) } != 0 {
        return Err(io::Error::last_os_error());
    }
    if socket_type != libc::SOCK_STREAM || i32::from(peer.ss_family) != libc::AF_UNIX {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    Ok(UnixStream::from(descriptor))
}

fn write_message(
    provider: &ProviderRef,
    target: &UnixIpcTarget,
    channel: &str,
    arguments: IpcArguments,
) -> io::Result<()> {
    if !Arc::ptr_eq(provider, &target.provider) {
        return Err(io::ErrorKind::PermissionDenied.into());
    }
    let values = arguments
        .into_iter()
        .map(|argument| match argument {
            None => Ok(Value::Null),
            Some(value) => value
                .downcast::<Value>()
                .map(|value| *value)
                .map_err(|_| io::ErrorKind::InvalidInput),
        })
        .collect::<Result<Vec<_>, _>>()?;
    let mut frame = serde_json::to_vec(&(channel, values)).map_err(io::Error::other)?;
    frame.push(b'\n');
    let mut socket = target
        .stream
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let stream = socket.as_mut().ok_or(io::ErrorKind::NotConnected)?;
    let result = stream.write_all(&frame);
    if result.is_err() {
        socket.take();
    }
    result
}
