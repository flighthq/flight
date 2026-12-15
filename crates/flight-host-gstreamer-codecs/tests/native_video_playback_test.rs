//! Timed playback through the native video host with the installed GStreamer registered as its
//! H.264 and H.265 decoder. The reference streams are muxed into MP4 here; the codec layer's
//! pictures must match the published per-picture md5 list, and every seek in the native owner must
//! show the frame the codec layer decodes for that time. A native owner without the registration
//! refuses the same file.

use std::future::Future;
use std::sync::Arc;
use std::task::{Poll, Waker};

use flight_host::HostImageSource;
use flight_host_gstreamer_codecs::*;
use flight_host_video_codecs::register_video_codecs_host_stream_codecs;
use flight_host_video_native::*;
use flight_video_codec::*;

use crate::support::*;

fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = Box::pin(future);
    let mut context = std::task::Context::from_waker(Waker::noop());
    loop {
        match future.as_mut().poll(&mut context) {
            Poll::Ready(value) => return value,
            Poll::Pending => std::thread::yield_now(),
        }
    }
}

fn create_test_source_factory() -> NativeVideoSourceFactory {
    return Arc::new(|provider, source| HostImageSource {
        provider,
        handle: Arc::new(source),
    });
}

// The codec layer's view of the MP4 through the same registrations: each picture's I420 md5 and
// each frame's RGBA, in presentation order.
fn decode_mp4(api: &GstreamerApi, mp4: &[u8]) -> (Vec<String>, Vec<Vec<u8>>) {
    let mut registry = create_video_codec_registry();
    register_video_codecs_host_stream_codecs(&mut registry);
    register_gstreamer_video_packet_decoders(api, &mut registry);
    let limits = create_video_stream_limits();
    let mut stream =
        open_video_stream(&registry, Arc::from(mp4), "video/mp4", &limits, None).unwrap();
    let mut md5s = Vec::new();
    while let Some(picture) = read_video_stream_picture(&mut stream, None).unwrap() {
        let mut context = md5::Context::new();
        context.consume(&picture.y);
        context.consume(&picture.u);
        context.consume(&picture.v);
        md5s.push(format!("{:x}", context.finalize()));
    }
    let mut stream =
        open_video_stream(&registry, Arc::from(mp4), "video/mp4", &limits, None).unwrap();
    let mut frames = Vec::new();
    while let Some(frame) = read_video_stream_frame(&mut stream, None).unwrap() {
        frames.push(frame.data.into_vec());
    }
    return (md5s, frames);
}

fn load_blob(host: &NativeVideoHost, mp4: &[u8]) -> Result<Arc<HostImageSource>, String> {
    let capability = get_native_video_host_capability(host);
    let blob = create_native_video_blob(host, "video/mp4", mp4).unwrap();
    let url = (capability.create_object_url.as_ref().unwrap())(&blob);
    return block_on((capability.load_url.as_ref().unwrap())(&url, None, None))
        .map_err(|error| error.message);
}

fn visit_frame(source: &HostImageSource) -> Vec<u8> {
    let frames = source
        .handle
        .downcast_ref::<Arc<NativeVideoFrameSource>>()
        .expect("the test factory lends the native frame source");
    let mut visited = None;
    assert!(with_native_video_frame_source_rgba8_frame(
        frames,
        &mut |width, height, data| {
            assert_eq!((width, height), (320, 240));
            visited = Some(data.to_vec());
        }
    ));
    return visited.unwrap();
}

// Muxes the reference stream into MP4, checks the codec layer against the reference md5s, then
// plays it through a native owner with GStreamer registered and seeks to every frame.
fn verify_native_playback(name: &str, hevc: bool) {
    let Some(api) = load_test_gstreamer() else {
        return;
    };
    let Some((bytes, expected_md5s)) = read_reference_stream(name) else {
        return;
    };
    let units = split_annexb_nal_units(&bytes);
    let (record, samples) = get_length_prefixed_stream(&units, hevc);
    let (entry, record_kind) = if hevc {
        (b"hvc1", b"hvcC")
    } else {
        (b"avc1", b"avcC")
    };
    let mp4 = write_test_mp4(entry, record_kind, &record, 320, 240, &samples);
    let (md5s, expected) = decode_mp4(&api, &mp4);
    assert_eq!(
        md5s, expected_md5s,
        "the MP4 decodes to the reference pictures"
    );
    assert_eq!(expected.len(), 250);

    let default_host = create_native_video_host("test", create_test_source_factory());
    assert!(
        load_blob(&default_host, &mp4).is_err(),
        "a native owner without the registration refuses the stream"
    );

    let host = create_native_video_host_with_stream_codecs(
        "test",
        create_test_source_factory(),
        &|registry| register_gstreamer_video_packet_decoders(&api, registry),
    );
    let source = load_blob(&host, &mp4).unwrap();
    let capability = get_native_video_host_capability(&host);
    let duration = (capability.get_duration.as_ref().unwrap())(&source);
    assert!((duration - 10.0).abs() < 1e-9, "{duration}");
    for (index, frame) in expected.iter().enumerate() {
        for offset in [0.05, 0.5] {
            assert!(set_native_video_host_current_time(
                &host,
                &source,
                (index as f64 + offset) / 25.0
            ));
            assert!(
                visit_frame(&source) == *frame,
                "frame {index} at offset {offset}"
            );
        }
    }
    assert!(set_native_video_host_current_time(&host, &source, 60.0));
    assert!(visit_frame(&source) == *expected.last().unwrap());
}

mod create_native_video_host_with_stream_codecs {
    use super::*;

    #[test]
    fn plays_h264_in_mp4_through_the_installed_gstreamer() {
        verify_native_playback("test-25fps.h264", false);
    }

    #[test]
    fn plays_h265_in_mp4_through_the_installed_gstreamer() {
        verify_native_playback("test-25fps.hevc", true);
    }
}
