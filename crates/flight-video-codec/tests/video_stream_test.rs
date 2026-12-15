//! flight-compiler: rust-only

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use flight_stream::{abort_controller, create_abort_controller};
use flight_video_codec::*;

// A scripted demuxer and decoder pair: the demuxer hands out `packets`, the decoder holds each
// packet's picture back by `delay` packets and releases the rest on finish.
struct ScriptDemuxer {
    packets: VecDeque<EncodedVideoPacket>,
    track: VideoTrackInfo,
}

struct ScriptDecoder {
    delay: usize,
    finished: Arc<Mutex<bool>>,
    held: VecDeque<VideoPicture>,
    picture_width: usize,
    ready: VecDeque<VideoPicture>,
}

impl VideoDemuxer for ScriptDemuxer {
    fn get_video_track(&self) -> &VideoTrackInfo {
        return &self.track;
    }

    fn read_video_packet(&mut self) -> Result<Option<EncodedVideoPacket>, VideoStreamFailure> {
        return Ok(self.packets.pop_front());
    }
}

impl VideoPacketDecoder for ScriptDecoder {
    fn finish_video_packets(&mut self) -> Result<(), VideoStreamFailure> {
        *self.finished.lock().unwrap() = true;
        self.ready.extend(self.held.drain(..));
        return Ok(());
    }

    fn receive_video_picture(&mut self) -> Result<Option<VideoPicture>, VideoStreamFailure> {
        return Ok(self.ready.pop_front());
    }

    fn send_video_packet(&mut self, packet: EncodedVideoPacket) -> Result<(), VideoStreamFailure> {
        let width = self.picture_width;
        self.held.push_back(create_gray_picture(
            width,
            2,
            packet.data[0],
            packet.timestamp_us,
        ));
        if self.held.len() > self.delay {
            self.ready.push_back(self.held.pop_front().unwrap());
        }
        return Ok(());
    }
}

fn create_gray_picture(width: usize, height: usize, luma: u8, timestamp_us: i64) -> VideoPicture {
    let (_, chroma) =
        get_video_picture_plane_lengths(width, height, VideoChromaSubsampling::Yuv420).unwrap();
    return VideoPicture {
        chroma: VideoChromaSubsampling::Yuv420,
        color_matrix: VideoColorMatrix::Bt601,
        color_range: VideoColorRange::Limited,
        duration_us: Some(1_000),
        height,
        timestamp_us,
        u: vec![128; chroma].into(),
        v: vec![128; chroma].into(),
        width,
        y: vec![luma; width * height].into(),
    };
}

fn create_packet(luma: u8, timestamp_us: i64) -> EncodedVideoPacket {
    return EncodedVideoPacket {
        data: Box::new([luma]),
        duration_us: Some(1_000),
        is_keyframe: false,
        timestamp_us,
    };
}

fn create_script_registry(
    packets: Vec<EncodedVideoPacket>,
    delay: usize,
    picture_width: usize,
    finished: Arc<Mutex<bool>>,
) -> VideoCodecRegistry {
    let mut registry = create_video_codec_registry();
    let packets = Arc::new(Mutex::new(Some(packets)));
    register_video_demuxer(
        &mut registry,
        "video/x-script",
        Arc::new(move |_, _| {
            return Ok(Box::new(ScriptDemuxer {
                packets: packets.lock().unwrap().take().unwrap_or_default().into(),
                track: VideoTrackInfo {
                    codec: "scrp".to_string(),
                    codec_private: Box::new([]),
                    height: 2,
                    width: 2,
                },
            }) as Box<dyn VideoDemuxer>);
        }),
    );
    register_video_packet_decoder(
        &mut registry,
        "scrp",
        Arc::new(move |_, _| {
            return Ok(Box::new(ScriptDecoder {
                delay,
                finished: finished.clone(),
                held: VecDeque::new(),
                picture_width,
                ready: VecDeque::new(),
            }) as Box<dyn VideoPacketDecoder>);
        }),
    );
    return registry;
}

fn open_script_stream(registry: &VideoCodecRegistry) -> VideoStream {
    let limits = create_video_stream_limits();
    return open_video_stream(registry, Arc::from([0u8]), "video/x-script", &limits, None).unwrap();
}

mod convert_video_picture_to_timed_frame {
    use super::*;

