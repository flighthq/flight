# flight-host-cpal

Native audio playback for Flight through [cpal](https://crates.io/crates/cpal): WASAPI on Windows,
CoreAudio on Apple platforms and ALSA on Linux. It provides the `HostAudioDeviceCapability`,
`HostAudioMixerCapability` and `HostAudioStreamCapability` that `flight-media` plays through, mixed
by `flight-host-audio-mixer`.

Use it when the application does not already link SDL. It needs no CMake or C compiler. On Linux,
building needs the ALSA development package (`libasound2-dev` or `alsa-lib-devel`).

```rust,no_run
use flight_host_cpal::{
    create_cpal_host, get_cpal_host_audio_capabilities, pump_cpal_host,
};

let mut host = create_cpal_host();
let audio = get_cpal_host_audio_capabilities(&host).device.clone().unwrap();
let device = (audio.create_device)(48_000.0);
loop {
    // flight_media::play_audio_resource(&audio, device, &resource, None);
    pump_cpal_host(&mut host); // once per frame
}
```

## Behavior

- Creating a host opens nothing. `pump_cpal_host` opens the default output device after a Flight
  device is created, and starts it once something plays.
- The stream uses the device's own format and sample rate, whatever rate was requested; sources are
  resampled. Mono devices get the average of left and right, and channels past the first two are silent.
- `get_cpal_host_audio_device_status` says why nothing is audible: `Failed` carries the platform's
  message when no device could be opened or the device was lost. A failed device is not reopened;
  destroy it and create another.
- Completion listeners run from the pump, never on the audio thread.
- Dropping the host stops its streams. Retained capabilities then do nothing.

Decoding is separate: see `flight-host-audio-codecs` for MP3, Ogg Vorbis and WAV. Recording is not provided.
