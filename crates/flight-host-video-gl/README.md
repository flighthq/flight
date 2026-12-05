# flight-host-video-gl

Native GL video playback adapter for Flight. It uses the renderer-neutral bounded native video
owner to load HTTP(S), base64 data URLs, or readable Y4M Blobs, then exposes the current decoded
straight-alpha RGBA8 frame through a synchronous GL external-image visitor. The renderer consumes
borrowed frame bytes before the visit returns, so neither cache entries nor retained source clones
can outlive decoded storage.

The first provider is deliberately Y4M video-only, with no audio track support or streaming
decoder. Loading completes only after the bounded clip has decoded. Releasing an element makes all
retained source clones refuse later frame visits; owner destruction also invalidates retained
capability callbacks.
