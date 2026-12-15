# flight-host-gstreamer-codecs

Opt-in H.264 (`avc1`) and H.265 (`hvc1`) packet decoders for the `flight-video-codec` stream
registry, backed by a GStreamer the user has installed. Nothing is linked at build time:
`load_gstreamer_api` opens `libgstreamer-1.0` and `libgstapp-1.0` with `libloading` when called and
returns `None` (with `explain_gstreamer_api` saying why) on a machine without them. No codec ships
with Flight; which streams decode depends on the plugins installed (for example `avdec_h264` and
`avdec_h265` from the libav plugin set).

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

The crate is a native host crate, outside the workspace default members and every default feature.
