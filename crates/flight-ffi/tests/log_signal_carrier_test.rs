//! Enabling log signals installs an SDK-built sink group on the caller-owned log state. It consumes
//! no caller-authored behavior, so it is a carrier producer rather than an extension-policy skip.

use std::fs;
use std::path::Path;

fn generated(name: &str) -> String {
    return fs::read_to_string(Path::new(env!("OUT_DIR")).join(name)).unwrap();
}

#[test]
fn log_state_installs_an_sdk_owned_signal_sink_and_reaches_signal_support() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let baseline = generated("ffi_reachability_baseline.tsv");
    let census = generated("ffi_root_census.tsv");
    let residual = generated("ffi_root_census_residual.tsv");
    let stats = generated("ffi_stats.txt");

    assert!(wrappers.contains(
        "pub unsafe extern \"C\" fn flight_enable_log_signals(state: *const std::ffi::c_void) -> *mut flight_sdk::LogSignals {\n    if state.is_null() { return std::ptr::null_mut(); }\n    return Box::into_raw(Box::new(flight_sdk::enable_log_signals(unsafe { &*(state as *const flight_sdk::Ref<flight_sdk::LogState>) })));\n}"
    ));
    assert!(
        header.contains("Caller owns the return value; call flight_free_log_signals when done.")
    );
    assert!(header.contains("void * flight_enable_log_signals(void * arg0);"));
    assert!(!stats.contains("extension_policy_skip(enable_log_signals)"));
    assert!(
        census
            .lines()
            .any(|line| line == "log\tenableLogSignals\tgenerated\t")
    );
    assert!(
        !residual
            .lines()
            .any(|line| line.starts_with("log\tenableLogSignals\t"))
    );

    for name in [
        "flight_connect_log_entry_signal",
        "flight_enable_log_signals",
        "flight_free_log_entry_signal",
        "flight_free_log_signals",
        "flight_get_log_entry_signal_slot_count",
        "flight_get_log_signals_on_log_entry",
        "flight_get_log_signals_on_log_error",
        "flight_get_log_signals_sink",
        "flight_has_log_entry_signal_slots",
        "flight_retain_log_entry_signal",
        "flight_retain_log_signals_on_log_entry",
        "flight_retain_log_signals_on_log_error",
    ] {
        assert!(
            graph.contains(&format!("function|{name}|support|reachable|-\n"))
                || graph.contains(&format!("function|{name}|surface|reachable|-\n")),
            "log signal operation remains unreachable: {name}"
        );
        assert!(
            !baseline
                .lines()
                .any(|line| line.starts_with(&format!("unreachable|{name}|"))),
            "log signal operation remains in the unreachable baseline: {name}"
        );
    }

    // A memory sink's entries read back through a Vec<LogEntry> handle lend C a LogEntry it can pass
    // to the generic emit helper, so the helper is reachable through that handle.
    assert!(graph.contains("function|flight_emit_log_entry_signal|support|reachable|-\n"));
    assert!(graph.contains("produce|flight_vec_log_entry_get|*const flight_sdk::LogEntry\n"));
}

#[test]
fn filter_log_sink_states_its_predicate_contract_in_the_header() {
    let header = generated("flight_ffi.h");
    let start = header
        .find("void * flight_create_filter_log_sink(")
        .expect("the filter log sink is generated");
    let comments = &header[header[..start].rfind(";\n").unwrap()..start];
    for term in [
        "predicate_fn and predicate_ctx must be thread-safe",
        "with no log state lock held",
        "NULL target or predicate_fn returns NULL without calling predicate_release",
        "predicate_release(predicate_ctx) (nullable) runs exactly once",
        "on whichever thread drops the last clone of the returned sink",
    ] {
        assert!(comments.contains(term), "missing {term:?} in:\n{comments}");
    }
}

#[test]
fn log_payloads_are_taken_before_any_other_argument_can_refuse_the_call() {
    let wrappers = generated("ffi_generated.rs");
    let start = wrappers
        .find("pub unsafe extern \"C\" fn flight_log_with(")
        .expect("flight_log_with is generated");
    let body = &wrappers[start..start + wrappers[start..].find("\n}\n").unwrap()];
    let take = body
        .find("let ffi_owned_data = if data.is_null() { None } else { Some(*unsafe { Box::from_raw(data) }) };")
        .unwrap_or_else(|| panic!("the payload is not taken:\n{body}"));
    for refusal in ["if context.is_null()", "if level.is_null()"] {
        let at = body
            .find(refusal)
            .unwrap_or_else(|| panic!("{refusal} missing:\n{body}"));
        assert!(
            take < at,
            "{refusal} returns before the payload is taken:\n{body}"
        );
    }
}
