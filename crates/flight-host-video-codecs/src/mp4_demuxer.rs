use std::sync::Arc;

use flight_video_codec::{
    EncodedVideoPacket, VIDEO_CODEC_AV1, VIDEO_CODEC_VP8, VIDEO_CODEC_VP9, VideoCodecRegistry,
    VideoDemuxer, VideoStreamFailure, VideoStreamFailureReason, VideoStreamLimits, VideoTrackInfo,
    create_video_stream_failure, register_video_demuxer,
};

use crate::video_timestamp::convert_video_ticks_to_microseconds;

struct Mp4Demuxer {
    bytes: Arc<[u8]>,
    next_sample: usize,
    samples: Vec<Mp4Sample>,
    timescale: u32,
    track: VideoTrackInfo,
}

#[derive(Clone, Copy)]
struct Mp4Box {
    end: usize,
    kind: [u8; 4],
    start: usize,
}

#[derive(Clone, Copy)]
struct Mp4Sample {
    composition_ticks: i64,
    duration_ticks: u32,
    is_sync: bool,
    offset: usize,
    size: usize,
}

// Offset of the first child box inside a visual sample entry's payload: 8 bytes of sample-entry
// fields and 70 bytes of visual fields (width and height sit at 24 and 26).
const MP4_VISUAL_SAMPLE_ENTRY_BYTES: usize = 78;

fn find_mp4_box(bytes: &[u8], start: usize, end: usize, kind: &[u8; 4]) -> Option<Mp4Box> {
    return list_mp4_boxes(bytes, start, end)
        .ok()?
        .into_iter()
        .find(|child| &child.kind == kind);
}

fn find_mp4_path(bytes: &[u8], parent: Mp4Box, path: &[&[u8; 4]]) -> Option<Mp4Box> {
    let mut current = parent;
    for kind in path {
        current = find_mp4_box(bytes, current.start, current.end, kind)?;
    }
    return Some(current);
}

fn get_mp4_codec(kind: &[u8; 4]) -> String {
    return match kind {
        b"av01" => VIDEO_CODEC_AV1.to_string(),
        b"vp08" => VIDEO_CODEC_VP8.to_string(),
        b"vp09" => VIDEO_CODEC_VP9.to_string(),
        b"avc1" | b"avc3" => "avc1".to_string(),
        b"hvc1" | b"hev1" => "hvc1".to_string(),
        other => String::from_utf8_lossy(other).to_string(),
    };
}

fn get_mp4_video_track(demuxer: &Mp4Demuxer) -> &VideoTrackInfo {
    return &demuxer.track;
}

fn list_mp4_boxes(
    bytes: &[u8],
    start: usize,
    end: usize,
) -> Result<Vec<Mp4Box>, VideoStreamFailure> {
    let mut boxes = Vec::new();
    let mut cursor = start;
    while cursor < end {
        if end - cursor < 8 {
            return Err(truncated());
        }
        let size32 = read_u32(bytes, cursor)? as u64;
        let kind: [u8; 4] = bytes[cursor + 4..cursor + 8].try_into().unwrap();
        let (header, size) = match size32 {
            0 => (8, (end - cursor) as u64),
            1 => (16, read_u64(bytes, cursor + 8)?),
            size => (8, size),
        };
        let size = usize::try_from(size).map_err(|_| truncated())?;
        if size < header || size > end - cursor {
            return Err(truncated());
        }
        boxes.push(Mp4Box {
            end: cursor + size,
            kind,
            start: cursor + header,
        });
        cursor += size;
    }
    return Ok(boxes);
}

fn malformed(message: &'static str) -> VideoStreamFailure {
    return create_video_stream_failure(VideoStreamFailureReason::MalformedInput, message);
}

