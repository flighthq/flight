use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, RwLock};

use super::*;

#[derive(Default)]
struct Completion {
    calls: usize,
    error: Option<String>,
    value: u32,
}

extern "C" fn record_attach(ctx: *mut std::ffi::c_void, value: u32, error: *mut std::ffi::c_char) {
    record(ctx, value, error);
}

extern "C" fn record_install(
    ctx: *mut std::ffi::c_void,
    outcome: *mut flight_sdk::AppUpdateInstallOutcome,
    error: *mut std::ffi::c_char,
) {
    let value = if outcome.is_null() {
        u32::MAX
    } else {
        let reason = unsafe { flight_get_app_update_install_outcome_reason(outcome) };
        unsafe { flight_free_app_update_install_outcome(outcome) };
        reason
    };
    record(ctx, value, error);
}

extern "C" fn record_check(
    ctx: *mut std::ffi::c_void,
    outcome: *mut flight_sdk::AppUpdateCheckOutcome,
    error: *mut std::ffi::c_char,
) {
    assert!(error.is_null());
    unsafe { *(ctx as *mut *mut flight_sdk::AppUpdateCheckOutcome) = outcome };
}

fn record(ctx: *mut std::ffi::c_void, value: u32, error: *mut std::ffi::c_char) {
    let completion = unsafe { &*(ctx as *const Mutex<Completion>) };
    let mut completion = completion.lock().unwrap();
    completion.calls += 1;
    completion.value = value;
    completion.error = (!error.is_null()).then(|| {
        let text = unsafe { std::ffi::CStr::from_ptr(error) }
            .to_string_lossy()
            .into_owned();
        unsafe { flight_free_string(error) };
        text
    });
}

#[test]
fn c_lends_its_keyboard_to_attach_and_detaches_the_written_subscription() {
    let released = Arc::new(AtomicBool::new(false));
    let unsubscribe_released = released.clone();
    let change = flight_sdk::HostSoftKeyboardChangeCapability {
        subscribe: Arc::new(move |_listener| {
            let released = unsubscribe_released.clone();
            return Box::pin(async move {
                Ok(flight_sdk::SoftKeyboardChangeSubscription {
                    result: flight_sdk::SoftKeyboardAttachResult::Ok,
                    unsubscribe: Some(Arc::new(move || released.store(true, Ordering::SeqCst))),
                })
            });
        }),
    };
    let info = flight_sdk::HostSoftKeyboardInfoCapability {
        get_info: Arc::new(|_info| {}),
    };
    let keyboard = unsafe { flight_create_soft_keyboard() };
    let completion = Mutex::new(Completion::default());
    let ctx = std::ptr::from_ref(&completion) as *mut std::ffi::c_void;

    unsafe { flight_attach_soft_keyboard(&change, &info, keyboard, Some(record_attach), ctx) };
    {
        let completion = completion.lock().unwrap();
        assert_eq!(completion.calls, 1);
        assert_eq!(completion.error, None);
        assert_eq!(
            completion.value,
            flight_sdk::SoftKeyboardAttachResult::Ok as u32
        );
    }
    assert!(!released.load(Ordering::SeqCst));
    unsafe { flight_detach_soft_keyboard(keyboard) };
    assert!(released.load(Ordering::SeqCst));

    unsafe {
        flight_attach_soft_keyboard(
            &change,
            &info,
            std::ptr::null_mut(),
            Some(record_attach),
            ctx,
        )
    };
    {
        let completion = completion.lock().unwrap();
        assert_eq!(completion.calls, 2);
        assert!(completion.error.is_some());
    }
    unsafe { flight_free_soft_keyboard(keyboard) };
}

#[test]
fn c_installs_the_update_lent_from_its_check_outcome_but_not_a_copy() {
    let installs = Arc::new(Mutex::new(0usize));
    let counted = installs.clone();
    let command: flight_sdk::Ref<flight_sdk::HostUpdaterCommandCapability> =
        Arc::new(RwLock::new(flight_sdk::HostUpdaterCommandCapability {
            check: Arc::new(|| {
                return Box::pin(async {
                    Ok(flight_sdk::AppUpdateCheckOutcome::Downloaded(
                        flight_sdk::AppUpdateCheckOutcomeDownloaded {
                            update: flight_sdk::create_downloaded_update(),
                        },
                    ))
                });
            }),
            destroy: Arc::new(|| {}),
            install: Arc::new(move |_update| {
                *counted.lock().unwrap() += 1;
                return Box::pin(async {
                    Ok(flight_sdk::AppUpdateInstallOutcome {
                        reason: flight_sdk::AppUpdateInstallReason::Ok,
                    })
                });
            }),
        }));
    let command_ptr = std::ptr::from_ref(&command) as *const std::ffi::c_void;
    let mut outcome: *mut flight_sdk::AppUpdateCheckOutcome = std::ptr::null_mut();
    unsafe {
        flight_check_for_app_update(
            command_ptr,
            Some(record_check),
            std::ptr::from_mut(&mut outcome) as *mut std::ffi::c_void,
        )
    };
    assert!(!outcome.is_null());
    let completion = Mutex::new(Completion::default());
    let ctx = std::ptr::from_ref(&completion) as *mut std::ffi::c_void;

    let copy = unsafe { flight_get_app_update_check_outcome_downloaded(outcome) };
    let copy_update = unsafe { std::ptr::from_mut(&mut (*copy).update) };
    unsafe {
        flight_install_downloaded_update(command_ptr, copy_update, Some(record_install), ctx)
    };
    {
        let completion = completion.lock().unwrap();
        assert_eq!(completion.calls, 1);
        assert!(completion.error.is_some());
    }
    assert_eq!(*installs.lock().unwrap(), 0);
    unsafe { flight_free_app_update_check_outcome_downloaded(copy) };

    let update = unsafe { flight_get_app_update_check_outcome_downloaded_update(outcome) };
    assert!(!update.is_null());
    unsafe { flight_install_downloaded_update(command_ptr, update, Some(record_install), ctx) };
    {
        let completion = completion.lock().unwrap();
        assert_eq!(completion.calls, 2);
        assert_eq!(completion.error, None);
        assert_eq!(
            completion.value,
            flight_sdk::AppUpdateInstallReason::Ok as u32
        );
    }
    assert_eq!(*installs.lock().unwrap(), 1);

    assert!(
        unsafe { flight_get_app_update_check_outcome_downloaded_update(std::ptr::null_mut()) }
            .is_null()
    );
    unsafe { flight_free_app_update_check_outcome(outcome) };
}
