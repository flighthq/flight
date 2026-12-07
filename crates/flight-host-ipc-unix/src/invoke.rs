use std::collections::BTreeMap;
use std::io;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{Arc, Mutex, Weak};
use std::task::{Context, Poll, Waker};

use flight_entity::contract::{FlightError, FlightErrorKind};
use flight_ipc::contract::{
    HostIpcHandleCapability, IpcInvokeFuture, IpcInvokeHandler, IpcInvokeResult,
};
use futures_channel::oneshot;
use serde_json::Value;

use crate::wire::{encode_invoke, from_json_value};

const MAX_PENDING_REQUESTS: usize = 64;

pub(crate) struct InvokeEndpoint(Mutex<Option<EndpointState>>);

pub(crate) struct InvokeHandlers(Mutex<Option<BTreeMap<String, Arc<Registration>>>>);

struct Registration(IpcInvokeHandler);

#[derive(Default)]
struct EndpointState {
    next_id: u64,
    last_request: u64,
    incoming: Vec<(u64, IpcInvokeFuture)>,
    outgoing: BTreeMap<u64, oneshot::Sender<IpcInvokeResult>>,
}

struct PendingRequest {
    endpoint: Weak<InvokeEndpoint>,
    id: u64,
}

pub(crate) fn create_handle_capability(handlers: &Arc<InvokeHandlers>) -> HostIpcHandleCapability {
    let handlers = Arc::downgrade(handlers);
    HostIpcHandleCapability {
        handle: Arc::new(move |channel, handler| {
            let Some(handlers) = handlers.upgrade() else {
                return Arc::new(|| {});
            };
            let registration = Arc::new(Registration(handler));
            let old = {
                let mut by_channel = handlers.0.lock().unwrap();
                let Some(by_channel) = by_channel.as_mut() else {
                    return Arc::new(|| {});
                };
                by_channel.insert(channel.clone(), registration.clone())
            };
            drop(old);
            let handlers = Arc::downgrade(&handlers);
            let registration = Arc::downgrade(&registration);
            Arc::new(move || {
                if let Some(handlers) = handlers.upgrade() {
                    let removed = {
                        let mut by_channel = handlers.0.lock().unwrap();
                        let Some(by_channel) = by_channel.as_mut() else {
                            return;
                        };
                        if by_channel
                            .get(&channel)
                            .is_some_and(|entry| Arc::as_ptr(entry) == registration.as_ptr())
                        {
                            by_channel.remove(&channel)
                        } else {
                            None
                        }
                    };
                    drop(removed);
                }
            })
        }),
    }
}

pub(crate) fn disconnected() -> FlightError {
    FlightError {
        kind: FlightErrorKind::NotReadableError,
        message: "Unix IPC endpoint closed".to_string(),
    }
}

pub(crate) fn handler_panic(payload: Box<dyn std::any::Any + Send>) -> FlightError {
    match payload.downcast::<FlightError>() {
        Ok(error) => *error,
        Err(_) => FlightError {
            kind: FlightErrorKind::Error,
            message: "Unix IPC handler panicked".to_string(),
        },
    }
}

impl InvokeEndpoint {
    pub(crate) fn new() -> Self {
        Self(Mutex::new(Some(EndpointState::default())))
    }

    pub(crate) fn accept_request(&self, id: u64) -> io::Result<bool> {
        let mut state = self.0.lock().unwrap();
        let state = state.as_mut().ok_or(io::ErrorKind::NotConnected)?;
        if id <= state.last_request {
            return Err(io::ErrorKind::InvalidData.into());
        }
        state.last_request = id;
        Ok(state.incoming.len() < MAX_PENDING_REQUESTS)
    }

    pub(crate) fn add_handler(&self, id: u64, future: IpcInvokeFuture) {
        let mut state = self.0.lock().unwrap();
        if let Some(state) = state.as_mut() {
            state.incoming.push((id, future));
        }
    }

    pub(crate) fn close(&self) {
        let state = self.0.lock().unwrap().take();
        if let Some(state) = state {
            drop(state.incoming);
            for sender in state.outgoing.into_values() {
                let _ = sender.send(Err(disconnected()));
            }
        }
    }

