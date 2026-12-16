# flight-media-openal

The opt-in OpenAL Soft engine for `flight-media`. It fills `HostAudioCapabilities` (device, stream
and mixer) from OpenAL Soft, so channels, streams, buses, sends, listeners and emitters play through
OpenAL's own mixer, positional audio and EFX reverb.
See [NOTICE.md](../../NOTICE.md) for the terms of its Rust dependencies.

OpenAL Soft is loaded at run time: `load_openal_api` opens the shared library and returns its entry
points as an `OpenAlApi`, or `None` with `explain_openal_api` saying why. Building Flight never needs
OpenAL, and a program that links OpenAL Soft itself can fill `OpenAlApi` directly.

```rust,ignore
let api = load_openal_api(None)?;
let outputs = list_openal_output_devices(&api);
let host = create_openal_audio_host(&api, outputs.first().map(String::as_str));
let audio = get_openal_audio_host_capabilities(&host);
// each frame:
pump_openal_audio_host(&host);
```

`create_device` opens the chosen output with a context at the requested rate, or returns the zero
handle; `explain_openal_audio_device` says why. The context must offer 32-bit float buffers, stereo
angles and per-source distance models, which OpenAL Soft does.

## How the shared tier maps

- Buses have no submix in OpenAL. Each voice is mixed at the level of every path from its bus to the
  master, through parents and sends, each scaled by the gains it passes; the master gain is part of
  every path. OpenAL holds a voice's final level at unity.
- An unpositioned voice is panned around the listener; a bus's pan adds to the pans of the voices
  routed up through it. A positioned voice is placed at its emitter, which replaces its pan.
- A bus effect runs in an auxiliary effect slot beside the dry path, so a bus holds one effect and a
  path meets at most one effect bus. `set_bus_node_effects`, `set_bus_node_parent` and
  `set_bus_node_send` refuse a change that would break that, or need more effect buses than the
  device's auxiliary sends.
- Bus effects: the shared `AudioReverbEffect` (as EAX reverb: decay time, pre-delay as the
  reflections delay up to 0.3 s, damping as the high-frequency decay ratio, mix as the wet and dry
  shares) and this crate's `OpenAlEnvironmentReverbEffect`, the full EAX room, which adds its tail and
  keeps the dry signal. Filters, delays and compressors are reported unsupported, as are voice effect
  chains: OpenAL has no cutoff filter, its echo cannot hold a general delay, and its compressor has no
  parameters.
- Emitters use OpenAL's clamped distance laws with per-source models; the inverse and exponential laws
  are never bounded by `max_distance`, as in the shared tier. A stereo voice is positioned through
  OpenAL Soft's spatialize property, which folds it to mono.
- `update_mixer_graph` and `pump_openal_audio_host` advance bus fades; the pump also refills streams
  and runs ended and needs-samples listeners.

From C, the default-off `host-openal` feature of `flight-ffi` lowers this crate into the header's
`FLIGHT_HOST_OPENAL` section: `flight_load_openal_api`, `flight_create_openal_audio_host` and the device,
mixer and stream capabilities it lends, the output device list, the pump, and the environment reverb
descriptor with its upcast to an `AudioEffectRef`.
