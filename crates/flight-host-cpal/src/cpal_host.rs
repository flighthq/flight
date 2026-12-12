//! flight-compiler: target-native

// flight-lint: allow-file(contract-vocabulary, f64, hidden-state) native host: owns cpal streams and the mixer their callbacks read; f64 is one of the device sample formats

use std::collections::BTreeMap;
use std::sync::Arc;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{ErrorKind, FromSample, SampleFormat, SizedSample, StreamConfig};
use flight_host::{AudioDeviceHandle, ProviderRef};
use flight_host_audio_mixer::{
    SoftwareAudioCommand, SoftwareAudioDeviceStatus, SoftwareAudioMixer,
    create_software_audio_mixer, create_software_audio_mixer_capabilities,
    dispatch_software_audio_mixer_callbacks, dispose_software_audio_mixer,
    get_software_audio_device_status, mix_software_audio_frames,
    set_software_audio_device_sample_rate, set_software_audio_device_status,
    take_software_audio_mixer_commands,
};
use flight_media::HostAudioCapabilities;

/// Owns native playback streams. Its capabilities may be cloned and outlive it, but every operation
/// fails closed once it is destroyed or dropped.
pub struct CpalHost {
    capabilities: HostAudioCapabilities,
    mixer: Arc<SoftwareAudioMixer>,
    streams: BTreeMap<i32, cpal::Stream>,
}

struct CpalHostProvider;

/// Creates a host. No native device is opened until a Flight device is created and the host pumped, so
/// this succeeds on a machine without audio.
pub fn create_cpal_host() -> CpalHost {
    let provider: ProviderRef = Arc::new(CpalHostProvider);
    let mixer = create_software_audio_mixer(&provider);
    return CpalHost {
        capabilities: create_software_audio_mixer_capabilities(&mixer),
        mixer,
        streams: BTreeMap::new(),
    };
}

// Streams play only after the Flight device is resumed, which playing any channel does.
fn create_cpal_stream(
    mixer: &Arc<SoftwareAudioMixer>,
    device: AudioDeviceHandle,
) -> Result<cpal::Stream, String> {
    let output = cpal::default_host()
        .default_output_device()
        .ok_or("no default audio output device")?;
    // The device's own format and rate always open; a requested rate may not. The mixer resamples.
    let supported = output
        .default_output_config()
        .map_err(|error| error.to_string())?;
    let config = supported.config();
    set_software_audio_device_sample_rate(mixer, device, config.sample_rate as f32);
    let build = match supported.sample_format() {
        SampleFormat::I8 => create_typed_cpal_stream::<i8>,
        SampleFormat::I16 => create_typed_cpal_stream::<i16>,
        SampleFormat::I24 => create_typed_cpal_stream::<cpal::I24>,
        SampleFormat::I32 => create_typed_cpal_stream::<i32>,
        SampleFormat::U8 => create_typed_cpal_stream::<u8>,
        SampleFormat::U16 => create_typed_cpal_stream::<u16>,
        SampleFormat::U32 => create_typed_cpal_stream::<u32>,
        SampleFormat::F32 => create_typed_cpal_stream::<f32>,
        SampleFormat::F64 => create_typed_cpal_stream::<f64>,
        format => return Err(format!("unsupported device sample format {format}")),
    };
    return build(&output, config, mixer, device).map_err(|error| error.to_string());
}

fn create_typed_cpal_stream<T: SizedSample + FromSample<f32>>(
    output: &cpal::Device,
    config: StreamConfig,
    mixer: &Arc<SoftwareAudioMixer>,
    device: AudioDeviceHandle,
) -> Result<cpal::Stream, cpal::Error> {
    let channels = usize::from(config.channels).max(1);
    let render_mixer = mixer.clone();
    let error_mixer = mixer.clone();
    // Kept between callbacks so the audio thread allocates only when the period grows.
    let mut stereo: Vec<f32> = Vec::new();
    return output.build_output_stream(
        config,
        move |out: &mut [T], _| {
            stereo.resize(out.len() / channels * 2, 0.0);
            mix_software_audio_frames(&mut stereo, &render_mixer, device);
            write_cpal_output_frames(out, channels, &stereo);
        },
        move |error| {
            if is_fatal_cpal_error(error.kind()) {
                set_software_audio_device_status(
                    &error_mixer,
                    device,
                    SoftwareAudioDeviceStatus::Failed(error.to_string()),
                );
            }
        },
        None,
    );
}

