// flight-lint: allow-file(hidden-state) the fake switch mirrors SDL's process-wide flag per test thread

use std::cell::Cell;

use super::*;

#[test]
fn a_closed_owner_drops_only_its_own_hold() {
    let mut holds = holds();
    let mut first = SdlKeepAwakeState::default();
    let mut second = SdlKeepAwakeState::default();
    let _ = acquire_screen_saver_hold(&mut first, &mut holds, &FAKE);
    let _ = acquire_screen_saver_hold(&mut second, &mut holds, &FAKE);
    close_sdl_keep_awake_state(&mut first);
    assert_eq!(
        release_screen_saver_hold(&mut first, &mut holds, &FAKE),
        PowerKeepAwakeReleaseReason::Ok
    );
    assert_eq!(
        acquire_screen_saver_hold(&mut first, &mut holds, &FAKE),
        PowerKeepAwakeAcquireReason::Unavailable
    );
    assert!(!ENABLED.get());
    let _ = release_screen_saver_hold(&mut second, &mut holds, &FAKE);
    assert!(ENABLED.get());
}

#[test]
fn a_held_screen_saver_restores_only_after_the_last_owner_releases() {
    let mut holds = holds();
    let mut window = SdlKeepAwakeState::default();
    let mut service = SdlKeepAwakeState::default();
    for owner in [&mut window, &mut service] {
        assert_eq!(
            acquire_screen_saver_hold(owner, &mut holds, &FAKE),
            PowerKeepAwakeAcquireReason::Ok
        );
    }
    // A repeated acquire by one owner is not a second hold.
    assert_eq!(
        acquire_screen_saver_hold(&mut window, &mut holds, &FAKE),
        PowerKeepAwakeAcquireReason::Ok
    );
    assert_eq!(holds.count, 2);
    assert!(!ENABLED.get());
    assert_eq!(
        release_screen_saver_hold(&mut window, &mut holds, &FAKE),
        PowerKeepAwakeReleaseReason::Ok
    );
    assert_eq!(
        release_screen_saver_hold(&mut window, &mut holds, &FAKE),
        PowerKeepAwakeReleaseReason::Inactive
    );
    assert!(!ENABLED.get());
    assert!(is_sdl_keep_awake_active(&service));
    assert_eq!(
        release_screen_saver_hold(&mut service, &mut holds, &FAKE),
        PowerKeepAwakeReleaseReason::Ok
    );
    assert!(ENABLED.get());
    assert_eq!(holds.count, 0);
}

#[test]
fn a_refused_disable_takes_no_hold_and_puts_the_switch_back() {
    let mut holds = holds();
    let mut owner = SdlKeepAwakeState::default();
    REFUSE.set(true);
    assert_eq!(
        acquire_screen_saver_hold(&mut owner, &mut holds, &FAKE),
        PowerKeepAwakeAcquireReason::Failed
    );
    assert!(ENABLED.get());
    assert!(!is_sdl_keep_awake_active(&owner));
    assert_eq!(holds.count, 0);
}

#[test]
fn a_refused_restore_keeps_the_hold_and_the_switch_off() {
    let mut holds = holds();
    let mut owner = SdlKeepAwakeState::default();
    let _ = acquire_screen_saver_hold(&mut owner, &mut holds, &FAKE);
    REFUSE.set(true);
    assert_eq!(
        release_screen_saver_hold(&mut owner, &mut holds, &FAKE),
        PowerKeepAwakeReleaseReason::Failed
    );
    assert!(!ENABLED.get());
    assert!(is_sdl_keep_awake_active(&owner));
    REFUSE.set(false);
    assert_eq!(
        release_screen_saver_hold(&mut owner, &mut holds, &FAKE),
        PowerKeepAwakeReleaseReason::Ok
    );
    assert!(ENABLED.get());
}

#[test]
fn an_already_suspended_screen_saver_stays_suspended() {
    let mut holds = holds();
    ENABLED.set(false);
    let mut owner = SdlKeepAwakeState::default();
    let _ = acquire_screen_saver_hold(&mut owner, &mut holds, &FAKE);
    let _ = release_screen_saver_hold(&mut owner, &mut holds, &FAKE);
    assert!(!ENABLED.get());
}

fn fake_disable() -> bool {
    ENABLED.set(false);
    return !REFUSE.get();
}

fn fake_enable() -> bool {
    ENABLED.set(true);
    return !REFUSE.get();
}

fn fake_is_enabled() -> bool {
    return ENABLED.get();
}

fn holds() -> SdlScreenSaverHolds {
    ENABLED.set(true);
    REFUSE.set(false);
    return SdlScreenSaverHolds {
        count: 0,
        restore_enabled: false,
    };
}

const FAKE: SdlScreenSaverSwitch = SdlScreenSaverSwitch {
    disable: fake_disable,
    enable: fake_enable,
    is_enabled: fake_is_enabled,
};

// Mirrors SDL: the switch flips before the driver call, which a test may refuse.
thread_local! {
    static ENABLED: Cell<bool> = const { Cell::new(true) };
    static REFUSE: Cell<bool> = const { Cell::new(false) };
}
