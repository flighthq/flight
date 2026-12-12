import type { BlendMode, CustomShaderMaterial, ShaderAttribute } from '@flighthq/materials/contract';
import { withKindMapEntry } from '@flighthq/registry/contract';
import {
  WgpuBufferUsage,
  WgpuShaderStage,
  WgpuTextureUsage,
  getWgpuBlendRealizationKey,
  resolveWgpuBlendRealization,
  getWgpuRenderStateDeviceResources,
  getWgpuRenderStateRuntime,
  resolveWgpuTexture,
  resolveWgpuTextureSamplerBindGroup,
  retireWgpuBuffer,
} from '@flighthq/render-wgpu/contract';
import type {
  WgpuBindGroup,
  WgpuBindGroupLayout,
  WgpuBuffer,
  WgpuCustomBatchShaderSource,
  WgpuPipelineLayout,
  WgpuRenderPipeline,
  WgpuRenderState,
  WgpuShaderModule,
} from '@flighthq/render-wgpu/contract';
import {
  SCENE2D_WORKING_COLOR_SPACE,
  compactRenderTriangleIndices,
  getRenderTrianglesDrawIndexCount,
  resolveRenderTriangleCullFace,
} from '@flighthq/render/contract';
import type { RenderTriangleCullFace, RenderTrianglesLike } from '@flighthq/render/contract';
import { hasTextureSource } from '@flighthq/texture/contract';

import type {
  WgpuCustomShaderBatchBuffers,
  WgpuCustomShaderBatchExplanation,
  WgpuCustomShaderBatchStatus,
} from './types/WgpuCustomShaderBatch.ts';

// The 2D batch pipeline for CustomShaderMaterial on WebGPU, shared by QuadBatch and TriangleBatch: one
// WGSL hook source per shader key (registerWgpuCustomBatchShader) composed into a module Flight writes
// around it. Everything here is opt-in; a state that never registers a batch shader references none of it.
//
// A batch whose material cannot draw (an empty key, no batch source for the key on this state, a stream,
// uniform or texture this pipeline cannot carry) draws NOTHING: there is no silent fallback to the
// standard material. explainWgpuCustomShaderBatch reports why, and enableWgpuCustomShaderBatchGuards warns
// once per key. Source that does not compile surfaces as a WebGPU validation error on the device.
//
// Bind groups: 0 holds Flight's uniforms (binding 0) and the material's uniform block (binding 1), 1 the
// node texture, and 2 and 3 the named textures, each with its own sampler. Vertex buffers: 0 positions,
// 1 texture coordinates, 2 colors, then one per named stream.

/**
 * Composes the WGSL module for one batch hook source and stream/uniform/texture layout. Exported for
 * tests and for callers who want to inspect the module they will run.
 */
