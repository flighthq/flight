use std::collections::HashMap;
use std::ffi::{CStr, c_char, c_void};
use std::sync::{Arc, Mutex};

use super::*;
use crate::host_loan_test_support::HostLoanForTest;

#[derive(Default)]
struct Probe {
    applied: Mutex<Vec<(u32, Option<String>)>>,
    releases: Mutex<Vec<u32>>,
}

struct Migration {
    probe: Arc<Probe>,
    version: u32,
}

extern "C" fn migrate(ctx: *mut c_void, prefix: *const c_char) {
    let migration = unsafe { &*(ctx.cast::<Migration>()) };
    let prefix = (!prefix.is_null()).then(|| {
        unsafe { CStr::from_ptr(prefix) }
            .to_str()
            .unwrap()
            .to_string()
    });
    migration
        .probe
        .applied
        .lock()
        .unwrap()
        .push((migration.version, prefix));
}

extern "C" fn release(ctx: *mut c_void) {
    let migration = unsafe { Box::from_raw(ctx.cast::<Migration>()) };
    migration
        .probe
        .releases
        .lock()
        .unwrap()
        .push(migration.version);
}

fn create_preferences(
    store: Arc<Mutex<HashMap<String, String>>>,
) -> flight_sdk::HostPreferencesCapability {
    let reads = store.clone();
    return flight_sdk::HostPreferencesCapability {
        clear: Arc::new(|| -> flight_sdk::StorageClearResult { unreachable!() }),
        get_item: Arc::new(move |key: &str| {
            flight_sdk::StorageValueOutcome::Ok(flight_sdk::StorageValueOk {
                value: reads.lock().unwrap().get(key).cloned(),
            })
        }),
        keys: Arc::new(|| -> flight_sdk::StorageKeysResult { unreachable!() }),
        provider: Arc::new(()),
        remove_item: Arc::new(|_: &str| -> flight_sdk::StorageRemoveItemResult { unreachable!() }),
        set_item: Arc::new(move |key: &str, value: &str| {
            store
                .lock()
                .unwrap()
                .insert(key.to_string(), value.to_string());
            return flight_sdk::StorageMutationOutcome::Ok;
        }),
    };
}

fn create_migration(probe: &Arc<Probe>, version: u32) -> *mut flight_sdk::StorageMigration {
    let ctx = Box::into_raw(Box::new(Migration {
        probe: probe.clone(),
        version,
    }));
    return unsafe {
        flight_create_storage_migration(version, Some(migrate), ctx.cast(), Some(release))
    };
}

#[test]
fn c_migrations_run_in_version_order_once_and_release_on_free() {
    let probe = Arc::new(Probe::default());
    let store = Arc::new(Mutex::new(HashMap::new()));
    let preferences = create_preferences(store.clone());
    let namespace = flight_sdk::StorageNamespace {
        prefix: "app".to_string(),
    };

    assert!(
        unsafe { flight_create_storage_migration(1, None, std::ptr::null_mut(), Some(release)) }
            .is_null()
    );

    let second = create_migration(&probe, 2);
    let first = create_migration(&probe, 1);
    let migrations = [
        second.cast_const().cast::<c_void>(),
        first.cast_const().cast::<c_void>(),
    ];
    for _ in 0..2 {
        let outcome = unsafe {
            flight_migrate_storage(
                preferences.lend_for_test(),
                &namespace,
                migrations.as_ptr(),
                migrations.len(),
                std::ptr::null(),
            )
        };
        assert!(matches!(
            unsafe { &*outcome },
            flight_sdk::StorageMigrationOutcome::Ok(flight_sdk::StorageMigrationOk { version: 2 })
        ));
        unsafe { flight_free_storage_migration_outcome(outcome) };
    }
    assert_eq!(
        *probe.applied.lock().unwrap(),
        vec![(1, Some("app".to_string())), (2, Some("app".to_string()))],
        "each migration runs once, oldest first"
    );
    assert_eq!(
        store
            .lock()
            .unwrap()
            .get("app.__flight_storage_version")
            .map(String::as_str),
        Some("2")
    );

    let third = create_migration(&probe, 3);
    let root = [third.cast_const().cast::<c_void>()];
    let outcome = unsafe {
        flight_migrate_storage(
            preferences.lend_for_test(),
            std::ptr::null(),
            root.as_ptr(),
            root.len(),
            std::ptr::null(),
        )
    };
    unsafe { flight_free_storage_migration_outcome(outcome) };
    assert_eq!(
        probe.applied.lock().unwrap().last(),
        Some(&(3, None)),
        "the root namespace passes NULL"
    );

    assert!(probe.releases.lock().unwrap().is_empty());
    for migration in [first, second, third] {
        unsafe { flight_free_storage_migration(migration) };
    }
    assert_eq!(*probe.releases.lock().unwrap(), vec![1, 2, 3]);
}
