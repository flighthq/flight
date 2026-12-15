//! flight-compiler: rust-only

use std::ffi::c_void;
use std::sync::{Arc, RwLock};

use flight_audio::AudioBuffer;
use flight_entity::Ref;

use crate::audiotoolbox_audio_host::{
    AudioToolboxAudioDecodeFailure, AudioToolboxAudioWatch, MAX_AUDIO_BUFFER_CHANNELS,
    check_audiotoolbox_audio_watch,
};
use crate::types::{
    AudioToolboxApi, AudioToolboxAudioDecodeExplanationReason as Reason, AudioToolboxAudioFormat,
    AudioToolboxAudioHostOptions, AudioToolboxBuffer, AudioToolboxBufferList,
    AudioToolboxStreamDescription,
};

// The in-memory input the read callbacks serve.
struct AudioToolboxSource<'a> {
    bytes: &'a [u8],
}

// The open AudioFile and the ExtAudioFile wrapping it; both are closed when this drops, the
// wrapper first because it does not own the file.
struct AudioToolboxOpenFile {
    api: AudioToolboxApi,
    ext_file: *mut c_void,
    file: *mut c_void,
}

// Closes both handles exactly once, the wrapper first because it does not own the file.
fn close_audiotoolbox_open_file(open: &mut AudioToolboxOpenFile) {
    // SAFETY: each handle was opened by the decode and is nulled once closed.
    unsafe {
        if !open.ext_file.is_null() {
            (open.api.ext_audio_file_dispose)(open.ext_file);
        }
        if !open.file.is_null() {
            (open.api.audio_file_close)(open.file);
        }
    }
    open.ext_file = std::ptr::null_mut();
    open.file = std::ptr::null_mut();
}