fn open_mp4_demuxer(
    bytes: Arc<[u8]>,
    limits: &VideoStreamLimits,
) -> Result<Mp4Demuxer, VideoStreamFailure> {
    if bytes.len() < 8 || &bytes[4..8] != b"ftyp" {
        return Err(create_video_stream_failure(
            VideoStreamFailureReason::UnsupportedContainer,
            "ISO base media ftyp box is missing",
        ));
    }
    let top = list_mp4_boxes(&bytes, 0, bytes.len())?;
    let Some(moov) = top.iter().find(|child| &child.kind == b"moov").copied() else {
        return Err(malformed("ISO base media file has no moov box"));
    };
    for trak in list_mp4_boxes(&bytes, moov.start, moov.end)?
        .into_iter()
        .filter(|child| &child.kind == b"trak")
    {
        let Some(hdlr) = find_mp4_path(&bytes, trak, &[b"mdia", b"hdlr"]) else {
            continue;
        };
        if bytes.get(hdlr.start + 8..hdlr.start + 12) != Some(b"vide".as_slice()) {
            continue;
        }
        return open_mp4_video_track(bytes.clone(), trak, limits);
    }
    return Err(create_video_stream_failure(
        VideoStreamFailureReason::NoVideoTrack,
        "the ISO base media file has no video track",
    ));
}

fn open_mp4_video_track(
    bytes: Arc<[u8]>,
    trak: Mp4Box,
    limits: &VideoStreamLimits,
) -> Result<Mp4Demuxer, VideoStreamFailure> {
    let missing = || malformed("an ISO base media sample table box is missing");
    let mdhd = find_mp4_path(&bytes, trak, &[b"mdia", b"mdhd"]).ok_or_else(missing)?;
    let timescale = match bytes.get(mdhd.start) {
        Some(1) => read_u32(&bytes, mdhd.start + 20)?,
        Some(_) => read_u32(&bytes, mdhd.start + 12)?,
        None => return Err(truncated()),
    };
    if timescale == 0 {
        return Err(malformed("ISO base media timescale must be positive"));
    }
    let stbl = find_mp4_path(&bytes, trak, &[b"mdia", b"minf", b"stbl"]).ok_or_else(missing)?;
    let stsd = find_mp4_box(&bytes, stbl.start, stbl.end, b"stsd").ok_or_else(missing)?;
    let entries = list_mp4_boxes(&bytes, stsd.start + 8, stsd.end)?;
    let Some(entry) = entries.first().copied() else {
        return Err(missing());
    };
    if entry.end - entry.start < MP4_VISUAL_SAMPLE_ENTRY_BYTES {
        return Err(truncated());
    }
    let codec_private = list_mp4_boxes(
        &bytes,
        entry.start + MP4_VISUAL_SAMPLE_ENTRY_BYTES,
        entry.end,
    )
    .unwrap_or_default()
    .into_iter()
    .find(|child| matches!(&child.kind, b"av1C" | b"vpcC" | b"avcC" | b"hvcC"))
    .map(|child| Box::from(&bytes[child.start..child.end]))
    .unwrap_or_default();
    let track = VideoTrackInfo {
        codec: get_mp4_codec(&entry.kind),
        codec_private,
        height: usize::from(read_u16(&bytes, entry.start + 26)?),
        width: usize::from(read_u16(&bytes, entry.start + 24)?),
    };
    let samples = read_mp4_samples(&bytes, stbl, limits)?;
    return Ok(Mp4Demuxer {
        bytes,
        next_sample: 0,
        samples,
        timescale,
        track,
    });
}

fn read_mp4_chunk_offsets(bytes: &[u8], stbl: Mp4Box) -> Result<Vec<usize>, VideoStreamFailure> {
    if let Some(stco) = find_mp4_box(bytes, stbl.start, stbl.end, b"stco") {
        let (count, first) = read_mp4_full_box_entries(bytes, stco, 4, 8)?;
        return (0..count)
            .map(|entry| Ok(read_u32(bytes, first + entry * 4)? as usize))
            .collect();
    }
    if let Some(co64) = find_mp4_box(bytes, stbl.start, stbl.end, b"co64") {
        let (count, first) = read_mp4_full_box_entries(bytes, co64, 8, 8)?;
        return (0..count)
            .map(|entry| {
                usize::try_from(read_u64(bytes, first + entry * 8)?).map_err(|_| truncated())
            })
            .collect();
    }
    return Err(malformed("an ISO base media sample table box is missing"));
}

fn read_mp4_full_box_entries(
    bytes: &[u8],
    full_box: Mp4Box,
    entry_bytes: usize,
    header_bytes: usize,
) -> Result<(usize, usize), VideoStreamFailure> {
    let count = read_u32(bytes, full_box.start + header_bytes - 4)? as usize;
    let first = full_box.start + header_bytes;
    let fits = count
        .checked_mul(entry_bytes)
        .and_then(|length| first.checked_add(length))
        .is_some_and(|end| end <= full_box.end);
    if !fits {
        return Err(truncated());
    }
    return Ok((count, first));
}

