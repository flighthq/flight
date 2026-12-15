// Which scale a node rasterizes its own content at: 'display' follows the display's pixel ratio and
// re-rasterizes when it changes; 'fixed' uses the node's rasterScale, rasterized once and stretched by the
// transform.
export type RasterScaleMode = 'display' | 'fixed';
