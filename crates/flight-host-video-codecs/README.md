# flight-host-video-codecs

`flight-host-video-codecs` is Flight's opt-in, Rust-only bounded video decode service. It compiles
no C and links no system codec, and it is outside the workspace default members because native
hosts opt into it explicitly.
See [NOTICE.md](../../NOTICE.md) for the terms of the Rust dependencies enabled by this host.

## Whole-file Y4M slot

The `y4m` slot accepts `video/x-yuv4mpeg`, progressive `C444` and even-sized `C420jpeg` frames, and
integer frame rates, and produces a fixed-rate sequence of straight-alpha RGBA8 frames. Encoded
bytes, header lengths, dimensions, frame count and total decoded bytes are bounded before
allocation or growth.

## Timed stream registry

The `streams` capability is an open `VideoCodecRegistry` (see `flight-video-codec`). Each piece is
registered by its own function, so a caller can assemble a smaller registry or add its own entries:

| Container                           | MIME                             | Register                      |
| ----------------------------------- | -------------------------------- | ----------------------------- |
| IVF                                 | `video/x-ivf`                    | `register_ivf_video_demuxer`  |
| Matroska / WebM (`webm`)            | `video/webm`, `video/x-matroska` | `register_webm_video_demuxer` |
| Ogg, VP8 or Theora (`ogg`)          | `video/ogg`                      | `register_ogg_video_demuxer`  |
| ISO base media, progressive (`mp4`) | `video/mp4`                      | `register_mp4_video_demuxer`  |

| Codec                   | Key    | Register                            |
| ----------------------- | ------ | ----------------------------------- |
| AV1 (`av1`, not wasm32) | `av01` | `register_av1_video_packet_decoder` |
| VP8 (`vp8`)             | `vp08` | `register_vp8_video_packet_decoder` |
| VP9 (`vp9`)             | `vp09` | `register_vp9_video_packet_decoder` |

`register_video_codecs_host_stream_codecs` registers every piece the enabled features compile.
Pictures are 8-bit; higher bit depths are refused as unsupported pixel formats. A container track
with a codec nothing is registered for (`avc1`, `hvc1`, `theo`) opens as `UnsupportedCodec`, so a
platform decoder can claim it by registering that key. Fragmented MP4 and MP4 edit lists are not
read.

AV1 decodes through rav1d with assembly off, so its build compiles and assembles nothing. The
browser decodes AV1 on wasm32, where rav1d does not build.

## Lifetime

Decode checks abort and host liveness between frames and before every stream packet. Explicit
disposal or drop invalidates retained Y4M callbacks and stream demuxers; the host owns no
process-global state.

## Reference vectors

The stream tests check every decoded picture against the official AV1, VP8 and VP9 conformance
vectors' per-frame md5 lists. The vectors are not committed: the tests read them from the
gitignored `.cache/fixtures/video-vectors` (or `FLIGHT_VIDEO_VECTORS_DIR`), verify each against its
recorded sha256, and skip when one is absent. `FLIGHT_VIDEO_VECTORS_FETCH=1` fetches missing
vectors with curl.
