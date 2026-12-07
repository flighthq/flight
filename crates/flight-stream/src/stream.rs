use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::task::{Context, Poll, Wake, Waker};

use flight_entity::{FlightError, FlightErrorKind, Uint8Array, Unknown};
use futures::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

/// One result modeled as an asynchronous operation failure (D10/D15).
// flight-lint: allow(contract-vocabulary) D15/D10: an IO rejection at the vocabulary stream boundary needs an explicit FlightError arm
pub type StreamResult<T> = Result<T, FlightError>;

/// A TS Promise stored in a field (D20). Cloneable and executor-neutral: every clone observes the
/// same result, and the underlying operation runs once. Use `Ref<T>`/`Arc<T>` as the output when
/// the value itself is not `Clone`. Returned promises stay `async fn`, not this type.
///
/// Waiting clones are woken only after the shared state's lock is released, and the operation is
/// polled outside it, so an executor that polls a woken task on the waking thread can poll this
/// future again from inside that wake. A wake the operation gives itself while being polled
/// reschedules its waiters instead of polling it again inline, so a yield inside it stays a yield.
pub struct SharedFuture<T> {
    inner: Arc<SharedFutureInner<T>>,
    // This clone's slot in the waiter table, distinct per clone.
    key: usize,
}

/// An asynchronous source of byte chunks (D20; TS `AsyncIterable<Readonly<Uint8Array>>`). Each item
/// is one logical chunk, so chunk boundaries survive; an `Err` is the iterator's rejection, carried
/// with its original identity. Polling to `None` is the end of iteration.
// flight-lint: allow(contract-vocabulary) D20: futures::Stream is the implementation behind the ByteChunkStream vocabulary row
pub type ByteChunkStream =
    Pin<Box<dyn futures::Stream<Item = Result<Box<Uint8Array>, Unknown>> + Send>>;

/// A writable sink's abort operation (TS `UnderlyingSink.abort(reason)`), supplied at construction.
/// It receives the abort reason unchanged: `None` is an omitted (undefined) reason, `Some(None)` an
/// explicit null, and `Some(Some(value))` the caller's shared value. Its rejection is returned with
/// its original identity.
// flight-lint: allow(contract-vocabulary) D15/D20: the sink abort is a Promise-returning callback whose rejection is an arbitrary Unknown
pub type WritableStreamAbortHook = Arc<
    dyn Fn(Option<Unknown>) -> Pin<Box<dyn Future<Output = Result<(), Unknown>> + Send>>
        + Send
        + Sync,
>;

/// A byte stream read from a host provider (D20; TS `ReadableStream<Uint8Array>`). Ownership is
/// the lock: an exclusive borrow reads, the caller's buffer is the BYOB view, and pull polling is
/// backpressure. Dropping the stream is cancellation; the source Exposes no separate close.
pub struct ReadableStream {
    inner: Box<dyn AsyncRead + Send + Unpin>,
}

/// A byte stream written to a host provider (D20; TS `WritableStream<Uint8Array>`). Ownership is
/// the lock: an exclusive borrow writes and closes, partial writes are the pull backpressure
/// signal, and dropping the stream is abort.
pub struct WritableStream {
    inner: Box<dyn AsyncWrite + Send + Unpin>,
    abort: Option<WritableStreamAbortHook>,
}

// flight-lint: allow(contract-vocabulary) D20: futures-io AsyncRead is the implementation type at the flight-stream construction boundary; the IR name is ReadableStream
pub fn create_readable_stream(reader: Box<dyn AsyncRead + Send + Unpin>) -> ReadableStream {
    return ReadableStream { inner: reader };
}

pub fn create_shared_future<T: Clone>(
    future: Pin<Box<dyn Future<Output = T> + Send>>,
) -> SharedFuture<T> {
    let inner = Arc::new(SharedFutureInner {
        state: Mutex::new(SharedFutureState {
            future: Some(future),
            output: None,
            polling: false,
        }),
        waiters: Arc::new(SharedFutureWaiters {
            next_key: AtomicUsize::new(1),
            table: Mutex::new(SharedFutureWaiterTable {
                notified: false,
                polling: false,
                wakers: HashMap::new(),
            }),
        }),
    });
    return SharedFuture { inner, key: 0 };
}

