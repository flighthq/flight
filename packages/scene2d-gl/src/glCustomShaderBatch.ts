import type { CustomShaderMaterial, ShaderAttribute } from '@flighthq/materials/contract';
import { withKindMapEntry } from '@flighthq/registry/contract';
import {
  bindGlTextureRealization,
  createGlProgram,
  ensureGlTrianglesResources,
  getGlRenderStateRuntime,
  resolveGlTexture,
} from '@flighthq/render-gl/contract';
import type {
  GlContext,
  GlCustomBatchShaderSource,
  GlRenderState,
  GlTextureRealization,
} from '@flighthq/render-gl/contract';
import {
  SCENE2D_WORKING_COLOR_SPACE,
  compactRenderTriangleIndices,
  getRenderTrianglesDrawIndexCount,
  resolveRenderTriangleCullFace,
} from '@flighthq/render/contract';
import type { RenderTrianglesLike } from '@flighthq/render/contract';
import { hasTextureSource } from '@flighthq/texture/contract';

import type { GlCustomShaderBatchExplanation, GlCustomShaderBatchStatus } from './types.ts';

// The 2D batch pipeline for CustomShaderMaterial on GL, shared by QuadBatch and TriangleBatch: one hook
// source per shader key (registerGlCustomBatchShader) composed into a program Flight writes around it.
// Everything here is opt-in; a state that never registers a batch shader references none of it.
//
// A batch whose material cannot draw (an empty key, no batch source for the key on this state, a
// stream or texture this pipeline cannot carry, or source that does not compile) draws NOTHING: there
// is no silent fallback to the standard material. explainGlCustomShaderBatch reports why, and
// enableGlCustomShaderBatchGuards warns once per key.

/**
 * Composes the vertex and fragment GLSL for one batch hook source and stream/texture layout. Exported
 * for tests and for callers who want to inspect the program they will run.
 */
