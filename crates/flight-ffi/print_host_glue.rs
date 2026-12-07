// A C host can supply a print callback using the same capability the portable job consumes.
#[doc = "flight-ffi contract|Creates an owned print capability. The callback borrows a read-only PrintJob for the call and returns a FlightPrintJobStatus value. It may read the job through the flight_get_print_job_* accessors. Calls are synchronous and may overlap. A NULL callback returns NULL without retaining ctx; otherwise release_fn runs once when the last SDK clone drops. Release the returned handle with flight_free_host_print_capability."]
#[doc = "flight-ffi ownership|owned-return|flight_free_host_print_capability|flight_sdk::HostPrintCapability"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_print_capability_with_callback(
    callback_fn: Option<extern "C" fn(*mut std::ffi::c_void, *const flight_sdk::PrintJob) -> u32>,
    ctx: *mut std::ffi::c_void,
    release_fn: Option<extern "C" fn(*mut std::ffi::c_void)>,
) -> *mut flight_sdk::HostPrintCapability {
    let Some(callback_fn) = callback_fn else {
        return std::ptr::null_mut();
    };
    let callback = FfiSignalCallbackRelease {
        ctx: ctx.expose_provenance(),
        release: release_fn,
    };
    let submit = std::sync::Arc::new(move |job: &flight_sdk::PrintJob| {
        match callback_fn(callback.ctx(), std::ptr::from_ref(job)) {
            0 => flight_sdk::PrintJobStatus::InvalidJob,
            1 => flight_sdk::PrintJobStatus::Submitted,
            2 => flight_sdk::PrintJobStatus::CapabilityUnavailable,
            _ => flight_sdk::PrintJobStatus::Failed,
        }
    });
    return Box::into_raw(Box::new(flight_sdk::HostPrintCapability {
        provider: std::sync::Arc::new(()),
        submit_print_job: submit,
    }));
}

#[doc = "flight-ffi contract|Releases an owned print capability returned by flight_create_print_capability_with_callback. NULL is a no-op."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_host_print_capability(ptr: *mut flight_sdk::HostPrintCapability) {
    if !ptr.is_null() {
        unsafe { drop(Box::from_raw(ptr)); }
    }
}
