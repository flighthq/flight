# flight-host-canvas-gl

Native GL adapter for the native canvas host. The renderer-neutral `flight-host-canvas` draws Canvas
2D into CPU surfaces; this crate lends those surfaces to the GL renderers as live
`GlExternalImageSource` images, so rich text, canvas-rasterized shape fills and any other offscreen
canvas content upload into GL textures through the existing external-image seam, on the thread
that owns the GL context.

`create_gl_canvas_image_host` extends an existing image capability with `create_image_from_surface`:
bitmap and URL images still come from the capability it extends. A surface image lends the
surface's current straight-alpha RGBA8 pixels for the length of one upload, so drawing on the
surface and invalidating the image re-uploads the new pixels. A destroyed surface lends no frame, so
the renderer keeps its previous texture. Destroying the host fails every capability callback
closed; images it already issued keep reading their surfaces.