export function composeGlCustomBatchShaderSource(
  source: Readonly<GlCustomBatchShaderSource>,
  attributes: readonly (readonly [name: string, components: number])[],
  textures: readonly string[],
): { fragment: string; vertex: string } {
  const varyings = attributes.map(([name, components]) => `${glslFloatType(components)} v_${name};`);
  const inputs = attributes.map(
    ([name, components], index) =>
      `layout(location = ${FIRST_ATTRIBUTE_LOCATION + index}) in ${glslFloatType(components)} a_${name};`,
  );
  const vertex = [
    '#version 300 es',
    'precision highp float;',
    'layout(location = 0) in vec2 a_position;',
    'layout(location = 1) in vec3 a_texCoord;',
    'layout(location = 2) in uint a_color;',
    ...inputs,
    'uniform mat3 u_matrix;',
    'out vec2 v_texCoord;',
    'out vec4 v_color;',
    ...varyings.map((line) => `out ${line}`),
    source.vertex ?? '',
    'void main() {',
    '  v_texCoord = a_texCoord.xy;',
    '  v_color = vec4(float((a_color >> 24u) & 255u), float((a_color >> 16u) & 255u),',
    '    float((a_color >> 8u) & 255u), float(a_color & 255u)) / 255.0;',
    ...attributes.map(([name]) => `  v_${name} = a_${name};`),
    source.vertex != null ? '  flightCustomVertex();' : '',
    // Written after the hook from the batch geometry: a hook cannot move a vertex.
    '  vec3 clip = u_matrix * vec3(a_position, 1.0);',
    '  gl_Position = vec4(clip.xy, 0.0, 1.0);',
    '}',
  ].join('\n');
  const fragment = [
    '#version 300 es',
    'precision highp float;',
    'in vec2 v_texCoord;',
    'in vec4 v_color;',
    ...varyings.map((line) => `in ${line}`),
    'uniform sampler2D u_flightNodeTexture;',
    'uniform bool u_flightTextured;',
    'uniform bool u_flightStraightTextureAlpha;',
    ...textures.flatMap((name) => [`uniform sampler2D u_${name};`, `uniform bool u_flightStraight_${name};`]),
    'uniform float u_alpha;',
    'uniform float u_flightAlphaCutoff;',
    'uniform bool u_colorMatrixEnabled;',
    'uniform vec4 u_colorRow0;',
    'uniform vec4 u_colorRow1;',
    'uniform vec4 u_colorRow2;',
    'uniform vec4 u_colorRow3;',
    'uniform vec4 u_colorBias;',
    'out vec4 fragColor;',
    'vec4 flightSampleNodeTexture(vec2 uv) {',
    '  if (!u_flightTextured) return vec4(1.0);',
    '  vec4 sampled = texture(u_flightNodeTexture, uv);',
    '  if (u_flightStraightTextureAlpha) sampled.rgb *= sampled.a;',
    '  return sampled;',
    '}',
    ...textures.flatMap((name) => [
      `vec4 flightSampleTexture_${name}(vec2 uv) {`,
      `  vec4 sampled = texture(u_${name}, uv);`,
      `  if (u_flightStraight_${name}) sampled.rgb *= sampled.a;`,
      '  return sampled;',
      '}',
    ]),
    source.fragment,
    'void main() {',
    '  vec4 color = vec4(v_color.rgb * v_color.a, v_color.a) * flightSampleNodeTexture(v_texCoord);',
    '  color = flightCustomFragment(color);',
    '  if (u_colorMatrixEnabled) {',
    '    vec4 straight = color.a > 0.0 ? vec4(color.rgb / color.a, color.a) : vec4(0.0);',
    '    straight = clamp(vec4(dot(u_colorRow0, straight), dot(u_colorRow1, straight), dot(u_colorRow2, straight),',
    '      dot(u_colorRow3, straight)) + u_colorBias, vec4(0.0), vec4(1.0));',
    '    color = vec4(straight.rgb * straight.a, straight.a);',
    '  }',
    '  color *= clamp(u_alpha, 0.0, 1.0);',
    '  if (color.a <= 0.0) discard;',
    '  fragColor = color;',
    '}',
  ].join('\n');
  return { fragment, vertex };
}

/**
 * Draws an indexed triangle list through the material's batch hook source in one `drawElements` call:
 * the custom-shaded counterpart of `drawGlTriangles`, with the same matrix, texture, alpha, color
 * matrix and culling rules, plus the batch's named attribute streams. Draws nothing when the material
 * cannot draw (see explainGlCustomShaderBatch) or a named texture has no source yet.
 */
