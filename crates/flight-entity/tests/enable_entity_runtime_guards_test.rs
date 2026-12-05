//! flight-compiler: rust-only
//! Rust-only because thread-local function pointers replace the Proxy behavior covered in TypeScript.

use std::cell::RefCell;
use std::sync::Arc;

use flight_entity::*;

thread_local! {
    static RECORDED_SLOTS: RefCell<Vec<EntityRuntimeWriteSlot>> = RefCell::new(Vec::new());
}

fn record_slot(slot: EntityRuntimeWriteSlot) {
    RECORDED_SLOTS.with(|s| s.borrow_mut().push(slot));
}

fn take_recorded_slots() -> Vec<EntityRuntimeWriteSlot> {
    RECORDED_SLOTS.with(|s| s.borrow_mut().drain(..).collect())
}

mod disable_entity_runtime_guards_tests {
    use super::*;

    #[test]
    fn uninstalls_the_guard_mode_and_the_reporter() {
        enable_entity_runtime_guards(record_slot);
        disable_entity_runtime_guards();

        // After disabling, report_entity_runtime_write should be silent.
        report_entity_runtime_write(EntityRuntimeWriteSlot::RuntimeSlot);
        let slots = take_recorded_slots();
        assert!(slots.is_empty());
        assert_eq!(are_entity_runtime_guards_enabled(), false);
    }
}

mod enable_entity_runtime_guards_tests {
    use super::*;

    #[test]
    fn enables_guard_mode_and_installs_reporter() {
        enable_entity_runtime_guards(record_slot);

        // Manually trigger a report (in TS, this would happen via Proxy interception
        // on a direct runtime-slot write).
        report_entity_runtime_write(EntityRuntimeWriteSlot::RuntimeSlot);
        let slots = take_recorded_slots();
        assert_eq!(slots, vec![EntityRuntimeWriteSlot::RuntimeSlot]);

        disable_entity_runtime_guards();
    }

    #[test]
    fn reports_binding_slot_write_separately() {
        enable_entity_runtime_guards(record_slot);

        report_entity_runtime_write(EntityRuntimeWriteSlot::BindingSlot);
        let slots = take_recorded_slots();
        assert_eq!(slots, vec![EntityRuntimeWriteSlot::BindingSlot]);

        disable_entity_runtime_guards();
    }

    #[test]
    fn stays_silent_without_the_guard_the_production_default() {
        // Without enabling guards, report_entity_runtime_write is a no-op.
        report_entity_runtime_write(EntityRuntimeWriteSlot::RuntimeSlot);
        let slots = take_recorded_slots();
        assert!(slots.is_empty());
        assert_eq!(are_entity_runtime_guards_enabled(), false);
    }
}

mod enable_entity_runtime_guards_with_tests {
    use super::*;

    #[test]
    fn a_callback_may_replace_the_guard_while_it_runs() {
        let callback: EntityRuntimeWriteCallback = Arc::new(|slot| {
            record_slot(slot);
            enable_entity_runtime_guards(record_slot);
        });
        enable_entity_runtime_guards_with(callback);

        report_entity_runtime_write(EntityRuntimeWriteSlot::BindingSlot);
        report_entity_runtime_write(EntityRuntimeWriteSlot::RuntimeSlot);
        assert_eq!(
            take_recorded_slots(),
            vec![
                EntityRuntimeWriteSlot::BindingSlot,
                EntityRuntimeWriteSlot::RuntimeSlot,
            ]
        );

        disable_entity_runtime_guards();
    }

    #[test]
    fn disabling_drops_the_callback() {
        let callback: EntityRuntimeWriteCallback = Arc::new(record_slot);
        enable_entity_runtime_guards_with(callback.clone());
        assert_eq!(Arc::strong_count(&callback), 2);

        disable_entity_runtime_guards();
        assert_eq!(Arc::strong_count(&callback), 1);
        report_entity_runtime_write(EntityRuntimeWriteSlot::RuntimeSlot);
        assert!(take_recorded_slots().is_empty());
    }

    #[test]
    fn installs_a_context_carrying_reporter_for_this_thread_only() {
        let recorded = Arc::new(std::sync::Mutex::new(Vec::new()));
        let sink = recorded.clone();
        enable_entity_runtime_guards_with(Arc::new(move |slot| sink.lock().unwrap().push(slot)));

        report_entity_runtime_write(EntityRuntimeWriteSlot::RuntimeSlot);
        std::thread::spawn(|| {
            assert_eq!(are_entity_runtime_guards_enabled(), false);
            report_entity_runtime_write(EntityRuntimeWriteSlot::BindingSlot);
        })
        .join()
        .unwrap();
        assert_eq!(
            *recorded.lock().unwrap(),
            vec![EntityRuntimeWriteSlot::RuntimeSlot]
        );

        disable_entity_runtime_guards();
    }

    #[test]
    fn replaces_an_installed_reporter_of_either_form() {
        let first: EntityRuntimeWriteCallback = Arc::new(|_| {});
        enable_entity_runtime_guards_with(first.clone());
        let second: EntityRuntimeWriteCallback = Arc::new(record_slot);
        enable_entity_runtime_guards_with(second.clone());
        assert_eq!(Arc::strong_count(&first), 1);

        enable_entity_runtime_guards(record_slot);
        assert_eq!(Arc::strong_count(&second), 1);
        report_entity_runtime_write(EntityRuntimeWriteSlot::RuntimeSlot);
        assert_eq!(
            take_recorded_slots(),
            vec![EntityRuntimeWriteSlot::RuntimeSlot]
        );

        disable_entity_runtime_guards();
    }
}
