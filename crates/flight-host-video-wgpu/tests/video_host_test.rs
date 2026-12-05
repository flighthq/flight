use std::sync::Arc;

use flight_host_video_wgpu::*;
use flight_video::VideoResourceLoadOptions;

use crate::support::{block_on, external_source, y4m_data_url};

mod create_wgpu_video_host {
    use super::*;

    #[test]
    fn loads_y4m_with_real_metadata_and_playback_state() {
        let host = create_wgpu_video_host();
        let capability = get_wgpu_video_host_capability(&host);
        assert!((capability.can_play_type)("video/x-yuv4mpeg; codecs=y4m"));
        assert!(!(capability.can_play_type)("video/mp4"));
        let options = VideoResourceLoadOptions {
            cross_origin: None,
            muted: Some(true),
            plays_inline: None,
            preload: None,
            readiness: None,
        };
        let source = block_on((capability.load_url.as_ref().unwrap())(
            &y4m_data_url(),
            Some(&options),
            None,
        ))
        .unwrap();
        assert!(Arc::ptr_eq(
            &source.provider,
            get_wgpu_video_host_provider(&host)
        ));
        assert_eq!((capability.get_width.as_ref().unwrap())(&source), 2.0);
        assert_eq!((capability.get_height.as_ref().unwrap())(&source), 1.0);
        assert_eq!((capability.get_duration.as_ref().unwrap())(&source), 1.0);
        assert!((capability.get_muted.as_ref().unwrap())(&source));
        assert!((capability.is_ready.as_ref().unwrap())(&source));
        let external = external_source(&source);
        assert_eq!((external.width(), external.height()), (2, 1));
        assert!(external.is_ready(2, 1));

        (capability.set_current_time.as_ref().unwrap())(&source, 0.75);
        (capability.set_loop.as_ref().unwrap())(&source, true);
        (capability.set_muted.as_ref().unwrap())(&source, false);
        (capability.set_playback_rate.as_ref().unwrap())(&source, 2.0);
        (capability.set_volume.as_ref().unwrap())(&source, 0.25);
        assert_eq!((capability.get_current_time.as_ref().unwrap())(&source), 0.75);
        assert!((capability.get_loop.as_ref().unwrap())(&source));
        assert!(!(capability.get_muted.as_ref().unwrap())(&source));
        assert_eq!((capability.get_playback_rate.as_ref().unwrap())(&source), 2.0);
        assert_eq!((capability.get_volume.as_ref().unwrap())(&source), 0.25);
        block_on((capability.play.as_ref().unwrap())(&source)).unwrap();
        (capability.pause.as_ref().unwrap())(&source);
    }

    #[test]
    fn isolates_elements_by_provider_identity() {
        let first = create_wgpu_video_host();
        let second = create_wgpu_video_host();
        let first_capability = get_wgpu_video_host_capability(&first);
        let second_capability = get_wgpu_video_host_capability(&second);
        let source = block_on((first_capability.load_url.as_ref().unwrap())(
            &y4m_data_url(),
            None,
            None,
        ))
        .unwrap();
        assert_eq!((second_capability.get_width.as_ref().unwrap())(&source), 0.0);
        assert!(!(second_capability.is_ready.as_ref().unwrap())(&source));
        assert!(block_on((second_capability.play.as_ref().unwrap())(&source)).is_err());
        (second_capability.release_element.as_ref().unwrap())(&source);
        assert!((first_capability.is_ready.as_ref().unwrap())(&source));
    }

    #[test]
    fn never_resolves_a_dropped_source_through_an_unrelated_provider_handle() {
        let mut host = create_wgpu_video_host();
        let capability = get_wgpu_video_host_capability(&host).clone();
        let source = block_on((capability.load_url.as_ref().unwrap())(
            &y4m_data_url(),
            None,
            None,
        ))
        .unwrap();
        let external = external_source(&source);
        let unrelated = Arc::new(flight_host::HostImageSource {
            provider: get_wgpu_video_host_provider(&host).clone(),
            handle: Arc::new(()),
        });
        drop(source);

        assert_eq!((capability.get_width.as_ref().unwrap())(&unrelated), 0.0);
        (capability.release_element.as_ref().unwrap())(&unrelated);
        assert!(external.is_ready(2, 1));

        destroy_wgpu_video_host(&mut host);
        assert!(!external.is_ready(2, 1));
    }
}

mod destroy_wgpu_video_host {
    use super::*;

    #[test]
    fn is_idempotent_and_invalidates_sessions_and_retained_callbacks() {
        let mut host = create_wgpu_video_host();
        let capability = get_wgpu_video_host_capability(&host).clone();
        let source = block_on((capability.load_url.as_ref().unwrap())(
            &y4m_data_url(),
            None,
            None,
        ))
        .unwrap();
        let external = external_source(&source);
        destroy_wgpu_video_host(&mut host);
        destroy_wgpu_video_host(&mut host);
        assert!(!external.is_ready(2, 1));
        assert_eq!((external.width(), external.height()), (0, 0));
        assert!(!(capability.can_play_type)("video/x-yuv4mpeg"));
        assert!(block_on((capability.load_url.as_ref().unwrap())(
            &y4m_data_url(),
            None,
            None,
        ))
        .is_err());
    }

    #[test]
    fn release_makes_every_retained_source_clone_refuse_frames() {
        let host = create_wgpu_video_host();
        let capability = get_wgpu_video_host_capability(&host);
        let source = block_on((capability.load_url.as_ref().unwrap())(
            &y4m_data_url(),
            None,
            None,
        ))
        .unwrap();
        let clone = source.clone();
        let external = external_source(&source);
        (capability.release_element.as_ref().unwrap())(&source);
        (capability.release_element.as_ref().unwrap())(&source);
        assert!(!(capability.is_ready.as_ref().unwrap())(&clone));
        assert_eq!((capability.get_width.as_ref().unwrap())(&clone), 0.0);
        assert!(!external.is_ready(2, 1));
        assert!(block_on((capability.play.as_ref().unwrap())(&clone)).is_err());
    }
}

mod get_wgpu_video_host_capability {
    use super::*;

    #[test]
    fn carries_the_owners_provider_and_y4m_loader() {
        let host = create_wgpu_video_host();
        let capability = get_wgpu_video_host_capability(&host);
        assert!(Arc::ptr_eq(
            &capability.provider,
            get_wgpu_video_host_provider(&host)
        ));
        assert!(capability.load_url.is_some());
        assert!(capability.create_object_url.is_none());
        assert!(capability.attach_stream.is_none());
    }
}

mod get_wgpu_video_host_provider {
    use super::*;

    #[test]
    fn differs_between_independent_owners() {
        let first = create_wgpu_video_host();
        let second = create_wgpu_video_host();
        assert!(!Arc::ptr_eq(
            get_wgpu_video_host_provider(&first),
            get_wgpu_video_host_provider(&second)
        ));
    }
}

mod is_wgpu_video_host_destroyed {
    use super::*;

    #[test]
    fn changes_only_after_destroy() {
        let mut host = create_wgpu_video_host();
        assert!(!is_wgpu_video_host_destroyed(&host));
        destroy_wgpu_video_host(&mut host);
        assert!(is_wgpu_video_host_destroyed(&host));
    }
}
