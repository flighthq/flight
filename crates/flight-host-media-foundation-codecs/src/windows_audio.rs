//! flight-compiler: rust-only

// flight-lint: allow-file(contract-vocabulary) native decoder binding: Media Foundation source reader calls behind the audio decode slots

use std::sync::{Arc, RwLock};

use flight_audio::AudioBuffer;
use flight_entity::Ref;
use windows::Win32::Media::MediaFoundation::{
    IMFAttributes, IMFByteStream, IMFSample, IMFSourceReader, MF_BYTESTREAM_CONTENT_TYPE,
    MF_E_INVALIDMEDIATYPE, MF_E_TOPO_CODEC_NOT_FOUND, MF_MT_AUDIO_NUM_CHANNELS,
    MF_MT_AUDIO_SAMPLES_PER_SECOND, MF_MT_MAJOR_TYPE, MF_MT_SUBTYPE, MF_SOURCE_READER_ALL_STREAMS,
    MF_SOURCE_READER_FIRST_AUDIO_STREAM, MF_SOURCE_READERF_CURRENTMEDIATYPECHANGED,
    MF_SOURCE_READERF_ENDOFSTREAM, MF_SOURCE_READERF_ERROR, MFAudioFormat_Float, MFMediaType_Audio,
};
use windows::Win32::System::Com::IStream;
use windows::core::{Interface, w};

use crate::media_foundation_audio_host::{
    MAX_AUDIO_BUFFER_CHANNELS, MediaFoundationAudioDecodeFailure, MediaFoundationAudioWatch,
    check_media_foundation_audio_watch, deinterleave_media_foundation_float_samples,
};
use crate::types::{
    MediaFoundationAudioDecodeExplanationReason, MediaFoundationAudioFormat,
    MediaFoundationAudioHostOptions,
};
use crate::windows_api::{
    MediaFoundationEntries, create_media_foundation_media_type, ensure_media_foundation_thread,
};

/// Moves decoded planar channels into a new AudioBuffer. Callers have validated the channel count,
/// sample rate and a nonzero equal length.
fn create_media_foundation_audio_buffer(
    sample_rate: u32,
    channels: Vec<Vec<f32>>,
) -> Ref<AudioBuffer> {
    let length = channels.first().map_or(0, Vec::len);
    let channels: Vec<Ref<Box<[f32]>>> = channels
        .into_iter()
        .map(|samples| return Arc::new(RwLock::new(samples.into_boxed_slice())))
        .collect();
    return Arc::new(RwLock::new(AudioBuffer {
        sample_rate: sample_rate as f32,
        length,
        channels: channels.into_boxed_slice(),
    }));
}

