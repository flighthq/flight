//! An empty canonical clip is the root carrier for shared animation APIs.

use std::fs;
use std::path::Path;

fn generated(name: &str) -> String {
    return fs::read_to_string(Path::new(env!("OUT_DIR")).join(name)).unwrap();
}

#[test]
fn empty_animation_clip_unlocks_clip_player_and_skeleton_consumers() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");

    let create = wrappers
        .split_once("fn flight_create_empty_animation_clip(")
        .unwrap()
        .1
        .split_once("\n}")
        .unwrap()
        .0;
    assert!(create.contains("create_animation_clip(Vec::new(), None, &[])"));
    assert!(create.contains("Ref<flight_sdk::AnimationClip>"));
    assert!(header.contains("flight_create_empty_animation_clip"));
    assert!(header.contains("flight_free_animation_clip_ref"));

    for row in [
        "function|flight_create_empty_animation_clip|support|reachable|-",
        "produce|flight_create_empty_animation_clip|Box<flight_sdk::Ref<flight_sdk::AnimationClip>>",
        "function|flight_clone_animation_clip|surface|reachable|-",
        "function|flight_create_animation_player|surface|reachable|-",
        "function|flight_get_animation_clip_duration|surface|reachable|-",
        "function|flight_play_animation_player|surface|reachable|-",
        "function|flight_sample_animation_clip|surface|reachable|-",
        "function|flight_free_animation_clip_ref|support|reachable|-",
    ] {
        assert!(graph.lines().any(|actual| actual == row), "missing {row}");
    }

    for (package, root) in [
        ("animation", "cloneAnimationClip"),
        ("animation", "createAnimationPlayer"),
        ("animation", "getAnimationClipDuration"),
        ("animation", "playAnimationPlayer"),
        ("animation", "sampleAnimationClip"),
        ("skeleton2d", "applyAnimationClipToSkeleton2D"),
    ] {
        let row = format!("{package}\t{root}\tgenerated\t");
        assert!(census.lines().any(|actual| actual == row), "missing {row}");
    }
}

#[test]
fn shared_animation_player_unlocks_crossfade_and_blend_consumers() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");

    assert!(wrappers.contains("fn flight_animation_player_into_ref("));
    assert!(wrappers.contains("Arc::new(std::sync::RwLock::new(player))"));
    assert!(header.contains("flight_animation_player_into_ref"));
    assert!(header.contains("flight_free_animation_player_ref"));

    for row in [
        "function|flight_animation_player_into_ref|support|reachable|-",
        "produce|flight_animation_player_into_ref|Box<flight_sdk::Ref<flight_sdk::AnimationPlayer>>",
        "function|flight_create_animation_blend_tree_input|surface|reachable|-",
        "function|flight_create_animation_crossfade|surface|reachable|-",
        "function|flight_is_animation_crossfade_complete|surface|reachable|-",
        "function|flight_free_animation_player_ref|support|reachable|-",
    ] {
        assert!(graph.lines().any(|actual| actual == row), "missing {row}");
    }

    for root in [
        "createAnimationBlendTreeInput",
        "createAnimationCrossfade",
        "isAnimationCrossfadeComplete",
        "sampleAnimationCrossfade",
    ] {
        let row = format!("animation\t{root}\tgenerated\t");
        assert!(census.lines().any(|actual| actual == row), "missing {row}");
    }
}

