// A notification entity crosses C as its one shared `Ref`: an async operation started through the C
// entry points owns its own reference, so it settles on the same live entity after the caller has
// released its handle. No native host provides notification capabilities yet, so the provider here
// is a Rust capability whose operations stay pending until the test settles them.

use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};

use super::*;

// A provider operation that stays pending until `settle` stores its value.
struct Gate<T> {
    slot: Arc<Mutex<(Option<T>, Option<Waker>)>>,
}

impl<T> Gate<T> {
    fn new() -> (Self, Arc<Mutex<(Option<T>, Option<Waker>)>>) {
        let slot = Arc::new(Mutex::new((None, None)));
        return (Gate { slot: slot.clone() }, slot);
    }
}

impl<T: Unpin> Future for Gate<T> {
    type Output = T;

    fn poll(self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<T> {
        let mut slot = self.slot.lock().unwrap();
        if let Some(value) = slot.0.take() {
            return Poll::Ready(value);
        }
        slot.1 = Some(context.waker().clone());
        return Poll::Pending;
    }
}

fn settle<T>(slot: &Arc<Mutex<(Option<T>, Option<Waker>)>>, value: T) {
    let waker = {
        let mut slot = slot.lock().unwrap();
        slot.0 = Some(value);
        slot.1.take()
    };
    waker.expect("the operation is pending").wake();
}

#[derive(Default)]
struct Completion {
    calls: AtomicUsize,
    reason: Mutex<Option<String>>,
}

extern "C" fn complete_close(
    ctx: *mut std::ffi::c_void,
    value: *mut flight_sdk::NotificationCloseOutcome,
    error: *mut std::ffi::c_char,
) {
    let completion = unsafe { &*(ctx as *const Completion) };
    completion.calls.fetch_add(1, Ordering::SeqCst);
    assert!(error.is_null());
    let outcome = unsafe { Box::from_raw(value) };
    *completion.reason.lock().unwrap() =
        Some(flight_sdk::get_notification_close_reason_string(outcome.reason).to_string());
}

extern "C" fn complete_attach(
    ctx: *mut std::ffi::c_void,
    value: *mut flight_sdk::NotificationSubscriptionAttachOutcome,
    error: *mut std::ffi::c_char,
) {
    let completion = unsafe { &*(ctx as *const Completion) };
    completion.calls.fetch_add(1, Ordering::SeqCst);
    assert!(error.is_null());
    let outcome = unsafe { Box::from_raw(value) };
    *completion.reason.lock().unwrap() = Some(
        flight_sdk::get_notification_subscription_attach_reason_string(outcome.reason).to_string(),
    );
}

#[derive(Default)]
struct Clicks {
    seen: Mutex<Vec<flight_sdk::Ref<flight_sdk::Notification>>>,
}

extern "C" fn record_click(ctx: *mut std::ffi::c_void, payload: *const std::ffi::c_void) {
    let clicks = unsafe { &*(ctx as *const Clicks) };
    let notification = unsafe { &*(payload as *const flight_sdk::Ref<flight_sdk::Notification>) };
    clicks.seen.lock().unwrap().push(notification.clone());
}

#[test]
fn close_settles_on_the_same_notification_after_the_caller_releases_its_handle() {
    let shown = flight_sdk::create_notification_resource();
    let (gate, slot) = Gate::new();
    let gate = Mutex::new(Some(gate));
    let closes = Arc::new(AtomicUsize::new(0));
    let counted = closes.clone();
    flight_sdk::bind_notification_close(
        &shown,
        Arc::new(move || {
            counted.fetch_add(1, Ordering::SeqCst);
            let gate = gate
                .lock()
                .unwrap()
                .take()
                .expect("one close reaches the provider");
            return Box::pin(gate);
        }),
    );
    // The provider delivers the notification; C reads its handle out of the outcome.
    let outcome = Box::into_raw(Box::new(flight_sdk::NotificationDeliveryOutcome {
        reason: flight_sdk::NotificationDeliveryReason::Accepted,
        notification: Some(shown.clone()),
        fields: None,
    }));
    let handle = unsafe { flight_get_notification_delivery_outcome_notification(outcome) };
    unsafe { flight_free_notification_delivery_outcome(outcome) };
    assert!(Arc::ptr_eq(
        unsafe { &*(handle as *const flight_sdk::Ref<flight_sdk::Notification>) },
        &shown
    ));

    let completion = Completion::default();
    unsafe {
        flight_close_notification(
            handle.cast(),
            Some(complete_close),
            &completion as *const Completion as *mut std::ffi::c_void,
        )
    };
    assert_eq!(
        completion.calls.load(Ordering::SeqCst),
        0,
        "the close is pending"
    );

    // The caller releases its only handle while the close is still pending.
    unsafe { flight_free_notification_ref(handle) };
    settle(
        &slot,
        flight_sdk::NotificationCloseOutcome {
            reason: flight_sdk::NotificationCloseReason::Ok,
        },
    );
    assert_eq!(completion.calls.load(Ordering::SeqCst), 1);
    assert_eq!(completion.reason.lock().unwrap().as_deref(), Some("ok"));

    // The close landed on the provider's own notification: it is closed, and only once.
    let mut context = Context::from_waker(Waker::noop());
    let mut again = Box::pin(flight_sdk::close_notification(&shown));
    let Poll::Ready(again) = again.as_mut().poll(&mut context) else {
        panic!("a closed notification answers at once");
    };
    assert_eq!(
        again.reason,
        flight_sdk::NotificationCloseReason::AlreadyClosed
    );
    assert_eq!(closes.load(Ordering::SeqCst), 1);
}

#[test]
fn attach_settles_on_the_same_subscription_after_the_caller_releases_its_handle() {
    let (gate, slot) = Gate::new();
    let gate = Mutex::new(Some(gate));
    let listener: Arc<Mutex<Option<flight_sdk::NotificationClickListener>>> =
        Arc::new(Mutex::new(None));
    let stored = listener.clone();
    let host = flight_sdk::HostNotificationClickCapability {
        attach: Arc::new(move |click: flight_sdk::NotificationClickListener| {
            *stored.lock().unwrap() = Some(click);
            let gate = gate
                .lock()
                .unwrap()
                .take()
                .expect("one attach reaches the provider");
            return Box::pin(gate) as flight_sdk::NotificationEventBackendAttachFuture;
        }),
        provider: Arc::new(()),
    };
    let subscription = unsafe { flight_create_notification_click_subscription() };
    let clicks = Clicks::default();
    let connection = unsafe {
        flight_connect_notification_click_subscription_on_notification_click(
            subscription,
            Some(record_click),
            &clicks as *const Clicks as *mut std::ffi::c_void,
            None,
            0,
            false,
            std::ptr::null(),
        )
    };
    assert!(!connection.is_null());

    let completion = Completion::default();
    unsafe {
        flight_attach_notification_click_subscription(
            &host,
            subscription,
            Some(complete_attach),
            &completion as *const Completion as *mut std::ffi::c_void,
        )
    };
    assert_eq!(
        completion.calls.load(Ordering::SeqCst),
        0,
        "the attach is pending"
    );

    // The caller releases its only subscription handle while the attach is still pending.
    unsafe {
        flight_free_notification_click_subscription_ref(
            subscription as *mut flight_sdk::Ref<flight_sdk::NotificationClickSubscription>,
        )
    };

    // A click the provider reports meanwhile reaches the listener C connected, with the provider's
    // own notification: the pending attach holds the live subscription, not a copy of it.
    let clicked = flight_sdk::create_notification_resource();
    listener.lock().unwrap().as_ref().unwrap()(&clicked);
    {
        let seen = clicks.seen.lock().unwrap();
        assert_eq!(seen.len(), 1);
        assert!(Arc::ptr_eq(&seen[0], &clicked));
    }

    settle(
        &slot,
        flight_sdk::NotificationEventBackendAttachResult {
            reason: flight_sdk::NotificationSubscriptionAttachReason::Ok,
            attachment: None,
            release_failed: None,
        },
    );
    assert_eq!(completion.calls.load(Ordering::SeqCst), 1);
    assert_eq!(completion.reason.lock().unwrap().as_deref(), Some("ok"));
    unsafe { flight_free_signal_connection(connection) };
}
