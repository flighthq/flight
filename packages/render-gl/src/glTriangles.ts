import {
  compactRenderTriangleIndices,
  getRenderTrianglesDrawIndexCount,
  resolveRenderTriangleCullFace,
} from '@flighthq/render/contract';
import type { RenderTrianglesLike } from '@flighthq/render/contract';

import { bindGlTextureRealization } from './glDraw.ts';
import type { GlTrianglesResources } from './glOwnerTypes.ts';
import { createGlProgram } from './glProgram.ts';
import { getGlRenderStateRuntime } from './glRenderState.ts';
import type { GlRenderState } from './glRenderStateTypes.ts';
import type { GlTextureRealization } from './glTextureResolverTypes.ts';

/**
 * Draws an indexed 2D triangle list in one `drawElements` call: the shared triangle primitive under
 * TriangleBatch and, later, stored shapes and skinned meshes.
 *
 * `matrix` is the column-major local-to-clip mat3. `texture` is a realization the caller resolved
 * (sampling comes from the texture's own sampler), or null to draw vertex colors alone. Vertex colors
 * are packed 0xRRGGBBAA and unpacked in the shader from a uint attribute, so byte order never depends
 * on the platform; a list without colors draws white. `alpha` multiplies the result. `colorMatrix`,
 * when given, is the node's 4x5 row-major color matrix (bias in 0..1, as `RenderProxy2D.colorMatrix`),
 * applied in straight alpha before the result is premultiplied for the standard ONE /
 * ONE_MINUS_SRC_ALPHA blend, which the caller sets.
 *
 * Triangles rasterize in index order with no depth test, so overlapping translucent triangles
 * composite in draw order. Culling maps the list's local winding through the sign of the matrix
 * determinant. Index data that names a vertex past `vertexCount` is compacted so only whole,
 * in-range triangles draw. Batched draws pending on the state are flushed first.
 */
export function drawGlTriangles(
  state: GlRenderState,
  triangles: Readonly<RenderTrianglesLike>,
  texture: Readonly<GlTextureRealization> | null,
  matrix: Readonly<Float32Array>,
  alpha: number,
  colorMatrix: Readonly<Float32Array> | null,
): void {
  let indexCount = getRenderTrianglesDrawIndexCount(triangles);
  if (indexCount === 0 || alpha <= 0) return;
  const runtime = getGlRenderStateRuntime(state);
  runtime.flushPendingDraws?.(state);
  const gl = state.gl;
  const resources = ensureGlTrianglesResources(state);
  let indices = triangles.indices;
  if (indexCount < 0) {
    if (resources.compactedIndices.length < triangles.indexCount) {
      resources.compactedIndices = new Uint32Array(triangles.indexCount);
    }
    indexCount = compactRenderTriangleIndices(resources.compactedIndices, triangles);
    if (indexCount === 0) return;
    indices = resources.compactedIndices;
  }

  gl.useProgram(resources.program);
  runtime.context.currentShader = { locations: null, program: resources.program };
  gl.uniformMatrix3fv(resources.locMatrix, false, matrix as Float32Array);
  gl.uniform1f(resources.locAlpha, alpha);

  gl.activeTexture(gl.TEXTURE0);
  if (texture !== null) bindGlTextureRealization(state, texture);
  gl.uniform1i(resources.locTexture, 0);
  gl.uniform1i(resources.locTextured, texture !== null ? 1 : 0);
  gl.uniform1i(resources.locStraightTextureAlpha, texture?.straightAlpha === true ? 1 : 0);

  gl.uniform1i(resources.locColorMatrixEnabled, colorMatrix !== null ? 1 : 0);
  if (colorMatrix !== null) {
    for (let row = 0; row < 4; row++) {
      const offset = row * 5;
      gl.uniform4f(
        resources.locColorRows[row],
        colorMatrix[offset],
        colorMatrix[offset + 1],
        colorMatrix[offset + 2],
        colorMatrix[offset + 3],
      );
    }
    gl.uniform4f(resources.locColorBias, colorMatrix[4], colorMatrix[9], colorMatrix[14], colorMatrix[19]);
  }

  const vertexCount = triangles.vertexCount;
  gl.bindBuffer(gl.ARRAY_BUFFER, resources.positionBuffer);
  gl.bufferData(gl.ARRAY_BUFFER, triangles.positions as Float32Array, gl.STREAM_DRAW, 0, vertexCount * 2);
  gl.enableVertexAttribArray(POSITION_LOCATION);
  gl.vertexAttribPointer(POSITION_LOCATION, 2, gl.FLOAT, false, 0, 0);
  gl.vertexAttribDivisor(POSITION_LOCATION, 0);
  gl.bindBuffer(gl.ARRAY_BUFFER, resources.uvBuffer);
  gl.bufferData(gl.ARRAY_BUFFER, triangles.uvs as Float32Array, gl.STREAM_DRAW, 0, vertexCount * 3);
  gl.enableVertexAttribArray(UV_LOCATION);
  gl.vertexAttribPointer(UV_LOCATION, 3, gl.FLOAT, false, 0, 0);
  gl.vertexAttribDivisor(UV_LOCATION, 0);
  if (triangles.colors !== null) {
    gl.bindBuffer(gl.ARRAY_BUFFER, resources.colorBuffer);
    gl.bufferData(gl.ARRAY_BUFFER, triangles.colors as Uint32Array, gl.STREAM_DRAW, 0, vertexCount);
    gl.enableVertexAttribArray(COLOR_LOCATION);
    gl.vertexAttribIPointer(COLOR_LOCATION, 1, gl.UNSIGNED_INT, 0, 0);
    gl.vertexAttribDivisor(COLOR_LOCATION, 0);
  } else {
    gl.disableVertexAttribArray(COLOR_LOCATION);
    gl.vertexAttribI4ui(COLOR_LOCATION, WHITE, 0, 0, 0);
  }
  gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, resources.indexBuffer);
  gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, indices as Uint32Array, gl.STREAM_DRAW, 0, indexCount);

  const cullFace = resolveRenderTriangleCullFace(triangles.culling, matrix[0] * matrix[4] - matrix[3] * matrix[1]);
  if (cullFace !== 'none') {
    gl.enable(gl.CULL_FACE);
    gl.frontFace(gl.CCW);
    gl.cullFace(cullFace === 'front' ? gl.FRONT : gl.BACK);
  }
  gl.drawElements(gl.TRIANGLES, indexCount, gl.UNSIGNED_INT, 0);
  if (cullFace !== 'none') gl.disable(gl.CULL_FACE);

  gl.disableVertexAttribArray(POSITION_LOCATION);
  gl.disableVertexAttribArray(UV_LOCATION);
  gl.disableVertexAttribArray(COLOR_LOCATION);
}

