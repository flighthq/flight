# flight-host-videotoolbox-codecs

Opt-in H.264 (`avc1`) and H.265 (`hvc1`) packet decoders for the `flight-video-codec` stream
registry, backed by Apple's VideoToolbox on macOS and iOS. Nothing is linked at build time:
`load_videotoolbox_api` opens the CoreFoundation, CoreMedia, CoreVideo and VideoToolbox frameworks
with `libloading` when called and returns `None` (with `explain_videotoolbox_api` saying why) where
they are absent, so the crate builds for every target and provides decoders only on Apple
platforms.
See [NOTICE.md](../../NOTICE.md) for the terms of the Rust dependencies enabled by this host.

`register_videotoolbox_video_packet_decoders` adds both codec keys to a registry. Each track gets a
decompression session built from its `avcC` or `hvcC` parameter sets; length-prefixed samples are
passed through unchanged, and temporal processing returns pictures in presentation order. The
session is asked for 8-bit bi-planar 4:2:0, and video-range bi-planar, full-range bi-planar and
planar 4:2:0 buffers are read back as I420 with the signalled BT.709 matrix honoured. A track with
no decoder configuration (a raw Annex B stream) fails as `UnsupportedCodec`.

To play these streams through the native video host:

```rust
let host = create_native_video_host_with_stream_codecs("gl", source_factory, &|registry| {
    if let Some(api) = load_videotoolbox_api() {
        register_videotoolbox_video_packet_decoders(&api, registry);
    }
});
```

The API table is plain data, so the decode loop is exercised on any host against a scripted
session. The crate is a native host crate, outside the workspace default members and every default
feature.
