//! Reference streams and test-only demuxing for the GStreamer decoders. The streams are fetched on
//! request into the gitignored fixture cache and verified by sha256; nothing but the recipe and the
//! hashes is committed.

use std::collections::VecDeque;
use std::future::Future;
use std::path::PathBuf;
use std::process::Command;
use std::sync::{Arc, Mutex, RwLock};
use std::task::{Context, Poll, Waker};

use flight_entity::{Ref, Uint8Array};

use flight_video_codec::*;

const STREAM_SOURCE: &str = "https://raw.githubusercontent.com/chromium/chromium/bee5ad6727b9b58456e3612489ae8831850df7de/media/test/data";

const STREAM_HASHES: &[(&str, &str)] = &[
    (
        "sfx.adts",
        "37fbe1221a9da383f857b2ce9407892386be93da1f3101545917866476c93cad",
    ),
    (
        "sfx.m4a",
        "55d22abaade1ba04cc7a5063c4d5ef008be82965b1a1ef6675c3bce6d30acb77",
    ),
    (
        "test-25fps.h264",
        "c018857e2eb964837dc033d77e56505e2417494f6542864b71a33c6895077db8",
    ),
    (
        "test-25fps.h264.json",
        "bd01f3d8ebbb19cce5765c0c2451c1c65c877707d4b4f3de1c659aa6ee2afc3c",
    ),
    (
        "test-25fps.hevc",
        "4cb52ca41a34f28c951324e6e08c5cdd41159e66c6faf11bb46071a354c4e45b",
    ),
    (
        "test-25fps.hevc.json",
        "131ef61d61221b5657ab05ebd08458fb4bf77c171e23e0d0d405b4a5dc9fbc8a",
    ),
];

/// Polls `future` to completion on this thread.
pub(crate) fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = Box::pin(future);
    let mut context = Context::from_waker(Waker::noop());
    loop {
        match future.as_mut().poll(&mut context) {
            Poll::Ready(value) => return value,
            Poll::Pending => std::thread::yield_now(),
        }
    }
}

pub(crate) fn create_byte_handle(bytes: &[u8]) -> Ref<Box<Uint8Array>> {
    return Arc::new(RwLock::new(bytes.to_vec().into_boxed_slice()));
}

/// The installed GStreamer, or `None` (with the reason printed) on a machine without one.
pub(crate) fn load_test_gstreamer() -> Option<flight_host_gstreamer_codecs::GstreamerApi> {
    let api = flight_host_gstreamer_codecs::load_gstreamer_api();
    if api.is_none() {
        eprintln!(
            "skipping: GStreamer is not installed ({:?})",
            flight_host_gstreamer_codecs::explain_gstreamer_api()
        );
    }
    return api;
}

/// The elementary stream's bytes and its per-picture I420 md5 list, or `None` (with the reason
/// printed) when absent. `FLIGHT_VIDEO_VECTORS_FETCH=1` fetches a missing file with curl.
pub(crate) fn read_reference_stream(name: &str) -> Option<(Vec<u8>, Vec<String>)> {
    let bytes = read_verified_stream_file(name)?;
    let json = String::from_utf8(read_verified_stream_file(&format!("{name}.json"))?).unwrap();
    let list = &json[json.find("\"md5_checksums\"").expect("an md5 list")..];
    let list = &list[..list.find(']').unwrap()];
    let md5s = list
        .split('"')
        .filter(|part| part.len() == 32 && part.bytes().all(|byte| byte.is_ascii_hexdigit()))
        .map(str::to_string)
        .collect();
    return Some((bytes, md5s));
}

// Splits an Annex B stream into its NAL units, start codes removed.
pub(crate) fn split_annexb_nal_units(bytes: &[u8]) -> Vec<&[u8]> {
    let mut starts = Vec::new();
    let mut index = 0;
    while index + 3 <= bytes.len() {
        if bytes[index] == 0 && bytes[index + 1] == 0 && bytes[index + 2] == 1 {
            starts.push(index + 3);
            index += 3;
        } else {
            index += 1;
        }
    }
    let mut units = Vec::new();
    for (position, start) in starts.iter().enumerate() {
        let mut end = starts
            .get(position + 1)
            .map_or(bytes.len(), |next| next - 3);
        while end > *start && bytes[end - 1] == 0 {
            end -= 1;
        }
        units.push(&bytes[*start..end]);
    }
    return units;
}