/**
 * The triangle program and buffers for the state's context, compiled on first use and released when
 * the context is torn down.
 */
export function ensureGlTrianglesResources(state: GlRenderState): GlTrianglesResources {
  const context = getGlRenderStateRuntime(state).context;
  if (context.trianglesResources !== null) return context.trianglesResources;
  const gl = state.gl;
  const program = createGlProgram(gl, TRIANGLES_VS, TRIANGLES_FS, 'Triangles');
  const resources: GlTrianglesResources = {
    colorBuffer: gl.createBuffer()!,
    compactedIndices: new Uint32Array(0),
    indexBuffer: gl.createBuffer()!,
    locAlpha: gl.getUniformLocation(program, 'u_alpha'),
    locColorBias: gl.getUniformLocation(program, 'u_colorBias'),
    locColorMatrixEnabled: gl.getUniformLocation(program, 'u_colorMatrixEnabled'),
    locColorRows: [
      gl.getUniformLocation(program, 'u_colorRow0'),
      gl.getUniformLocation(program, 'u_colorRow1'),
      gl.getUniformLocation(program, 'u_colorRow2'),
      gl.getUniformLocation(program, 'u_colorRow3'),
    ],
    locMatrix: gl.getUniformLocation(program, 'u_matrix'),
    locStraightTextureAlpha: gl.getUniformLocation(program, 'u_straightTextureAlpha'),
    locTexture: gl.getUniformLocation(program, 'u_texture'),
    locTextured: gl.getUniformLocation(program, 'u_textured'),
    positionBuffer: gl.createBuffer()!,
    program,
    uvBuffer: gl.createBuffer()!,
  };
  context.trianglesResources = resources;
  context.teardowns.push((owner) => {
    owner.deleteProgram(resources.program);
    owner.deleteBuffer(resources.positionBuffer);
    owner.deleteBuffer(resources.uvBuffer);
    owner.deleteBuffer(resources.colorBuffer);
    owner.deleteBuffer(resources.indexBuffer);
    context.trianglesResources = null;
  });
  return resources;
}

const POSITION_LOCATION = 0;
const UV_LOCATION = 1;
const COLOR_LOCATION = 2;
const WHITE = 0xffffffff;

// The third texture coordinate is carried for the reserved perspective slot and not read yet.
const TRIANGLES_VS = `#version 300 es
precision highp float;
layout(location = 0) in vec2 a_position;
layout(location = 1) in vec3 a_texCoord;
layout(location = 2) in uint a_color;
uniform mat3 u_matrix;
out vec2 v_texCoord;
out vec4 v_color;
void main() {
  vec3 clip = u_matrix * vec3(a_position, 1.0);
  gl_Position = vec4(clip.xy, 0.0, 1.0);
  v_texCoord = a_texCoord.xy;
  v_color = vec4(
    float((a_color >> 24u) & 255u),
    float((a_color >> 16u) & 255u),
    float((a_color >> 8u) & 255u),
    float(a_color & 255u)
  ) / 255.0;
}`;

const TRIANGLES_FS = `#version 300 es
precision highp float;
in vec2 v_texCoord;
in vec4 v_color;
uniform sampler2D u_texture;
uniform bool u_textured;
uniform bool u_straightTextureAlpha;
uniform float u_alpha;
uniform bool u_colorMatrixEnabled;
uniform vec4 u_colorRow0;
uniform vec4 u_colorRow1;
uniform vec4 u_colorRow2;
uniform vec4 u_colorRow3;
uniform vec4 u_colorBias;
out vec4 fragColor;
void main() {
  vec4 color = vec4(v_color.rgb * v_color.a, v_color.a);
  if (u_textured) {
    vec4 sampled = texture(u_texture, v_texCoord);
    if (u_straightTextureAlpha) sampled.rgb *= sampled.a;
    color *= sampled;
  }
  if (u_colorMatrixEnabled) {
    vec4 straight = color.a > 0.0 ? vec4(color.rgb / color.a, color.a) : vec4(0.0);
    straight = clamp(vec4(dot(u_colorRow0, straight), dot(u_colorRow1, straight), dot(u_colorRow2, straight),
      dot(u_colorRow3, straight)) + u_colorBias, vec4(0.0), vec4(1.0));
    color = vec4(straight.rgb * straight.a, straight.a);
  }
  color *= clamp(u_alpha, 0.0, 1.0);
  if (color.a <= 0.0) discard;
  fragColor = color;
}`;
