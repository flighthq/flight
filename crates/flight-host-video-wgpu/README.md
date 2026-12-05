# flight-host-video-wgpu

Native WGPU video playback host for Flight. It owns the bounded native network and video-codec
hosts, loads HTTP(S), base64 data URLs, or readable Y4M Blobs, fully decodes bounded progressive Y4M
video into straight-alpha RGBA8 frames, and exposes those frames through one
`HostVideoCapability` and WGPU external-image source family. Blob object URLs belong to the host:
resource teardown revokes one URL, and host teardown clears every URL still live.

The first provider is deliberately **Y4M video-only**. It has no audio track support, no streaming
decoder, and no GL external-image payload. Loading completes only after the bounded clip has
decoded. `preload`, `plays_inline`, and readiness options therefore do not change loading; `muted`
initializes the playback state.

The owner releases every live decoded session exactly once on explicit destroy or drop. Releasing
an element invalidates all retained source clones, and capability calls reject elements from another
provider.