/// The MP4 form of an Annex B stream: its `avcC` or `hvcC` record (the first of each parameter set)
/// and one length-prefixed sample per access unit with the parameter sets and delimiters removed,
/// each paired with whether it begins with a random-access picture.
pub(crate) fn get_length_prefixed_stream(
    units: &[&[u8]],
    hevc: bool,
) -> (Vec<u8>, Vec<(Vec<u8>, bool)>) {
    let first = |kind: u8| -> &[u8] {
        return units
            .iter()
            .copied()
            .find(|unit| get_nal_kind(unit, hevc) == kind)
            .expect("the stream carries its parameter sets");
    };
    let record = if hevc {
        let mut hvcc = vec![1];
        hvcc.extend_from_slice(&[0; 20]);
        hvcc.push(0x03);
        let kinds = [32u8, 33, 34];
        hvcc.push(kinds.len() as u8);
        for kind in kinds {
            let set = first(kind);
            hvcc.push(kind);
            hvcc.extend_from_slice(&1u16.to_be_bytes());
            hvcc.extend_from_slice(&(set.len() as u16).to_be_bytes());
            hvcc.extend_from_slice(set);
        }
        hvcc
    } else {
        let (sps, pps) = (first(7), first(8));
        let mut avcc = vec![1, sps[1], sps[2], sps[3], 0xff, 0xe0 | 1];
        avcc.extend_from_slice(&(sps.len() as u16).to_be_bytes());
        avcc.extend_from_slice(sps);
        avcc.push(1);
        avcc.extend_from_slice(&(pps.len() as u16).to_be_bytes());
        avcc.extend_from_slice(pps);
        avcc
    };
    let samples = group_access_units(units, hevc)
        .iter()
        .map(|access_unit| {
            let mut sample = Vec::new();
            let mut is_keyframe = false;
            for unit in access_unit {
                let kind = get_nal_kind(unit, hevc);
                let is_parameter = if hevc {
                    (32..=35).contains(&kind)
                } else {
                    (7..=9).contains(&kind)
                };
                if is_parameter {
                    continue;
                }
                is_keyframe |= if hevc {
                    (16..=21).contains(&kind)
                } else {
                    kind == 5
                };
                sample.extend_from_slice(&(unit.len() as u32).to_be_bytes());
                sample.extend_from_slice(unit);
            }
            return (sample, is_keyframe);
        })
        .collect();
    return (record, samples);
}

/// Groups NAL units into access units. A new picture starts at a parameter set, delimiter or SEI
/// after a slice, or at a slice that is first in its picture (H.264 `first_mb_in_slice == 0`, whose
/// Exp-Golomb code is a single 1 bit; H.265 `first_slice_segment_in_pic_flag`).
pub(crate) fn group_access_units<'a>(units: &[&'a [u8]], hevc: bool) -> Vec<Vec<&'a [u8]>> {
    let mut access_units: Vec<Vec<&[u8]>> = Vec::new();
    let mut current: Vec<&[u8]> = Vec::new();
    let mut has_slice = false;
    for unit in units {
        let (is_slice, is_first_slice, starts_picture) = if hevc {
            let kind = (unit[0] >> 1) & 0x3f;
            (
                kind < 32,
                kind < 32 && unit[2] & 0x80 != 0,
                matches!(kind, 32..=35 | 39),
            )
        } else {
            let kind = unit[0] & 0x1f;
            (
                matches!(kind, 1 | 5),
                matches!(kind, 1 | 5) && unit[1] & 0x80 != 0,
                matches!(kind, 6..=9),
            )
        };
        if has_slice && (starts_picture || is_first_slice) {
            access_units.push(std::mem::take(&mut current));
            has_slice = false;
        }
        current.push(unit);
        has_slice |= is_slice;
    }
    if !current.is_empty() {
        access_units.push(current);
    }
    return access_units;
}

/// Registers a test demuxer for `video/x-test-es` that hands out `packets` at 25 frames per second
/// in decode order, on a track of `codec` with `codec_private`.
pub(crate) fn register_test_elementary_demuxer(
    registry: &mut VideoCodecRegistry,
    codec: &str,
    codec_private: Vec<u8>,
    packets: Vec<Vec<u8>>,
) {
    let packets = Arc::new(Mutex::new(Some(packets)));
    let codec = codec.to_string();
    register_video_demuxer(
        registry,
        "video/x-test-es",
        Arc::new(move |_, _| {
            let packets = packets.lock().unwrap().take().unwrap_or_default();
            return Ok(Box::new(TestElementaryDemuxer {
                packets: packets
                    .into_iter()
                    .enumerate()
                    .map(|(index, data)| EncodedVideoPacket {
                        data: data.into_boxed_slice(),
                        duration_us: Some(40_000),
                        is_keyframe: index == 0,
                        timestamp_us: index as i64 * 40_000,
                    })
                    .collect(),
                track: VideoTrackInfo {
                    codec: codec.clone(),
                    codec_private: codec_private.clone().into_boxed_slice(),
                    height: 240,
                    width: 320,
                },
            }) as Box<dyn VideoDemuxer>);
        }),
    );
}