/// Decodes the first audio track of an in-memory ADTS or MP4 file to planar f32 through a
/// synchronous Media Foundation source reader asked for float output, so the reader inserts the
/// installed AAC decoder. Limits and the watch are checked before each sample's storage grows.
pub(crate) fn decode_windows_media_foundation_audio(
    entries: &MediaFoundationEntries,
    options: &MediaFoundationAudioHostOptions,
    bytes: &[u8],
    format: MediaFoundationAudioFormat,
    watch: &MediaFoundationAudioWatch<'_>,
) -> Result<Ref<AudioBuffer>, MediaFoundationAudioDecodeFailure> {
    use MediaFoundationAudioDecodeExplanationReason as Reason;
    let fail = |reason, message| {
        return MediaFoundationAudioDecodeFailure { message, reason };
    };
    ensure_media_foundation_thread();
    let reader = open_source_reader(entries, bytes, format)?;
    let first_audio = MF_SOURCE_READER_FIRST_AUDIO_STREAM.0 as u32;
    // SAFETY: the reader and media types are live COM objects owned here.
    let (channel_count, sample_rate) = unsafe {
        let _ = reader.SetStreamSelection(MF_SOURCE_READER_ALL_STREAMS.0 as u32, false);
        reader
            .SetStreamSelection(first_audio, true)
            .map_err(|_| fail(Reason::NoAudioStream, "the container holds no audio track"))?;
        let request = create_media_foundation_media_type(entries).ok_or_else(|| {
            fail(
                Reason::DecodeFailed,
                "Media Foundation could not create a media type",
            )
        })?;
        request
            .SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Audio)
            .and_then(|()| request.SetGUID(&MF_MT_SUBTYPE, &MFAudioFormat_Float))
            .map_err(|_| {
                fail(
                    Reason::DecodeFailed,
                    "Media Foundation refused the float output type",
                )
            })?;
        if let Err(error) = reader.SetCurrentMediaType(first_audio, None, &request) {
            let code = error.code();
            return Err(
                if code == MF_E_TOPO_CODEC_NOT_FOUND || code == MF_E_INVALIDMEDIATYPE {
                    fail(
                        Reason::DecoderMissing,
                        "Media Foundation has no decoder for this audio track (an N edition lacks AAC)",
                    )
                } else {
                    fail(
                        Reason::DecodeFailed,
                        "Media Foundation could not set up the audio decoder",
                    )
                },
            );
        }
        let current = reader.GetCurrentMediaType(first_audio).map_err(|_| {
            fail(
                Reason::DecodeFailed,
                "the audio decoder reports no output type",
            )
        })?;
        (
            current.GetUINT32(&MF_MT_AUDIO_NUM_CHANNELS).unwrap_or(0) as usize,
            current
                .GetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND)
                .unwrap_or(0),
        )
    };
    if !(1..=MAX_AUDIO_BUFFER_CHANNELS).contains(&channel_count) {
        return Err(fail(
            Reason::UnsupportedChannelCount,
            "the stream's channel count is outside the AudioBuffer range of 1 to 32",
        ));
    }
    if channel_count > options.max_channels {
        return Err(fail(
            Reason::ResourceLimitExceeded,
            "the stream's channel count exceeds the host limit",
        ));
    }
    if !(MIN_AUDIO_BUFFER_SAMPLE_RATE..=MAX_AUDIO_BUFFER_SAMPLE_RATE).contains(&sample_rate) {
        return Err(fail(
            Reason::UnsupportedSampleRate,
            "the stream's sample rate is outside the AudioBuffer range of 3000 to 768000 Hz",
        ));
    }
    let mut channels = vec![Vec::new(); channel_count];
    let mut frames = 0usize;
    loop {
        check_media_foundation_audio_watch(watch)?;
        let mut flags = 0u32;
        let mut sample: Option<IMFSample> = None;
        // SAFETY: the reader is live; ReadSample writes the flags and an owned sample, if any.
        unsafe {
            reader
                .ReadSample(
                    first_audio,
                    0,
                    None,
                    Some(&mut flags),
                    None,
                    Some(&mut sample),
                )
                .map_err(|_| {
                    fail(
                        Reason::DecodeFailed,
                        "Media Foundation failed to read a sample",
                    )
                })?;
        }
        if flags & MF_SOURCE_READERF_ERROR.0 as u32 != 0 {
            return Err(fail(
                Reason::DecodeFailed,
                "Media Foundation reported a stream error",
            ));
        }
        if flags & MF_SOURCE_READERF_CURRENTMEDIATYPECHANGED.0 as u32 != 0 {
            return Err(fail(
                Reason::DecodeFailed,
                "the stream changed its channel count or sample rate partway",
            ));
        }
        if let Some(sample) = sample {
            // SAFETY: the sample is live; its contiguous buffer is locked only for the copy.
            unsafe {
                let buffer = sample
                    .ConvertToContiguousBuffer()
                    .map_err(|_| fail(Reason::DecodeFailed, "a decoded sample is unreadable"))?;
                let mut data = std::ptr::null_mut();
                let mut length = 0u32;
                buffer
                    .Lock(&mut data, None, Some(&mut length))
                    .map_err(|_| fail(Reason::DecodeFailed, "a decoded sample is unreadable"))?;
                let incoming = length as usize / (channel_count * 4);
                let within = frames
                    .checked_add(incoming)
                    .and_then(|total| total.checked_mul(channel_count))
                    .is_some_and(|samples| samples <= options.max_decoded_samples);
                if !within {
                    let _ = buffer.Unlock();
                    return Err(fail(
                        Reason::ResourceLimitExceeded,
                        "the decoded sample count exceeds the host limit",
                    ));
                }
                if !data.is_null() {
                    frames += deinterleave_media_foundation_float_samples(
                        &mut channels,
                        std::slice::from_raw_parts(data, length as usize),
                    );
                }
                let _ = buffer.Unlock();
            }
        }
        if flags & MF_SOURCE_READERF_ENDOFSTREAM.0 as u32 != 0 {
            break;
        }
    }
    if frames == 0 {
        return Err(fail(
            Reason::NoAudioFrames,
            "the stream decodes to zero frames",
        ));
    }
    return Ok(create_media_foundation_audio_buffer(sample_rate, channels));
}

// Wraps the bytes in a memory stream, names its container so Media Foundation picks the ADTS or
// MPEG-4 source, and opens a synchronous source reader over it.
fn open_source_reader(
    entries: &MediaFoundationEntries,
    bytes: &[u8],
    format: MediaFoundationAudioFormat,
) -> Result<IMFSourceReader, MediaFoundationAudioDecodeFailure> {
    use MediaFoundationAudioDecodeExplanationReason as Reason;
    let fail = |reason, message| {
        return MediaFoundationAudioDecodeFailure { message, reason };
    };
    // SAFETY: SHCreateMemStream copies the bytes and returns an owned IStream; the byte stream and
    // reader constructors return owned references on success.
    unsafe {
        let raw_stream = (entries.sh_create_mem_stream)(bytes.as_ptr(), bytes.len() as u32);
        if raw_stream.is_null() {
            return Err(fail(
                Reason::ResourceLimitExceeded,
                "the input could not be copied into a memory stream",
            ));
        }
        let stream = IStream::from_raw(raw_stream);
        let mut raw_byte_stream = std::ptr::null_mut();
        if (entries.create_mf_byte_stream_on_stream)(stream.as_raw(), &mut raw_byte_stream).is_err()
            || raw_byte_stream.is_null()
        {
            return Err(fail(
                Reason::DecodeFailed,
                "Media Foundation could not wrap the input",
            ));
        }
        let byte_stream = IMFByteStream::from_raw(raw_byte_stream);
        if let Ok(attributes) = byte_stream.cast::<IMFAttributes>() {
            let content_type = match format {
                MediaFoundationAudioFormat::Aac => w!("audio/aac"),
                MediaFoundationAudioFormat::Mp4 => w!("audio/mp4"),
            };
            let _ = attributes.SetString(&MF_BYTESTREAM_CONTENT_TYPE, content_type);
        }
        let mut raw_reader = std::ptr::null_mut();
        if (entries.create_source_reader_from_byte_stream)(
            byte_stream.as_raw(),
            std::ptr::null_mut(),
            &mut raw_reader,
        )
        .is_err()
            || raw_reader.is_null()
        {
            return Err(fail(
                Reason::MalformedInput,
                "Media Foundation could not read the input as the requested container",
            ));
        }
        return Ok(IMFSourceReader::from_raw(raw_reader));
    }
}

const MAX_AUDIO_BUFFER_SAMPLE_RATE: u32 = 768_000;
const MIN_AUDIO_BUFFER_SAMPLE_RATE: u32 = 3_000;