// Expands stsz, stts, ctts, stsc, stco/co64 and stss into one record per sample. The sample count
// is bounded by the stream's picture limit and by the file itself before the table is allocated.
fn read_mp4_samples(
    bytes: &[u8],
    stbl: Mp4Box,
    limits: &VideoStreamLimits,
) -> Result<Vec<Mp4Sample>, VideoStreamFailure> {
    let find = |kind: &[u8; 4]| find_mp4_box(bytes, stbl.start, stbl.end, kind);
    let missing = || malformed("an ISO base media sample table box is missing");
    let stsz = find(b"stsz").ok_or_else(missing)?;
    let fixed_size = read_u32(bytes, stsz.start + 4)? as usize;
    let sample_count = read_u32(bytes, stsz.start + 8)? as usize;
    if sample_count == 0 {
        return Err(create_video_stream_failure(
            VideoStreamFailureReason::UnsupportedContainer,
            "the video track has no samples in its sample table (fragmented files are not read)",
        ));
    }
    if sample_count > limits.max_pictures || sample_count > bytes.len() {
        return Err(create_video_stream_failure(
            VideoStreamFailureReason::ResourceLimitExceeded,
            "the ISO base media sample count exceeds the stream limit",
        ));
    }
    let mut samples = Vec::with_capacity(sample_count);
    if fixed_size == 0 && stsz.start + 12 + sample_count * 4 > stsz.end {
        return Err(truncated());
    }
    for index in 0..sample_count {
        let size = if fixed_size == 0 {
            read_u32(bytes, stsz.start + 12 + index * 4)? as usize
        } else {
            fixed_size
        };
        samples.push(Mp4Sample {
            composition_ticks: 0,
            duration_ticks: 0,
            is_sync: true,
            offset: 0,
            size,
        });
    }

    let stts = find(b"stts").ok_or_else(missing)?;
    let (count, first) = read_mp4_full_box_entries(bytes, stts, 8, 8)?;
    let mut index = 0;
    let mut decode_ticks: i64 = 0;
    for entry in 0..count {
        let run = read_u32(bytes, first + entry * 8)? as usize;
        let delta = read_u32(bytes, first + entry * 8 + 4)?;
        for _ in 0..run {
            let Some(sample) = samples.get_mut(index) else {
                break;
            };
            sample.composition_ticks = decode_ticks;
            sample.duration_ticks = delta;
            decode_ticks = decode_ticks
                .checked_add(i64::from(delta))
                .ok_or_else(|| malformed("ISO base media decode time overflows"))?;
            index += 1;
        }
    }
    if index != sample_count {
        return Err(malformed("ISO base media stts does not cover every sample"));
    }

    if let Some(ctts) = find(b"ctts") {
        let signed = bytes.get(ctts.start) == Some(&1);
        let (count, first) = read_mp4_full_box_entries(bytes, ctts, 8, 8)?;
        let mut index = 0;
        for entry in 0..count {
            let run = read_u32(bytes, first + entry * 8)? as usize;
            let raw = read_u32(bytes, first + entry * 8 + 4)?;
            let offset = if signed {
                i64::from(raw as i32)
            } else {
                i64::from(raw)
            };
            for _ in 0..run {
                let Some(sample) = samples.get_mut(index) else {
                    break;
                };
                sample.composition_ticks += offset;
                index += 1;
            }
        }
    }

    if let Some(stss) = find(b"stss") {
        for sample in &mut samples {
            sample.is_sync = false;
        }
        let (count, first) = read_mp4_full_box_entries(bytes, stss, 4, 8)?;
        for entry in 0..count {
            let number = read_u32(bytes, first + entry * 4)? as usize;
            if let Some(sample) = number
                .checked_sub(1)
                .and_then(|index| samples.get_mut(index))
            {
                sample.is_sync = true;
            }
        }
    }

    let chunk_offsets = read_mp4_chunk_offsets(bytes, stbl)?;
    let stsc = find(b"stsc").ok_or_else(missing)?;
    let (count, first) = read_mp4_full_box_entries(bytes, stsc, 12, 8)?;
    let mut index = 0;
    for entry in 0..count {
        let first_chunk = read_u32(bytes, first + entry * 12)? as usize;
        let per_chunk = read_u32(bytes, first + entry * 12 + 4)? as usize;
        let last_chunk = if entry + 1 < count {
            read_u32(bytes, first + (entry + 1) * 12)? as usize
        } else {
            chunk_offsets.len() + 1
        };
        if first_chunk == 0 || last_chunk < first_chunk {
            return Err(malformed("ISO base media stsc chunk runs are out of order"));
        }
        for chunk in first_chunk..last_chunk {
            let Some(mut offset) = chunk_offsets.get(chunk - 1).copied() else {
                return Err(malformed("ISO base media stsc names a missing chunk"));
            };
            for _ in 0..per_chunk {
                let Some(sample) = samples.get_mut(index) else {
                    break;
                };
                sample.offset = offset;
                offset = offset
                    .checked_add(sample.size)
                    .ok_or_else(|| malformed("ISO base media sample offset overflows"))?;
                index += 1;
            }
        }
    }
    if index != sample_count {
        return Err(malformed("ISO base media chunks do not cover every sample"));
    }
    for sample in &samples {
        let fits = sample
            .offset
            .checked_add(sample.size)
            .is_some_and(|end| end <= bytes.len());
        if !fits {
            return Err(truncated());
        }
    }
    return Ok(samples);
}

