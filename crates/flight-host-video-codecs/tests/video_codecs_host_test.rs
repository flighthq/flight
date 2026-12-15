use std::sync::Arc;

use flight_host_video_codecs::*;
use flight_stream::{abort_controller, create_abort_controller};
use flight_video_codec::*;

use crate::support::{block_on, encode_y4m_420, encode_y4m_444};
use crate::video_media::*;

fn valid_y4m() -> Vec<u8> {
    return encode_y4m_444(1, 1, 1, 1, &[(&[81], &[90], &[240])]);
}

mod create_video_codecs_host {
    use super::*;

    #[test]
    fn creates_a_ready_bounded_host() {
        let host = create_video_codecs_host(None).unwrap();
        assert!(!is_video_codecs_host_disposed(&host));
        assert!(
            get_video_codecs_host_decode_capabilities(&host)
                .y4m
                .is_some()
        );
    }
}

mod create_video_codecs_host_options {
    use super::*;

    #[test]
    fn returns_documented_positive_bounds() {
        let options = create_video_codecs_host_options();
        assert_eq!(options.max_decoded_bytes, 256 * 1024 * 1024);
        assert_eq!(options.max_encoded_bytes, 256 * 1024 * 1024);
        assert_eq!(options.max_frames, 4_096);
        assert_eq!(options.max_header_bytes, 4 * 1024);
        assert_eq!((options.max_width, options.max_height), (16_384, 16_384));
    }
}

mod decode_video_with_video_codecs_host {
    use super::*;

    #[test]
    fn decodes_c420_and_c444_with_real_dimensions_frame_rate_and_colors() {
        let host = create_video_codecs_host(None).unwrap();
        let c444 = encode_y4m_444(2, 1, 30, 1, &[(&[81, 145], &[90, 54], &[240, 34])]);
        let decoded =
            decode_video_with_video_codecs_host(&host, &c444, "video/x-yuv4mpeg; codecs=y4m", None)
                .unwrap();
        assert_eq!((decoded.width, decoded.height), (2, 1));
        assert_eq!((decoded.frame_rate_num, decoded.frame_rate_den), (30, 1));
        assert_eq!(
            decoded.frames[0].data.as_ref(),
            &[255, 0, 0, 255, 0, 255, 1, 255]
        );

        let c420 = encode_y4m_420(2, 2, &[41; 4], &[240], &[110]);
        let decoded =
            decode_video_with_video_codecs_host(&host, &c420, "video/x-yuv4mpeg", None).unwrap();
        assert_eq!((decoded.width, decoded.height), (2, 2));
        for pixel in decoded.frames[0].data.chunks_exact(4) {
            assert_eq!(pixel, [0, 0, 255, 255]);
        }
    }
}

mod dispose_video_codecs_host {
    use super::*;

    #[test]
    fn fails_retained_stream_demuxers_closed_after_disposal() {
        let mut host = create_video_codecs_host(None).unwrap();
        let registry = get_video_codecs_host_decode_capabilities(&host)
            .streams
            .clone()
            .unwrap()
            .registry;
        dispose_video_codecs_host(&mut host);
        let bytes = write_ivf(b"VP80", 2, 2, 30, 1, &[]);
        let limits = create_video_stream_limits();
        let failure =
            open_video_stream(&registry, bytes.into(), "video/x-ivf", &limits, None).err();
        assert_eq!(
            failure.map(|failure| failure.reason),
            Some(VideoStreamFailureReason::DecoderFailed)
        );
    }

    #[test]
    fn is_idempotent_and_invalidates_retained_decode_callbacks() {
        let mut host = create_video_codecs_host(None).unwrap();
        let decode = get_video_codecs_host_decode_capabilities(&host)
            .y4m
            .as_ref()
            .unwrap()
            .decode
            .clone();
        dispose_video_codecs_host(&mut host);
        dispose_video_codecs_host(&mut host);
        let signal = create_abort_controller().signal;
        assert!(block_on(decode(valid_y4m(), signal)).is_none());
    }
}

mod explain_video_codecs_host_decode {
    use super::*;