    fn convert_sample(
        matrix: VideoColorMatrix,
        range: VideoColorRange,
        luma: u8,
        cb: u8,
        cr: u8,
    ) -> [u8; 4] {
        let picture = VideoPicture {
            chroma: VideoChromaSubsampling::Yuv444,
            color_matrix: matrix,
            color_range: range,
            duration_us: None,
            height: 1,
            timestamp_us: 7,
            u: Box::new([cb]),
            v: Box::new([cr]),
            width: 1,
            y: Box::new([luma]),
        };
        let frame = convert_video_picture_to_timed_frame(&picture);
        assert_eq!(frame.timestamp_us, 7);
        return frame.data.as_ref().try_into().unwrap();
    }

    #[test]
    fn maps_limited_and_full_range_black_and_white() {
        for matrix in [VideoColorMatrix::Bt601, VideoColorMatrix::Bt709] {
            let limited = VideoColorRange::Limited;
            assert_eq!(
                convert_sample(matrix, limited, 16, 128, 128),
                [0, 0, 0, 255]
            );
            assert_eq!(
                convert_sample(matrix, limited, 235, 128, 128),
                [255, 255, 255, 255]
            );
            let full = VideoColorRange::Full;
            assert_eq!(convert_sample(matrix, full, 0, 128, 128), [0, 0, 0, 255]);
            assert_eq!(
                convert_sample(matrix, full, 255, 128, 128),
                [255, 255, 255, 255]
            );
        }
    }

    // Limited-range red is Y 81 Cb 90 Cr 240 under BT.601 and Y 63 Cb 102 Cr 240 under BT.709;
    // each decodes to red only under its own matrix.
    #[test]
    fn decodes_red_under_its_own_matrix() {
        let limited = VideoColorRange::Limited;
        let bt601 = convert_sample(VideoColorMatrix::Bt601, limited, 81, 90, 240);
        let bt709 = convert_sample(VideoColorMatrix::Bt709, limited, 63, 102, 240);
        for red in [bt601, bt709] {
            assert!(red[0] >= 253 && red[1] <= 2 && red[2] <= 2, "{red:?}");
        }
        let crossed = convert_sample(VideoColorMatrix::Bt709, limited, 81, 90, 240);
        assert!(
            crossed[1] > 10 || crossed[2] > 10 || crossed[0] < 245,
            "{crossed:?}"
        );
    }

    #[test]
    fn samples_subsampled_chroma_per_block_and_gray_without_chroma() {
        let picture = VideoPicture {
            chroma: VideoChromaSubsampling::Yuv420,
            color_matrix: VideoColorMatrix::Bt601,
            color_range: VideoColorRange::Full,
            duration_us: Some(5),
            height: 3,
            timestamp_us: 0,
            u: Box::new([128, 128, 128, 128]),
            v: Box::new([128, 255, 128, 128]),
            width: 3,
            y: Box::new([100; 9]),
        };
        let frame = convert_video_picture_to_timed_frame(&picture);
        let pixel = |x: usize, y: usize| &frame.data[(y * 3 + x) * 4..(y * 3 + x) * 4 + 4];
        assert_eq!(pixel(0, 0), pixel(1, 1));
        assert!(
            pixel(2, 0)[0] > pixel(1, 0)[0],
            "the second chroma column is redder"
        );
        assert_eq!(pixel(2, 2), pixel(0, 0));
        assert_eq!(frame.duration_us, Some(5));
        let gray = VideoPicture {
            chroma: VideoChromaSubsampling::Yuv400,
            u: Box::new([]),
            v: Box::new([]),
            ..picture
        };
        let frame = convert_video_picture_to_timed_frame(&gray);
        assert!(
            frame
                .data
                .chunks(4)
                .all(|pixel| pixel == [100, 100, 100, 255])
        );
    }
}

mod create_video_codec_registry {
    #[test]
    fn starts_empty() {
        let registry = flight_video_codec::create_video_codec_registry();
        assert!(registry.decoders.is_empty());
        assert!(registry.demuxers.is_empty());
    }
}

mod create_video_stream_failure {
    use super::*;

    #[test]
    fn carries_the_reason_and_message() {
        let failure = flight_video_codec::create_video_stream_failure(
            VideoStreamFailureReason::TruncatedInput,
            "short",
        );
        assert_eq!(failure.reason, VideoStreamFailureReason::TruncatedInput);
        assert_eq!(failure.message, "short");
    }
}

