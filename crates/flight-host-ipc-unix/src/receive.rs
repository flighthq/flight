use std::collections::BTreeMap;
use std::io;
use std::os::fd::AsRawFd;
use std::os::unix::net::UnixStream;
use std::sync::{Arc, Mutex};

use flight_ipc::contract::{
    HostIpcMessageCapability, IpcArguments, IpcMessageListener, IpcUnsubscribe,
};
use serde_json::Value;

const MAX_FRAME_BYTES: usize = 1024 * 1024;

pub(crate) struct Connection {
    pub(crate) stream: UnixStream,
    incoming: Vec<u8>,
}

struct Subscription {
    listener: IpcMessageListener,
}

type Channels = BTreeMap<String, Vec<Arc<Subscription>>>;

pub(crate) struct Subscriptions {
    channels: Mutex<Option<Channels>>,
}

pub(crate) fn create_message_capability(
    subscriptions: &Arc<Subscriptions>,
) -> HostIpcMessageCapability {
    let subscriptions = Arc::downgrade(subscriptions);
    HostIpcMessageCapability {
        subscribe: Arc::new(move |channel, listener| {
            let Some(subscriptions) = subscriptions.upgrade() else {
                return Arc::new(|| {});
            };
            subscribe(&subscriptions, channel, listener)
        }),
    }
}

// Read only through the first complete frame. A single recv can bring bytes for the next poll.
pub(crate) fn read_message(connection: &mut Connection) -> io::Result<Option<(String, Vec<Value>)>> {
    let mut chunk = [0_u8; 8192];
    let mut scanned = 0;
    loop {
        if let Some(newline) = connection.incoming[scanned..]
            .iter()
            .position(|byte| *byte == b'\n')
        {
            let end = scanned + newline;
            if end > MAX_FRAME_BYTES {
                return Err(io::ErrorKind::InvalidData.into());
            }
            let message = serde_json::from_slice(&connection.incoming[..end])
                .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
            drop(connection.incoming.drain(..=end));
            return Ok(Some(message));
        }
        scanned = connection.incoming.len();
        if scanned > MAX_FRAME_BYTES {
            return Err(io::ErrorKind::InvalidData.into());
        }
        // SAFETY: the stream owns the descriptor and the buffer is writable for its full length.
        // MSG_DONTWAIT applies only to this call, including when the descriptor was duplicated.
        let bytes = unsafe {
            libc::recv(
                connection.stream.as_raw_fd(),
                chunk.as_mut_ptr().cast(),
                chunk.len(),
                libc::MSG_DONTWAIT,
            )
        };
        if bytes == 0 {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
        if bytes < 0 {
            let error = io::Error::last_os_error();
            return match error.kind() {
                io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted => Ok(None),
                _ => Err(error),
            };
        }
        connection.incoming.extend_from_slice(&chunk[..bytes as usize]);
    }
}

fn subscribe(
    subscriptions: &Arc<Subscriptions>,
    channel: String,
    listener: IpcMessageListener,
) -> IpcUnsubscribe {
    let subscription = Arc::new(Subscription { listener });
    {
        let mut channels = subscriptions.channels.lock().unwrap();
        let Some(channels) = channels.as_mut() else {
            return Arc::new(|| {});
        };
        channels
            .entry(channel.clone())
            .or_default()
            .push(subscription.clone());
    }
    let subscriptions = Arc::downgrade(subscriptions);
    let subscription = Arc::downgrade(&subscription);
    Arc::new(move || {
        if let Some(subscriptions) = subscriptions.upgrade() {
            let removed = {
                let mut channels = subscriptions.channels.lock().unwrap();
                let Some(channels) = channels.as_mut() else {
                    return;
                };
                let Some(listeners) = channels.get_mut(&channel) else {
                    return;
                };
                let removed = listeners
                    .iter()
                    .position(|entry| Arc::as_ptr(entry) == subscription.as_ptr())
                    .map(|index| listeners.remove(index));
                if listeners.is_empty() {
                    channels.remove(&channel);
                }
                removed
            };
            // Releasing a C callback can reenter registration. Do it outside the lock.
            drop(removed);
        }
    })
}

impl Connection {
    pub(crate) fn new(stream: UnixStream) -> Self {
        Self {
            stream,
            incoming: Vec::new(),
        }
    }
}

impl Subscriptions {
    pub(crate) fn new() -> Self {
        Self {
            channels: Mutex::new(Some(BTreeMap::new())),
        }
    }

    pub(crate) fn close(&self) {
        let channels = self.channels.lock().unwrap().take();
        drop(channels);
    }

    pub(crate) fn dispatch(&self, channel: &str, arguments: &IpcArguments) {
        // Hold only weak registrations in the snapshot. Unregistering a pending listener from
        // another callback drops its registration before the dispatch reaches it.
        let listeners: Vec<_> = self
            .channels
            .lock()
            .unwrap()
            .as_ref()
            .and_then(|channels| channels.get(channel))
            .map(|listeners| listeners.iter().map(Arc::downgrade).collect())
            .unwrap_or_default();
        for subscription in listeners.into_iter().filter_map(|listener| listener.upgrade()) {
            (subscription.listener)(arguments);
        }
    }
}
