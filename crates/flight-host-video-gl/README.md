# flight-host-video-gl

Native GL video playback adapter for Flight. It uses the renderer-neutral bounded native video
owner to load HTTP(S), base64 data URLs, or readable Blobs of Y4M or of an IVF, WebM, Ogg or MP4
stream (AV1, VP8 or VP9), then exposes the current decoded
straight-alpha RGBA8 frame through a synchronous GL external-image visitor. The renderer consumes
borrowed frame bytes before the visit returns, so neither cache entries nor retained source clones
can outlive decoded storage.

Playback is video-only, with no audio track. Loading completes only after the bounded clip has
decoded in full; the current frame follows each frame's own timestamp. Releasing an element makes all
retained source clones refuse later frame visits; owner destruction also invalidates retained
capability callbacks.
