# flight-host-video-wgpu

Native WGPU video playback adapter for Flight. It uses the renderer-neutral bounded native video
owner to load HTTP(S), base64 data URLs, or readable Y4M Blobs, then exposes decoded straight-alpha
RGBA8 frames through one `HostVideoCapability` and WGPU external-image source family. Blob object URLs belong to the host:
resource teardown revokes one URL, and host teardown clears every URL still live.

The first provider is deliberately **Y4M video-only**. It has no audio track support, no streaming
decoder. Loading completes only after the bounded clip has decoded. `preload`, `plays_inline`, and
readiness options therefore do not change loading; `muted` initializes the playback state.

The owner releases every live decoded session exactly once on explicit destroy or drop. Releasing
an element invalidates all retained source clones, and capability calls reject elements from another
provider.
