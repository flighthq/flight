# flight-host-gstreamer-codecs

Opt-in H.264 (`avc1`) and H.265 (`hvc1`) packet decoders for the `flight-video-codec` stream
registry, backed by a GStreamer the user has installed. Nothing is linked at build time:
`load_gstreamer_api` opens `libgstreamer-1.0` and `libgstapp-1.0` with `libloading` when called and
returns `None` (with `explain_gstreamer_api` saying why) on a machine without them. No codec ships
with Flight; which streams decode depends on the plugins installed (for example `avdec_h264` and
`avdec_h265` from the libav plugin set).
See [NOTICE.md](../../NOTICE.md) for the terms of the Rust dependencies enabled by this host.

`register_gstreamer_video_packet_decoders` adds both codec keys to a registry, so MP4 and Matroska
tracks that the built-in demuxers report as `avc1` or `hvc1` decode through it. Length-prefixed
samples and their `avcC` or `hvcC` parameter sets are rewritten to Annex B; a track without decoder
configuration is taken as Annex B already. Pictures come back as 8-bit I420 with the matrix and
range GStreamer reports.

To play these streams through the native video host, create the owner with
`create_native_video_host_with_stream_codecs` and register the decoders in its callback:

```rust
let host = create_native_video_host_with_stream_codecs("gl", source_factory, &|registry| {
    if let Some(api) = load_gstreamer_api() {
        register_gstreamer_video_packet_decoders(&api, registry);
    }
});
```

## AAC audio

Pass the loaded API to `create_gstreamer_audio_host`. The host checks for `appsrc`, `appsink`,
`aacparse`, `audioconvert` and an AAC decoder (`avdec_aac`, `avdec_aac_fixed`, `fdkaacdec` or
`faad`). ADTS uses the `aac` slot. The `mp4` slot also requires `qtdemux` and selects the first
audio track in an MP4 or M4A file. A missing plugin leaves the affected slot empty.
`explain_gstreamer_audio_host_decode` identifies the missing element or decoder choices.
Both paths return planar f32 samples at the decoded sample rate. The default limits are
32 channels, 64 Mi decoded samples across channels and 256 MiB of input.

The `host-gstreamer` FFI feature exposes the host under `FLIGHT_HOST_GSTREAMER`. Pass the
borrowed decode group to `flight_load_audio_resource_from_bytes` while the host is live.

For the opt-in Linux proof, put Chromium's `sfx.adts` and `sfx.m4a` in
`.cache/fixtures/video-vectors` or set `FLIGHT_VIDEO_VECTORS_DIR` to their directory.
The Rust test checks SHA-256 against the pinned revision in `tests/support.rs` before
decoding. Set `FLIGHT_VIDEO_VECTORS_FETCH=1` for the Rust test to fetch absent fixtures.
Run the C consumer second with the same verified files.

```sh
export FLIGHT_GSTREAMER_AAC_TEST=1
cargo test -p flight-host-gstreamer-codecs --test tests gstreamer_audio_host
cargo test -p flight-ffi --features host-audiotoolbox,host-gstreamer,host-mediacodec,host-videotoolbox,host-video-gl,host-video-wgpu --test tests platform_codec_sections_report
```

The crate is a native host crate, outside the workspace default members and every default feature.
