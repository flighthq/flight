# flight-effects-canvas

Canvas 2D recipes for Flight render effects, the source of `@flighthq/effects-canvas`.

An effect pass renders the scene into an offscreen canvas between `begin_canvas_effect_pass` and
`end_canvas_effect_pass`. The end of the pass runs the frame's effect and adjustment list through
the render state's effect registry, ping-ponging pooled offscreen canvases, and presents the result
into the enclosing pass. Each recipe is a CSS filter, a draw-op composite or a per-pixel image-data
pass over the host Canvas 2D context, so the same recipes run on the web and on a native canvas host.

Registration is opt-in: `register_canvas_<kind>_effect` installs one built-in runner, and
`register_canvas_effect` installs your own under any kind. An effect whose kind has no runner passes
its input through unchanged.