export function composeWgpuCustomBatchShaderSource(
  source: Readonly<WgpuCustomBatchShaderSource>,
  attributes: readonly (readonly [name: string, components: number])[],
  uniforms: readonly string[],
  textures: readonly string[],
): string {
  return [
    'struct FlightUniforms {',
    '  matrix : mat3x3f,',
    '  colorRow0 : vec4f,',
    '  colorRow1 : vec4f,',
    '  colorRow2 : vec4f,',
    '  colorRow3 : vec4f,',
    '  colorBias : vec4f,',
    '  alpha : f32,',
    '  flags : u32,',
    '  alphaCutoff : f32,',
    '}',
    '@group(0) @binding(0) var<uniform> flight : FlightUniforms;',
    'struct FlightCustomUniforms {',
    ...(uniforms.length === 0 ? ['  flightUnused : vec4f,'] : uniforms.map((name) => `  ${name} : vec4f,`)),
    '}',
    '@group(0) @binding(1) var<uniform> custom : FlightCustomUniforms;',
    '@group(1) @binding(0) var flightNodeTexture : texture_2d<f32>;',
    '@group(1) @binding(1) var flightNodeSampler : sampler;',
    ...textures.flatMap((name, i) => [
      `@group(${2 + i}) @binding(0) var flightTexture_${name} : texture_2d<f32>;`,
      `@group(${2 + i}) @binding(1) var flightSampler_${name} : sampler;`,
    ]),
    'struct FlightVertex {',
    '  @builtin(position) position : vec4f,',
    '  @location(0) texCoord : vec2f,',
    '  @location(1) color : vec4f,',
    ...attributes.map(([name, components], i) => `  @location(${2 + i}) ${name} : ${wgslFloatType(components)},`),
    '}',
    'fn flightSampleNodeTexture(uv : vec2f) -> vec4f {',
    '  var sampled = textureSample(flightNodeTexture, flightNodeSampler, uv);',
    '  if ((flight.flags & 2u) != 0u) { sampled = vec4f(sampled.rgb * sampled.a, sampled.a); }',
    '  if ((flight.flags & 1u) == 0u) { sampled = vec4f(1.0); }',
    '  return sampled;',
    '}',
    ...textures.flatMap((name, i) => [
      `fn flightSampleTexture_${name}(uv : vec2f) -> vec4f {`,
      `  var sampled = textureSample(flightTexture_${name}, flightSampler_${name}, uv);`,
      `  if ((flight.flags & ${16 << i}u) != 0u) { sampled = vec4f(sampled.rgb * sampled.a, sampled.a); }`,
      '  return sampled;',
      '}',
    ]),
    source.vertex ?? '',
    source.fragment,
    '@vertex fn vs_main(',
    '  @location(0) position : vec2f,',
    '  @location(1) uvw : vec3f,',
    '  @location(2) packed : u32,',
    ...attributes.map(
      ([name, components], i) => `  @location(${3 + i}) attribute_${name} : ${wgslFloatType(components)},`,
    ),
    ') -> FlightVertex {',
    '  var v : FlightVertex;',
    '  v.texCoord = uvw.xy;',
    '  v.color = vec4f(1.0);',
    '  if ((flight.flags & 8u) != 0u) {',
    '    v.color = vec4f(f32((packed >> 24u) & 255u), f32((packed >> 16u) & 255u),',
    '      f32((packed >> 8u) & 255u), f32(packed & 255u)) / 255.0;',
    '  }',
    ...attributes.map(([name]) => `  v.${name} = attribute_${name};`),
    source.vertex != null ? '  v = flightCustomVertex(v);' : '',
    // Written after the hook from the batch geometry: a hook cannot move a vertex.
    '  let clip = flight.matrix * vec3f(position, 1.0);',
    '  v.position = vec4f(clip.xy, 0.0, 1.0);',
    '  return v;',
    '}',
    '@fragment fn fs_main(v : FlightVertex) -> @location(0) vec4f {',
    '  var color = vec4f(v.color.rgb * v.color.a, v.color.a) * flightSampleNodeTexture(v.texCoord);',
    '  color = flightCustomFragment(color, v);',
    '  if ((flight.flags & 4u) != 0u) {',
    '    var straight = vec4f(0.0);',
    '    if (color.a > 0.0) { straight = vec4f(color.rgb / color.a, color.a); }',
    '    straight = clamp(vec4f(dot(flight.colorRow0, straight), dot(flight.colorRow1, straight),',
    '      dot(flight.colorRow2, straight), dot(flight.colorRow3, straight)) + flight.colorBias, vec4f(0.0), vec4f(1.0));',
    '    color = vec4f(straight.rgb * straight.a, straight.a);',
    '  }',
    '  color = color * clamp(flight.alpha, 0.0, 1.0);',
    '  if (color.a <= 0.0) { discard; }',
    '  return color;',
    '}',
  ].join('\n');
}

/** An empty per-node buffer set for a custom-shaded batch; buffers are allocated by the first draw. */
export function createWgpuCustomShaderBatchBuffers(): WgpuCustomShaderBatchBuffers {
  return { buffers: new Map(), customUniformBytes: 0, uniformBindGroup: null };
}

/**
 * Retires every buffer of `buffers` (an in-flight submit may still read them) and empties the set so a
 * later draw allocates fresh ones.
 */
