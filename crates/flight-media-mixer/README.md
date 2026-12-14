# flight-media-mixer

The built-in audio engine: the software mixer behind Flight's native audio device hosts. It implements
`HostAudioDeviceCapability`, `HostAudioMixerCapability` and `HostAudioStreamCapability` over plain
memory and opens no device.

It produces nothing audible alone. It needs either a device host that drives it, or a caller that
pulls frames from its own audio callback with `mix_software_audio_frames`. It is one implementation
of the audio contract, not the contract: an engine host that fills `HostAudioCapabilities` from its
own audio engine replaces it entirely, and `flight-media` plays through either unchanged.

A host such as `flight-host-sdl` or `flight-host-cpal` owns the native streams:

1. On its own thread, the host takes pending commands (open, resume, destroy) and applies them to
   native streams, recording each device's status.
2. The native audio callback asks the mixer for interleaved stereo frames.
3. From its pump, the host dispatches completion listeners, so they never run on the audio thread.

A stream source holds queued interleaved PCM of any channel count; the first two channels are mixed
and a mono stream feeds both sides. Only whole frames are queued. Its position counts frames played,
and a paused or dry stream renders silence without advancing.

Buffers are mono or stereo. A source is resampled to the device rate by taking the nearest earlier
sample, and the mix is clamped to [-1, 1]. `fade_source_gain` is not provided; bus gain fades are.

Applications depend on a device host, not on this crate.
