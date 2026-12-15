use std::sync::Arc;

use base64::Engine;
use flight_host::HostImageSource;
use flight_host_video_codecs::register_video_codecs_host_stream_codecs;
use flight_host_video_native::*;
use flight_video_codec::{
    VideoStreamFailureReason, create_video_codec_registry, create_video_stream_failure,
    create_video_stream_limits, open_video_stream, read_video_stream_frame, register_video_demuxer,
};

use crate::support::*;

// The RGBA frames the codec layer decodes from the same IVF, in presentation order: the oracle the
// native playback clock must show frame for frame.
fn decode_clip_frames(ivf: &[u8]) -> Vec<Vec<u8>> {
    let mut registry = create_video_codec_registry();
    register_video_codecs_host_stream_codecs(&mut registry);
    let limits = create_video_stream_limits();
    let mut stream = open_video_stream(&registry, Arc::from(ivf), "video/x-ivf", &limits, None)
        .expect("the clip opens through the registry");
    let mut frames = Vec::new();
    while let Some(frame) = read_video_stream_frame(&mut stream, None).unwrap() {
        frames.push(frame.data.into_vec());
    }
    return frames;
}

fn get_mean_red(frame: &[u8]) -> u32 {
    let total: u32 = frame.chunks(4).map(|pixel| u32::from(pixel[0])).sum();
    return total / (frame.len() / 4) as u32;
}

fn load_url(host: &NativeVideoHost, url: &str) -> Result<Arc<HostImageSource>, String> {
    let capability = get_native_video_host_capability(host);
    return block_on((capability.load_url.as_ref().unwrap())(url, None, None))
        .map_err(|error| error.message);
}

fn visit_frame(source: &NativeVideoFrameSource) -> (u32, u32, Vec<u8>) {
    let mut visited = None;
    let available =
        with_native_video_frame_source_rgba8_frame(source, &mut |width, height, data| {
            visited = Some((width, height, data.to_vec()));
        });
    assert!(available);
    return visited.unwrap();
}

// Seeks to every frame's start and midpoint and requires the frame the decoder produced for that
// time, then past the end, where the last frame holds.
fn verify_clip_playback(
    host: &NativeVideoHost,
    source: &Arc<HostImageSource>,
    expected: &[Vec<u8>],
) {
    let capability = get_native_video_host_capability(host);
    let frames = frame_source(source);
    assert_eq!(
        (capability.get_width.as_ref().unwrap())(source),
        CLIP_WIDTH as f32
    );
    assert_eq!(
        (capability.get_height.as_ref().unwrap())(source),
        CLIP_HEIGHT as f32
    );
    let rate = f64::from(CLIP_RATE);
    for (index, frame) in expected.iter().enumerate() {
        for offset in [0.05, 0.5] {
            assert!(set_native_video_host_current_time(
                host,
                source,
                (index as f64 + offset) / rate
            ));
            let (width, height, data) = visit_frame(&frames);
            assert_eq!((width, height), (CLIP_WIDTH as u32, CLIP_HEIGHT as u32));
            assert!(data == *frame, "frame {index} at offset {offset}");
        }
    }
    assert!(set_native_video_host_current_time(host, source, 10.0));
    assert!(visit_frame(&frames).2 == *expected.last().unwrap());
}

mod create_native_video_blob {
    use super::*;

    #[test]
    fn plays_a_webm_blob_through_the_stream_registry() {
        let packets = encode_av1_clip();
        let expected = decode_clip_frames(&write_clip_ivf(&packets));
        let host = create_test_native_video_host();
        let capability = get_native_video_host_capability(&host);
        let blob =
            create_native_video_blob(&host, "video/webm", &write_clip_webm(&packets)).unwrap();
        let url = (capability.create_object_url.as_ref().unwrap())(&blob);
        let source = load_url(&host, &url).unwrap();
        // WebM times are whole milliseconds, so the clip lasts 208 ms plus one 42 ms frame gap.
        let duration = (capability.get_duration.as_ref().unwrap())(&source);
        assert!((duration - 0.250).abs() < 0.002, "{duration}");
        verify_clip_playback(&host, &source, &expected);
    }
}

mod create_native_video_host {
    use super::*;

