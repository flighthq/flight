//! flight-compiler: rust-only

// Signal teardown under threads: slots must drop after every lock is released, and a once listener
// must run exactly once across concurrent emitters. Threads, barriers and drop hooks have no
// TypeScript meaning, so these stay Rust-only beside each function's portable tests.
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Barrier, Mutex};
use std::thread;

use flight_entity::Ref;
use flight_signals::contract::{
    connect_signal_at_frame_rate_tracked, create_signal_timer_state_ref, initialize_signal,
};
use flight_signals::*;

type TimerRef = Ref<SignalTimerState>;

mod clear_signal {
    use super::*;

    #[test]
    fn drops_cleared_slots_after_releasing_the_data_lock() {
        z_run_within_deadline(|| {
            let signal: Signal<()> = create_signal();
            let probe = signal.clone();
            let dropped = Arc::new(AtomicUsize::new(0));
            let hook_dropped = dropped.clone();
            let hook = z_create_drop_hook(move || {
                assert!(!has_signal_slots(&probe));
                clear_signal(&probe);
                hook_dropped.fetch_add(1, Ordering::SeqCst);
            });
            connect_signal(
                &signal,
                Arc::new(move |_: &()| {
                    let _ = &hook;
                }),
                None,
            );
            clear_signal(&signal);
            assert_eq!(dropped.load(Ordering::SeqCst), 1);
        });
    }
}

mod clear_signal_timeout {
    use super::*;

