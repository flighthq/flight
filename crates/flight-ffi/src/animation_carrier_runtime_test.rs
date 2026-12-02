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
        let guards = flight_create_skeleton_2_d_guard_state();
        assert!(!setup.is_null());
        assert!(!pose.is_null());
        assert!(!registry.is_null());
        assert!(!guards.is_null());
        flight_apply_animation_clip_to_skeleton_2d(
            clip, setup, pose, 0.0, registry, guards,
        );

        flight_free_skeleton2_dguard_state(guards);
        flight_free_skeleton_2d_animation_target_registry(registry);
        flight_free_skeleton2_d(pose);
        flight_free_skeleton2_d(setup);
        flight_free_animation_player(player);
        flight_free_animation_clip_ref(cloned.cast());
        flight_free_animation_clip_ref(clip.cast());
    }
}
