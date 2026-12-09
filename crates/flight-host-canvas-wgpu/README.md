# flight-host-canvas-wgpu

Native WGPU adapter for the native canvas host. The renderer-neutral `flight-host-canvas` draws
Canvas 2D into CPU surfaces; this crate lends those surfaces to the WGPU renderers as live
`WgpuExternalImageSource` images, so rich text, canvas-rasterized shape fills and any other
offscreen canvas content upload into WGPU textures through the existing external-image seam.

`create_wgpu_canvas_image_host` extends an existing image capability, typically the WGPU image
host's, with `create_image_from_surface`: bitmap and URL images still come from the capability it
extends. A surface image reads its canvas live, so drawing on the surface and invalidating the
image re-uploads the new pixels. A destroyed surface is not ready, so the renderer keeps its
previous texture. Destroying the host fails every capability callback closed; images it already
issued keep reading their surfaces.