export function disposeWgpuCustomShaderBatchBuffers(
  state: WgpuRenderState,
  buffers: WgpuCustomShaderBatchBuffers,
): void {
  for (const entry of buffers.buffers.values()) retireWgpuBuffer(state, entry.buffer);
  buffers.buffers.clear();
  buffers.customUniformBytes = 0;
  buffers.uniformBindGroup = null;
}

/**
 * Draws an indexed triangle list through the material's batch hook source in one `drawIndexed` on the
 * open render pass: the custom-shaded counterpart of `drawWgpuTriangles`, with the same matrix, texture,
 * alpha, color matrix, blend, culling and clip rules, plus the batch's named attribute streams. `buffers`
 * is the batch's own buffer set. Draws nothing when the material cannot draw (see
 * explainWgpuCustomShaderBatch) or a named texture has no source yet.
 */
export function drawWgpuCustomShaderTriangles(
  state: WgpuRenderState,
  triangles: Readonly<RenderTrianglesLike>,
  attributes: Readonly<Record<string, ShaderAttribute>> | null,
  material: Readonly<CustomShaderMaterial>,
  buffers: WgpuCustomShaderBatchBuffers,
  textureBindGroup: WgpuBindGroup | null,
  straightAlpha: boolean,
  matrix: Readonly<Float32Array>,
  alpha: number,
  colorMatrix: Readonly<Float32Array> | null,
  blendMode: BlendMode | null,
): void {
  const runtime = getWgpuRenderStateRuntime(state);
  const explanation = explainWgpuCustomShaderBatch(state, material, attributes, triangles.vertexCount);
  if (explanation.status !== 'ready') {
    runtime.registries.customBatchShaderGuard?.(material.shaderKey, explanation.status);
    return;
  }
  let indexCount = getRenderTrianglesDrawIndexCount(triangles);
  if (indexCount === 0 || alpha <= 0) return;
  runtime.flushPendingDraws?.(state);
  const pass = runtime.renderPass;
  if (pass === null) return;
  let indices = triangles.indices;
  if (indexCount < 0) {
    if (_compacted.length < triangles.indexCount) _compacted = new Uint32Array(triangles.indexCount);
    indexCount = compactRenderTriangleIndices(_compacted, triangles);
    if (indexCount === 0) return;
    indices = _compacted;
  }

  // Named textures resolve before anything is written, so a texture still loading skips the draw whole.
  const textureNames = getWgpuCustomBatchTextureNames(material);
  const namedGroups: WgpuBindGroup[] = [];
  let flags = (textureBindGroup !== null ? 1 : 0) | (textureBindGroup !== null && straightAlpha ? 2 : 0);
  for (let i = 0; i < textureNames.length; i++) {
    const texture = material.textures![textureNames[i]];
    if (!hasTextureSource(texture)) return;
    const entry = resolveWgpuTexture(state, texture, true, SCENE2D_WORKING_COLOR_SPACE);
    if (entry === null) return;
    namedGroups.push(resolveWgpuTextureSamplerBindGroup(state, entry, texture.sampler));
    if (entry.straightAlpha === true) flags |= 16 << i;
  }

  const queue = state.device.queue;
  const vertexCount = triangles.vertexCount;
  const write = (name: string, data: ArrayBufferView, byteLength: number, usage: number): WgpuBuffer => {
    const buffer = ensureWgpuCustomBatchBuffer(state, buffers, name, byteLength, usage);
    queue.writeBuffer(buffer, 0, data.buffer, data.byteOffset, byteLength);
    return buffer;
  };
  const positionBuffer = write('position', triangles.positions, vertexCount * 8, WgpuBufferUsage.VERTEX);
  const uvBuffer = write('uv', triangles.uvs, vertexCount * 12, WgpuBufferUsage.VERTEX);
  const indexBuffer = write('index', indices, indexCount * 4, WgpuBufferUsage.INDEX);
  const colors = triangles.colors;
  const colorBuffer = colors !== null ? write('color', colors, vertexCount * 4, WgpuBufferUsage.VERTEX) : uvBuffer;
  if (colors !== null) flags |= 8;
  const streamNames = attributes === null ? [] : Object.keys(attributes);
  const streamBuffers = streamNames.map((name) => {
    const stream = attributes![name];
    return write(`stream:${name}`, stream.values, vertexCount * stream.components * 4, WgpuBufferUsage.VERTEX);
  });

  const uniformNames = getWgpuCustomBatchUniformNames(material);
  const program = ensureWgpuCustomBatchProgram(state, material, attributes, uniformNames, textureNames);
  writeWgpuCustomBatchUniforms(matrix, alpha, colorMatrix, flags, material.alphaCutoff);
  const flightUniforms = ensureWgpuCustomBatchBuffer(
    state,
    buffers,
    'uniform:flight',
    FLIGHT_UNIFORM_BYTES,
    WgpuBufferUsage.UNIFORM,
  );
  queue.writeBuffer(flightUniforms, 0, _flightUniforms.buffer, 0, FLIGHT_UNIFORM_BYTES);
  const customBytes = Math.max(16, uniformNames.length * 16);
  if (_customUniforms.length < customBytes / 4) _customUniforms = new Float32Array(customBytes / 4);
  _customUniforms.fill(0, 0, customBytes / 4);
  for (let i = 0; i < uniformNames.length; i++) {
    const value = material.uniforms![uniformNames[i]];
    if (typeof value === 'number') _customUniforms[i * 4] = value;
    else for (let k = 0; k < value.length; k++) _customUniforms[i * 4 + k] = value[k];
  }
  const customUniforms = ensureWgpuCustomBatchBuffer(
    state,
    buffers,
    'uniform:custom',
    customBytes,
    WgpuBufferUsage.UNIFORM,
  );
  queue.writeBuffer(customUniforms, 0, _customUniforms.buffer, 0, customBytes);
  if (buffers.uniformBindGroup === null || buffers.customUniformBytes !== customBytes) {
    buffers.customUniformBytes = customBytes;
    buffers.uniformBindGroup = state.device.createBindGroup({
      layout: getWgpuCustomBatchResources(state).uniformBindGroupLayout,
      entries: [
        { binding: 0, resource: { buffer: flightUniforms } },
        { binding: 1, resource: { buffer: customUniforms } },
      ],
    });
  }

  const cullFace = resolveRenderTriangleCullFace(triangles.culling, matrix[0] * matrix[4] - matrix[3] * matrix[1]);
  pass.setPipeline(ensureWgpuCustomBatchPipeline(state, program, blendMode, cullFace));
  pass.setStencilReference(runtime.currentMaskDepth);
  pass.setBindGroup(0, buffers.uniformBindGroup);
  pass.setBindGroup(1, textureBindGroup ?? getWgpuCustomBatchResources(state).whiteBindGroup);
  for (let i = 0; i < namedGroups.length; i++) pass.setBindGroup(2 + i, namedGroups[i]);
  pass.setVertexBuffer(0, positionBuffer);
  pass.setVertexBuffer(1, uvBuffer);
  // A list without colors binds its uv stream in the color slot; the shader ignores it and draws white.
  pass.setVertexBuffer(2, colorBuffer);
  for (let i = 0; i < streamBuffers.length; i++) pass.setVertexBuffer(3 + i, streamBuffers[i]);
  pass.setIndexBuffer(indexBuffer, 'uint32');
  pass.drawIndexed(indexCount);
}

