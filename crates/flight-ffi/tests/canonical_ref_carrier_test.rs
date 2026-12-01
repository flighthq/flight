//! Canonical carriers use one shared `Ref<T>` representation across owned constructors and public
//! borrowers, so C never holds an unlocked pointee or two incompatible handle families.

use std::fs;
use std::path::Path;

fn generated(name: &str) -> String {
    return fs::read_to_string(Path::new(env!("OUT_DIR")).join(name)).unwrap();
}

#[test]
fn log_state_constructor_seeds_the_shared_handle_family() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");

    assert!(wrappers.contains(
        "pub unsafe extern \"C\" fn flight_create_log_state() -> *mut std::ffi::c_void {\n    let arc = std::sync::Arc::new(std::sync::RwLock::new(flight_sdk::create_log_state()));\n    return Box::into_raw(Box::new(arc)) as *mut std::ffi::c_void;\n}"
    ));
    assert!(header.contains(
        "Caller owns the return value; call flight_free_log_state_ref when done."
    ));
    assert!(header.contains("void flight_free_log_state_ref(void * arg0);"));
    assert!(!header.contains("void flight_free_log_state(void * arg0);"));
    assert!(graph.contains(
        "function|flight_create_log_state|surface|reachable|-\nproduce|flight_create_log_state|Box<flight_sdk::Ref<flight_sdk::LogState>>\n"
    ));

    for (package, export) in [
        ("camera", "enableCameraGuards"),
        ("collision", "enableCollisionGuards"),
        ("debug", "endDebugSpan"),
        ("easing", "enableEasingGuards"),
        ("geometry", "enableGeometryPoolGuards"),
        ("log", "addLogSink"),
        ("log", "advanceLogSink"),
        ("log", "beginLogGroup"),
        ("log", "clearLogChannelLevel"),
        ("log", "clearLogChannelLevels"),
        ("log", "clearLogGroups"),
        ("log", "clearLogOnceKeys"),
        ("log", "clearLogRedactionPaths"),
        ("log", "clearLogSerializers"),
        ("log", "clearLogSinks"),
        ("log", "createBufferedLogSink"),
        ("log", "createConsoleLogSink"),
        ("log", "createJsonLogFormatter"),
        ("log", "createLogSpan"),
        ("log", "createSampledLogSink"),
        ("log", "createTextLogFormatter"),
        ("log", "disposeLogSink"),
        ("log", "endLogGroup"),
        ("log", "endLogTimer"),
        ("log", "enterLogSpan"),
        ("log", "exitLogSpan"),
        ("log", "flushLogSink"),
        ("log", "getLogChannelLevel"),
        ("log", "getLogConsoleLevel"),
        ("log", "getLogLevel"),
        ("log", "getLogLevelName"),
        ("log", "removeLogSink"),
        ("log", "setLogChannelLevel"),
        ("log", "setLogConsoleLevel"),
        ("log", "setLogLevel"),
        ("log", "setLogRedactionPaths"),
        ("materials", "enableMaterialConversionGuards"),
        ("media", "enableAudioMixerGuards"),
        ("movieclip", "enableMovieClipGuards"),
        ("node", "enableNodeGuards"),
        (
            "scene2d-resources",
            "enableScene2DResourceFailureGuards",
        ),
        ("snapshot", "enableSnapshotGuards"),
        ("socket", "enableSocketGuards"),
        ("text-markup", "enableTextMarkupGuards"),
        ("textbidi", "enableTextBidiGuards"),
        ("textsegment", "enableTextSegmentGuards"),
        ("tilemap-formats", "enableTilemapFormatsGuards"),
    ] {
        let row = format!("{package}\t{export}\tgenerated\t");
        assert!(
            census.lines().any(|line| line == row),
            "LogState root row was not removed from the residual: {package}.{export}"
        );
    }
}
