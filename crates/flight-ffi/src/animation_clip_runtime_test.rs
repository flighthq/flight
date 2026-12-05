use super::*;

#[test]
fn c_builds_an_animation_clip_from_a_channel_list_and_event_handle() {
    let track = unsafe { flight_animation_track_into_ref(flight_create_animation_track()) };
    let target = unsafe { flight_create_empty_animation_target_ref() };
    let channel = unsafe { flight_create_animation_channel(track.cast(), target) };
    assert!(!channel.is_null());

    let channels = unsafe { flight_create_animation_channel_list() };
    assert!(unsafe { flight_push_animation_channel_list(channels, channel) });
    assert!(unsafe { flight_push_animation_channel_list(channels, channel) });
    assert!(!unsafe { flight_push_animation_channel_list(channels, std::ptr::null()) });
    assert!(!unsafe { flight_push_animation_channel_list(std::ptr::null_mut(), channel) });
    assert_eq!(
        unsafe { flight_get_animation_channel_list_length(channels) },
        2
    );

    let events = unsafe { flight_vec_animation_clip_event_create() };
    let event = unsafe { flight_create_animation_clip_event() };
    assert!(unsafe { flight_set_animation_clip_event_name(event, c"hit".as_ptr()) });
    unsafe { flight_set_animation_clip_event_time(event, 0.25) };
    assert!(unsafe { flight_vec_animation_clip_event_push(events, event) });
    unsafe { flight_free_animation_clip_event(event) };

    assert!(unsafe { flight_create_animation_clip(std::ptr::null_mut(), 1.0, events) }.is_null());
    let clip = unsafe { flight_create_animation_clip(channels.cast(), 2.0, events) };
    assert!(!clip.is_null());
    {
        let clip = unsafe { &*clip.cast::<flight_sdk::Ref<flight_sdk::AnimationClip>>() };
        let clip = clip.read().unwrap();
        assert_eq!(clip.channels.len(), 2);
        assert_eq!(clip.duration, 2.0);
        assert_eq!(clip.events.len(), 1);
        assert_eq!(clip.events[0].name, "hit");
        assert_eq!(clip.events[0].time, 0.25);
    }

    unsafe { flight_free_animation_clip_ref(clip.cast()) };
    unsafe { flight_vec_animation_clip_event_free(events) };
    unsafe { flight_free_animation_channel(channel) };
    unsafe { flight_free_animation_target_ref(target) };
    unsafe { flight_free_animation_track_ref(track) };

    let unused = unsafe { flight_create_animation_channel_list() };
    unsafe { flight_free_animation_channel_list(unused) };
}
