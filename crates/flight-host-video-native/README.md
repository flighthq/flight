# flight-host-video-native

Renderer-neutral native video playback core for Flight. It owns bounded network and video-codec
hosts and loads HTTP(S), base64 data URLs, or readable Blobs. The container is read from the bytes:
progressive Y4M decodes through the whole-file slot on its fixed frame clock, and IVF, WebM/Matroska,
Ogg or MP4 decodes through the video-codecs host's stream registry (AV1, VP8, VP9) into frames that
each keep their own timestamp. Either way the clip is decoded in full into straight-alpha RGBA8
frames, bounded by the codec host's decoded-byte, frame-count and dimension limits. A renderer adapter supplies the payload factory for each
`HostImageSource` and may inspect the current frame only through a synchronous, non-escaping visit.

`create_native_video_host_with_stream_codecs` adds caller registrations to that registry once, at
creation, for example an installed platform decoder for `avc1` or `hvc1` (see
`flight-host-gstreamer-codecs`). The default owner registers nothing beyond the built-in codecs.

Playback is video-only, with no audio track. A type is playable when it is Y4M or a container the
stream registry can demux; a track whose codec has no decoder fails at load. The owner releases every live decoded session exactly once on explicit destroy or drop.
Releasing an element invalidates all retained backend source clones, and capability calls reject
elements from another provider.