export function drawGlCustomShaderTriangles(
  state: GlRenderState,
  triangles: Readonly<RenderTrianglesLike>,
  attributes: Readonly<Record<string, ShaderAttribute>> | null,
  material: Readonly<CustomShaderMaterial>,
  texture: Readonly<GlTextureRealization> | null,
  matrix: Readonly<Float32Array>,
  alpha: number,
  colorMatrix: Readonly<Float32Array> | null,
): void {
  const runtime = getGlRenderStateRuntime(state);
  const explanation = explainGlCustomShaderBatch(state, material, attributes, triangles.vertexCount);
  if (explanation.status !== 'ready') {
    runtime.registries.customBatchShaderGuard?.(material.shaderKey, explanation.status);
    return;
  }
  let indexCount = getRenderTrianglesDrawIndexCount(triangles);
  if (indexCount === 0 || alpha <= 0) return;
  runtime.flushPendingDraws?.(state);
  const gl = state.gl;
  const program = ensureGlCustomBatchProgram(state, material, attributes);
  if (program === null) {
    runtime.registries.customBatchShaderGuard?.(material.shaderKey, 'compile-failed');
    return;
  }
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

  // Named textures resolve before the program binds, so a texture still loading skips the draw whole.
  const textureNames = getGlCustomBatchTextureNames(material);
  _namedTextures.length = 0;
  for (let i = 0; i < textureNames.length; i++) {
    const named = material.textures![textureNames[i]];
    gl.activeTexture(gl.TEXTURE0 + FIRST_NAMED_TEXTURE_UNIT + i);
    if (!hasTextureSource(named) || resolveGlTexture(state, named, true, SCENE2D_WORKING_COLOR_SPACE) === null) {
      gl.activeTexture(gl.TEXTURE0);
      return;
    }
    _namedTextures.push(runtime.context.currentTextureRealization!);
  }

  gl.useProgram(program.program);
  runtime.context.currentShader = { locations: null, program: program.program };
  gl.uniformMatrix3fv(program.uniform('u_matrix'), false, matrix as Float32Array);
  gl.uniform1f(program.uniform('u_alpha'), alpha);
  gl.uniform1f(program.uniform('u_flightAlphaCutoff'), material.alphaCutoff);
  for (let i = 0; i < _namedTextures.length; i++) {
    gl.activeTexture(gl.TEXTURE0 + FIRST_NAMED_TEXTURE_UNIT + i);
    bindGlTextureRealization(state, _namedTextures[i]);
    gl.uniform1i(program.uniform(`u_${textureNames[i]}`), FIRST_NAMED_TEXTURE_UNIT + i);
    gl.uniform1i(program.uniform(`u_flightStraight_${textureNames[i]}`), _namedTextures[i].straightAlpha ? 1 : 0);
  }
  _namedTextures.length = 0;
  gl.activeTexture(gl.TEXTURE0);
  if (texture !== null) bindGlTextureRealization(state, texture);
  gl.uniform1i(program.uniform('u_flightNodeTexture'), 0);
  gl.uniform1i(program.uniform('u_flightTextured'), texture !== null ? 1 : 0);
  gl.uniform1i(program.uniform('u_flightStraightTextureAlpha'), texture?.straightAlpha === true ? 1 : 0);
  setGlCustomBatchUniforms(gl, program, material.uniforms);
  gl.uniform1i(program.uniform('u_colorMatrixEnabled'), colorMatrix !== null ? 1 : 0);
  if (colorMatrix !== null) {
    for (let row = 0; row < 4; row++) {
      const offset = row * 5;
      gl.uniform4f(
        program.uniform(`u_colorRow${row}`),
        colorMatrix[offset],
        colorMatrix[offset + 1],
        colorMatrix[offset + 2],
        colorMatrix[offset + 3],
      );
    }
    gl.uniform4f(program.uniform('u_colorBias'), colorMatrix[4], colorMatrix[9], colorMatrix[14], colorMatrix[19]);
  }

  const vertexCount = triangles.vertexCount;
  gl.bindBuffer(gl.ARRAY_BUFFER, resources.positionBuffer);
  gl.bufferData(gl.ARRAY_BUFFER, triangles.positions as Float32Array, gl.STREAM_DRAW, 0, vertexCount * 2);
  gl.enableVertexAttribArray(0);
  gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
  gl.vertexAttribDivisor(0, 0);
  gl.bindBuffer(gl.ARRAY_BUFFER, resources.uvBuffer);
  gl.bufferData(gl.ARRAY_BUFFER, triangles.uvs as Float32Array, gl.STREAM_DRAW, 0, vertexCount * 3);
  gl.enableVertexAttribArray(1);
  gl.vertexAttribPointer(1, 3, gl.FLOAT, false, 0, 0);
  gl.vertexAttribDivisor(1, 0);
  if (triangles.colors !== null) {
    gl.bindBuffer(gl.ARRAY_BUFFER, resources.colorBuffer);
    gl.bufferData(gl.ARRAY_BUFFER, triangles.colors as Uint32Array, gl.STREAM_DRAW, 0, vertexCount);
    gl.enableVertexAttribArray(2);
    gl.vertexAttribIPointer(2, 1, gl.UNSIGNED_INT, 0, 0);
    gl.vertexAttribDivisor(2, 0);
  } else {
    gl.disableVertexAttribArray(2);
    gl.vertexAttribI4ui(2, WHITE, 0, 0, 0);
  }
  const streams = program.attributeNames;
  for (let i = 0; i < streams.length; i++) {
    const stream = attributes![streams[i]];
    const location = FIRST_ATTRIBUTE_LOCATION + i;
    gl.bindBuffer(gl.ARRAY_BUFFER, program.attributeBuffers[i]);
    gl.bufferData(gl.ARRAY_BUFFER, stream.values, gl.STREAM_DRAW, 0, vertexCount * stream.components);
    gl.enableVertexAttribArray(location);
    gl.vertexAttribPointer(location, stream.components, gl.FLOAT, false, 0, 0);
    gl.vertexAttribDivisor(location, 0);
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
  for (let location = 0; location < FIRST_ATTRIBUTE_LOCATION + streams.length; location++) {
    gl.disableVertexAttribArray(location);
  }
}

/**
 * Why a CustomShaderMaterial on a batch of `elementCount` vertices would or would not draw on this
 * state, as plain data: 'ready', or the first blocking reason. 'compile-failed' is known only after a
 * draw attempted the program.
 */
export function explainGlCustomShaderBatch(
  state: GlRenderState,
  material: Readonly<CustomShaderMaterial>,
  attributes: Readonly<Record<string, ShaderAttribute>> | null,
  elementCount: number,
): GlCustomShaderBatchExplanation {
  return {
    status: getGlCustomShaderBatchStatus(state, material, attributes, elementCount),
  };
}

/**
 * Registers the batch-pipeline GLSL hook source for `shaderKey` on this state; QuadBatch and
 * TriangleBatch nodes whose CustomShaderMaterial names the key draw with it. The same key may also hold
 * 3D mesh source (registerGlCustomMaterialShader); the two never mix. A program compiles on first draw
 * and is kept per key and layout, so register edited source under a new key to recompile.
 */
export function registerGlCustomBatchShader(
  state: GlRenderState,
  shaderKey: string,
  source: Readonly<GlCustomBatchShaderSource>,
): void {
  const registries = getGlRenderStateRuntime(state).registries;
  registries.customBatchShaders = withKindMapEntry(registries.customBatchShaders ?? new Map(), shaderKey, source);
}

interface GlCustomBatchProgram {
  readonly attributeBuffers: WebGLBuffer[];
  readonly attributeNames: readonly string[];
  readonly program: WebGLProgram;
  uniform(name: string): WebGLUniformLocation | null;
}

function ensureGlCustomBatchProgram(
  state: GlRenderState,
  material: Readonly<CustomShaderMaterial>,
  attributes: Readonly<Record<string, ShaderAttribute>> | null,
): GlCustomBatchProgram | null {
  const runtime = getGlRenderStateRuntime(state);
  const context = runtime.context;
  let programs = _programs.get(context);
  if (programs === undefined) {
    programs = new Map();
    _programs.set(context, programs);
    const owned = programs;
    context.teardowns.push((owner) => {
      for (const entry of owned.values()) {
        if (entry === null) continue;
        owner.deleteProgram(entry.program);
        for (const buffer of entry.attributeBuffers) owner.deleteBuffer(buffer);
      }
      owned.clear();
      _programs.delete(context);
    });
  }
  const attributeNames = attributes === null ? [] : Object.keys(attributes);
  const layout = attributeNames.map((name) => [name, attributes![name].components] as const);
  const textureNames = getGlCustomBatchTextureNames(material);
  const cacheKey = `${material.shaderKey}|${layout.map(([name, n]) => `${name}:${n}`).join(',')}|${textureNames.join(',')}`;
  const cached = programs.get(cacheKey);
  if (cached !== undefined) return cached;
  const source = runtime.registries.customBatchShaders!.get(material.shaderKey)!;
  const composed = composeGlCustomBatchShaderSource(source, layout, textureNames);
  const gl = state.gl;
  let entry: GlCustomBatchProgram | null = null;
  try {
    const program = createGlProgram(gl, composed.vertex, composed.fragment, `CustomBatch:${material.shaderKey}`);
    const locations = new Map<string, WebGLUniformLocation | null>();
    entry = {
      attributeBuffers: attributeNames.map(() => gl.createBuffer()!),
      attributeNames,
      program,
      uniform(name: string): WebGLUniformLocation | null {
        let location = locations.get(name);
        if (location === undefined) {
          location = gl.getUniformLocation(program, name);
          locations.set(name, location);
        }
        return location;
      },
    };
  } catch {
    entry = null;
  }
  programs.set(cacheKey, entry);
  return entry;
}

function getGlCustomBatchTextureNames(material: Readonly<CustomShaderMaterial>): string[] {
  return material.textures === null ? [] : Object.keys(material.textures);
}

function getGlCustomShaderBatchStatus(
  state: GlRenderState,
  material: Readonly<CustomShaderMaterial>,
  attributes: Readonly<Record<string, ShaderAttribute>> | null,
  elementCount: number,
): GlCustomShaderBatchStatus {
  if (material.shaderKey === '') return 'empty-key';
  const registries = getGlRenderStateRuntime(state).registries;
  if (registries.customBatchShaders?.get(material.shaderKey) === undefined) return 'missing-source';
  if (attributes !== null) {
    const names = Object.keys(attributes);
    if (names.length > MAX_ATTRIBUTE_STREAMS) return 'too-many-attributes';
    for (const name of names) {
      const { components, values } = attributes[name];
      if (!GLSL_IDENTIFIER.test(name) || !(components >= 1 && components <= 4)) return 'invalid-attribute';
      if (values.length < elementCount * components) return 'invalid-attribute';
    }
  }
  const textureNames = getGlCustomBatchTextureNames(material);
  if (textureNames.length > MAX_NAMED_TEXTURES) return 'too-many-textures';
  for (const name of textureNames) if (!GLSL_IDENTIFIER.test(name)) return 'invalid-texture';
  return 'ready';
}

function glslFloatType(components: number): string {
  return components === 1 ? 'float' : `vec${components}`;
}

function setGlCustomBatchUniforms(
  gl: GlContext,
  program: GlCustomBatchProgram,
  uniforms: Readonly<Record<string, number | number[]>> | null,
): void {
  if (uniforms === null) return;
  for (const name of Object.keys(uniforms)) {
    const location = program.uniform(`u_${name}`);
    if (location === null) continue;
    const value = uniforms[name];
    if (typeof value === 'number') gl.uniform1f(location, value);
    else if (value.length === 2) gl.uniform2fv(location, value);
    else if (value.length === 3) gl.uniform3fv(location, value);
    else if (value.length === 4) gl.uniform4fv(location, value);
    else gl.uniform1fv(location, value);
  }
}

// Positions, texture coordinates and colors take locations 0-2; WebGL 2 guarantees 16 vertex inputs.
const FIRST_ATTRIBUTE_LOCATION = 3;
// The node texture keeps unit 0; named textures take the units after it.
const FIRST_NAMED_TEXTURE_UNIT = 1;
const GLSL_IDENTIFIER = /^[A-Za-z][A-Za-z0-9_]*$/;
const MAX_ATTRIBUTE_STREAMS = 13;
const MAX_NAMED_TEXTURES = 8;
const WHITE = 0xffffffff;

// Compiled batch programs per GL context, keyed by shader key and stream/texture layout; a null entry
// records source that failed to compile so it is not retried every frame. Released with the context.
const _programs = new WeakMap<object, Map<string, GlCustomBatchProgram | null>>();
const _namedTextures: GlTextureRealization[] = [];
