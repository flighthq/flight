# flight-host-audiotoolbox-codecs

Opt-in AAC decoding for the `flight-audio` decode slots, backed by Apple's AudioToolbox on macOS
and iOS. Nothing is linked at build time: `load_audiotoolbox_api` opens the AudioToolbox framework
with `libloading` when called and returns `None` (with `explain_audiotoolbox_api` saying why)
where it is absent, so the crate builds for every target and provides a decoder only on Apple
platforms.
See [NOTICE.md](../../NOTICE.md) for the terms of the Rust dependencies enabled by this host.

`create_audiotoolbox_audio_host` fills the `aac` slot (ADTS, `audio/aac`) and the `mp4` slot (an
AAC track in MP4 or M4A, `audio/mp4`). AudioToolbox reads the encoded bytes through callbacks, so
no file is written; it parses the container and converts to 32-bit float, and the host returns
planar f32 in an `AudioBuffer`. The host's surface, limits and explanation reasons match the other
AAC providers (`flight-host-media-foundation-codecs` on Windows), so a caller treats them alike:
bounded by `max_channels`, `max_decoded_samples` and `max_encoded_bytes`, failing closed after
dispose or abort, with `explain_audiotoolbox_audio_host_decode` naming why a decode returned
`None`.

The API table is plain data, so the decode is exercised on any host against a scripted
AudioToolbox. The crate is a native host crate, outside the workspace default members and every
default feature.