    #[test]
    fn distinguishes_abort_malformed_truncated_unsupported_and_empty_inputs() {
        let host = create_video_codecs_host(None).unwrap();
        let mut controller = create_abort_controller();
        abort_controller(&mut controller, None);
        assert_eq!(
            explain_video_codecs_host_decode(
                &host,
                &valid_y4m(),
                "video/x-yuv4mpeg",
                Some(&controller.signal),
            )
            .reason,
            VideoCodecsHostDecodeExplanationReason::Aborted
        );
        let cases: Vec<(Vec<u8>, &str, VideoCodecsHostDecodeExplanationReason)> = vec![
            (
                Vec::new(),
                "video/x-yuv4mpeg",
                VideoCodecsHostDecodeExplanationReason::EmptyInput,
            ),
            (
                b"YUV4MPEG2 W1 H1 F1:1 Ip C444".to_vec(),
                "video/x-yuv4mpeg",
                VideoCodecsHostDecodeExplanationReason::TruncatedInput,
            ),
            (
                b"not-y4m\n".to_vec(),
                "video/x-yuv4mpeg",
                VideoCodecsHostDecodeExplanationReason::MalformedInput,
            ),
            (
                b"YUV4MPEG2 W1 H1 F1:1 It C444\n".to_vec(),
                "video/x-yuv4mpeg",
                VideoCodecsHostDecodeExplanationReason::UnsupportedInterlace,
            ),
            (
                b"YUV4MPEG2 W1 H1 F1:1 Ip C422\n".to_vec(),
                "video/x-yuv4mpeg",
                VideoCodecsHostDecodeExplanationReason::UnsupportedChroma,
            ),
            (
                valid_y4m(),
                "video/mp4",
                VideoCodecsHostDecodeExplanationReason::UnsupportedMimeType,
            ),
        ];
        for (bytes, mime_type, reason) in cases {
            assert_eq!(
                explain_video_codecs_host_decode(&host, &bytes, mime_type, None).reason,
                reason
            );
        }
    }

    #[test]
    fn enforces_every_encoded_layout_and_decoded_storage_bound() {
        let bytes = encode_y4m_444(
            2,
            1,
            24,
            1,
            &[
                (&[81, 81], &[90, 90], &[240, 240]),
                (&[145, 145], &[54, 54], &[34, 34]),
            ],
        );
        let cases = [
            VideoCodecsHostOptions {
                max_encoded_bytes: bytes.len() - 1,
                ..create_video_codecs_host_options()
            },
            VideoCodecsHostOptions {
                max_width: 1,
                ..create_video_codecs_host_options()
            },
            VideoCodecsHostOptions {
                max_frames: 1,
                ..create_video_codecs_host_options()
            },
            VideoCodecsHostOptions {
                max_decoded_bytes: 8,
                ..create_video_codecs_host_options()
            },
            VideoCodecsHostOptions {
                max_header_bytes: 8,
                ..create_video_codecs_host_options()
            },
        ];
        for (index, options) in cases.into_iter().enumerate() {
            let host = create_video_codecs_host(Some(&options)).unwrap();
            let expected = if index == 0 {
                VideoCodecsHostDecodeExplanationReason::InputTooLarge
            } else {
                VideoCodecsHostDecodeExplanationReason::ResourceLimitExceeded
            };
            assert_eq!(
                explain_video_codecs_host_decode(&host, &bytes, "video/x-yuv4mpeg", None,).reason,
                expected
            );
        }
    }
}

mod explain_video_codecs_host_options {
    use super::*;

    #[test]
    fn rejects_each_zero_limit() {
        let cases = [
            (
                VideoCodecsHostOptions {
                    max_decoded_bytes: 0,
                    ..create_video_codecs_host_options()
                },
                VideoCodecsHostOptionsExplanationReason::MaxDecodedBytesZero,
            ),
            (
                VideoCodecsHostOptions {
                    max_encoded_bytes: 0,
                    ..create_video_codecs_host_options()
                },
                VideoCodecsHostOptionsExplanationReason::MaxEncodedBytesZero,
            ),
            (
                VideoCodecsHostOptions {
                    max_frames: 0,
                    ..create_video_codecs_host_options()
                },
                VideoCodecsHostOptionsExplanationReason::MaxFramesZero,
            ),
            (
                VideoCodecsHostOptions {
                    max_header_bytes: 0,
                    ..create_video_codecs_host_options()
                },
                VideoCodecsHostOptionsExplanationReason::MaxHeaderBytesZero,
            ),
            (
                VideoCodecsHostOptions {
                    max_height: 0,
                    ..create_video_codecs_host_options()
                },
                VideoCodecsHostOptionsExplanationReason::MaxHeightZero,
            ),
            (
                VideoCodecsHostOptions {
                    max_width: 0,
                    ..create_video_codecs_host_options()
                },
                VideoCodecsHostOptionsExplanationReason::MaxWidthZero,
            ),
        ];
        for (options, reason) in cases {
            assert!(create_video_codecs_host(Some(&options)).is_none());
            assert_eq!(explain_video_codecs_host_options(&options).reason, reason);
        }
    }
}