/**
 * Why a CustomShaderMaterial on a batch of `elementCount` vertices would or would not draw on this
 * state, as plain data: 'ready', or the first blocking reason.
 */
export function explainWgpuCustomShaderBatch(
  state: WgpuRenderState,
  material: Readonly<CustomShaderMaterial>,
  attributes: Readonly<Record<string, ShaderAttribute>> | null,
  elementCount: number,
): WgpuCustomShaderBatchExplanation {
  return { status: getWgpuCustomShaderBatchStatus(state, material, attributes, elementCount) };
}

/**
 * Registers the batch-pipeline WGSL hook source for `shaderKey` on this state; QuadBatch and
 * TriangleBatch nodes whose CustomShaderMaterial names the key draw with it. The same key may also hold
 * 3D mesh source (registerWgpuCustomMaterialShader); the two never mix. A module is created on first draw
 * and kept per key and layout, so register edited source under a new key to rebuild.
 */
export function registerWgpuCustomBatchShader(
  state: WgpuRenderState,
  shaderKey: string,
  source: Readonly<WgpuCustomBatchShaderSource>,
): void {
  const registries = getWgpuRenderStateRuntime(state).registries;
  registries.customBatchShaders = withKindMapEntry(registries.customBatchShaders ?? new Map(), shaderKey, source);
}

