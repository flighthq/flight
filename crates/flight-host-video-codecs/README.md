# flight-host-video-codecs

`flight-host-video-codecs` is Flight's opt-in, Rust-only bounded YUV4MPEG2 decode service. It has
no external codec or system dependency and is outside the workspace default members because native
hosts opt into it explicitly.

## First-provider boundary

This first native provider is Y4M video-only. It accepts `video/x-yuv4mpeg`, progressive `C444` and
even-sized `C420jpeg` frames, and integer frame rates. It produces straight-alpha RGBA8 frames.
It does not provide audio, Blob object URLs, streaming containers, MP4/WebM codecs or GL handles.

Encoded bytes, header lengths, dimensions, frame count and total decoded bytes are bounded before
allocation or growth. Decode checks abort and host liveness between frames. Explicit disposal or
drop invalidates retained capability callbacks; the host owns no process-global state.