    // A real encoded AV1 clip played through the native owner: the IVF data URL decodes through the
    // stream registry, lasts six frames at 24 fps, and every seek shows the frame the codec layer
    // decodes for that time. The frames really differ: brightness rises frame by frame.
    #[test]
    fn plays_a_timed_av1_stream_frame_by_frame() {
        let packets = encode_av1_clip();
        let ivf = write_clip_ivf(&packets);
        let expected = decode_clip_frames(&ivf);
        assert_eq!(expected.len(), CLIP_FRAMES);
        let reds: Vec<u32> = expected.iter().map(|frame| get_mean_red(frame)).collect();
        assert!(
            reds.windows(2).all(|pair| pair[1] > pair[0] + 15),
            "{reds:?}"
        );

        let host = flight_host_video_native::create_native_video_host(
            "test",
            Arc::new(|provider, source| HostImageSource {
                provider,
                handle: Arc::new(source),
            }),
        );
        let capability = get_native_video_host_capability(&host);
        assert!((capability.can_play_type)("video/x-ivf"));
        let encoded = base64::engine::general_purpose::STANDARD.encode(&ivf);
        let source = load_url(&host, &format!("data:video/x-ivf;base64,{encoded}")).unwrap();
        let duration = (capability.get_duration.as_ref().unwrap())(&source);
        assert!((duration - CLIP_FRAMES as f64 / f64::from(CLIP_RATE)).abs() < 1e-9);
        assert!((capability.is_ready.as_ref().unwrap())(&source));
        verify_clip_playback(&host, &source, &expected);
    }

    #[test]
    fn refuses_unknown_containers_and_unplayable_types() {
        let host = create_test_native_video_host();
        let encoded = base64::engine::general_purpose::STANDARD.encode(b"not a video stream");
        let error = load_url(&host, &format!("data:video/webm;base64,{encoded}")).unwrap_err();
        assert_eq!(error, "native video bytes are not a known container");
        let error = load_url(&host, "data:video/quicktime;base64,AAAA").unwrap_err();
        assert_eq!(
            error,
            "native video host accepts base64 data URLs of a playable video type"
        );
    }
}

mod create_native_video_host_with_stream_codecs {
    use super::*;

    // The registration runs once and adds to the built-in registry: the added container type
    // becomes playable on this owner only, and the built-in AV1 path still plays frame by frame.
    #[test]
    fn adds_registrations_beside_the_built_in_codecs() {
        let calls = std::sync::atomic::AtomicUsize::new(0);
        let host = create_native_video_host_with_stream_codecs(
            "test",
            Arc::new(|provider, source| HostImageSource {
                provider,
                handle: Arc::new(source),
            }),
            &|registry| {
                calls.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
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
            },
        );
        assert_eq!(calls.load(std::sync::atomic::Ordering::Relaxed), 1);
        let can_play = |host: &NativeVideoHost, mime_type: &str| {
            let capability = get_native_video_host_capability(host);
            return (capability.can_play_type)(mime_type);
        };
        assert!(can_play(&host, "video/x-flight-test"));
        assert!(can_play(&host, "video/webm"));
        assert!(!can_play(
            &create_test_native_video_host(),
            "video/x-flight-test"
        ));

        let packets = encode_av1_clip();
        let ivf = write_clip_ivf(&packets);
        let expected = decode_clip_frames(&ivf);
        let encoded = base64::engine::general_purpose::STANDARD.encode(&ivf);
        let source = load_url(&host, &format!("data:video/x-ivf;base64,{encoded}")).unwrap();
        verify_clip_playback(&host, &source, &expected);
    }
}

mod destroy_native_video_host {
    use super::*;

    #[test]
    fn releases_stream_sessions_and_refuses_frames() {
        let packets = encode_av1_clip();
        let encoded = base64::engine::general_purpose::STANDARD.encode(write_clip_ivf(&packets));
        let mut host = create_test_native_video_host();
        let source = load_url(&host, &format!("data:video/x-ivf;base64,{encoded}")).unwrap();
        let frames = frame_source(&source);
        assert!(is_native_video_frame_source_ready(&frames));
        destroy_native_video_host(&mut host);
        assert!(is_native_video_host_destroyed(&host));
        assert!(!is_native_video_frame_source_ready(&frames));
        assert!(!with_native_video_frame_source_rgba8_frame(
            &frames,
            &mut |_, _, _| {}
        ));
        assert_eq!(get_native_video_frame_source_width(&frames), 0);
        assert_eq!(get_native_video_frame_source_height(&frames), 0);
    }
}

mod get_native_video_frame_source_height {
    use super::*;

    #[test]
    fn reports_the_showing_frame_until_release() {
        let host = create_test_native_video_host();
        let capability = get_native_video_host_capability(&host);
        let source = load_url(&host, &y4m_data_url()).unwrap();
        let frames = frame_source(&source);
        assert_eq!(
            flight_host_video_native::get_native_video_frame_source_height(&frames),
            1
        );
        (capability.release_element.as_ref().unwrap())(&source);
        assert_eq!(
            flight_host_video_native::get_native_video_frame_source_height(&frames),
            0
        );
    }
}