mod create_video_stream_limits {
    #[test]
    fn returns_documented_positive_bounds() {
        let limits = flight_video_codec::create_video_stream_limits();
        assert_eq!(limits.max_encoded_bytes, 256 * 1024 * 1024);
        assert_eq!(limits.max_packet_bytes, 16 * 1024 * 1024);
        assert_eq!((limits.max_width, limits.max_height), (8_192, 8_192));
        assert_eq!(limits.max_pending_pictures, 16);
        assert_eq!(limits.max_pictures, 1_048_576);
    }
}

mod get_video_picture_plane_lengths {
    use super::*;

    #[test]
    fn rounds_subsampled_axes_up() {
        let lengths = |chroma| flight_video_codec::get_video_picture_plane_lengths(5, 3, chroma);
        assert_eq!(lengths(VideoChromaSubsampling::Yuv400), Some((15, 0)));
        assert_eq!(lengths(VideoChromaSubsampling::Yuv420), Some((15, 6)));
        assert_eq!(lengths(VideoChromaSubsampling::Yuv422), Some((15, 9)));
        assert_eq!(lengths(VideoChromaSubsampling::Yuv444), Some((15, 15)));
        assert_eq!(
            flight_video_codec::get_video_picture_plane_lengths(
                usize::MAX,
                2,
                VideoChromaSubsampling::Yuv444
            ),
            None
        );
    }
}

mod get_video_stream_track {
    use super::*;

    #[test]
    fn returns_the_track_the_demuxer_selected() {
        let finished = Arc::new(Mutex::new(false));
        let registry = create_script_registry(vec![], 0, 2, finished);
        let stream = open_script_stream(&registry);
        let track = flight_video_codec::get_video_stream_track(&stream);
        assert_eq!(
            (track.codec.as_str(), track.width, track.height),
            ("scrp", 2, 2)
        );
    }
}

mod open_video_stream {
    use super::*;

    #[test]
    fn refuses_inputs_and_tracks_before_decoding() {
        let finished = Arc::new(Mutex::new(false));
        let registry = create_script_registry(vec![], 0, 2, finished);
        let limits = create_video_stream_limits();
        let reason = |bytes: &[u8], mime_type: &str, limits: &VideoStreamLimits| {
            return flight_video_codec::open_video_stream(
                &registry,
                Arc::from(bytes),
                mime_type,
                limits,
                None,
            )
            .err()
            .map(|failure| failure.reason);
        };
        assert_eq!(
            reason(&[], "video/x-script", &limits),
            Some(VideoStreamFailureReason::EmptyInput)
        );
        assert_eq!(
            reason(&[0], "video/x-unknown", &limits),
            Some(VideoStreamFailureReason::UnsupportedContainer)
        );
        let mut small = limits.clone();
        small.max_encoded_bytes = 1;
        assert_eq!(
            reason(&[0, 0], "video/x-script", &small),
            Some(VideoStreamFailureReason::InputTooLarge)
        );
        let mut narrow = limits.clone();
        narrow.max_width = 1;
        assert_eq!(
            reason(&[0], "video/x-script", &narrow),
            Some(VideoStreamFailureReason::ResourceLimitExceeded)
        );
        let mut zero = limits.clone();
        zero.max_pending_pictures = 0;
        assert_eq!(
            reason(&[0], "video/x-script", &zero),
            Some(VideoStreamFailureReason::ResourceLimitExceeded)
        );
        assert!(reason(&[0], "Video/X-Script; codecs=scrp", &limits).is_none());
    }

    #[test]
    fn reports_a_codec_without_a_registered_decoder() {
        let finished = Arc::new(Mutex::new(false));
        let mut registry = create_script_registry(vec![], 0, 2, finished);
        registry.decoders.clear();
        let limits = create_video_stream_limits();
        let failure = flight_video_codec::open_video_stream(
            &registry,
            Arc::from([0u8]),
            "video/x-script",
            &limits,
            None,
        )
        .err();
        assert_eq!(
            failure.map(|failure| failure.reason),
            Some(VideoStreamFailureReason::UnsupportedCodec)
        );
    }
}

mod read_video_stream_frame {
    use super::*;

    #[test]
    fn converts_each_picture_with_its_time() {
        let finished = Arc::new(Mutex::new(false));
        let registry = create_script_registry(vec![create_packet(235, 40_000)], 0, 2, finished);
        let mut stream = open_script_stream(&registry);
        let frame = flight_video_codec::read_video_stream_frame(&mut stream, None)
            .unwrap()
            .unwrap();
        assert_eq!(
            (frame.width, frame.height, frame.timestamp_us),
            (2, 2, 40_000)
        );
        assert!(
            frame
                .data
                .chunks(4)
                .all(|pixel| pixel == [255, 255, 255, 255])
        );
        assert!(
            flight_video_codec::read_video_stream_frame(&mut stream, None)
                .unwrap()
                .is_none()
        );
    }
}

