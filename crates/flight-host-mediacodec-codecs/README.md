# flight-host-mediacodec-codecs

Opt-in H.264 (`avc1`) and H.265 (`hvc1`) packet decoders for the `flight-video-codec` stream
registry, backed by Android's NDK MediaCodec. Nothing is linked at build time:
`load_mediacodec_api` opens `libmediandk.so` with `libloading` when called and returns `None` (with
`explain_mediacodec_api` saying why) where it is absent, so the crate builds for every target and
provides decoders only on Android.
See [NOTICE.md](../../NOTICE.md) for the terms of the Rust dependencies enabled by this host.

`register_mediacodec_video_packet_decoders` adds both codec keys to a registry. Each track gets its
own `video/avc` or `video/hevc` decoder, configured from the track's dimensions; length-prefixed
samples are rewritten to Annex B and their `avcC` or `hvcC` parameter sets are queued first as
codec-config data. Output is read through the ByteBuffer path in the two layouts MediaCodec
defines, planar and semi-planar YUV 4:2:0, honouring the reported stride, slice height and crop,
and is returned as 8-bit I420 in presentation order. A decoder that only offers another layout
fails the stream as `UnsupportedPixelFormat`.

To play these streams through the native video host:

```rust
let host = create_native_video_host_with_stream_codecs("gl", source_factory, &|registry| {
    if let Some(api) = load_mediacodec_api() {
        register_mediacodec_video_packet_decoders(&api, registry);
    }
});
```

## AAC audio

`create_mediacodec_audio_host` fills the `flight-audio` `aac` slot (ADTS) and `mp4` slot (an AAC
track in MP4 or M4A) when the device has a MediaCodec AAC decoder. It loads its own table,
`load_mediacodec_audio_api`, because reading from memory needs the NDK custom data source from
Android 9 (API 28); the video decoders keep working on older releases. The NDK extractor reads the
encoded bytes through that data source, so no file is written, and identifies the container
itself; the decoder is asked for float PCM and 16-bit output is accepted too. The decoded buffer
follows the codec's announced channel count and rate (an HE-AAC stream reports twice its track
rate). The host's surface, limits and explanation reasons match the other AAC providers
(`flight-host-media-foundation-codecs`, `flight-host-audiotoolbox-codecs`).

The API tables are plain data, so the decode loops are exercised on any host against a scripted
codec and extractor. The crate is a native host crate, outside the workspace default members and every default
feature.
