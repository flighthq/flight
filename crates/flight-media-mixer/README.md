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

## Updating live effects

Set the source or bus chain again after editing its descriptors. Each slot keeps its history when
the ordered registered kinds, descriptor types, factories and device rate still match. Changing
that configuration builds a fresh chain off the render thread. Removing the chain clears its state.

A registered factory initializes one processor per slot. Its `update` method receives the new
descriptor on the setter thread between render blocks. Both `update` and `process` must finish
without allocating, waiting on locks or calling into the mixer. Allocate storage in the factory.
The delay reserves ten seconds of stereo history and reverb reserves one second of pre-delay,
so moving either tap needs no buffer resize.

Applications depend on a device host, not on this crate.
