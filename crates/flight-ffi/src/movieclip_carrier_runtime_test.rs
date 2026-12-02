use super::*;

#[test]
fn movieclip_timeline_and_spritesheet_carriers_reach_consumers() {
    unsafe {
        let clip = flight_create_movie_clip();
        assert!(!clip.is_null());
        assert!(flight_get_movie_clip_timeline(clip).is_null());

        let timeline = flight_create_timeline(std::ptr::null());
        assert!(!timeline.is_null());
        assert!(flight_set_movie_clip_timeline(clip, timeline));
        let timeline_copy = flight_get_movie_clip_timeline(clip);
        assert!(!timeline_copy.is_null());

        let guards = flight_create_movie_clip_guard_state();
        let spritesheet = flight_create_empty_spritesheet_ref();
        let animation = flight_create_spritesheet_animation();
        let source = flight_create_spritesheet_timeline_source(
            guards,
            spritesheet.cast(),
            animation,
        );
        assert!(!source.is_null());

        flight_free_timeline_source_ref(source);
        flight_free_spritesheet_animation_ref(animation.cast());
        flight_free_spritesheet_ref(spritesheet);
        flight_free_movie_clip_guard_state(guards);
        flight_free_timeline_ref(timeline_copy.cast());
        flight_free_timeline_ref(timeline.cast());
        flight_free_node(clip);
    }
}
