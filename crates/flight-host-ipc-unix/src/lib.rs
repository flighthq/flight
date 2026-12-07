//! Process messages on connected Unix-domain stream sockets.
//!
//! The embedder supplies each connection. The provider duplicates the descriptor with
//! close-on-exec and owns that duplicate until the target closes or the host is destroyed. The
//! embedder may close its original after attachment. If it keeps the original, it must reserve
//! writes for the provider while the target is live. If it polls that target, it must also reserve
//! reads for the provider. Attach each connected stream once.
//!
//! Each message is a JSON array containing the channel and ordered argument array, followed by
//! one newline. Sends use the socket's configured blocking mode and never wait for a reply. A
//! write error retires the duplicate. The peer should discard an incomplete trailing frame.
//!
//! Register through `get_unix_ipc_message_capability` and call `poll_unix_ipc_message` for each
//! target to deliver incoming messages. Each poll dispatches at most one frame on the caller's
//! thread. Subscriptions match the exact channel across targets issued by that host. The provider
//! is available only on Unix targets.
//!
//! `duplicate_unix_ipc_invoke_target` opts a new connection into v1 invoke framing. Both ends must
//! agree out of band before either sends tagged traffic. Message-only attachments use the same
//! `[channel, args]` frames as before. Invoke targets also understand `["invoke", id, channel,
//! args]` and `["reply", id, succeeded, value]`, with decimal-string IDs and `[kind, message]` as
//! the rejection value. Drive the pump even while waiting for asynchronous handler completion.

#![cfg(unix)]

use std::io::{self, Write};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd, RawFd};
use std::os::unix::net::UnixStream;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock, TryLockError, Weak};

use flight_entity::contract::{FlightError, FlightErrorKind};
use flight_host::ProviderRef;
use flight_ipc::contract::{
    HostIpcHandleCapability, HostIpcInvokeCapability, HostIpcMessageCapability,
    HostIpcSendCapability, HostIpcTargetedSendCapability, IpcArguments, IpcInvokeFuture,
    IpcInvokeResult, create_host_ipc_targeted_send_capability, send_ipc_message_to,
};

mod invoke;
mod receive;
mod wire;

use invoke::{
    InvokeEndpoint, InvokeHandlers, create_handle_capability, disconnected, handler_panic,
};
use receive::{Connection, Subscriptions, create_message_capability, read_frame};
use wire::{WireFrame, encode_reply, from_json_arguments, into_json_arguments};

pub struct UnixIpcHost {
    provider: ProviderRef,
    targets: Mutex<HostTargets>,
    capability: HostIpcTargetedSendCapability<SendRequest>,
    message: HostIpcMessageCapability,
    subscriptions: Arc<Subscriptions>,
    handle: HostIpcHandleCapability,
    handlers: Arc<InvokeHandlers>,
    dispatch: AtomicBool,
}

pub struct UnixIpcTarget {
    provider: ProviderRef,
    connection: Mutex<Option<Connection>>,
    send: HostIpcSendCapability,
    invoke: Option<InvokeTarget>,
}

struct InvokeTarget {
    capability: HostIpcInvokeCapability,
    endpoint: Arc<InvokeEndpoint>,
}

struct DispatchPermit<'a>(&'a AtomicBool);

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
    let socket = target
        .connection
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .take();
    let was_open = socket.is_some();
    drop(socket);
    if let Some(invoke) = &target.invoke {
        invoke.endpoint.close();
    }
    was_open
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
    let subscriptions = Arc::new(Subscriptions::new());
    let handlers = Arc::new(InvokeHandlers::new());
    UnixIpcHost {
        provider,
        targets: Mutex::default(),
        capability,
        message: create_message_capability(&subscriptions),
        subscriptions,
        handle: create_handle_capability(&handlers),
        handlers,
        dispatch: AtomicBool::default(),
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
    host.subscriptions.close();
    host.handlers.close();
    true
}

/// Duplicates a connected Unix stream with the invoke v1 protocol enabled. Both ends must agree
/// on this mode before sending tagged frames. The caller retains its original descriptor.
pub fn duplicate_unix_ipc_invoke_target(
    host: &UnixIpcHost,
    descriptor: RawFd,
) -> io::Result<Arc<UnixIpcTarget>> {
    duplicate_target(host, descriptor, true)
}