interface WgpuCustomBatchProgram {
  readonly key: string;
  readonly module: WgpuShaderModule;
  readonly pipelineLayout: WgpuPipelineLayout;
  readonly pipelines: Map<string, WgpuRenderPipeline>;
  readonly streamComponents: readonly number[];
}

interface WgpuCustomBatchResources {
  readonly programs: Map<string, WgpuCustomBatchProgram>;
  readonly uniformBindGroupLayout: WgpuBindGroupLayout;
  readonly whiteBindGroup: WgpuBindGroup;
}

function ensureWgpuCustomBatchBuffer(
  state: WgpuRenderState,
  buffers: WgpuCustomShaderBatchBuffers,
  name: string,
  byteLength: number,
  usage: number,
): WgpuBuffer {
  const existing = buffers.buffers.get(name);
  if (existing !== undefined && existing.capacity >= byteLength) return existing.buffer;
  if (existing !== undefined) retireWgpuBuffer(state, existing.buffer);
  const capacity = Math.max(16, byteLength, (existing?.capacity ?? 0) * 2);
  const buffer = state.device.createBuffer({ size: capacity, usage: usage | WgpuBufferUsage.COPY_DST });
  buffers.buffers.set(name, { buffer, capacity });
  // A uniform buffer changing identity invalidates the bind group that names it.
  if (name.startsWith('uniform:')) buffers.uniformBindGroup = null;
  return buffer;
}

function ensureWgpuCustomBatchPipeline(
  state: WgpuRenderState,
  program: WgpuCustomBatchProgram,
  blendMode: BlendMode | null,
  cullFace: RenderTriangleCullFace,
): WgpuRenderPipeline {
  const format = getWgpuRenderStateRuntime(state).currentColorFormat ?? state.format;
  const blend = resolveWgpuBlendRealization(state, blendMode);
  const key = `${format}|${getWgpuBlendRealizationKey(blend)}|${cullFace}`;
  const existing = program.pipelines.get(key);
  if (existing !== undefined) return existing;
  const module = program.module;
  const pipeline = state.device.createRenderPipeline({
    layout: program.pipelineLayout,
    vertex: {
      module,
      entryPoint: 'vs_main',
      buffers: [
        { arrayStride: 8, attributes: [{ shaderLocation: 0, offset: 0, format: 'float32x2' }] },
        { arrayStride: 12, attributes: [{ shaderLocation: 1, offset: 0, format: 'float32x3' }] },
        { arrayStride: 4, attributes: [{ shaderLocation: 2, offset: 0, format: 'uint32' }] },
        ...program.streamComponents.map((components, i) => ({
          arrayStride: components * 4,
          attributes: [{ shaderLocation: 3 + i, offset: 0, format: wgpuFloatVertexFormat(components) }],
        })),
      ],
    },
    fragment: { module, entryPoint: 'fs_main', targets: [{ format, blend }] },
    primitive: { topology: 'triangle-list', frontFace: 'ccw', cullMode: cullFace },
    depthStencil: {
      format: 'depth24plus-stencil8',
      depthWriteEnabled: false,
      depthCompare: 'always',
      stencilFront: { compare: 'equal', passOp: 'keep', failOp: 'keep', depthFailOp: 'keep' },
      stencilBack: { compare: 'equal', passOp: 'keep', failOp: 'keep', depthFailOp: 'keep' },
      stencilReadMask: 0xff,
      stencilWriteMask: 0x00,
    },
  });
  program.pipelines.set(key, pipeline);
  return pipeline;
}