mod get_video_codecs_host_decode_capabilities {
    use super::*;

    // The always-compiled IVF demuxer stands for the registry; the full default set is checked
    // under register_video_codecs_host_stream_codecs.
    #[test]
    fn exposes_the_y4m_slot_beside_the_stream_registry() {
        let host = create_video_codecs_host(None).unwrap();
        let capabilities = get_video_codecs_host_decode_capabilities(&host);
        assert!(capabilities.y4m.is_some());
        let streams = capabilities.streams.as_ref().unwrap();
        assert!(Arc::ptr_eq(
            &streams.provider,
            get_video_codecs_host_provider(&host)
        ));
        assert!(streams.registry.demuxers.contains_key("video/x-ivf"));
    }
}

mod get_video_codecs_host_provider {
    use super::*;

    #[test]
    fn matches_the_provider_on_the_borrowed_decode_slot() {
        let host = create_video_codecs_host(None).unwrap();
        let slot = get_video_codecs_host_decode_capabilities(&host)
            .y4m
            .as_ref()
            .unwrap();
        assert!(Arc::ptr_eq(
            get_video_codecs_host_provider(&host),
            &slot.provider
        ));
    }
}

mod is_video_codecs_host_disposed {
    use super::*;

    #[test]
    fn changes_after_dispose() {
        let mut host = create_video_codecs_host(None).unwrap();
        assert!(!is_video_codecs_host_disposed(&host));
        dispose_video_codecs_host(&mut host);
        assert!(is_video_codecs_host_disposed(&host));
    }
}

mod register_video_codecs_host_stream_codecs {
    use super::*;

    #[test]
    #[cfg(all(
        feature = "av1",
        feature = "mp4",
        feature = "ogg",
        feature = "vp8",
        feature = "vp9",
        feature = "webm"
    ))]
    fn registers_every_default_container_and_codec() {
        let mut registry = create_video_codec_registry();
        register_video_codecs_host_stream_codecs(&mut registry);
        for mime_type in [
            "video/mp4",
            "video/ogg",
            "video/webm",
            "video/x-ivf",
            "video/x-matroska",
        ] {
            assert!(registry.demuxers.contains_key(mime_type), "{mime_type}");
        }
        for codec in [VIDEO_CODEC_AV1, VIDEO_CODEC_VP8, VIDEO_CODEC_VP9] {
            assert!(registry.decoders.contains_key(codec), "{codec}");
        }
    }

    #[test]
    fn stops_at_the_picture_limit() {
        let registry = create_echo_registry(register_video_codecs_host_stream_codecs, "test");
        let frames = [[1u8], [2], [3]];
        let packets: Vec<_> = frames
            .iter()
            .enumerate()
            .map(|(index, data)| MuxedPacket {
                data,
                is_keyframe: false,
                ticks: index as u64,
            })
            .collect();
        let bytes = write_ivf(b"TEST", 2, 2, 30, 1, &packets);
        let mut limits = create_video_stream_limits();
        limits.max_pictures = 2;
        let mut stream =
            open_video_stream(&registry, bytes.into(), "video/x-ivf", &limits, None).unwrap();
        assert!(
            read_video_stream_picture(&mut stream, None)
                .unwrap()
                .is_some()
        );
        assert!(
            read_video_stream_picture(&mut stream, None)
                .unwrap()
                .is_some()
        );
        let failure = read_video_stream_picture(&mut stream, None).unwrap_err();
        assert_eq!(
            failure.reason,
            VideoStreamFailureReason::ResourceLimitExceeded
        );
    }

    #[test]
    fn stops_when_the_signal_aborts() {
        let registry = create_echo_registry(register_video_codecs_host_stream_codecs, "test");
        let bytes = write_ivf(
            b"TEST",
            2,
            2,
            30,
            1,
            &[MuxedPacket {
                data: &[1],
                is_keyframe: false,
                ticks: 0,
            }],
        );
        let controller = create_abort_controller();
        let limits = create_video_stream_limits();
        let mut stream = open_video_stream(
            &registry,
            bytes.into(),
            "video/x-ivf",
            &limits,
            Some(&controller.signal),
        )
        .unwrap();
        abort_controller(&controller, None);
        let failure = read_video_stream_picture(&mut stream, Some(&controller.signal)).unwrap_err();
        assert_eq!(failure.reason, VideoStreamFailureReason::Aborted);
    }
}