/// Duplicates a connected Unix stream descriptor. The caller retains its original descriptor.
pub fn duplicate_unix_ipc_target(
    host: &UnixIpcHost,
    descriptor: RawFd,
) -> io::Result<Arc<UnixIpcTarget>> {
    duplicate_target(host, descriptor, false)
}

/// Borrows the host's channel handler registry. Registering again replaces the previous handler
/// for that channel while preserving requests it already accepted.
pub fn get_unix_ipc_handle_capability(host: &UnixIpcHost) -> &HostIpcHandleCapability {
    &host.handle
}

/// Borrows the invoke capability bound to this endpoint when attached in invoke mode.
pub fn get_unix_ipc_invoke_capability(target: &UnixIpcTarget) -> Option<&HostIpcInvokeCapability> {
    target.invoke.as_ref().map(|invoke| &invoke.capability)
}

/// Borrows the host's message subscription capability for all of its connected targets.
/// A registration after host destruction has no effect.
pub fn get_unix_ipc_message_capability(host: &UnixIpcHost) -> &HostIpcMessageCapability {
    &host.message
}

/// Borrows a fire-and-forget sender bound to this endpoint. Clones do not keep the connection
/// alive. Like `send_ipc_message`, it reports no delivery status.
pub fn get_unix_ipc_send_capability(target: &UnixIpcTarget) -> &HostIpcSendCapability {
    &target.send
}

