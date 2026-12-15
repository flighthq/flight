# flight-video-codec

Renderer-neutral contracts for native video decoding, in two independently optional shapes.

- **Whole-file slot** (`HostVideoDecodeCapabilities::y4m`): fixed metadata plus a fixed sequence of
  straight-alpha RGBA8 frames at one frame rate.
- **Timed streams** (`HostVideoDecodeCapabilities::streams`): an open `VideoCodecRegistry` of
  container demuxers keyed by MIME essence and packet decoders keyed by codec identifier.
  `open_video_stream` pairs them; `read_video_stream_picture` yields 8-bit YCbCr pictures in
  presentation order with microsecond timestamps, and `read_video_stream_frame` converts each to
  RGBA. Encoded input, packet size, picture dimensions, pending pictures and picture count are
  bounded by `VideoStreamLimits` before storage is allocated.

Renderer hosts own playback clocks and upload handles. This crate defines no audio track, renderer
handle or process-global runtime.