/// A progressive MP4 with one `width` x `height` video track of sample entry `entry` (its codec
/// record in a `record_kind` child box), one sample every 1/25 s, all in one chunk.
pub(crate) fn write_test_mp4(
    entry: &[u8; 4],
    record_kind: &[u8; 4],
    record: &[u8],
    width: u16,
    height: u16,
    samples: &[(Vec<u8>, bool)],
) -> Vec<u8> {
    let ftyp = write_mp4_box(
        b"ftyp",
        &[b"isom".as_slice(), &0u32.to_be_bytes(), b"isom"].concat(),
    );
    let mdat_payload: Vec<u8> = samples
        .iter()
        .flat_map(|(data, _)| data.iter().copied())
        .collect();
    let mdat = write_mp4_box(b"mdat", &mdat_payload);
    let build_moov = |chunk_offset: u32| {
        let mut visual = vec![0u8; 78];
        visual[7] = 1;
        visual[24..26].copy_from_slice(&width.to_be_bytes());
        visual[26..28].copy_from_slice(&height.to_be_bytes());
        visual.extend_from_slice(&write_mp4_box(record_kind, record));
        let stsd = write_mp4_full_box(
            b"stsd",
            &[
                1u32.to_be_bytes().as_slice(),
                &write_mp4_box(entry, &visual),
            ]
            .concat(),
        );
        let stts = [1u32, samples.len() as u32, 1]
            .iter()
            .flat_map(|value| value.to_be_bytes())
            .collect::<Vec<_>>();
        let mut stsz = 0u32.to_be_bytes().to_vec();
        stsz.extend_from_slice(&(samples.len() as u32).to_be_bytes());
        for (data, _) in samples {
            stsz.extend_from_slice(&(data.len() as u32).to_be_bytes());
        }
        let stsc = [1u32, 1, samples.len() as u32, 1]
            .iter()
            .flat_map(|value| value.to_be_bytes())
            .collect::<Vec<_>>();
        let stco = [1u32, chunk_offset]
            .iter()
            .flat_map(|value| value.to_be_bytes())
            .collect::<Vec<_>>();
        let sync: Vec<u32> = samples
            .iter()
            .enumerate()
            .filter(|(_, (_, is_keyframe))| *is_keyframe)
            .map(|(index, _)| index as u32 + 1)
            .collect();
        let mut stss = (sync.len() as u32).to_be_bytes().to_vec();
        for number in sync {
            stss.extend_from_slice(&number.to_be_bytes());
        }
        let tables = [
            stsd,
            write_mp4_full_box(b"stts", &stts),
            write_mp4_full_box(b"stsc", &stsc),
            write_mp4_full_box(b"stsz", &stsz),
            write_mp4_full_box(b"stco", &stco),
            write_mp4_full_box(b"stss", &stss),
        ]
        .concat();
        let mut mdhd = vec![0u8; 20];
        mdhd[8..12].copy_from_slice(&25u32.to_be_bytes());
        let mut hdlr = vec![0u8; 20];
        hdlr[4..8].copy_from_slice(b"vide");
        let minf = write_mp4_box(b"minf", &write_mp4_box(b"stbl", &tables));
        let mdia = write_mp4_box(
            b"mdia",
            &[
                write_mp4_full_box(b"mdhd", &mdhd),
                write_mp4_full_box(b"hdlr", &hdlr),
                minf,
            ]
            .concat(),
        );
        return write_mp4_box(b"moov", &write_mp4_box(b"trak", &mdia));
    };
    let moov_length = build_moov(0).len();
    let chunk_offset = (ftyp.len() + moov_length + 8) as u32;
    return [ftyp, build_moov(chunk_offset), mdat].concat();
}

struct TestElementaryDemuxer {
    packets: VecDeque<EncodedVideoPacket>,
    track: VideoTrackInfo,
}

impl VideoDemuxer for TestElementaryDemuxer {
    fn get_video_track(&self) -> &VideoTrackInfo {
        return &self.track;
    }