function ensureWgpuCustomBatchProgram(
  state: WgpuRenderState,
  material: Readonly<CustomShaderMaterial>,
  attributes: Readonly<Record<string, ShaderAttribute>> | null,
  uniformNames: readonly string[],
  textureNames: readonly string[],
): WgpuCustomBatchProgram {
  const resources = getWgpuCustomBatchResources(state);
  const streamNames = attributes === null ? [] : Object.keys(attributes);
  const layout = streamNames.map((name) => [name, attributes![name].components] as const);
  const key = `${material.shaderKey}|${layout.map(([name, n]) => `${name}:${n}`).join(',')}|${uniformNames.join(',')}|${textureNames.join(',')}`;
  const cached = resources.programs.get(key);
  if (cached !== undefined) return cached;
  const device = state.device;
  const source = getWgpuRenderStateRuntime(state).registries.customBatchShaders!.get(material.shaderKey)!;
  const textureLayout = getWgpuRenderStateDeviceResources(state).textureBindGroupLayout;
  const program: WgpuCustomBatchProgram = {
    key,
    module: device.createShaderModule({
      code: composeWgpuCustomBatchShaderSource(source, layout, uniformNames, textureNames),
    }),
    pipelineLayout: device.createPipelineLayout({
      bindGroupLayouts: [resources.uniformBindGroupLayout, textureLayout, ...textureNames.map(() => textureLayout)],
    }),
    pipelines: new Map(),
    streamComponents: layout.map(([, components]) => components),
  };
  resources.programs.set(key, program);
  return program;
}

function getWgpuCustomBatchResources(state: WgpuRenderState): WgpuCustomBatchResources {
  const context = getWgpuRenderStateRuntime(state).context;
  let resources = _resources.get(context);
  if (resources !== undefined) return resources;
  const device = state.device;
  const deviceResources = getWgpuRenderStateDeviceResources(state);
  const uniform = { type: 'uniform' as const };
  const visibility = WgpuShaderStage.VERTEX | WgpuShaderStage.FRAGMENT;
  const whiteTexture = device.createTexture({
    size: [1, 1, 1],
    format: 'rgba8unorm',
    usage: WgpuTextureUsage.TEXTURE_BINDING | WgpuTextureUsage.COPY_DST,
  });
  device.queue.writeTexture({ texture: whiteTexture }, WHITE_TEXEL, { bytesPerRow: 4 }, [1, 1, 1]);
  resources = {
    programs: new Map(),
    uniformBindGroupLayout: device.createBindGroupLayout({
      entries: [
        { binding: 0, visibility, buffer: uniform },
        { binding: 1, visibility, buffer: uniform },
      ],
    }),
    whiteBindGroup: device.createBindGroup({
      layout: deviceResources.textureBindGroupLayout,
      entries: [
        { binding: 0, resource: whiteTexture.createView() },
        { binding: 1, resource: deviceResources.nearestSampler },
      ],
    }),
  };
  _resources.set(context, resources);
  return resources;
}

function getWgpuCustomBatchTextureNames(material: Readonly<CustomShaderMaterial>): string[] {
  return material.textures === null ? [] : Object.keys(material.textures);
}

function getWgpuCustomBatchUniformNames(material: Readonly<CustomShaderMaterial>): string[] {
  return material.uniforms === null ? [] : Object.keys(material.uniforms);
}