/// Stops every stream and releases the host. Dropping the host does the same.
pub fn destroy_cpal_host(host: CpalHost) {
    drop(host);
}

/// Borrows the audio device, mixer and stream capabilities.
pub fn get_cpal_host_audio_capabilities(host: &CpalHost) -> &HostAudioCapabilities {
    return &host.capabilities;
}

/// Returns a device's readiness: `Pending` until the host is pumped, `Failed` with the platform's
/// message when no stream could be opened or the device was lost, and `Invalid` for a stale handle.
pub fn get_cpal_host_audio_device_status(
    host: &CpalHost,
    device: AudioDeviceHandle,
) -> SoftwareAudioDeviceStatus {
    return get_software_audio_device_status(&host.mixer, device);
}

// Whether a stream error means the device stopped, rather than glitched, moved or lost priority.
fn is_fatal_cpal_error(kind: ErrorKind) -> bool {
    return !matches!(
        kind,
        ErrorKind::DeviceBusy
            | ErrorKind::DeviceChanged
            | ErrorKind::RealtimeDenied
            | ErrorKind::Xrun
    );
}

/// Opens, suspends, resumes and closes native streams as requested since the last call, then runs the completion
/// listeners of sounds that ended. Call it once per frame.
pub fn pump_cpal_host(host: &mut CpalHost) {
    for command in take_software_audio_mixer_commands(&host.mixer) {
        match command {
            SoftwareAudioCommand::Destroy(device) => {
                host.streams.remove(&device.0);
            }
            SoftwareAudioCommand::Open(device, _) => {
                // The device may have been destroyed before this pump.
                if get_software_audio_device_status(&host.mixer, device)
                    == SoftwareAudioDeviceStatus::Invalid
                {
                    continue;
                }
                let status = match create_cpal_stream(&host.mixer, device) {
                    Ok(stream) => {
                        host.streams.insert(device.0, stream);
                        SoftwareAudioDeviceStatus::Ready
                    }
                    Err(message) => SoftwareAudioDeviceStatus::Failed(message),
                };
                set_software_audio_device_status(&host.mixer, device, status);
            }
            SoftwareAudioCommand::Resume(device) => {
                if let Some(stream) = host.streams.get(&device.0)
                    && let Err(error) = stream.play()
                {
                    set_software_audio_device_status(
                        &host.mixer,
                        device,
                        SoftwareAudioDeviceStatus::Failed(error.to_string()),
                    );
                }
            }
            SoftwareAudioCommand::Suspend(device) => {
                if let Some(stream) = host.streams.get(&device.0)
                    && let Err(error) = stream.pause()
                {
                    set_software_audio_device_status(
                        &host.mixer,
                        device,
                        SoftwareAudioDeviceStatus::Failed(error.to_string()),
                    );
                }
            }
        }
    }
    dispatch_software_audio_mixer_callbacks(&host.mixer);
}

/// Spreads interleaved stereo `frames` over a device's channels: mono gets the average, and channels
/// past the first two are silent. Samples past the last whole frame are silent too.
pub fn write_cpal_output_frames<T: SizedSample + FromSample<f32>>(
    out: &mut [T],
    channels: usize,
    frames: &[f32],
) {
    out.fill(T::EQUILIBRIUM);
    for (out, frame) in out
        .chunks_exact_mut(channels.max(1))
        .zip(frames.as_chunks::<2>().0)
    {
        if let [mono] = out {
            *mono = T::from_sample((frame[0] + frame[1]) / 2.0);
        } else {
            out[0] = T::from_sample(frame[0]);
            out[1] = T::from_sample(frame[1]);
        }
    }
}

impl Drop for CpalHost {
    fn drop(&mut self) {
        dispose_software_audio_mixer(&self.mixer);
        self.streams.clear();
    }
}
