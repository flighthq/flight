# flight-host-video-native

Renderer-neutral native video playback core for Flight. It owns bounded network and video-codec
hosts, loads HTTP(S), base64 data URLs, or readable Y4M Blobs, and fully decodes bounded progressive
Y4M video into straight-alpha RGBA8 frames. A renderer adapter supplies the payload factory for each
`HostImageSource` and may inspect the current frame only through a synchronous, non-escaping visit.

The first provider is deliberately Y4M video-only. It has no audio track support or streaming
decoder. The owner releases every live decoded session exactly once on explicit destroy or drop.
Releasing an element invalidates all retained backend source clones, and capability calls reject
elements from another provider.
