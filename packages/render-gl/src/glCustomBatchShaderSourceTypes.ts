// The GLSL hook source a CustomShaderMaterial key holds for the 2D batch pipeline (QuadBatch and
// TriangleBatch), registered with registerGlCustomBatchShader. Flight writes the program around it and
// owns position, transform and texture coordinate.
//
// `fragment` defines `vec4 flightCustomFragment(vec4 color)`, which receives the premultiplied vertex
// color times the node texture sampled at the interpolated UV, and returns premultiplied color. It may
// sample again at any UV with `flightSampleNodeTexture(vec2 uv)` and `flightSampleTexture_<name>(vec2 uv)`
// for each named material texture (both premultiplied), and read `v_texCoord`, `v_color` and one
// `v_<name>` per named attribute stream. Material uniforms are set by name as `u_<name>` (float, vec2,
// vec3, vec4 by array length, or a float array), which the hook declares itself;
// `u_flightAlphaCutoff` carries the material's cutoff for a 'mask' discard the hook performs. Flight
// applies the node's color adjustment and alpha after the hook.
//
// `vertex`, when given, defines `void flightCustomVertex()`, which may rewrite `v_texCoord`, `v_color`
// and the `v_<name>` outputs from the `a_<name>` inputs. It cannot move a vertex: Flight writes
// `gl_Position` from the batch geometry after the hook returns, so bounds and hit testing, which read
// the same geometry on the CPU, always match what is drawn.
export interface GlCustomBatchShaderSource {
  fragment: string;
  vertex?: string | null;
}
