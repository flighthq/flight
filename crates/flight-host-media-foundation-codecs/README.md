# flight-host-media-foundation-codecs

Opt-in Windows decoders backed by Media Foundation:

- H.264 (`avc1`) and H.265 (`hvc1`) packet decoders for the `flight-video-codec` stream registry;
- an AAC decode host that fills `flight-audio`'s `aac` (ADTS) and `mp4` (MP4/M4A audio) decode slots.

See [NOTICE.md](../../NOTICE.md) for the terms of the Rust dependencies enabled by this host.

Nothing is linked at build time. `load_media_foundation_api` opens `mfplat.dll`, `mfreadwrite.dll`
and `shlwapi.dll` from System32 when called and starts Media Foundation. It returns `None` off
Windows and on an edition without Media Foundation (an N edition lacking the Media Feature Pack);
`explain_media_foundation_api` says which. No codec ships with Flight: what decodes depends on the
decoders registered on the machine. `explain_media_foundation_codec` reports `DecoderMissing` for a
codec with no synchronous decoder; on stock Windows that is usual for H.265, whose decoder is the
separately installed HEVC Video Extensions.

## Video

`register_media_foundation_video_packet_decoders` adds both codec keys to a registry, so MP4 and
Matroska tracks that the built-in demuxers report as `avc1` or `hvc1` decode through it.
Length-prefixed samples and their `avcC` or `hvcC` parameter sets are rewritten to Annex B with
`flight-video-codec`'s shared rewriter; a track without decoder configuration is taken as Annex B
already. The first synchronous decoder Media Foundation lists for the codec is activated; hardware-only
(asynchronous) decoders are not used. Its NV12, I420 or IYUV output is copied out as 8-bit I420,
cropped to the decoder's minimum display aperture, with BT.709 when the decoder reports it and
BT.601 otherwise, and full range only when it reports 0-255. Each picture keeps the timestamp of
the packet it decoded from. A decoder that is missing when a stream opens fails it as
`DecoderFailed`.

## Audio

`create_media_foundation_audio_host` builds a host whose `aac` and `mp4` slots decode a whole
in-memory file through a synchronous source reader asked for float output, producing a planar
`AudioBuffer` with the stream's channel count and rate. The slots are filled only when Media
Foundation has an AAC decoder registered, so on a machine without one other providers keep those
types. `can_play_type` accepts the slot types with no `codecs` parameter or with `mp4a`/`mp4a.40.*`
codecs. Every limit (channels, decoded samples, encoded bytes) is checked before storage grows;
dispose and the caller's abort signal end a decode at its next sample.
`explain_media_foundation_audio_host_decode` re-runs a decode and names why it returned `None`.

## Limits

- Pictures whose display aperture does not start at the top-left corner, and decoders that write
  bottom-up, fail as `UnsupportedPixelFormat`. Only 8-bit 4:2:0 output is read.
- The MP4 slot decodes the first audio track with whatever decoder Media Foundation inserts; a
  track whose channel count or rate changes partway fails the decode.
- Media Foundation stays started for the life of the process once loaded.

The crate is a native host crate, outside the workspace default members and every default feature.
Off Windows it builds, and `load_media_foundation_api` always returns `None`.