// Samples come out in decode order; the decoder restores presentation order, and each packet
// carries its composition time.
fn read_mp4_video_packet(
    demuxer: &mut Mp4Demuxer,
) -> Result<Option<EncodedVideoPacket>, VideoStreamFailure> {
    let Some(sample) = demuxer.samples.get(demuxer.next_sample).copied() else {
        return Ok(None);
    };
    demuxer.next_sample += 1;
    let ticks = u64::try_from(sample.composition_ticks.max(0)).unwrap_or(0);
    let timestamp_us = convert_video_ticks_to_microseconds(ticks, 1, demuxer.timescale)
        .ok_or_else(|| malformed("ISO base media time overflows"))?;
    let duration_us =
        convert_video_ticks_to_microseconds(u64::from(sample.duration_ticks), 1, demuxer.timescale)
            .and_then(|value| u64::try_from(value).ok());
    return Ok(Some(EncodedVideoPacket {
        data: demuxer.bytes[sample.offset..sample.offset + sample.size].into(),
        duration_us,
        is_keyframe: sample.is_sync,
        timestamp_us,
    }));
}

fn read_u16(bytes: &[u8], at: usize) -> Result<u16, VideoStreamFailure> {
    let slice = bytes.get(at..at + 2).ok_or_else(truncated)?;
    return Ok(u16::from_be_bytes([slice[0], slice[1]]));
}

fn read_u32(bytes: &[u8], at: usize) -> Result<u32, VideoStreamFailure> {
    let slice = bytes.get(at..at + 4).ok_or_else(truncated)?;
    return Ok(u32::from_be_bytes(slice.try_into().unwrap()));
}

fn read_u64(bytes: &[u8], at: usize) -> Result<u64, VideoStreamFailure> {
    let slice = bytes.get(at..at + 8).ok_or_else(truncated)?;
    return Ok(u64::from_be_bytes(slice.try_into().unwrap()));
}

/// Registers the ISO base media demuxer for `video/mp4`. It reads the first `vide` track of a
/// progressive file through its sample tables; fragmented files (`moof`) and edit lists are not
/// read. Sample entries other than `av01`, `vp08` and `vp09` keep their own fourcc as the codec
/// key (`avc1`, `hvc1`), so platform decoders can be registered for them.
pub fn register_mp4_video_demuxer(registry: &mut VideoCodecRegistry) {
    register_video_demuxer(
        registry,
        "video/mp4",
        Arc::new(|bytes, limits| {
            return open_mp4_demuxer(bytes, limits)
                .map(|demuxer| Box::new(demuxer) as Box<dyn VideoDemuxer>);
        }),
    );
}

fn truncated() -> VideoStreamFailure {
    return create_video_stream_failure(
        VideoStreamFailureReason::TruncatedInput,
        "an ISO base media box is truncated",
    );
}

impl VideoDemuxer for Mp4Demuxer {
    fn get_video_track(&self) -> &VideoTrackInfo {
        return get_mp4_video_track(self);
    }

    fn read_video_packet(&mut self) -> Result<Option<EncodedVideoPacket>, VideoStreamFailure> {
        return read_mp4_video_packet(self);
    }
}
