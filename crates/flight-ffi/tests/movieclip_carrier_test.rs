use std::fs;
use std::path::Path;

fn generated(name: &str) -> String {
    return fs::read_to_string(Path::new(env!("OUT_DIR")).join(name)).unwrap();
}

fn wrapper<'a>(wrappers: &'a str, name: &str) -> &'a str {
    return wrappers
        .split_once(&format!("fn {name}("))
        .unwrap_or_else(|| panic!("missing generated wrapper {name}"))
        .1
        .split("#[unsafe(no_mangle)]")
        .next()
        .unwrap();
}

#[test]
fn movieclip_timeline_and_spritesheet_carriers_unlock_owned_paths() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");

    for row in [
        "function|flight_create_empty_spritesheet_ref|support|reachable|-",
        "produce|flight_create_empty_spritesheet_ref|Box<flight_sdk::Ref<flight_sdk::Spritesheet>>",
        "function|flight_free_spritesheet_ref|support|reachable|-",
        "consume|flight_free_spritesheet_ref|Box<flight_sdk::Ref<flight_sdk::Spritesheet>>",
        "function|flight_create_spritesheet_timeline_source|surface|reachable|-",
        "function|flight_get_movie_clip_timeline|surface|reachable|-",
        "function|flight_set_movie_clip_timeline|surface|reachable|-",
    ] {
        assert!(graph.lines().any(|actual| actual == row), "missing {row}");
    }
    for row in [
        "movieclip\tMovieClip.data.timeline\tgenerated\t",
        "movieclip\tcreateSpritesheetTimelineSource\tgenerated\t",
    ] {
        assert!(census.lines().any(|actual| actual == row), "missing {row}");
    }
    // Still blocked on their carriers, or generated once a producer lands.
    for (root, cause) in [
        ("MovieClip.data.runtime", "node_data_field_accessor"),
        ("addMovieClipFrameScript", "unreachable_carrier"),
    ] {
        let blocked = format!("movieclip\t{root}\tactionable\t{cause}");
        let generated = format!("movieclip\t{root}\tgenerated\t");
        assert!(
            census
                .lines()
                .any(|actual| actual == blocked || actual == generated),
            "missing {blocked}"
        );
    }

    for contract in [
        "Creates a caller-owned shared empty Spritesheet handle",
        "call flight_free_spritesheet_ref when done",
        "Returns an owned clone of MovieClip.data.timeline",
        "NULL clears it; a non-NULL Timeline handle remains caller-owned and is cloned",
    ] {
        assert!(header.contains(contract), "missing contract: {contract}");
    }
    assert!(
        wrapper(&wrappers, "flight_create_empty_spritesheet_ref")
            .contains("flight_sdk::create_spritesheet()")
    );
    assert!(
        wrapper(&wrappers, "flight_set_movie_clip_timeline")
            .contains("value as *const flight_sdk::Ref<flight_sdk::Timeline>")
    );
    assert!(
        wrapper(&wrappers, "flight_create_spritesheet_timeline_source")
            .contains("flight_sdk::Ref<flight_sdk::Spritesheet>")
    );
}