#[test]
fn shared_blend_tree_unlocks_layers_stacks_and_state_records() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");

    assert!(wrappers.contains("fn flight_create_empty_animation_blend_tree_ref("));
    assert!(wrappers.contains("create_animation_blend_tree_ref(&[])"));
    assert!(header.contains("flight_create_empty_animation_blend_tree_ref"));
    assert!(header.contains("flight_free_animation_blend_tree_ref"));

    for row in [
        "function|flight_create_empty_animation_blend_tree_ref|support|reachable|-",
        "produce|flight_create_empty_animation_blend_tree_ref|Box<flight_sdk::Ref<flight_sdk::AnimationBlendTree>>",
        "function|flight_create_animation_blend_tree_layer|surface|reachable|-",
        "function|flight_create_animation_layer_stack|surface|reachable|-",
        "function|flight_create_animation_state_machine_state|surface|reachable|-",
        "function|flight_sample_animation_layer_stack_channel|surface|reachable|-",
        "function|flight_free_animation_blend_tree_ref|support|reachable|-",
    ] {
        assert!(graph.lines().any(|actual| actual == row), "missing {row}");
    }

    for root in [
        "advanceAnimationLayerStack",
        "createAnimationBlendTreeLayer",
        "createAnimationLayerStack",
        "createAnimationStateMachineState",
        "sampleAnimationLayerStack",
        "sampleAnimationLayerStackChannel",
        "setAnimationLayerWeight",
    ] {
        let row = format!("animation\t{root}\tgenerated\t");
        assert!(census.lines().any(|actual| actual == row), "missing {row}");
    }
}

#[test]
fn state_machine_carriers_unlock_direct_and_layer_consumers() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");

    assert!(wrappers.contains("fn flight_create_animation_state_machine_from_blend_tree("));
    assert!(wrappers.contains("create_animation_state_machine(&[state], None)"));
    assert!(wrappers.contains("fn flight_animation_state_machine_into_ref("));
    assert!(header.contains("flight_free_animation_state_machine_ref"));

    for row in [
        "function|flight_create_animation_state_machine_from_blend_tree|support|reachable|-",
        "produce|flight_create_animation_state_machine_from_blend_tree|Box<flight_sdk::AnimationStateMachine>",
        "function|flight_animation_state_machine_into_ref|support|reachable|-",
        "produce|flight_animation_state_machine_into_ref|Box<flight_sdk::Ref<flight_sdk::AnimationStateMachine>>",
        "function|flight_advance_animation_state_machine|surface|reachable|-",
        "function|flight_create_animation_state_machine_layer|surface|reachable|-",
        "function|flight_sample_animation_state_machine_channel|surface|reachable|-",
        "function|flight_free_animation_state_machine|support|reachable|-",
        "function|flight_free_animation_state_machine_ref|support|reachable|-",
    ] {
        assert!(graph.lines().any(|actual| actual == row), "missing {row}");
    }

    for root in [
        "advanceAnimationStateMachine",
        "createAnimationStateMachineLayer",
        "getAnimationStateMachineCurrentState",
        "isAnimationStateMachineTransitioning",
        "sampleAnimationStateMachine",
        "sampleAnimationStateMachineChannel",
    ] {
        let row = format!("animation\t{root}\tgenerated\t");
        assert!(census.lines().any(|actual| actual == row), "missing {row}");
    }
}

#[test]
fn track_carriers_unlock_channels_and_validation() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");

    assert!(wrappers.contains("fn flight_animation_track_into_ref("));
    assert!(wrappers.contains("fn flight_create_empty_animation_target_ref("));
    assert!(wrappers.contains("fn flight_vec_animation_track_validation_diagnostic_create("));
    assert!(header.contains("flight_free_animation_track_ref"));
    assert!(header.contains("flight_free_animation_target_ref"));
    assert!(header.contains("flight_vec_animation_track_validation_diagnostic_free"));

    for row in [
        "function|flight_animation_track_into_ref|support|reachable|-",
        "produce|flight_animation_track_into_ref|Box<flight_sdk::Ref<flight_sdk::AnimationTrack>>",
        "function|flight_create_empty_animation_target_ref|support|reachable|-",
        "produce|flight_create_empty_animation_target_ref|Box<flight_sdk::TargetRef>",
        "function|flight_create_animation_channel|surface|reachable|-",
        "function|flight_validate_animation_track|surface|reachable|-",
        "function|flight_free_animation_track_ref|support|reachable|-",
        "function|flight_free_animation_target_ref|support|reachable|-",
    ] {
        assert!(graph.lines().any(|actual| actual == row), "missing {row}");
    }

    for root in ["createAnimationChannel", "validateAnimationTrack"] {
        let row = format!("animation\t{root}\tgenerated\t");
        assert!(census.lines().any(|actual| actual == row), "missing {row}");
    }
}
