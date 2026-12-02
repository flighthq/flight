use std::sync::{Arc, Mutex};

use flight_signals::{
    Signal, SignalConnectOptions, clear_signal, connect_signal, create_signal, disconnect_signal,
    emit_signal, get_signal_slot_count, has_signal_slots, retain_signal,
};

#[test]
fn retain_signal_shares_the_owner_emit_cell_and_slot_data() {
    let mut owner: Signal<i32> = create_signal();
    flight_entity::set_entity_uid(&mut owner, "owner".to_string());

    let mut retained = retain_signal(&owner);

    assert!(Arc::ptr_eq(&retained.emit, &owner.emit));
    assert!(Arc::ptr_eq(&retained.data, &owner.data));
    assert!(!flight_entity::has_entity_runtime(&retained));
    assert_ne!(flight_entity::get_entity_uid(&mut retained), "owner");
}

#[test]
fn retained_alias_observes_owner_emitter_install_and_teardown() {
    let owner: Signal<i32> = create_signal();
    let retained = retain_signal(&owner);
    let seen = Arc::new(Mutex::new(Vec::new()));
    let output = seen.clone();

    connect_signal(
        &owner,
        Arc::new(move |value| output.lock().unwrap().push(*value)),
        None,
    );
    emit_signal(&retained, &7);

    clear_signal(&owner);
    assert!(!has_signal_slots(&retained));
    emit_signal(&retained, &8);

    assert_eq!(*seen.lock().unwrap(), [7]);
}

#[test]
fn retained_alias_observes_owner_custom_emitter_replacement() {
    let owner: Signal<i32> = create_signal();
    let retained = retain_signal(&owner);
    let seen = Arc::new(Mutex::new(Vec::new()));
    let output = seen.clone();

    *owner.emit.write().unwrap() =
        Arc::new(move |value| output.lock().unwrap().push(*value));
    emit_signal(&retained, &11);

    assert_eq!(*seen.lock().unwrap(), [11]);
}

#[test]
fn signal_slot_count_tracks_connect_disconnect_and_once_dispatch() {
    let signal: Signal<()> = create_signal();
    let repeating = connect_signal(&signal, Arc::new(|_| {}), None);
    let during_once = Arc::new(Mutex::new(None));
    let observed = during_once.clone();
    let callback_signal = retain_signal(&signal);
    connect_signal(
        &signal,
        Arc::new(move |_| {
            *observed.lock().unwrap() = Some(get_signal_slot_count(&callback_signal));
        }),
        Some(&SignalConnectOptions {
            priority: Some(1),
            once: Some(true),
        }),
    );

    assert_eq!(get_signal_slot_count(&signal), 2);
    emit_signal(&signal, &());
    assert_eq!(*during_once.lock().unwrap(), Some(1));
    assert_eq!(get_signal_slot_count(&signal), 1);

    disconnect_signal(&signal, repeating);
    assert_eq!(get_signal_slot_count(&signal), 0);
}
