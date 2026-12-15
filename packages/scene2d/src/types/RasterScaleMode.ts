// Which scale a node rasterizes its own content at: 'display' follows the display's pixel ratio and
// re-rasterizes when it changes; 'fixed' uses the node's rasterScale, rasterized once and stretched by the
// transform; 'screen' uses the node's on-screen scale on each axis (its transform's axis lengths times the
// display ratio), capped to the device's largest texture, so a magnified shape stays sharp. Shapes honour
// 'screen'; text rasterizes at the display ratio under it.
export type RasterScaleMode = 'display' | 'fixed' | 'screen';
