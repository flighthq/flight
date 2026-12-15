use std::future::Future;
use std::sync::Arc;
use std::task::{Poll, Waker};

use flight_host::HostImageSource;
use flight_host_video_native::*;
use rav1e::prelude::*;

pub(crate) const CLIP_FRAMES: usize = 6;
pub(crate) const CLIP_HEIGHT: usize = 48;
pub(crate) const CLIP_RATE: u32 = 24;
pub(crate) const CLIP_WIDTH: usize = 64;

pub(crate) fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = Box::pin(future);
    let mut context = std::task::Context::from_waker(Waker::noop());
    loop {
        match future.as_mut().poll(&mut context) {
            Poll::Ready(value) => return value,
            Poll::Pending => std::thread::yield_now(),
        }
    }
}

pub(crate) fn create_test_native_video_host() -> NativeVideoHost {
    return create_native_video_host(
        "test",
        Arc::new(|provider, source| HostImageSource {
            provider,
            handle: Arc::new(source),
        }),
    );
}

// A real AV1 clip: CLIP_FRAMES frames whose luma ramps brighter frame by frame over a diagonal
// gradient, encoded by rav1e at CLIP_RATE frames per second. Each packet is one shown frame.
// rav1e builds its encoder configuration by setting fields on its default.
#[allow(clippy::field_reassign_with_default)]
pub(crate) fn encode_av1_clip() -> Vec<Vec<u8>> {
    let mut config = EncoderConfig::default();
    config.width = CLIP_WIDTH;
    config.height = CLIP_HEIGHT;
    config.time_base = Rational::new(1, u64::from(CLIP_RATE));
    config.speed_settings = SpeedSettings::from_preset(10);
    config.low_latency = true;
    config.min_key_frame_interval = 0;
    config.max_key_frame_interval = 60;
    let mut context: rav1e::Context<u8> = Config::new()
        .with_encoder_config(config)
        .with_threads(1)
        .new_context()
        .expect("a valid rav1e configuration");
    for index in 0..CLIP_FRAMES {
        let mut frame = context.new_frame();
        for (plane_index, plane) in frame.planes.iter_mut().enumerate() {
            let width = plane.cfg.width;
            for (row, line) in plane.rows_iter_mut().enumerate() {
                for (column, sample) in line[..width].iter_mut().enumerate() {
                    *sample = if plane_index == 0 {
                        (40 + index * 30 + (row + column) / 4) as u8
                    } else {
                        128
                    };
                }
            }
        }
        context.send_frame(frame).expect("rav1e accepts the frame");
    }
    context.flush();
    let mut packets = Vec::new();
    loop {
        match context.receive_packet() {
            Ok(packet) => packets.push(packet.data),
            Err(EncoderStatus::Encoded) => continue,
            Err(EncoderStatus::LimitReached) => break,
            Err(status) => panic!("rav1e failed: {status:?}"),
        }
    }
    assert_eq!(packets.len(), CLIP_FRAMES);
    return packets;
}

pub(crate) fn frame_source(source: &HostImageSource) -> Arc<NativeVideoFrameSource> {
    return source
        .handle
        .downcast_ref::<Arc<NativeVideoFrameSource>>()
        .expect("the test factory lends the native frame source")
        .clone();
}

// IVF with a 1/CLIP_RATE time base; packet `index` sits at tick `index`.
pub(crate) fn write_clip_ivf(packets: &[Vec<u8>]) -> Vec<u8> {
    let mut bytes = b"DKIF".to_vec();
    bytes.extend_from_slice(&0u16.to_le_bytes());
    bytes.extend_from_slice(&32u16.to_le_bytes());
    bytes.extend_from_slice(b"AV01");
    bytes.extend_from_slice(&(CLIP_WIDTH as u16).to_le_bytes());
    bytes.extend_from_slice(&(CLIP_HEIGHT as u16).to_le_bytes());
    bytes.extend_from_slice(&CLIP_RATE.to_le_bytes());
    bytes.extend_from_slice(&1u32.to_le_bytes());
    bytes.extend_from_slice(&(packets.len() as u32).to_le_bytes());
    bytes.extend_from_slice(&0u32.to_le_bytes());
    for (index, packet) in packets.iter().enumerate() {
        bytes.extend_from_slice(&(packet.len() as u32).to_le_bytes());
        bytes.extend_from_slice(&(index as u64).to_le_bytes());
        bytes.extend_from_slice(packet);
    }
    return bytes;
}

// WebM with a 1 ms timestamp scale and every packet as a SimpleBlock of one cluster, timed in
// whole milliseconds at CLIP_RATE.
pub(crate) fn write_clip_webm(packets: &[Vec<u8>]) -> Vec<u8> {
    let element = |id: &[u8], payload: &[u8]| {
        let mut bytes = id.to_vec();
        bytes.push(0x01);
        bytes.extend_from_slice(&(payload.len() as u64).to_be_bytes()[1..]);
        bytes.extend_from_slice(payload);
        return bytes;
    };
    let header = element(
        &[0x1a, 0x45, 0xdf, 0xa3],
        &[
            element(&[0x42, 0x82], b"webm"),
            element(&[0x42, 0x87], &[4]),
            element(&[0x42, 0x85], &[2]),
        ]
        .concat(),
    );
    let info = element(
        &[0x15, 0x49, 0xa9, 0x66],
        &[
            element(&[0x2a, 0xd7, 0xb1], &1_000_000u32.to_be_bytes()),
            element(&[0x4d, 0x80], b"flight"),
            element(&[0x57, 0x41], b"flight"),
        ]
        .concat(),
    );
    let video = element(
        &[0xe0],
        &[
            element(&[0xb0], &(CLIP_WIDTH as u16).to_be_bytes()),
            element(&[0xba], &(CLIP_HEIGHT as u16).to_be_bytes()),
        ]
        .concat(),
    );
    let entry = element(
        &[0xae],
        &[
            element(&[0xd7], &[1]),
            element(&[0x73, 0xc5], &[1]),
            element(&[0x83], &[1]),
            element(&[0x86], b"V_AV1"),
            video,
        ]
        .concat(),
    );
    let tracks = element(&[0x16, 0x54, 0xae, 0x6b], &entry);
    let mut cluster = element(&[0xe7], &[0]);
    for (index, packet) in packets.iter().enumerate() {
        let milliseconds = (index as u32 * 1_000 / CLIP_RATE) as i16;
        let mut block = vec![0x81];
        block.extend_from_slice(&milliseconds.to_be_bytes());
        block.push(if index == 0 { 0x80 } else { 0 });
        block.extend_from_slice(packet);
        cluster.extend_from_slice(&element(&[0xa3], &block));
    }
    let segment = element(
        &[0x18, 0x53, 0x80, 0x67],
        &[info, tracks, element(&[0x1f, 0x43, 0xb6, 0x75], &cluster)].concat(),
    );
    return [header, segment].concat();
}