    fn read_video_packet(&mut self) -> Result<Option<EncodedVideoPacket>, VideoStreamFailure> {
        return Ok(self.packets.pop_front());
    }
}

pub(crate) fn read_verified_stream_file(name: &str) -> Option<Vec<u8>> {
    let expected = STREAM_HASHES
        .iter()
        .find(|(file, _)| *file == name)
        .map(|(_, hash)| *hash)
        .unwrap_or_else(|| panic!("{name} has no recorded sha256"));
    let directory = std::env::var_os("FLIGHT_VIDEO_VECTORS_DIR").map_or_else(
        || PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.cache/fixtures/video-vectors"),
        PathBuf::from,
    );
    let path = directory.join(name);
    if !path.exists() && std::env::var_os("FLIGHT_VIDEO_VECTORS_FETCH").is_some() {
        std::fs::create_dir_all(&directory).expect("create the fixture cache");
        let fetched = Command::new("curl")
            .args(["-fsSL", "-o"])
            .arg(&path)
            .arg(format!("{STREAM_SOURCE}/{name}"))
            .status()
            .is_ok_and(|status| status.success());
        if !fetched {
            let _ = std::fs::remove_file(&path);
            eprintln!("skipping: could not fetch {name}");
            return None;
        }
    }
    let Ok(bytes) = std::fs::read(&path) else {
        eprintln!(
            "skipping: {} is absent; set FLIGHT_VIDEO_VECTORS_FETCH=1 to fetch it",
            path.display()
        );
        return None;
    };
    assert_eq!(
        format_sha256(&compute_sha256(&bytes)),
        expected,
        "{name} does not match its recorded sha256"
    );
    return Some(bytes);
}

fn compute_sha256(bytes: &[u8]) -> [u8; 32] {
    let mut state: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let mut message = bytes.to_vec();
    message.push(0x80);
    while message.len() % 64 != 56 {
        message.push(0);
    }
    message.extend_from_slice(&((bytes.len() as u64) * 8).to_be_bytes());
    for block in message.chunks(64) {
        let mut words = [0u32; 64];
        for index in 0..16 {
            words[index] = u32::from_be_bytes(block[index * 4..index * 4 + 4].try_into().unwrap());
        }
        for index in 16..64 {
            let s0 = words[index - 15].rotate_right(7)
                ^ words[index - 15].rotate_right(18)
                ^ (words[index - 15] >> 3);
            let s1 = words[index - 2].rotate_right(17)
                ^ words[index - 2].rotate_right(19)
                ^ (words[index - 2] >> 10);
            words[index] = words[index - 16]
                .wrapping_add(s0)
                .wrapping_add(words[index - 7])
                .wrapping_add(s1);
        }
        let mut work = state;
        for index in 0..64 {
            let [a, b, c, d, e, f, g, h] = work;
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let choice = (e & f) ^ (!e & g);
            let first = h
                .wrapping_add(s1)
                .wrapping_add(choice)
                .wrapping_add(SHA256_ROUND_CONSTANTS[index])
                .wrapping_add(words[index]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let majority = (a & b) ^ (a & c) ^ (b & c);
            let second = s0.wrapping_add(majority);
            work = [
                first.wrapping_add(second),
                a,
                b,
                c,
                d.wrapping_add(first),
                e,
                f,
                g,
            ];
        }
        for (value, add) in state.iter_mut().zip(work) {
            *value = value.wrapping_add(add);
        }
    }
    let mut digest = [0u8; 32];
    for (index, value) in state.iter().enumerate() {
        digest[index * 4..index * 4 + 4].copy_from_slice(&value.to_be_bytes());
    }
    return digest;
}

fn format_sha256(digest: &[u8; 32]) -> String {
    return digest.iter().map(|byte| format!("{byte:02x}")).collect();
}

const SHA256_ROUND_CONSTANTS: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

fn get_nal_kind(unit: &[u8], hevc: bool) -> u8 {
    return if hevc {
        (unit[0] >> 1) & 0x3f
    } else {
        unit[0] & 0x1f
    };
}

fn write_mp4_box(kind: &[u8; 4], payload: &[u8]) -> Vec<u8> {
    let mut bytes = ((payload.len() + 8) as u32).to_be_bytes().to_vec();
    bytes.extend_from_slice(kind);
    bytes.extend_from_slice(payload);
    return bytes;
}

fn write_mp4_full_box(kind: &[u8; 4], payload: &[u8]) -> Vec<u8> {
    return write_mp4_box(kind, &[[0u8; 4].as_slice(), payload].concat());
}
