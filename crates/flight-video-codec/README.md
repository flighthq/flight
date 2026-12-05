# flight-video-codec

Renderer-neutral contracts for native video decoding. A decoded video is fixed metadata plus a
fixed sequence of straight-alpha RGBA8 frames. Host codec crates provide independently optional
format slots and renderer hosts own playback clocks and upload handles.

The first native implementation is YUV4MPEG2 video-only. This crate defines no audio track,
container streaming, renderer handle or process-global runtime.
