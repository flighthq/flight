use super::*;

#[test]
fn empty_animation_clip_reaches_clip_player_and_skeleton_consumers() {
    unsafe {
        let clip = flight_create_empty_animation_clip();
        assert!(!clip.is_null());
        assert_eq!(flight_get_animation_clip_duration(clip), 0.0);

        let cloned = flight_clone_animation_clip(clip);
        let player = flight_create_animation_player(clip);
        assert!(!cloned.is_null());
        assert!(!player.is_null());
        flight_play_animation_player(player);
        flight_seek_animation_player(player, 0.0);
        flight_stop_animation_player(player);

        let setup = flight_create_empty_skeleton_2d();
        let pose = flight_clone_skeleton_2d(setup);
        let registry = flight_create_skeleton_2d_animation_target_registry();
        let guards = flight_create_skeleton_2d_guard_state();
        assert!(!setup.is_null());
        assert!(!pose.is_null());
        assert!(!registry.is_null());
        assert!(!guards.is_null());
        flight_apply_animation_clip_to_skeleton_2d(
            clip, setup, pose, 0.0, registry, guards,
        );

        flight_free_skeleton2_dguard_state(guards);
        flight_free_skeleton_2d_animation_target_registry(registry);
        flight_free_skeleton_2d(pose);
        flight_free_skeleton_2d(setup);
        flight_free_animation_player(player);
        flight_free_animation_clip_ref(cloned.cast());
        flight_free_animation_clip_ref(clip.cast());
    }
}

#[test]
fn shared_animation_players_reach_crossfade_and_blend_consumers() {
    unsafe {
        let from_clip = flight_create_empty_animation_clip();
        let to_clip = flight_create_empty_animation_clip();
        let from = flight_animation_player_into_ref(flight_create_animation_player(from_clip));
        let to = flight_animation_player_into_ref(flight_create_animation_player(to_clip));
        assert!(!from.is_null());
        assert!(!to.is_null());

        let input = flight_create_animation_blend_tree_input(from.cast());
        let crossfade = flight_create_animation_crossfade(
            from.cast(),
            to.cast(),
            1.0,
            std::ptr::null(),
        );
        assert!(!input.is_null());
        assert!(!crossfade.is_null());
        assert!(!flight_is_animation_crossfade_complete(crossfade));

        flight_free_animation_crossfade(crossfade);
        flight_free_animation_blend_tree_input(input);
        flight_free_animation_player_ref(to);
        flight_free_animation_player_ref(from);
        flight_free_animation_clip_ref(to_clip.cast());
        flight_free_animation_clip_ref(from_clip.cast());
    }
}

#[test]
fn shared_blend_tree_reaches_layer_stack_consumers() {
    unsafe {
        let tree = flight_create_empty_animation_blend_tree_ref();
        assert!(!tree.is_null());
        let layer = flight_create_animation_blend_tree_layer(tree.cast(), std::ptr::null());
        let state = flight_create_animation_state_machine_state(tree.cast());
        assert!(!layer.is_null());
        assert!(!state.is_null());

        let stack = flight_create_animation_layer_stack(layer, 1);
        assert!(!stack.is_null());
        flight_advance_animation_layer_stack(stack, 0.0);
        assert!(flight_set_animation_layer_weight(stack, 0, 0.5));
        assert!(!flight_sample_animation_layer_stack_channel(
            std::ptr::null_mut(),
            0,
            stack,
            0,
        ));

        flight_free_animation_layer_stack(stack);
        flight_free_animation_state_machine_state(state);
        flight_free_animation_layer(layer);
        flight_free_animation_blend_tree_ref(tree);
    }
}

#[test]
fn state_machine_carriers_reach_direct_and_layer_consumers() {
    unsafe {
        let tree = flight_create_empty_animation_blend_tree_ref();
        let machine = flight_create_animation_state_machine_from_blend_tree(tree);
        assert!(!tree.is_null());
        assert!(!machine.is_null());
        assert!(!flight_get_animation_state_machine_current_state(machine).is_null());
        assert!(!flight_is_animation_state_machine_transitioning(machine));
        flight_advance_animation_state_machine(machine, 0.0);
        assert!(!flight_sample_animation_state_machine_channel(
            std::ptr::null_mut(),
            0,
            machine,
            0,
        ));

        let shared_machine = flight_animation_state_machine_into_ref(
            flight_create_animation_state_machine_from_blend_tree(tree),
        );
        assert!(!shared_machine.is_null());
        let layer =
            flight_create_animation_state_machine_layer(shared_machine.cast(), std::ptr::null());
        assert!(!layer.is_null());

        flight_free_animation_layer(layer);
        flight_free_animation_state_machine_ref(shared_machine);
        flight_free_animation_state_machine(machine);
        flight_free_animation_blend_tree_ref(tree);
    }
}

#[test]
fn track_carriers_reach_channel_and_validation_consumers() {
    unsafe {
        let track = flight_create_animation_track();
        let diagnostics = flight_vec_animation_track_validation_diagnostic_create();
        assert!(!track.is_null());
        assert!(!diagnostics.is_null());
        assert!(!flight_validate_animation_track(diagnostics, track));
        assert_eq!(
            flight_vec_animation_track_validation_diagnostic_len(diagnostics),
            0,
        );

        let shared_track = flight_animation_track_into_ref(track);
        let target = flight_create_empty_animation_target_ref();
        assert!(!shared_track.is_null());
        assert!(!target.is_null());
        let channel = flight_create_animation_channel(shared_track.cast(), target);
        assert!(!channel.is_null());

        flight_free_animation_channel(channel);
        flight_free_animation_target_ref(target);
        flight_free_animation_track_ref(shared_track);
        flight_vec_animation_track_validation_diagnostic_free(diagnostics);
    }
}
