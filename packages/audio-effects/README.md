# @flighthq/audio-effects

The open audio effect family: `AudioEffect` and the built-in descriptors `AudioFilterEffect`, `AudioDelayEffect`, `AudioReverbEffect` and `AudioCompressorEffect`, each a plain data entity made by its `create*` function.

Descriptors do nothing on their own. Pass them to `setAudioBusEffects`, `setAudioChannelEffects` or `setAudioStreamEffects` from `@flighthq/media`; the engine applies the chain in order and leaves out any kind it has no handler for, which `explainAudioMixerEffect` and `explainAudioDeviceEffect` report. A custom kind extends `AudioEffect` with a vendor-prefixed `kind` and is set up by `initializeAudioEffect`.

Units are Hz, seconds and dB. A filter's `q` is the linear cookbook Q; shelves use slope 1.
