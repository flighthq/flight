use std::sync::Arc;

use flight_host_video_gl::*;

use crate::support::{block_on, external_source, y4m_data_url};

fn current_frame(source: &dyn flight_render_gl::GlExternalImageSource) -> Option<Vec<u8>> {
    let mut frame = None;
    let available = source.with_current_rgba8_frame(&mut |width, height, pixels| {
        assert_eq!((width, height), (2, 1));
        frame = Some(pixels.to_vec());
    });
    assert_eq!(available, frame.is_some());
    return frame;
}

#[test]
fn one_live_source_visits_two_distinct_frames() {
    let host = create_gl_video_host();
    let capability = get_gl_video_host_capability(&host);
    let source = block_on((capability.load_url.as_ref().unwrap())(
        &y4m_data_url(),
        None,
        None,
    ))
    .unwrap();
    let external = external_source(&source);

    let first = current_frame(external.as_ref()).unwrap();
    assert!(set_gl_video_host_current_time(&host, &source, 0.75));
    let second = current_frame(external.as_ref()).unwrap();

    assert_eq!(first.len(), 8);
    assert_eq!(second.len(), 8);
    assert_ne!(first, second);
}

#[test]
fn release_makes_every_retained_source_clone_refuse_frames() {
    let host = create_gl_video_host();
    let capability = get_gl_video_host_capability(&host);
    let source = block_on((capability.load_url.as_ref().unwrap())(
        &y4m_data_url(),
        None,
        None,
    ))
    .unwrap();
    let retained_source = source.clone();
    let external = external_source(&source);

    (capability.release_element.as_ref().unwrap())(&source);
    (capability.release_element.as_ref().unwrap())(&source);

    assert!(!(capability.is_ready.as_ref().unwrap())(&retained_source));
    assert!(current_frame(external.as_ref()).is_none());
    assert!(!set_gl_video_host_current_time(
        &host,
        &retained_source,
        0.75
    ));
}

#[test]
fn destroy_invalidates_sessions_and_retained_callbacks() {
    let mut host = create_gl_video_host();
    let capability = get_gl_video_host_capability(&host).clone();
    let source = block_on((capability.load_url.as_ref().unwrap())(
        &y4m_data_url(),
        None,
        None,
    ))
    .unwrap();
    let external = external_source(&source);

    destroy_gl_video_host(&mut host);
    destroy_gl_video_host(&mut host);

    assert!(is_gl_video_host_destroyed(&host));
    assert!(current_frame(external.as_ref()).is_none());
    assert!(!(capability.can_play_type)("video/x-yuv4mpeg"));
    assert!(
        block_on((capability.load_url.as_ref().unwrap())(
            &y4m_data_url(),
            None,
            None,
        ))
        .is_err()
    );
}

#[test]
fn isolates_elements_by_provider_identity() {
    let first = create_gl_video_host();
    let second = create_gl_video_host();
    let first_capability = get_gl_video_host_capability(&first);
    let second_capability = get_gl_video_host_capability(&second);
    let source = block_on((first_capability.load_url.as_ref().unwrap())(
        &y4m_data_url(),
        None,
        None,
    ))
    .unwrap();

    assert!(Arc::ptr_eq(
        &source.provider,
        get_gl_video_host_provider(&first)
    ));
    assert!(!Arc::ptr_eq(
        get_gl_video_host_provider(&first),
        get_gl_video_host_provider(&second)
    ));
    assert_eq!(
        (second_capability.get_width.as_ref().unwrap())(&source),
        0.0
    );
    assert!(!set_gl_video_host_current_time(&second, &source, 0.75));
}

mod create_gl_video_host_with_stream_codecs {
    use flight_video_codec::{
        VideoStreamFailureReason, create_video_stream_failure, register_video_demuxer,
    };

    use super::*;

    // Each registration runs once, at creation, and adds to the built-in registry: the added
    // container type is playable on this owner only, beside the built-in ones.
    #[test]
    fn adds_registrations_to_this_owner_only() {
        let calls = std::sync::atomic::AtomicUsize::new(0);
        let calls = Arc::new(calls);
        let counted = calls.clone();
        let registration: flight_video_codec::VideoStreamCodecRegistration =
            Arc::new(move |registry| {
                counted.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                register_video_demuxer(
                    registry,
                    "video/x-flight-test",
                    Arc::new(|_, _| {
                        Err(create_video_stream_failure(
                            VideoStreamFailureReason::UnsupportedContainer,
                            "test container",
                        ))
                    }),
                );
            });
        let host = create_gl_video_host_with_stream_codecs(&[registration]);
        assert_eq!(calls.load(std::sync::atomic::Ordering::Relaxed), 1);
        let capability = get_gl_video_host_capability(&host);
        assert!((capability.can_play_type)("video/x-flight-test"));
        assert!((capability.can_play_type)("video/webm"));
        let plain = create_gl_video_host();
        assert!(!(get_gl_video_host_capability(&plain).can_play_type)(
            "video/x-flight-test"
        ));
    }
}
