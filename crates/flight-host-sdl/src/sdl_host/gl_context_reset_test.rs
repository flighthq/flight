use super::*;

unsafe extern "system" fn no_reset() -> u32 {
    return 0;
}

unsafe extern "system" fn guilty_reset() -> u32 {
    return 0x8253;
}

#[test]
fn classifies_the_optional_graphics_reset_entry_point() {
    assert!(!sdl_gl_context_is_reset(None));
    assert!(!sdl_gl_context_is_reset(Some(no_reset)));
    assert!(sdl_gl_context_is_reset(Some(guilty_reset)));
}

#[test]
fn reports_context_loss_to_each_active_subscriber_once() {
    let calls = Arc::new(AtomicUsize::new(0));
    let listener_calls = calls.clone();
    let active = Arc::new(GlSubscription {
        active: AtomicBool::new(true),
        lost: Arc::new(move || {
            listener_calls.fetch_add(1, Ordering::AcqRel);
        }),
        restored: Arc::new(|| {}),
    });
    let inactive = Arc::new(GlSubscription {
        active: AtomicBool::new(false),
        lost: Arc::new(|| panic!("inactive loss subscriber must not run")),
        restored: Arc::new(|| {}),
    });
    let lost = AtomicBool::new(false);
    let subscriptions = Mutex::new(vec![active, inactive]);

    notify_gl_context_lost_subscribers(&lost, &subscriptions);
    notify_gl_context_lost_subscribers(&lost, &subscriptions);

    assert!(lost.load(Ordering::Acquire));
    assert_eq!(calls.load(Ordering::Acquire), 1);
}

#[test]
fn reports_restoration_to_each_active_subscriber_once_per_loss() {
    let calls = Arc::new(AtomicUsize::new(0));
    let listener_calls = calls.clone();
    let active = Arc::new(GlSubscription {
        active: AtomicBool::new(true),
        lost: Arc::new(|| {}),
        restored: Arc::new(move || {
            listener_calls.fetch_add(1, Ordering::AcqRel);
        }),
    });
    let inactive = Arc::new(GlSubscription {
        active: AtomicBool::new(false),
        lost: Arc::new(|| {}),
        restored: Arc::new(|| panic!("inactive restore subscriber must not run")),
    });
    let lost = AtomicBool::new(false);
    let subscriptions = Mutex::new(vec![active, inactive]);

    // Nothing was lost, so nothing is restored.
    notify_gl_context_restored_subscribers(&lost, &subscriptions);
    assert_eq!(calls.load(Ordering::Acquire), 0);

    notify_gl_context_lost_subscribers(&lost, &subscriptions);
    notify_gl_context_restored_subscribers(&lost, &subscriptions);
    notify_gl_context_restored_subscribers(&lost, &subscriptions);
    assert!(!lost.load(Ordering::Acquire));
    assert_eq!(calls.load(Ordering::Acquire), 1);

    // A second loss is reported and restored afresh.
    notify_gl_context_lost_subscribers(&lost, &subscriptions);
    assert!(lost.load(Ordering::Acquire));
    notify_gl_context_restored_subscribers(&lost, &subscriptions);
    assert_eq!(calls.load(Ordering::Acquire), 2);
}

#[test]
fn requires_a_live_lose_context_strategy_even_when_egl_accepts_the_request() {
    for strategy in [0, 0x8261] {
        assert_eq!(
            select_reset_status_function((4, 5), |_| false, |_| strategy),
            None
        );
    }
    assert_eq!(
        select_reset_status_function((3, 3), |_| false, |_| panic!("unsupported query")),
        None
    );
    let lose = |parameter| {
        assert_eq!(parameter, 0x8256);
        return 0x8252;
    };
    assert_eq!(
        select_reset_status_function((4, 5), |_| false, lose),
        Some("glGetGraphicsResetStatus")
    );
    assert_eq!(
        select_reset_status_function((3, 3), |name| name == c"GL_ARB_robustness", lose),
        Some("glGetGraphicsResetStatusARB")
    );
    assert_eq!(
        select_reset_status_function((3, 3), |name| name == c"GL_KHR_robustness", lose),
        Some("glGetGraphicsResetStatus")
    );
}