// flight-lint: allow(contract-vocabulary) D20: futures-io AsyncWrite is the implementation type at the flight-stream construction boundary; the IR name is WritableStream
pub fn create_writable_stream(writer: Box<dyn AsyncWrite + Send + Unpin>) -> WritableStream {
    return WritableStream {
        inner: writer,
        abort: None,
    };
}

/// A writable stream whose sink also supplies an abort operation (TS `UnderlyingSink.abort`).
// flight-lint: allow(contract-vocabulary) D20: futures-io AsyncWrite is the implementation type at the flight-stream construction boundary; the IR name is WritableStream
pub fn create_writable_stream_with_abort(
    writer: Box<dyn AsyncWrite + Send + Unpin>,
    abort: WritableStreamAbortHook,
) -> WritableStream {
    return WritableStream {
        inner: writer,
        abort: Some(abort),
    };
}

/// Aborts the writable end (TS writer `abort(reason)`), consuming the stream. A stream built with an
/// abort hook hands the hook the reason unchanged and returns its result once it settles, then drops
/// the writer; a stream without one is aborted by dropping it, as before, and succeeds.
pub async fn abort_writable_stream(
    stream: WritableStream,
    reason: Option<Unknown>,
) -> Result<(), Unknown> {
    let WritableStream { inner, abort } = stream;
    let result = match abort {
        Some(abort) => abort(reason).await,
        None => Ok(()),
    };
    drop(inner);
    return result;
}

/// Closes the writable end (TS writer `close`). The source exposes no separate readable close.
pub async fn close_writable_stream(stream: &mut WritableStream) -> StreamResult<()> {
    return match stream.inner.close().await {
        Ok(()) => Ok(()),
        Err(error) => Err(to_flight_error(error)),
    };
}

/// Waits for pending bytes in a native sink to reach its underlying transport.
// flight-lint: allow(conform-extra) Native AsyncWrite sinks expose flush separately from accepting bytes.
pub async fn flush_writable_stream(stream: &mut WritableStream) -> StreamResult<()> {
    return stream.inner.flush().await.map_err(to_flight_error);
}

/// Reads into the caller's buffer (D9b out-first; BYOB). `Ok(0)` is end of stream; a partial
/// count means the provider has more to pull.
pub async fn read_readable_stream(
    out: &mut Uint8Array,
    stream: &mut ReadableStream,
) -> StreamResult<usize> {
    return match stream.inner.read(out).await {
        Ok(count) => Ok(count),
        Err(error) => Err(to_flight_error(error)),
    };
}

fn to_flight_error(error: std::io::Error) -> FlightError {
    return FlightError {
        kind: FlightErrorKind::Error,
        message: error.to_string(),
    };
}

/// Writes a chunk (D9 borrowed input). A count below the chunk length is the provider's pull
/// backpressure signal; callers write the remainder on the next pull.
pub async fn write_writable_stream(
    stream: &mut WritableStream,
    data: &Uint8Array,
) -> StreamResult<usize> {
    return match stream.inner.write(data).await {
        Ok(count) => Ok(count),
        Err(error) => Err(to_flight_error(error)),
    };
}

impl<T> SharedFuture<T> {
    /// Whether `self` and `other` are clones of the same shared operation.
    pub fn ptr_eq(&self, other: &Self) -> bool {
        return Arc::ptr_eq(&self.inner, &other.inner);
    }
}

impl<T> std::fmt::Debug for SharedFuture<T> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        return formatter
            .debug_struct("SharedFuture")
            .finish_non_exhaustive();
    }
}

impl<T> Clone for SharedFuture<T> {
    fn clone(&self) -> Self {
        let key = self.inner.waiters.next_key.fetch_add(1, Ordering::Relaxed);
        return SharedFuture {
            inner: Arc::clone(&self.inner),
            key,
        };
    }
}

