# flight-host-audio-mixer

The software mixer behind Flight's native audio device hosts. It implements
`HostAudioDeviceCapability` and `HostAudioMixerCapability` over plain memory and opens no device.

A host such as `flight-host-sdl` or `flight-host-cpal` owns the native streams:

1. On its own thread, the host takes pending commands (open, resume, destroy) and applies them to
   native streams, recording each device's status.
2. The native audio callback asks the mixer for interleaved stereo frames.
3. From its pump, the host dispatches completion listeners, so they never run on the audio thread.

Buffers are mono or stereo. A source is resampled to the device rate by taking the nearest earlier
sample, and the mix is clamped to [-1, 1]. `fade_source_gain` is not provided; bus gain fades are.

Applications depend on a device host, not on this crate.