/// Decodes an in-memory ADTS or MP4 file to planar f32. AudioToolbox reads the bytes through
/// callbacks (no file is written), parses the container, and converts to interleaved 32-bit float
/// through ExtAudioFile; limits and the watch are checked before each chunk's storage grows.
pub(crate) fn decode_audiotoolbox_audio(
    api: &AudioToolboxApi,
    options: &AudioToolboxAudioHostOptions,
    bytes: &[u8],
    format: AudioToolboxAudioFormat,
    watch: &AudioToolboxAudioWatch<'_>,
) -> Result<Ref<AudioBuffer>, AudioToolboxAudioDecodeFailure> {
    let fail = |reason, message| {
        return Err(AudioToolboxAudioDecodeFailure { message, reason });
    };
    let hint = match format {
        AudioToolboxAudioFormat::Aac => AUDIOTOOLBOX_FILE_TYPE_ADTS,
        AudioToolboxAudioFormat::Mp4 => AUDIOTOOLBOX_FILE_TYPE_M4A,
    };
    let mut source = AudioToolboxSource { bytes };
    let mut open = AudioToolboxOpenFile {
        api: *api,
        ext_file: std::ptr::null_mut(),
        file: std::ptr::null_mut(),
    };
    // SAFETY: `source` outlives the open file, which is closed when `open` drops at the end of this
    // function; the callbacks read only through the client-data pointer.
    let status = unsafe {
        (api.audio_file_open_with_callbacks)(
            (&mut source as *mut AudioToolboxSource).cast(),
            read_audiotoolbox_source,
            std::ptr::null(),
            get_audiotoolbox_source_size,
            std::ptr::null(),
            hint,
            &mut open.file,
        )
    };
    if status != 0 || open.file.is_null() {
        return fail(
            Reason::MalformedInput,
            "AudioToolbox could not read the input as the requested container",
        );
    }
    // SAFETY: the file is open; the wrapper is disposed before the file closes.
    let status =
        unsafe { (api.ext_audio_file_wrap_audio_file_id)(open.file, 0, &mut open.ext_file) };
    if status != 0 || open.ext_file.is_null() {
        return fail(
            Reason::NoAudioStream,
            "the container holds no decodable audio stream",
        );
    }
    let mut file_format = AudioToolboxStreamDescription::default();
    let mut size = size_of::<AudioToolboxStreamDescription>() as u32;
    // SAFETY: the property out parameter is a stream description of `size` bytes.
    let status = unsafe {
        (api.ext_audio_file_get_property)(
            open.ext_file,
            AUDIOTOOLBOX_PROPERTY_FILE_DATA_FORMAT,
            &mut size,
            (&mut file_format as *mut AudioToolboxStreamDescription).cast(),
        )
    };
    if status != 0 {
        return fail(
            Reason::NoAudioStream,
            "the container holds no decodable audio stream",
        );
    }
    let channel_count = file_format.channels_per_frame as usize;
    if channel_count == 0 || channel_count > MAX_AUDIO_BUFFER_CHANNELS {
        return fail(
            Reason::UnsupportedChannelCount,
            "the stream declares zero channels or more than an AudioBuffer can hold",
        );
    }
    if channel_count > options.max_channels {
        return fail(
            Reason::ResourceLimitExceeded,
            "the stream has more channels than max_channels",
        );
    }
    let sample_rate = file_format.sample_rate;
    if !sample_rate.is_finite()
        || !(MIN_AUDIO_BUFFER_SAMPLE_RATE..=MAX_AUDIO_BUFFER_SAMPLE_RATE).contains(&sample_rate)
    {
        return fail(
            Reason::UnsupportedSampleRate,
            "the stream's sample rate is outside 3,000 to 768,000 Hz",
        );
    }
    let frame_bytes = 4 * channel_count as u32;
    let client_format = AudioToolboxStreamDescription {
        sample_rate,
        format_id: AUDIOTOOLBOX_FORMAT_LINEAR_PCM,
        format_flags: AUDIOTOOLBOX_FORMAT_FLAG_IS_FLOAT | AUDIOTOOLBOX_FORMAT_FLAG_IS_PACKED,
        bytes_per_packet: frame_bytes,
        frames_per_packet: 1,
        bytes_per_frame: frame_bytes,
        channels_per_frame: channel_count as u32,
        bits_per_channel: 32,
        reserved: 0,
    };
    // SAFETY: the property value is a stream description of the stated size.
    let status = unsafe {
        (api.ext_audio_file_set_property)(
            open.ext_file,
            AUDIOTOOLBOX_PROPERTY_CLIENT_DATA_FORMAT,
            size_of::<AudioToolboxStreamDescription>() as u32,
            (&client_format as *const AudioToolboxStreamDescription).cast(),
        )
    };
    if status != 0 {
        return fail(
            Reason::DecodeFailed,
            "AudioToolbox would not convert the stream to 32-bit float",
        );
    }
    let mut channels: Vec<Vec<f32>> = vec![Vec::new(); channel_count];
    let mut chunk = vec![0.0_f32; AUDIOTOOLBOX_READ_FRAMES * channel_count];
    let mut decoded_samples = 0usize;
    loop {
        check_audiotoolbox_audio_watch(watch)?;
        let mut frames = AUDIOTOOLBOX_READ_FRAMES as u32;
        let mut list = AudioToolboxBufferList {
            number_buffers: 1,
            buffers: [AudioToolboxBuffer {
                number_channels: channel_count as u32,
                data_byte_size: (chunk.len() * 4) as u32,
                data: chunk.as_mut_ptr().cast(),
            }],
        };
        // SAFETY: the list describes `chunk`, which holds `frames` interleaved frames.
        let status = unsafe { (api.ext_audio_file_read)(open.ext_file, &mut frames, &mut list) };
        if status != 0 {
            return fail(
                Reason::DecodeFailed,
                "AudioToolbox failed while decoding a packet",
            );
        }
        let frames = (frames as usize).min(AUDIOTOOLBOX_READ_FRAMES);
        if frames == 0 {
            break;
        }
        decoded_samples = decoded_samples.saturating_add(frames * channel_count);
        if decoded_samples > options.max_decoded_samples {
            return fail(
                Reason::ResourceLimitExceeded,
                "the stream decodes to more samples than max_decoded_samples",
            );
        }
        for frame in chunk[..frames * channel_count].chunks_exact(channel_count) {
            for (channel, sample) in channels.iter_mut().zip(frame) {
                channel.push(*sample);
            }
        }
    }
    if channels[0].is_empty() {
        return fail(Reason::NoAudioFrames, "the stream decodes to zero frames");
    }
    let length = channels[0].len();
    let channels: Vec<Ref<Box<[f32]>>> = channels
        .into_iter()
        .map(|samples| return Arc::new(RwLock::new(samples.into_boxed_slice())))
        .collect();
    return Ok(Arc::new(RwLock::new(AudioBuffer {
        sample_rate: sample_rate as f32,
        length,
        channels: channels.into_boxed_slice(),
    })));
}