impl<T> Drop for SharedFuture<T> {
    fn drop(&mut self) {
        self.inner.waiters.lock().wakers.remove(&self.key);
    }
}

impl<T: Clone> Future for SharedFuture<T> {
    type Output = T;

    fn poll(self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<T> {
        let this = self.get_mut();
        let waiters = &this.inner.waiters;
        let mut state = this.inner.lock_state();
        if let Some(output) = &state.output {
            return Poll::Ready(output.clone());
        }
        waiters
            .lock()
            .wakers
            .insert(this.key, context.waker().clone());
        if state.polling {
            // The clone already polling the operation wakes this one when it settles.
            return Poll::Pending;
        }
        let Some(mut future) = state.future.take() else {
            return Poll::Pending;
        };
        state.polling = true;
        drop(state);
        let notifier = Waker::from(Arc::clone(waiters));
        {
            let mut table = waiters.lock();
            table.notified = false;
            table.polling = true;
        }
        let poll = future.as_mut().poll(&mut Context::from_waker(&notifier));
        let mut state = this.inner.lock_state();
        match poll {
            Poll::Ready(output) => {
                state.output = Some(output.clone());
                state.polling = false;
                drop(state);
                {
                    // This clone returns the output itself; only the others need waking.
                    let mut table = waiters.lock();
                    table.polling = false;
                    table.wakers.remove(&this.key);
                }
                waiters.wake_all();
                return Poll::Ready(output);
            }
            Poll::Pending => {
                state.future = Some(future);
                state.polling = false;
                drop(state);
                let notified = {
                    let mut table = waiters.lock();
                    table.polling = false;
                    table.wakers.insert(this.key, context.waker().clone());
                    std::mem::replace(&mut table.notified, false)
                };
                if notified {
                    // The operation woke itself while being polled. Its waiters, this clone
                    // included, are rescheduled rather than polled again here, so a yield in the
                    // operation stays a yield to the executor.
                    waiters.wake_all();
                }
                return Poll::Pending;
            }
        }
    }
}

struct SharedFutureInner<T> {
    state: Mutex<SharedFutureState<T>>,
    waiters: Arc<SharedFutureWaiters>,
}

impl<T> SharedFutureInner<T> {
    fn lock_state(&self) -> std::sync::MutexGuard<'_, SharedFutureState<T>> {
        return self.state.lock().unwrap_or_else(PoisonError::into_inner);
    }
}

struct SharedFutureState<T> {
    future: Option<Pin<Box<dyn Future<Output = T> + Send>>>,
    output: Option<T>,
    polling: bool,
}

// The waiting clones' wakers, apart from the output so the waker the operation sees needs no bound
// on it. Wakers are taken under the lock and woken after it is released.
struct SharedFutureWaiters {
    next_key: AtomicUsize,
    table: Mutex<SharedFutureWaiterTable>,
}

impl SharedFutureWaiters {
    fn lock(&self) -> std::sync::MutexGuard<'_, SharedFutureWaiterTable> {
        return self.table.lock().unwrap_or_else(PoisonError::into_inner);
    }

    fn wake_all(&self) {
        let wakers: Vec<Waker> = self.lock().wakers.drain().map(|(_, waker)| waker).collect();
        for waker in wakers {
            waker.wake();
        }
    }
}

impl Wake for SharedFutureWaiters {
    fn wake(self: Arc<Self>) {
        self.wake_by_ref();
    }

    fn wake_by_ref(self: &Arc<Self>) {
        {
            let mut table = self.lock();
            if table.polling {
                // The polling clone delivers this wake once it has stored the operation back.
                table.notified = true;
                return;
            }
        }
        self.wake_all();
    }
}

struct SharedFutureWaiterTable {
    // Set by a wake of the operation that arrives while a clone is polling it; that clone wakes the
    // waiters after it releases the shared state, so the wake is neither lost nor delivered inside
    // the poll.
    notified: bool,
    // Whether a clone is polling the operation right now.
    polling: bool,
    wakers: HashMap<usize, Waker>,
}