function getWgpuCustomShaderBatchStatus(
  state: WgpuRenderState,
  material: Readonly<CustomShaderMaterial>,
  attributes: Readonly<Record<string, ShaderAttribute>> | null,
  elementCount: number,
): WgpuCustomShaderBatchStatus {
  if (material.shaderKey === '') return 'empty-key';
  const registries = getWgpuRenderStateRuntime(state).registries;
  if (registries.customBatchShaders?.get(material.shaderKey) === undefined) return 'missing-source';
  if (attributes !== null) {
    const names = Object.keys(attributes);
    if (names.length > MAX_ATTRIBUTE_STREAMS) return 'too-many-attributes';
    for (const name of names) {
      const { components, values } = attributes[name];
      if (!WGSL_IDENTIFIER.test(name) || !(components >= 1 && components <= 4)) return 'invalid-attribute';
      if (values.length < elementCount * components) return 'invalid-attribute';
    }
  }
  for (const name of getWgpuCustomBatchUniformNames(material)) {
    const value = material.uniforms![name];
    if (!WGSL_IDENTIFIER.test(name) || (typeof value !== 'number' && value.length > 4)) return 'invalid-uniform';
  }
  const textureNames = getWgpuCustomBatchTextureNames(material);
  if (textureNames.length > MAX_NAMED_TEXTURES) return 'too-many-textures';
  for (const name of textureNames) if (!WGSL_IDENTIFIER.test(name)) return 'invalid-texture';
  return 'ready';
}

function wgpuFloatVertexFormat(components: number): 'float32' | 'float32x2' | 'float32x3' | 'float32x4' {
  return components === 1 ? 'float32' : (`float32x${components}` as 'float32x2' | 'float32x3' | 'float32x4');
}

function wgslFloatType(components: number): string {
  return components === 1 ? 'f32' : `vec${components}f`;
}

// Flight's uniform block: mat3x3f matrix as three padded columns (floats 0..11), four color-matrix rows
// (12..27), the color bias (28..31), alpha (32), the flag word (33: 1 textured, 2 straight node texture
// alpha, 4 color matrix, 8 vertex colors, 16 << i straight alpha of named texture i) and the material's
// alpha cutoff (34), padded to 144 bytes.
function writeWgpuCustomBatchUniforms(
  matrix: Readonly<Float32Array>,
  alpha: number,
  colorMatrix: Readonly<Float32Array> | null,
  flags: number,
  alphaCutoff: number,
): void {
  const out = _flightUniforms;
  out[0] = matrix[0];
  out[1] = matrix[1];
  out[2] = matrix[2];
  out[4] = matrix[3];
  out[5] = matrix[4];
  out[6] = matrix[5];
  out[8] = matrix[6];
  out[9] = matrix[7];
  out[10] = matrix[8];
  if (colorMatrix !== null) {
    for (let row = 0; row < 4; row++) {
      for (let column = 0; column < 4; column++) out[12 + row * 4 + column] = colorMatrix[row * 5 + column];
      out[28 + row] = colorMatrix[row * 5 + 4];
    }
  }
  out[32] = alpha;
  _flightFlags[33] = flags | (colorMatrix !== null ? 4 : 0);
  out[34] = alphaCutoff;
}

const FLIGHT_UNIFORM_BYTES = 144;
// Positions, texture coordinates and colors take buffers 0-2; WebGPU guarantees 8 vertex buffers.
const MAX_ATTRIBUTE_STREAMS = 5;
// Groups 0 and 1 are Flight's; WebGPU guarantees 4 bind groups.
const MAX_NAMED_TEXTURES = 2;
const WGSL_IDENTIFIER = /^[A-Za-z][A-Za-z0-9_]*$/;
const WHITE_TEXEL = new Uint8Array([255, 255, 255, 255]);

// Device resources and composed modules per WebGPU context, keyed by shader key and layout.
const _resources = new WeakMap<object, WgpuCustomBatchResources>();
// One uniform upload's staging, with a uint view over the same bytes for the flag word; single-threaded
// render loop, written immediately before each writeBuffer.
const _flightUniforms = new Float32Array(FLIGHT_UNIFORM_BYTES / 4);
const _flightFlags = new Uint32Array(_flightUniforms.buffer);
let _customUniforms = new Float32Array(4);
let _compacted = new Uint32Array(0);