/// Reads one newline-delimited message from this target and dispatches it to the host's listeners
/// for its channel. Returns `Ok(false)` when no complete message is ready or another call is
/// already polling this host. The caller can retry without changing the socket's blocking mode.
/// Callbacks run on this thread and may register, unregister, send, or close the host or target.
/// EOF, malformed frames and frames larger than 1 MiB retire the duplicate and return an error.
/// Invoke targets also advance pending handlers, including when the read has no complete frame.
/// A reply follows the socket's configured write behavior. Sending a reply counts as progress.
pub fn poll_unix_ipc_message(host: &UnixIpcHost, target: &UnixIpcTarget) -> io::Result<bool> {
    if !Arc::ptr_eq(&host.provider, &target.provider) {
        return Err(io::ErrorKind::PermissionDenied.into());
    }
    // Serialize dispatch on a host without blocking a poll from inside one of its callbacks.
    if host.dispatch.swap(true, Ordering::Acquire) {
        return Ok(false);
    }
    let _dispatch = DispatchPermit(&host.dispatch);
    let frame = {
        let mut connection = match target.connection.try_lock() {
            Ok(connection) => connection,
            Err(TryLockError::WouldBlock) => return Ok(false),
            Err(TryLockError::Poisoned(error)) => error.into_inner(),
        };
        let socket = connection.as_mut().ok_or(io::ErrorKind::NotConnected)?;
        let result = read_frame(socket, target.invoke.is_some());
        if result.is_err() {
            connection.take();
        }
        result
    };
    let result = (|| {
        let frame = frame?;
        let received = frame.is_some();
        if let Some(frame) = frame {
            dispatch_frame(host, target, frame)?;
        }
        let replied = match &target.invoke {
            Some(invoke) => invoke
                .endpoint
                .poll_handlers(|id, result| write_reply(target, id, result))?,
            None => false,
        };
        Ok(received || replied)
    })();
    if result.is_err() {
        close_unix_ipc_target(target);
    }
    result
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

fn dispatch_frame(host: &UnixIpcHost, target: &UnixIpcTarget, frame: WireFrame) -> io::Result<()> {
    match frame {
        WireFrame::Message(channel, arguments) => {
            host.subscriptions
                .dispatch(&channel, &from_json_arguments(arguments));
        }
        WireFrame::Reply(id, result) => {
            let invoke = target.invoke.as_ref().ok_or(io::ErrorKind::InvalidData)?;
            invoke.endpoint.complete(id, result);
        }
        WireFrame::Invoke(id, channel, arguments) => {
            let invoke = target.invoke.as_ref().ok_or(io::ErrorKind::InvalidData)?;
            if !invoke.endpoint.accept_request(id)? {
                return write_reply(
                    target,
                    id,
                    Err(FlightError {
                        kind: FlightErrorKind::Error,
                        message: "Unix IPC pending handler limit reached".to_string(),
                    }),
                );
            }
            let Some(handler) = host.handlers.get(&channel) else {
                return write_reply(
                    target,
                    id,
                    Err(FlightError {
                        kind: FlightErrorKind::NotSupportedError,
                        message: "Unix IPC channel has no invoke handler".to_string(),
                    }),
                );
            };
            let arguments = from_json_arguments(arguments);
            match catch_unwind(AssertUnwindSafe(|| handler(&arguments))) {
                Ok(future) => invoke.endpoint.add_handler(id, future),
                Err(payload) => write_reply(target, id, Err(handler_panic(payload)))?,
            }
        }
    }
    Ok(())
}

fn duplicate_target(
    host: &UnixIpcHost,
    descriptor: RawFd,
    invoke_enabled: bool,
) -> io::Result<Arc<UnixIpcTarget>> {
    // SAFETY: F_DUPFD_CLOEXEC takes an integer argument and rejects invalid descriptors.
    let duplicate = unsafe { libc::fcntl(descriptor, libc::F_DUPFD_CLOEXEC, 0) };
    if duplicate < 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: successful F_DUPFD_CLOEXEC returns an independently owned descriptor.
    let duplicate = unsafe { OwnedFd::from_raw_fd(duplicate) };
    let stream = connected_unix_stream(duplicate)?;
    let mut targets = host.targets.lock().unwrap();
    if targets.closed {
        return Err(io::ErrorKind::NotConnected.into());
    }
    let target = Arc::new_cyclic(|target: &Weak<UnixIpcTarget>| {
        let invoke = invoke_enabled.then(|| {
            let target = target.clone();
            InvokeTarget {
                endpoint: Arc::new(InvokeEndpoint::new()),
                capability: HostIpcInvokeCapability {
                    invoke: Arc::new(move |channel, arguments| -> IpcInvokeFuture {
                        let target = target.clone();
                        Box::pin(async move {
                            let request = {
                                let target = target.upgrade().ok_or_else(disconnected)?;
                                start_invoke(&target, &channel, arguments)?
                            };
                            request.await
                        })
                    }),
                },
            }
        });
        let target = target.clone();
        UnixIpcTarget {
            provider: host.provider.clone(),
            connection: Mutex::new(Some(Connection::new(stream))),
            send: HostIpcSendCapability {
                send: Arc::new(move |channel, arguments| {
                    if let Some(target) = target.upgrade() {
                        let _ = write_message(&target.provider, &target, channel, arguments);
                    }
                }),
            },
            invoke,
        }
    });
    targets
        .endpoints
        .retain(|target| target.strong_count() != 0);
    targets.endpoints.push(Arc::downgrade(&target));
    Ok(target)
}

fn start_invoke(
    target: &UnixIpcTarget,
    channel: &str,
    arguments: IpcArguments,
) -> Result<IpcInvokeFuture, FlightError> {
    let arguments = into_json_arguments(arguments).map_err(|_| FlightError {
        kind: FlightErrorKind::TypeError,
        message: "Unix IPC invoke arguments must be JSON".to_string(),
    })?;
    let invoke = target.invoke.as_ref().ok_or_else(disconnected)?;
    let (request, result) = {
        let mut connection = target.connection.lock().unwrap();
        let socket = connection.as_mut().ok_or_else(disconnected)?;
        let (frame, request) = invoke.endpoint.prepare(channel, arguments)?;
        let result = socket.stream.write_all(&frame);
        if result.is_err() {
            connection.take();
        }
        (request, result)
    };
    if result.is_err() {
        invoke.endpoint.close();
    }
    Ok(request)
}

fn write_frame(target: &UnixIpcTarget, frame: &[u8]) -> io::Result<()> {
    let result = {
        let mut connection = target.connection.lock().unwrap();
        let socket = connection.as_mut().ok_or(io::ErrorKind::NotConnected)?;
        let result = socket.stream.write_all(frame);
        if result.is_err() {
            connection.take();
        }
        result
    };
    if result.is_err()
        && let Some(invoke) = &target.invoke
    {
        invoke.endpoint.close();
    }
    result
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
    let values = into_json_arguments(arguments)?;
    let mut frame = serde_json::to_vec(&(channel, values)).map_err(io::Error::other)?;
    frame.push(b'\n');
    write_frame(target, &frame)
}

fn write_reply(target: &UnixIpcTarget, id: u64, result: IpcInvokeResult) -> io::Result<()> {
    write_frame(target, &encode_reply(id, result)?)
}

impl Drop for DispatchPermit<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

impl Drop for UnixIpcHost {
    fn drop(&mut self) {
        destroy_unix_ipc_host(self);
    }
}

impl Drop for UnixIpcTarget {
    fn drop(&mut self) {
        close_unix_ipc_target(self);
    }
}
