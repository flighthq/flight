// The WGSL hook source a CustomShaderMaterial key holds for the 2D batch pipeline (QuadBatch and
// TriangleBatch), registered with registerWgpuCustomBatchShader. Flight writes the module around it and
// owns position, transform and texture coordinate.
//
// Both hooks see a `FlightVertex` with `texCoord : vec2f`, `color : vec4f` (straight vertex color) and one
// member per named attribute stream, under the stream's name.
//
// `fragment` defines `fn flightCustomFragment(color : vec4f, v : FlightVertex) -> vec4f`, which receives
// the premultiplied vertex color times the node texture sampled at `v.texCoord`, and returns
// premultiplied color. It may sample again at any UV with `flightSampleNodeTexture(uv)` and
// `flightSampleTexture_<name>(uv)` for each named material texture (both premultiplied; at most two named
// textures, as WebGPU guarantees four bind groups). Material uniforms are members of `custom`, one
// `vec4f` each in the material's uniform order (a scalar in `.x`, at most four values);
// `flight.alphaCutoff` carries the material's cutoff for a 'mask' discard the hook performs. Flight
// applies the node's color adjustment and alpha after the hook.
//
// `vertex`, when given, defines `fn flightCustomVertex(v : FlightVertex) -> FlightVertex`, which may
// rewrite `texCoord`, `color` and the stream members. It cannot move a vertex: Flight writes the clip
// position from the batch geometry after the hook returns, so bounds and hit testing, which read the same
// geometry on the CPU, always match what is drawn.
export interface WgpuCustomBatchShaderSource {
  fragment: string;
  vertex?: string | null;
}