mod read_video_stream_picture {
    use super::*;

    // A decoder with two pictures of delay still yields all three, in order, once the demuxer
    // ends and the stream finishes the decoder.
    #[test]
    fn drains_a_delayed_decoder_at_the_end_of_the_track() {
        let finished = Arc::new(Mutex::new(false));
        let packets = vec![
            create_packet(1, 0),
            create_packet(2, 10),
            create_packet(3, 20),
        ];
        let registry = create_script_registry(packets, 2, 2, finished.clone());
        let mut stream = open_script_stream(&registry);
        let mut seen = Vec::new();
        while let Some(picture) =
            flight_video_codec::read_video_stream_picture(&mut stream, None).unwrap()
        {
            seen.push((picture.y[0], picture.timestamp_us));
        }
        assert_eq!(seen, [(1, 0), (2, 10), (3, 20)]);
        assert!(*finished.lock().unwrap());
        assert!(
            flight_video_codec::read_video_stream_picture(&mut stream, None)
                .unwrap()
                .is_none()
        );
        assert_eq!(get_video_stream_track(&stream).codec, "scrp");
    }

    #[test]
    fn refuses_oversized_packets_and_pictures() {
        let finished = Arc::new(Mutex::new(false));
        let mut packet = create_packet(1, 0);
        packet.data = vec![1; 8].into();
        let registry = create_script_registry(vec![packet], 0, 2, finished.clone());
        let mut limits = create_video_stream_limits();
        limits.max_packet_bytes = 4;
        let mut stream =
            open_video_stream(&registry, Arc::from([0u8]), "video/x-script", &limits, None)
                .unwrap();
        let failure = flight_video_codec::read_video_stream_picture(&mut stream, None).unwrap_err();
        assert_eq!(
            failure.reason,
            VideoStreamFailureReason::ResourceLimitExceeded
        );

        let registry = create_script_registry(vec![create_packet(1, 0)], 0, 16, finished);
        let mut limits = create_video_stream_limits();
        limits.max_width = 8;
        let mut stream =
            open_video_stream(&registry, Arc::from([0u8]), "video/x-script", &limits, None)
                .unwrap();
        let failure = flight_video_codec::read_video_stream_picture(&mut stream, None).unwrap_err();
        assert_eq!(
            failure.reason,
            VideoStreamFailureReason::ResourceLimitExceeded
        );
    }

    #[test]
    fn stops_once_the_signal_aborts() {
        let finished = Arc::new(Mutex::new(false));
        let registry = create_script_registry(vec![create_packet(1, 0)], 0, 2, finished);
        let mut stream = open_script_stream(&registry);
        let controller = create_abort_controller();
        abort_controller(&controller, None);
        let failure =
            flight_video_codec::read_video_stream_picture(&mut stream, Some(&controller.signal))
                .unwrap_err();
        assert_eq!(failure.reason, VideoStreamFailureReason::Aborted);
    }
}

mod register_video_demuxer {
    use super::*;

    #[test]
    fn keys_by_lower_case_mime_essence() {
        let mut registry = create_video_codec_registry();
        flight_video_codec::register_video_demuxer(
            &mut registry,
            " Video/WebM ; codecs=vp9",
            Arc::new(|_, _| {
                return Err(create_video_stream_failure(
                    VideoStreamFailureReason::MalformedInput,
                    "unused",
                ));
            }),
        );
        assert!(registry.demuxers.contains_key("video/webm"));
    }
}

mod register_video_packet_decoder {
    use super::*;

    #[test]
    fn replaces_an_earlier_decoder_for_the_codec() {
        let finished = Arc::new(Mutex::new(false));
        let mut registry = create_script_registry(vec![create_packet(9, 0)], 0, 2, finished);
        flight_video_codec::register_video_packet_decoder(
            &mut registry,
            "scrp",
            Arc::new(|_, _| {
                return Err(create_video_stream_failure(
                    VideoStreamFailureReason::UnsupportedCodec,
                    "replaced",
                ));
            }),
        );
        let limits = create_video_stream_limits();
        let failure =
            open_video_stream(&registry, Arc::from([0u8]), "video/x-script", &limits, None).err();
        assert_eq!(failure.map(|failure| failure.message), Some("replaced"));
    }
}
