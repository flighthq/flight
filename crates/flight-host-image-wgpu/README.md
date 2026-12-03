# flight-host-image-wgpu

Native image host for Flight's WGPU backend. It owns a bounded HTTP host and the existing bounded
PNG/JPEG codec host, and exposes one `HostImageCapability` plus its matching `ImageResolverState`.
Completed images retain immutable straight-alpha RGBA8 pixels independently of the host lifetime.

This host deliberately has no GL payload and no surface read-back bridge.