    #[test]
    fn releases_a_cancelled_callback_after_unlocking_timer_state() {
        let state = timer_state();
        let released = Arc::new(AtomicUsize::new(0));
        let release_count = released.clone();
        let weak_state = Arc::downgrade(&state);
        let hook = z_create_drop_hook(move || {
            let state = weak_state.upgrade().unwrap();
            assert!(state.try_write().is_ok());
            release_count.fetch_add(1, Ordering::SeqCst);
        });
        let id = set_signal_timeout(
            &state,
            10.0,
            Arc::new(move || {
                let _ = &hook;
            }),
        );

        clear_signal_timeout(&state, id);

        assert_eq!(released.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn an_already_taken_callback_finishes_and_releases_after_clear_returns() {
        z_run_within_deadline(|| {
            let state = timer_state();
            let (entered, entered_wait) = std::sync::mpsc::sync_channel(0);
            let (resume, resume_wait) = std::sync::mpsc::sync_channel::<()>(0);
            let resume_wait = Mutex::new(resume_wait);
            let completed = Arc::new(AtomicBool::new(false));
            let released = Arc::new(AtomicUsize::new(0));
            let (hook_completed, hook_released) = (completed.clone(), released.clone());
            let hook = z_create_drop_hook(move || {
                assert!(hook_completed.load(Ordering::SeqCst));
                hook_released.fetch_add(1, Ordering::SeqCst);
            });
            let callback_completed = completed.clone();
            let id = set_signal_timeout(
                &state,
                10.0,
                Arc::new(move || {
                    let _ = &hook;
                    entered.send(()).unwrap();
                    resume_wait.lock().unwrap().recv().unwrap();
                    callback_completed.store(true, Ordering::SeqCst);
                }),
            );
            let advance_state = state.clone();
            let advance = std::thread::spawn(move || advance_signal_timers(&advance_state, 10.0));
            entered_wait.recv().unwrap();

            clear_signal_timeout(&state, id);
            assert!(!completed.load(Ordering::SeqCst));
            assert_eq!(released.load(Ordering::SeqCst), 0);

            resume.send(()).unwrap();
            advance.join().unwrap();
            assert!(completed.load(Ordering::SeqCst));
            assert_eq!(released.load(Ordering::SeqCst), 1);
        });
    }
}

mod connect_signal_at_frame_rate {
    use super::*;

    #[test]
    fn the_disposer_does_not_keep_the_source_alive() {
        let source: Signal<FrameTick> = create_signal();
        let dropped = Arc::new(AtomicUsize::new(0));
        let hook_dropped = dropped.clone();
        let hook = z_create_drop_hook(move || {
            hook_dropped.fetch_add(1, Ordering::SeqCst);
        });
        let detach = connect_signal_at_frame_rate(
            &source,
            10.0,
            Arc::new(move |_: f64| {
                let _ = &hook;
            }),
        );
        drop(source);
        assert_eq!(dropped.load(Ordering::SeqCst), 1);
        detach();
        assert_eq!(dropped.load(Ordering::SeqCst), 1);
    }
}

mod connect_signal_at_frame_rate_tracked {
    use super::*;

    #[test]
    fn reports_disconnected_on_clear_while_a_callback_is_still_running() {
        z_run_within_deadline(|| {
            let source: Signal<FrameTick> = create_signal();
            let (entered, entered_wait) = std::sync::mpsc::channel();
            let (resume, resume_wait) = std::sync::mpsc::channel::<()>();
            let resume_wait = Mutex::new(resume_wait);
            let returned = Arc::new(AtomicBool::new(false));
            let dropped = Arc::new(AtomicUsize::new(0));
            let (hook_returned, hook_dropped) = (returned.clone(), dropped.clone());
            let hook = z_create_drop_hook(move || {
                assert!(hook_returned.load(Ordering::SeqCst));
                hook_dropped.fetch_add(1, Ordering::SeqCst);
            });
            let slot_returned = returned.clone();
            let connection = connect_signal_at_frame_rate_tracked(
                &source,
                1000.0,
                Arc::new(move |_: f64| {
                    let _ = &hook;
                    entered.send(()).unwrap();
                    resume_wait.lock().unwrap().recv().unwrap();
                    slot_returned.store(true, Ordering::SeqCst);
                }),
                None,
            );
            let emitter = source.clone();
            let emission =
                std::thread::spawn(move || emit_signal(&emitter, &FrameTick { delta_time: 5.0 }));
            entered_wait.recv().unwrap();
            clear_signal(&source);
            assert!(!is_signal_connection_connected(&connection));
            assert_eq!(dropped.load(Ordering::SeqCst), 0);
            resume.send(()).unwrap();
            emission.join().unwrap();
            assert_eq!(dropped.load(Ordering::SeqCst), 1);
        });
    }
}

mod connect_signal_tracked {
    use super::*;

    #[test]
    fn dropping_the_only_source_drops_the_slot_and_disconnects_the_handle() {
        let signal: Signal<()> = create_signal();
        let dropped = Arc::new(AtomicUsize::new(0));
        let hook_dropped = dropped.clone();
        let hook = z_create_drop_hook(move || {
            hook_dropped.fetch_add(1, Ordering::SeqCst);
        });
        let connection = connect_signal_tracked(
            &signal,
            Arc::new(move |_: &()| {
                let _ = &hook;
            }),
            None,
        );
        drop(signal);
        assert_eq!(dropped.load(Ordering::SeqCst), 1);
        assert!(!is_signal_connection_connected(&connection));
        pause_signal_connection(&connection);
        resume_signal_connection(&connection);
        disconnect_signal_connection(&connection);
        assert_eq!(dropped.load(Ordering::SeqCst), 1);
    }
}

mod disconnect_signal {
    use super::*;

    /// flight-compiler: rust-only — JavaScript has no parallel reconnect race.
    #[test]
    fn a_concurrent_reconnect_is_not_cleared_with_the_last_old_slot() {
        for _ in 0..2_000 {
            let signal: Signal<()> = create_signal();
            let old = connect_signal(&signal, Arc::new(|_: &()| {}), None);
            let start = Arc::new(Barrier::new(3));

            let disconnect_signal_handle = signal.clone();
            let disconnect_start = start.clone();
            let disconnect = thread::spawn(move || {
                disconnect_start.wait();
                disconnect_signal(&disconnect_signal_handle, old);
            });

            let reconnect_signal_handle = signal.clone();
            let reconnect_start = start.clone();
            let reconnect = thread::spawn(move || {
                reconnect_start.wait();
                return connect_signal(&reconnect_signal_handle, Arc::new(|_: &()| {}), None);
            });

            start.wait();
            disconnect.join().unwrap();
            let connected = reconnect.join().unwrap();
            assert!(is_slot_connected(&signal, connected));
        }
    }

    #[test]
    fn drops_the_last_slot_after_releasing_the_data_lock() {
        z_run_within_deadline(|| {
            let signal: Signal<()> = create_signal();
            let probe = signal.clone();
            let dropped = Arc::new(AtomicUsize::new(0));
            let hook_dropped = dropped.clone();
            let hook = z_create_drop_hook(move || {
                assert!(!has_signal_slots(&probe));
                connect_signal(&probe, Arc::new(|_: &()| {}), None);
                hook_dropped.fetch_add(1, Ordering::SeqCst);
            });
            let id = connect_signal(
                &signal,
                Arc::new(move |_: &()| {
                    let _ = &hook;
                }),
                None,
            );
            disconnect_signal(&signal, id);
            assert_eq!(dropped.load(Ordering::SeqCst), 1);
            assert!(has_signal_slots(&signal));
        });
    }

    #[test]
    fn drops_the_removed_slot_after_releasing_the_data_lock() {
        z_run_within_deadline(|| {
            let signal: Signal<()> = create_signal();
            let probe = signal.clone();
            let other = connect_signal(&signal, Arc::new(|_: &()| {}), None);
            let hook = z_create_drop_hook(move || {
                assert!(has_signal_slots(&probe));
                disconnect_signal(&probe, other);
            });
            let id = connect_signal(
                &signal,
                Arc::new(move |_: &()| {
                    let _ = &hook;
                }),
                None,
            );
            disconnect_signal(&signal, id);
            assert!(!has_signal_slots(&signal));
        });
    }
}

mod disconnect_signal_connection {
    use super::*;

    #[test]
    fn drops_the_slot_after_releasing_the_data_lock() {
        z_run_within_deadline(|| {
            let signal: Signal<()> = create_signal();
            let probe = signal.clone();
            let hook = z_create_drop_hook(move || {
                assert!(has_signal_slots(&probe));
                clear_signal(&probe);
            });
            connect_signal(&signal, Arc::new(|_: &()| {}), None);
            let connection = connect_signal_tracked(
                &signal,
                Arc::new(move |_: &()| {
                    let _ = &hook;
                }),
                None,
            );
            disconnect_signal_connection(&connection);
            assert!(!has_signal_slots(&signal));
        });
    }
}

mod disconnect_signal_scope {
    use super::*;

    #[test]
    fn drops_scoped_slots_after_releasing_every_lock() {
        z_run_within_deadline(|| {
            let signal: Signal<()> = create_signal();
            let scope = create_signal_scope();
            let (probe, reentrant_scope) = (signal.clone(), scope.clone());
            let hook = z_create_drop_hook(move || {
                has_signal_slots(&probe);
                disconnect_signal_scope(&reentrant_scope);
                clear_signal(&probe);
            });
            let options = SignalTrackedConnectOptions {
                priority: None,
                once: None,
                scope: Some(scope.clone()),
            };
            connect_signal_tracked(
                &signal,
                Arc::new(move |_: &()| {
                    let _ = &hook;
                }),
                Some(&options),
            );
            connect_signal_tracked(&signal, Arc::new(|_: &()| {}), Some(&options));
            disconnect_signal_scope(&scope);
            assert!(!has_signal_slots(&signal));
        });
    }
}

mod emit_signal {
    use super::*;

    #[test]
    fn consumes_a_once_slot_before_its_callback_so_a_nested_emission_cannot_repeat_it() {
        z_run_within_deadline(|| {
            let signal: Signal<()> = create_signal();
            let nested = signal.clone();
            let calls = Arc::new(AtomicUsize::new(0));
            let in_call = Arc::new(AtomicBool::new(false));
            let dropped_during_call = Arc::new(AtomicBool::new(false));
            let dropped = Arc::new(AtomicUsize::new(0));
            let (hook_in_call, hook_during, hook_dropped) = (
                in_call.clone(),
                dropped_during_call.clone(),
                dropped.clone(),
            );
            let hook = z_create_drop_hook(move || {
                hook_during.store(hook_in_call.load(Ordering::SeqCst), Ordering::SeqCst);
                hook_dropped.fetch_add(1, Ordering::SeqCst);
            });
            let (slot_calls, slot_in_call) = (calls.clone(), in_call.clone());
            let once = SignalConnectOptions {
                priority: None,
                once: Some(true),
            };
            connect_signal(
                &signal,
                Arc::new(move |_: &()| {
                    let _ = &hook;
                    slot_in_call.store(true, Ordering::SeqCst);
                    slot_calls.fetch_add(1, Ordering::SeqCst);
                    emit_signal(&nested, &());
                    slot_in_call.store(false, Ordering::SeqCst);
                }),
                Some(&once),
            );
            emit_signal(&signal, &());
            assert_eq!(calls.load(Ordering::SeqCst), 1);
            assert_eq!(dropped.load(Ordering::SeqCst), 1);
            assert!(!dropped_during_call.load(Ordering::SeqCst));
        });
    }

    #[test]
    fn drops_a_slot_disconnected_during_dispatch_after_releasing_the_data_lock() {
        z_run_within_deadline(|| {
            let signal: Signal<()> = create_signal();
            let probe = signal.clone();
            let disconnecting = signal.clone();
            let dropped = Arc::new(AtomicUsize::new(0));
            let hook_dropped = dropped.clone();
            let target: Arc<Mutex<Option<SlotId>>> = Arc::new(Mutex::new(None));
            let slot_target = target.clone();
            connect_signal(
                &signal,
                Arc::new(move |_: &()| {
                    if let Some(id) = slot_target.lock().unwrap().take() {
                        disconnect_signal(&disconnecting, id);
                    }
                }),
                Some(&SignalConnectOptions {
                    priority: Some(1),
                    once: None,
                }),
            );
            let hook = z_create_drop_hook(move || {
                assert!(has_signal_slots(&probe));
                hook_dropped.fetch_add(1, Ordering::SeqCst);
            });
            let id = connect_signal(
                &signal,
                Arc::new(move |_: &()| {
                    let _ = &hook;
                }),
                None,
            );
            *target.lock().unwrap() = Some(id);
            emit_signal(&signal, &());
            assert_eq!(dropped.load(Ordering::SeqCst), 1);
        });
    }

    #[test]
    fn concurrent_emitters_invoke_a_once_listener_exactly_once() {
        z_run_within_deadline(|| {
            assert_eq!(z_race_once_listener(false, false), (1, 1, true, false));
        });
    }
}

mod emit_signal_safe {
    use super::*;

    #[test]
    fn concurrent_safe_and_native_emitters_invoke_a_once_listener_exactly_once() {
        z_run_within_deadline(|| {
            assert_eq!(z_race_once_listener(true, false), (1, 1, true, false));
            assert_eq!(z_race_once_listener(false, true), (1, 1, true, false));
        });
    }

    #[test]
    fn concurrent_safe_emitters_invoke_a_once_listener_exactly_once() {
        z_run_within_deadline(|| {
            assert_eq!(z_race_once_listener(true, true), (1, 1, true, false));
        });
    }
}

mod initialize_signal {
    use super::*;

    #[test]
    fn drops_previous_slots_after_releasing_the_data_lock() {
        z_run_within_deadline(|| {
            let mut signal: Signal<()> = create_signal();
            let probe = signal.clone();
            let hook = z_create_drop_hook(move || {
                has_signal_slots(&probe);
            });
            connect_signal(
                &signal,
                std::sync::Arc::new(move |_: &()| {
                    let _ = &hook;
                }),
                None,
            );
            initialize_signal(&mut signal);
            assert!(!has_signal_slots(&signal));
        });
    }
}

// Runs `test` on its own thread and fails instead of hanging when it deadlocks.
fn z_run_within_deadline(test: impl FnOnce() + Send + 'static) {
    let (done, finished) = std::sync::mpsc::channel();
    let worker = std::thread::spawn(move || {
        test();
        done.send(()).unwrap();
    });
    if finished
        .recv_timeout(std::time::Duration::from_secs(5))
        .is_err()
    {
        panic!("signal teardown deadlocked or panicked");
    }
    worker.join().unwrap();
}

// A value whose drop runs `hook`: slots capture one to observe when, and under which locks, the
// signal drops them.
struct DropHook {
    hook: Mutex<Option<Box<dyn FnOnce() + Send>>>,
}

fn z_create_drop_hook(hook: impl FnOnce() + Send + 'static) -> DropHook {
    return DropHook {
        hook: Mutex::new(Some(Box::new(hook))),
    };
}

fn z_run_drop_hook(drop_hook: &DropHook) {
    if let Some(hook) = drop_hook.hook.lock().unwrap().take() {
        hook();
    }
}

impl Drop for DropHook {
    fn drop(&mut self) {
        z_run_drop_hook(self);
    }
}

fn timer_state() -> TimerRef {
    return create_signal_timer_state_ref();
}

// Two emitters reach one once listener together: a higher-priority repeating slot holds both at
// a barrier, so each has already captured (safe) or is about to read (native) the once
// registration before either claims it. Returns (callbacks, releases, released_after_callback,
// still_connected).
fn z_race_once_listener(first_safe: bool, second_safe: bool) -> (usize, usize, bool, bool) {
    let signal: Signal<()> = create_signal();
    let barrier = Arc::new(std::sync::Barrier::new(2));
    let gate = barrier.clone();
    connect_signal(
        &signal,
        Arc::new(move |_: &()| {
            gate.wait();
        }),
        Some(&SignalConnectOptions {
            priority: Some(1),
            once: None,
        }),
    );
    let calls = Arc::new(AtomicUsize::new(0));
    let finished = Arc::new(AtomicBool::new(false));
    let releases = Arc::new(AtomicUsize::new(0));
    let released_after_callback = Arc::new(AtomicBool::new(false));
    let (hook_finished, hook_releases, hook_after) = (
        finished.clone(),
        releases.clone(),
        released_after_callback.clone(),
    );
    let hook = z_create_drop_hook(move || {
        hook_after.store(hook_finished.load(Ordering::SeqCst), Ordering::SeqCst);
        hook_releases.fetch_add(1, Ordering::SeqCst);
    });
    let (slot_calls, slot_finished) = (calls.clone(), finished.clone());
    let connection = connect_signal_tracked(
        &signal,
        Arc::new(move |_: &()| {
            let _ = &hook;
            slot_calls.fetch_add(1, Ordering::SeqCst);
            std::thread::sleep(std::time::Duration::from_millis(20));
            slot_finished.store(true, Ordering::SeqCst);
        }),
        Some(&SignalTrackedConnectOptions {
            priority: None,
            once: Some(true),
            scope: None,
        }),
    );
    let emitters: Vec<_> = [first_safe, second_safe]
        .into_iter()
        .map(|safe| {
            let emitter = signal.clone();
            std::thread::spawn(move || {
                if safe {
                    emit_signal_safe(&emitter, &());
                } else {
                    emit_signal(&emitter, &());
                }
            })
        })
        .collect();
    for emitter in emitters {
        emitter.join().unwrap();
    }
    return (
        calls.load(Ordering::SeqCst),
        releases.load(Ordering::SeqCst),
        released_after_callback.load(Ordering::SeqCst),
        is_signal_connection_connected(&connection),
    );
}