    pub(crate) fn complete(&self, id: u64, result: Result<Value, FlightError>) {
        let sender = self
            .0
            .lock()
            .unwrap()
            .as_mut()
            .and_then(|state| state.outgoing.remove(&id));
        if let Some(sender) = sender {
            let _ = sender.send(result.map(from_json_value));
        }
    }

    // Only the host's serial dispatch caller polls handlers. Transfer the futures out of the
    // state before polling so a handler can close its endpoint or complete another request.
    pub(crate) fn poll_handlers(
        &self,
        mut reply: impl FnMut(u64, IpcInvokeResult) -> io::Result<()>,
    ) -> io::Result<bool> {
        let incoming = self
            .0
            .lock()
            .unwrap()
            .as_mut()
            .map(|state| std::mem::take(&mut state.incoming))
            .unwrap_or_default();
        let mut pending = Vec::new();
        let mut wrote_reply = false;
        let mut context = Context::from_waker(Waker::noop());
        for (id, mut future) in incoming {
            if self.0.lock().unwrap().is_none() {
                break;
            }
            let result = match catch_unwind(AssertUnwindSafe(|| future.as_mut().poll(&mut context)))
            {
                Ok(Poll::Pending) => {
                    pending.push((id, future));
                    continue;
                }
                Ok(Poll::Ready(result)) => result,
                Err(payload) => Err(handler_panic(payload)),
            };
            if self.0.lock().unwrap().is_none() {
                break;
            }
            reply(id, result)?;
            wrote_reply = true;
        }
        if let Some(state) = self.0.lock().unwrap().as_mut() {
            state.incoming = std::mem::take(&mut pending);
        }
        Ok(wrote_reply)
    }

    // Called under the socket writer lock so ID allocation and writes have the same order.
    pub(crate) fn prepare(
        self: &Arc<Self>,
        channel: &str,
        arguments: Vec<Value>,
    ) -> Result<(Vec<u8>, IpcInvokeFuture), FlightError> {
        let mut state = self.0.lock().unwrap();
        let state = state.as_mut().ok_or_else(disconnected)?;
        if state.outgoing.len() >= MAX_PENDING_REQUESTS {
            return Err(FlightError {
                kind: FlightErrorKind::Error,
                message: "Unix IPC pending invoke limit reached".to_string(),
            });
        }
        let id = state.next_id.checked_add(1).ok_or_else(|| FlightError {
            kind: FlightErrorKind::RangeError,
            message: "Unix IPC invoke ID exhausted".to_string(),
        })?;
        let frame = encode_invoke(id, channel, arguments).map_err(|error| FlightError {
            kind: FlightErrorKind::RangeError,
            message: error.to_string(),
        })?;
        state.next_id = id;
        let (sender, receiver) = oneshot::channel();
        state.outgoing.insert(id, sender);
        let pending = PendingRequest {
            endpoint: Arc::downgrade(self),
            id,
        };
        let request = Box::pin(async move {
            let _pending = pending;
            receiver.await.unwrap_or_else(|_| Err(disconnected()))
        });
        Ok((frame, request))
    }
}

impl InvokeHandlers {
    pub(crate) fn new() -> Self {
        Self(Mutex::new(Some(BTreeMap::new())))
    }

    pub(crate) fn close(&self) {
        let handlers = self.0.lock().unwrap().take();
        drop(handlers);
    }

    pub(crate) fn get(&self, channel: &str) -> Option<IpcInvokeHandler> {
        self.0
            .lock()
            .unwrap()
            .as_ref()?
            .get(channel)
            .map(|handler| handler.0.clone())
    }
}

impl Drop for PendingRequest {
    fn drop(&mut self) {
        if let Some(endpoint) = self.endpoint.upgrade() {
            let sender = endpoint
                .0
                .lock()
                .unwrap()
                .as_mut()
                .and_then(|state| state.outgoing.remove(&self.id));
            drop(sender);
        }
    }
}
