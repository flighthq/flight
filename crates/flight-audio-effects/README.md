# flight-audio-effects

The open audio effect family, with the same API as `@flighthq/audio-effects`: `AudioEffect`, its shared
`AudioEffectFields` and `impl_audio_effect!` for custom kinds, and the built-in descriptors
`AudioFilterEffect`, `AudioDelayEffect`, `AudioReverbEffect` and `AudioCompressorEffect`.

Descriptors are plain data. An engine applies them in order on a bus or voice through
`flight-media`; an engine with no handler for a kind leaves it out and reports it through
`explain_audio_mixer_effect` or `explain_audio_device_effect`.

Units are Hz, seconds and dB. A filter's `q` is the linear cookbook Q; shelves use slope 1.
