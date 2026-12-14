# @flighthq/media-web

The browser audio engine for `@flighthq/media`, built on Web Audio. `webHostAudioDevice` and `webHostAudioStream` play voices (decoded clips and queued PCM streams through an audio worklet); `webHostAudioMixer` runs bus trees, ordered effect chains on buses and voices, sends, and positioned emitters heard by a listener.

Every built-in effect kind from `@flighthq/audio-effects` maps to Web Audio nodes: filters to `BiquadFilterNode`, the delay to a `DelayNode` feedback loop, the reverb to a `ConvolverNode` over a generated impulse, and the compressor to `DynamicsCompressorNode`. Emitters are equal-power `PannerNode`s, so every distance law and the cone map one to one. A custom kind the engine has no handler for is left out and reported by `explainAudioMixerEffect` / `explainAudioDeviceEffect`.

`@flighthq/host-web` composes these capabilities into `webHost.audio`. The mapping of the shared tier onto every engine is in `crates/flight-media/engine-mapping.md`.