mod get_native_video_frame_source_width {
    use super::*;

    #[test]
    fn reports_the_showing_frame_until_release() {
        let host = create_test_native_video_host();
        let capability = get_native_video_host_capability(&host);
        let source = load_url(&host, &y4m_data_url()).unwrap();
        let frames = frame_source(&source);
        assert_eq!(
            flight_host_video_native::get_native_video_frame_source_width(&frames),
            2
        );
        (capability.release_element.as_ref().unwrap())(&source);
        assert_eq!(
            flight_host_video_native::get_native_video_frame_source_width(&frames),
            0
        );
    }
}

mod get_native_video_host_capability {
    use super::*;

    #[test]
    fn lends_one_capability_for_the_owner() {
        let host = create_test_native_video_host();
        let first = flight_host_video_native::get_native_video_host_capability(&host);
        let second = flight_host_video_native::get_native_video_host_capability(&host);
        assert!(std::ptr::eq(first, second));
        assert!(Arc::ptr_eq(
            &first.provider,
            get_native_video_host_provider(&host)
        ));
    }
}

mod get_native_video_host_provider {
    use super::*;

    #[test]
    fn matches_every_loaded_source() {
        let host = create_test_native_video_host();
        let source = load_url(&host, &y4m_data_url()).unwrap();
        assert!(Arc::ptr_eq(
            &source.provider,
            get_native_video_host_provider(&host)
        ));
    }
}

mod is_native_video_frame_source_ready {
    use super::*;

    #[test]
    fn turns_false_once_the_element_is_released() {
        let host = create_test_native_video_host();
        let capability = get_native_video_host_capability(&host);
        let source = load_url(&host, &y4m_data_url()).unwrap();
        let frames = frame_source(&source);
        assert!(flight_host_video_native::is_native_video_frame_source_ready(&frames));
        (capability.release_element.as_ref().unwrap())(&source);
        assert!(!flight_host_video_native::is_native_video_frame_source_ready(&frames));
    }
}

mod is_native_video_host_destroyed {
    use super::*;

    #[test]
    fn changes_after_destroy() {
        let mut host = create_test_native_video_host();
        assert!(!flight_host_video_native::is_native_video_host_destroyed(
            &host
        ));
        destroy_native_video_host(&mut host);
        assert!(flight_host_video_native::is_native_video_host_destroyed(
            &host
        ));
    }
}

mod set_native_video_host_current_time {
    use super::*;

    #[test]
    fn refuses_non_finite_times_and_foreign_sources() {
        let host = create_test_native_video_host();
        let other = create_test_native_video_host();
        let source = load_url(&host, &y4m_data_url()).unwrap();
        let foreign = load_url(&other, &y4m_data_url()).unwrap();
        assert!(flight_host_video_native::set_native_video_host_current_time(&host, &source, 0.5));
        assert!(
            !flight_host_video_native::set_native_video_host_current_time(&host, &source, f64::NAN)
        );
        assert!(
            !flight_host_video_native::set_native_video_host_current_time(&host, &foreign, 0.5)
        );
    }
}

mod with_native_video_frame_source_rgba8_frame {
    use super::*;

    // Y4M keeps its fixed frame clock: two frames at 2 fps switch exactly at half a second.
    #[test]
    fn keeps_the_y4m_fixed_rate_clock() {
        let host = create_test_native_video_host();
        let source = load_url(&host, &y4m_data_url()).unwrap();
        let frames = frame_source(&source);
        assert_eq!(get_native_video_frame_source_width(&frames), 2);
        assert_eq!(get_native_video_frame_source_height(&frames), 1);
        let capability = get_native_video_host_capability(&host);
        assert_eq!((capability.get_duration.as_ref().unwrap())(&source), 1.0);
        assert!(set_native_video_host_current_time(&host, &source, 0.499));
        let first = visit_frame(&frames).2;
        assert!(set_native_video_host_current_time(&host, &source, 0.5));
        let second = visit_frame(&frames).2;
        assert_ne!(first, second);
        assert_eq!(&first[..4], &[255, 0, 0, 255]);
    }
}

fn y4m_data_url() -> String {
    let mut bytes = b"YUV4MPEG2 W2 H1 F2:1 Ip C444\n".to_vec();
    bytes.extend_from_slice(b"FRAME\n");
    bytes.extend_from_slice(&[81, 81, 90, 90, 240, 240]);
    bytes.extend_from_slice(b"FRAME\n");
    bytes.extend_from_slice(&[41, 41, 240, 240, 110, 110]);
    let encoded = base64::engine::general_purpose::STANDARD.encode(bytes);
    return format!("data:video/x-yuv4mpeg;base64,{encoded}");
}