// `AudioFile_GetSizeProc` over the in-memory input.
//
// SAFETY: AudioToolbox passes back the client-data pointer the decoder registered.
unsafe extern "C" fn get_audiotoolbox_source_size(client: *mut c_void) -> i64 {
    // SAFETY: see the function's contract.
    let source = unsafe { &*(client as *const AudioToolboxSource) };
    return source.bytes.len() as i64;
}

// `AudioFile_ReadProc` over the in-memory input: copies what lies at `position`, stopping at the
// end of the input.
//
// SAFETY: AudioToolbox passes back the registered client data and a buffer of `count` bytes.
unsafe extern "C" fn read_audiotoolbox_source(
    client: *mut c_void,
    position: i64,
    count: u32,
    buffer: *mut c_void,
    actual: *mut u32,
) -> i32 {
    // SAFETY: see the function's contract.
    let source = unsafe { &*(client as *const AudioToolboxSource) };
    let start = usize::try_from(position)
        .unwrap_or(usize::MAX)
        .min(source.bytes.len());
    let end = start.saturating_add(count as usize).min(source.bytes.len());
    // SAFETY: the buffer holds `count` bytes and `end - start` is at most `count`.
    unsafe {
        std::ptr::copy_nonoverlapping(
            source.bytes[start..end].as_ptr(),
            buffer.cast(),
            end - start,
        );
        *actual = (end - start) as u32;
    }
    return 0;
}

impl Drop for AudioToolboxOpenFile {
    fn drop(&mut self) {
        return close_audiotoolbox_open_file(self);
    }
}

// kAudioFileAAC_ADTSType and kAudioFileM4AType, as their four-character codes.
const AUDIOTOOLBOX_FILE_TYPE_ADTS: u32 = u32::from_be_bytes(*b"adts");
const AUDIOTOOLBOX_FILE_TYPE_M4A: u32 = u32::from_be_bytes(*b"m4af");
// kAudioFormatFlagIsFloat and kAudioFormatFlagIsPacked; without NonInterleaved the one buffer
// carries interleaved frames.
const AUDIOTOOLBOX_FORMAT_FLAG_IS_FLOAT: u32 = 1;
const AUDIOTOOLBOX_FORMAT_FLAG_IS_PACKED: u32 = 8;
// kAudioFormatLinearPCM.
const AUDIOTOOLBOX_FORMAT_LINEAR_PCM: u32 = u32::from_be_bytes(*b"lpcm");
// kExtAudioFileProperty_ClientDataFormat and kExtAudioFileProperty_FileDataFormat.
const AUDIOTOOLBOX_PROPERTY_CLIENT_DATA_FORMAT: u32 = u32::from_be_bytes(*b"cfmt");
const AUDIOTOOLBOX_PROPERTY_FILE_DATA_FORMAT: u32 = u32::from_be_bytes(*b"ffmt");
// Frames read per ExtAudioFileRead call.
const AUDIOTOOLBOX_READ_FRAMES: usize = 4096;
// flight-lint: allow(f64) AudioStreamBasicDescription carries the sample rate as a C Float64
const MAX_AUDIO_BUFFER_SAMPLE_RATE: f64 = 768_000.0;
// flight-lint: allow(f64) AudioStreamBasicDescription carries the sample rate as a C Float64
const MIN_AUDIO_BUFFER_SAMPLE_RATE: f64 = 3_000.0;
