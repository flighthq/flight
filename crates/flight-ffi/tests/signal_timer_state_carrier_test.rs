//! The Rust-only shared timer-state constructor supplies the exact carrier consumed by all three
//! explicit-time signal operations without changing the TypeScript-facing value constructor.

use std::fs;
use std::path::Path;

fn generated(name: &str) -> String {
    return fs::read_to_string(Path::new(env!("OUT_DIR")).join(name)).unwrap();
}

#[test]
fn shared_timer_state_constructor_reaches_exactly_the_three_timer_operations() {
    let wrappers = generated("ffi_generated.rs");
    let graph = generated("ffi_reachability_graph.tsv");
    let reachability = generated("ffi_reachability_baseline.tsv");
    let census = generated("ffi_root_census.tsv");
    let residual = generated("ffi_root_census_residual.tsv");
    let stats = generated("ffi_stats.txt");

    assert!(stats.contains("  state seam: flight_create_signal_timer_state_ref\n"));
    assert!(wrappers.contains(
        "pub unsafe extern \"C\" fn flight_create_signal_timer_state_ref() -> *mut std::ffi::c_void {\n    let arc = flight_sdk::signals::contract::create_signal_timer_state_ref();\n    return Box::into_raw(Box::new(arc)) as *mut std::ffi::c_void;\n}"
    ));
    assert!(wrappers.contains(
        "pub unsafe extern \"C\" fn flight_create_signal_timer_state() -> *mut flight_sdk::SignalTimerState {"
    ));
    assert!(graph.contains(
        "function|flight_create_signal_timer_state_ref|surface|reachable|-\nproduce|flight_create_signal_timer_state_ref|Box<flight_sdk::Ref<flight_sdk::SignalTimerState>>\n"
    ));

    for (ffi_name, source_name) in [
        ("flight_advance_signal_timers", "advanceSignalTimers"),
        ("flight_clear_signal_timeout", "clearSignalTimeout"),
        ("flight_set_signal_timeout", "setSignalTimeout"),
    ] {
        assert!(
            graph.contains(&format!("function|{ffi_name}|surface|reachable|-\n")),
            "timer operation remains unreachable: {ffi_name}"
        );
        assert!(
            !reachability
                .lines()
                .any(|line| line.starts_with(&format!("unreachable|{ffi_name}|"))),
            "timer operation remains in the unreachable baseline: {ffi_name}"
        );
        assert!(
            census
                .lines()
                .any(|line| line == format!("signals\t{source_name}\tgenerated\t")),
            "timer operation remains outside the generated root census: {source_name}"
        );
        assert!(
            !residual
                .lines()
                .any(|line| line.starts_with(&format!("signals\t{source_name}\t"))),
            "timer operation remains in the actionable residual: {source_name}"
        );
    }
}
