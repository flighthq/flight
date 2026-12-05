//! A log transport implemented by C, the line destination a file log sink owns.
//!
//! C fills an operations record one operation at a time, the file dialog handle shape: write runs
//! synchronously and returns an outcome code; flush and destroy each receive an owned completion C
//! settles exactly once, during the call or later on any thread, which resolves the SDK future the
//! sink awaits. Each operation's context is released once, when the transport and every share of
//! the operation drop. The record moves into a transport handle that `create_file_log_sink` takes.

pub const SOURCE: &str = r#"// The settled outcome, and the waker of the transport future awaiting it.
pub struct FfiLogTransportCompletion<T> {
    slot: std::sync::Arc<std::sync::Mutex<(Option<Result<T, String>>, Option<std::task::Waker>)>>,
}
pub type FfiLogTransportFlushCompletion = FfiLogTransportCompletion<flight_sdk::LogTransportFlushOutcome>;
pub type FfiLogTransportDestroyCompletion = FfiLogTransportCompletion<flight_sdk::LogTransportDestroyOutcome>;
struct FfiLogTransportFuture<T> {
    slot: std::sync::Arc<std::sync::Mutex<(Option<Result<T, String>>, Option<std::task::Waker>)>>,
}
impl<T> std::future::Future for FfiLogTransportFuture<T> {
    type Output = Result<T, flight_sdk::entity::contract::FlightError>;
    fn poll(self: std::pin::Pin<&mut Self>, cx: &mut std::task::Context<'_>) -> std::task::Poll<Self::Output> {
        let mut slot = self.slot.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        match slot.0.take() {
            Some(Ok(value)) => std::task::Poll::Ready(Ok(value)),
            Some(Err(message)) => std::task::Poll::Ready(Err(flight_sdk::entity::contract::FlightError {
                kind: flight_sdk::entity::contract::FlightErrorKind::Error,
                message,
            })),
            None => {
                slot.1 = Some(cx.waker().clone());
                std::task::Poll::Pending
            }
        }
    }
}
fn ffi_log_transport_completion<T>() -> (*mut FfiLogTransportCompletion<T>, FfiLogTransportFuture<T>) {
    let slot = std::sync::Arc::new(std::sync::Mutex::new((None, None)));
    let completion = Box::into_raw(Box::new(FfiLogTransportCompletion { slot: slot.clone() }));
    (completion, FfiLogTransportFuture { slot })
}
fn ffi_settle_log_transport<T>(completion: *mut FfiLogTransportCompletion<T>, outcome: Result<T, String>) {
    let completion = unsafe { Box::from_raw(completion) };
    let waker = {
        let mut slot = completion.slot.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        slot.0 = Some(outcome);
        slot.1.take()
    };
    if let Some(waker) = waker {
        waker.wake();
    }
}
type FfiLogTransportWrite = std::sync::Arc<dyn Fn(String) -> flight_sdk::LogTransportWriteOutcome + Send + Sync>;
type FfiLogTransportFlush = std::sync::Arc<dyn Fn() -> FfiLogTransportFuture<flight_sdk::LogTransportFlushOutcome> + Send + Sync>;
type FfiLogTransportDestroy = std::sync::Arc<dyn Fn() -> FfiLogTransportFuture<flight_sdk::LogTransportDestroyOutcome> + Send + Sync>;
/// The operations C supplies; an omitted operation reports OperationFailed.
#[derive(Default)]
pub struct FfiLogTransportOperations {
    write: Option<FfiLogTransportWrite>,
    flush: Option<FfiLogTransportFlush>,
    destroy: Option<FfiLogTransportDestroy>,
}
struct FfiLogTransport {
    runtime: flight_sdk::EntityRuntimeSlot,
    operations: FfiLogTransportOperations,
}
impl flight_sdk::Entity for FfiLogTransport {
    fn entity_runtime(&self) -> &flight_sdk::EntityRuntimeSlot {
        &self.runtime
    }
    fn entity_runtime_mut(&mut self) -> &mut flight_sdk::EntityRuntimeSlot {
        &mut self.runtime
    }
}
impl flight_sdk::LogTransport for FfiLogTransport {
    fn write(&self, line: String) -> flight_sdk::LogTransportWriteOutcome {
        match &self.operations.write {
            Some(write) => write(line),
            None => flight_sdk::LogTransportWriteOutcome::OperationFailed { message: "log transport has no write operation".to_string() },
        }
    }
    fn flush(&self) -> flight_sdk::LogTransportFuture<'_, flight_sdk::LogTransportFlushOutcome> {
        match &self.operations.flush {
            Some(flush) => Box::pin(flush()),
            None => Box::pin(async { Ok(flight_sdk::LogTransportFlushOutcome::OperationFailed { message: "log transport has no flush operation".to_string() }) }),
        }
    }
    fn destroy(&self) -> flight_sdk::LogTransportFuture<'_, flight_sdk::LogTransportDestroyOutcome> {
        match &self.operations.destroy {
            Some(destroy) => Box::pin(destroy()),
            None => Box::pin(async { Ok(flight_sdk::LogTransportDestroyOutcome::OperationFailed { message: "log transport has no destroy operation".to_string() }) }),
        }
    }
}
#[doc = "flight-ffi contract|Creates caller-owned log transport operations with every operation omitted (an omitted operation reports OperationFailed). Supply operations with the flight_set_log_transport_operations_* setters, then pass the record to flight_create_log_transport, which takes ownership, or release it with flight_free_log_transport_operations."]
#[doc = "flight-ffi ownership|owned-return|flight_free_log_transport_operations|FfiLogTransportOperations"]
#[unsafe(no_mangle)]
pub extern "C" fn flight_create_log_transport_operations() -> *mut FfiLogTransportOperations {
    Box::into_raw(Box::new(FfiLogTransportOperations::default()))
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_log_transport_operations(operations: *mut FfiLogTransportOperations) {
    if !operations.is_null() {
        unsafe { drop(Box::from_raw(operations)); }
    }
}
#[doc = "flight-ffi contract|Supplies the write operation, replacing and releasing any earlier one. Each accepted log line calls write_fn synchronously with op_ctx and the line's UTF-8 bytes (not NUL-terminated, valid for that call only), and its return is the outcome: 0 accepted, 1 backpressure (retry_after_ms, NaN for none, is read from *retry_after_ms), 2 destroyed, any other value a failed write. NULL operations or write_fn returns false without calling op_release. Otherwise op_release(op_ctx) (nullable) runs exactly once, when the transport and every share of the operation drop."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_log_transport_operations_write(operations: *mut FfiLogTransportOperations, write_fn: Option<extern "C" fn(*mut std::ffi::c_void, *const u8, usize, *mut f64) -> u32>, op_ctx: *mut std::ffi::c_void, op_release: Option<extern "C" fn(*mut std::ffi::c_void)>) -> bool {
    let Some(operations) = (unsafe { operations.as_mut() }) else { return false; };
    let Some(write_fn) = write_fn else { return false; };
    let guard = std::sync::Arc::new(FfiSignalCallbackRelease { ctx: op_ctx as usize, release: op_release });
    operations.write = Some(std::sync::Arc::new(move |line: String| {
        let mut retry_after_ms = f64::NAN;
        match write_fn(guard.ctx(), line.as_ptr(), line.len(), &mut retry_after_ms) {
            0 => flight_sdk::LogTransportWriteOutcome::Accepted,
            1 => flight_sdk::LogTransportWriteOutcome::Backpressure { retry_after_ms: (!retry_after_ms.is_nan()).then_some(retry_after_ms) },
            2 => flight_sdk::LogTransportWriteOutcome::Destroyed,
            _ => flight_sdk::LogTransportWriteOutcome::OperationFailed { message: "log transport write failed".to_string() },
        }
    }));
    true
}
#[doc = "flight-ffi contract|Supplies the flush operation, replacing and releasing any earlier one. Each flush calls flush_fn synchronously with op_ctx and an owned completion, which must be passed to exactly one of flight_complete_log_transport_flush, flight_fail_log_transport_flush and flight_free_log_transport_flush_completion, during the call or later on any thread, without blocking on it. NULL operations or flush_fn returns false without calling op_release. Otherwise op_release(op_ctx) (nullable) runs exactly once, when the transport and every share of the operation drop."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_log_transport_operations_flush(operations: *mut FfiLogTransportOperations, flush_fn: Option<extern "C" fn(*mut std::ffi::c_void, *mut FfiLogTransportFlushCompletion)>, op_ctx: *mut std::ffi::c_void, op_release: Option<extern "C" fn(*mut std::ffi::c_void)>) -> bool {
    let Some(operations) = (unsafe { operations.as_mut() }) else { return false; };
    let Some(flush_fn) = flush_fn else { return false; };
    let guard = std::sync::Arc::new(FfiSignalCallbackRelease { ctx: op_ctx as usize, release: op_release });
    operations.flush = Some(std::sync::Arc::new(move || {
        let (completion, future) = ffi_log_transport_completion();
        flush_fn(guard.ctx(), completion);
        future
    }));
    true
}
#[doc = "flight-ffi contract|Supplies the destroy operation, replacing and releasing any earlier one. Each destroy calls destroy_fn synchronously with op_ctx and an owned completion, which must be passed to exactly one of flight_complete_log_transport_destroy, flight_fail_log_transport_destroy and flight_free_log_transport_destroy_completion, during the call or later on any thread, without blocking on it. NULL operations or destroy_fn returns false without calling op_release. Otherwise op_release(op_ctx) (nullable) runs exactly once, when the transport and every share of the operation drop."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_log_transport_operations_destroy(operations: *mut FfiLogTransportOperations, destroy_fn: Option<extern "C" fn(*mut std::ffi::c_void, *mut FfiLogTransportDestroyCompletion)>, op_ctx: *mut std::ffi::c_void, op_release: Option<extern "C" fn(*mut std::ffi::c_void)>) -> bool {
    let Some(operations) = (unsafe { operations.as_mut() }) else { return false; };
    let Some(destroy_fn) = destroy_fn else { return false; };
    let guard = std::sync::Arc::new(FfiSignalCallbackRelease { ctx: op_ctx as usize, release: op_release });
    operations.destroy = Some(std::sync::Arc::new(move || {
        let (completion, future) = ffi_log_transport_completion();
        destroy_fn(guard.ctx(), completion);
        future
    }));
    true
}
#[doc = "flight-ffi contract|Settles a flush completion as drained to delivery, a LogTransportDeliveryBoundary discriminant, and consumes it. A NULL completion or unknown delivery returns false and consumes nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_complete_log_transport_flush(completion: *mut FfiLogTransportFlushCompletion, delivery: u32) -> bool {
    if completion.is_null() { return false; }
    let Some(delivery) = ffi_enum_from_u32!(delivery, [flight_sdk::LogTransportDeliveryBoundary::DurableStorage, flight_sdk::LogTransportDeliveryBoundary::OperatingSystem, flight_sdk::LogTransportDeliveryBoundary::ProcessBuffer, flight_sdk::LogTransportDeliveryBoundary::RemoteAcknowledged]) else { return false; };
    ffi_settle_log_transport(completion, Ok(flight_sdk::LogTransportFlushOutcome::Drained { delivery }));
    true
}
#[doc = "flight-ffi contract|Settles a flush completion as a failed flush with a copy of message (NULL or invalid UTF-8 uses a generic message), and consumes it. A NULL completion returns false."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_fail_log_transport_flush(completion: *mut FfiLogTransportFlushCompletion, message: *const std::ffi::c_char) -> bool {
    if completion.is_null() { return false; }
    let message = unsafe { ffi_c_str(message) }.unwrap_or("log transport flush failed").to_string();
    ffi_settle_log_transport(completion, Ok(flight_sdk::LogTransportFlushOutcome::OperationFailed { message }));
    true
}
#[doc = "flight-ffi contract|Abandons a flush completion: the flush rejects, and the completion is consumed. NULL is ignored."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_log_transport_flush_completion(completion: *mut FfiLogTransportFlushCompletion) {
    if completion.is_null() { return; }
    ffi_settle_log_transport(completion, Err("log transport flush abandoned".to_string()));
}
#[doc = "flight-ffi contract|Settles a destroy completion as destroyed now, or as already destroyed when already_destroyed is true, and consumes it. A NULL completion returns false."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_complete_log_transport_destroy(completion: *mut FfiLogTransportDestroyCompletion, already_destroyed: bool) -> bool {
    if completion.is_null() { return false; }
    let outcome = if already_destroyed { flight_sdk::LogTransportDestroyOutcome::AlreadyDestroyed } else { flight_sdk::LogTransportDestroyOutcome::Destroyed };
    ffi_settle_log_transport(completion, Ok(outcome));
    true
}
#[doc = "flight-ffi contract|Settles a destroy completion as a failed teardown with a copy of message (NULL or invalid UTF-8 uses a generic message), and consumes it. A NULL completion returns false."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_fail_log_transport_destroy(completion: *mut FfiLogTransportDestroyCompletion, message: *const std::ffi::c_char) -> bool {
    if completion.is_null() { return false; }
    let message = unsafe { ffi_c_str(message) }.unwrap_or("log transport destroy failed").to_string();
    ffi_settle_log_transport(completion, Ok(flight_sdk::LogTransportDestroyOutcome::OperationFailed { message }));
    true
}
#[doc = "flight-ffi contract|Abandons a destroy completion: the destroy rejects, and the completion is consumed. NULL is ignored."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_log_transport_destroy_completion(completion: *mut FfiLogTransportDestroyCompletion) {
    if completion.is_null() { return; }
    ffi_settle_log_transport(completion, Err("log transport destroy abandoned".to_string()));
}
#[doc = "ffi-param operations: ownership transferred; do not use or free after call"]
#[doc = "flight-ffi contract|Moves operations into a caller-owned log transport for flight_create_file_log_sink, which takes ownership of the transport. NULL returns NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_log_transport|Box<dyn flight_sdk::LogTransport>"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_log_transport(operations: *mut FfiLogTransportOperations) -> *mut Box<dyn flight_sdk::LogTransport> {
    if operations.is_null() { return std::ptr::null_mut(); }
    let operations = unsafe { *Box::from_raw(operations) };
    let transport: Box<dyn flight_sdk::LogTransport> = Box::new(FfiLogTransport { runtime: flight_sdk::EntityRuntimeSlot::default(), operations });
    Box::into_raw(Box::new(transport))
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_log_transport(transport: *mut Box<dyn flight_sdk::LogTransport>) {
    if !transport.is_null() {
        unsafe { drop(Box::from_raw(transport)); }
    }
}
"#;
