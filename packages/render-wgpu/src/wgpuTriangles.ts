import type { BlendMode } from '@flighthq/materials/contract';
import {
  compactRenderTriangleIndices,
  getRenderTrianglesDrawIndexCount,
  resolveRenderTriangleCullFace,
} from '@flighthq/render/contract';
import type { RenderTriangleCullFace, RenderTrianglesLike } from '@flighthq/render/contract';

import type { WgpuBindGroup } from './types/WgpuBindGroup.ts';
import { WgpuShaderStage } from './types/WgpuBindGroupLayout.ts';
import { WgpuBufferUsage } from './types/WgpuBuffer.ts';
import type { WgpuBuffer } from './types/WgpuBuffer.ts';
import type { WgpuRenderPipeline } from './types/WgpuRenderPipeline.ts';
import type { WgpuRenderState } from './types/WgpuRenderState.ts';
import { WgpuTextureUsage } from './types/WgpuTexture.ts';
import type { WgpuTrianglesBuffers, WgpuTrianglesResources } from './types/WgpuTrianglesResources.ts';
import { getWgpuBlendRealizationKey, resolveWgpuBlendRealization } from './wgpuBlendMode.ts';
import { retireWgpuBuffer } from './wgpuFrame.ts';
import { getWgpuRenderStateDeviceResources, getWgpuRenderStateRuntime } from './wgpuRenderState.ts';

/** An empty buffer set for one triangle list; buffers are allocated by the first draw. */
export function createWgpuTrianglesBuffers(): WgpuTrianglesBuffers {
  return {
    colorBuffer: null,
    colorCapacity: 0,
    indexBuffer: null,
    indexCapacity: 0,
    positionBuffer: null,
    positionCapacity: 0,
    uniformBindGroup: null,
    uniformBuffer: null,
    uvBuffer: null,
    uvCapacity: 0,
  };
}

/**
 * Retires every buffer of `buffers` (an in-flight submit may still read them) and empties the set so a
 * later draw allocates fresh ones.
 */
export function disposeWgpuTrianglesBuffers(state: WgpuRenderState, buffers: WgpuTrianglesBuffers): void {
  for (const buffer of [
    buffers.colorBuffer,
    buffers.indexBuffer,
    buffers.positionBuffer,
    buffers.uniformBuffer,
    buffers.uvBuffer,
  ]) {
    if (buffer !== null) retireWgpuBuffer(state, buffer);
  }
  Object.assign(buffers, createWgpuTrianglesBuffers());
}

/**
 * Draws an indexed 2D triangle list in one `drawIndexed` on the open render pass: the WebGPU twin of
 * `drawGlTriangles`, under TriangleBatch and, later, stored shapes and skinned meshes.
 *
 * `buffers` is the list's own buffer set (see `WgpuTrianglesBuffers`). `matrix` is the column-major
 * local-to-clip mat3. `textureBindGroup` is a group(1) texture/sampler bind group the caller resolved
 * against the device texture layout (sampling comes from the texture's own sampler), and
 * `straightAlpha` reports that texture's alpha interpretation; null draws vertex colors alone. Packed
 * 0xRRGGBBAA vertex colors are unpacked in the shader from a uint32 attribute; a list without colors
 * draws white. `alpha` multiplies the result, and `colorMatrix`, when given, is the node's 4x5 row-major
 * color matrix (bias in 0..1), applied in straight alpha before premultiplying. `blendMode` selects the
 * baked fixed-function blend, and the fill is gated by any active contour clip like every 2D content draw.
 *
 * Triangles rasterize in index order with no depth test, so overlapping translucent triangles composite
 * in draw order. Culling maps local winding through the sign of the matrix determinant, and index data
 * naming a vertex past `vertexCount` is compacted so only whole, in-range triangles draw. Batched draws
 * pending on the state are flushed first.
 */
export function drawWgpuTriangles(
  state: WgpuRenderState,
  triangles: Readonly<RenderTrianglesLike>,
  buffers: WgpuTrianglesBuffers,
  textureBindGroup: WgpuBindGroup | null,
  straightAlpha: boolean,
  matrix: Readonly<Float32Array>,
  alpha: number,
  colorMatrix: Readonly<Float32Array> | null,
  blendMode: BlendMode | null,
): void {
  let indexCount = getRenderTrianglesDrawIndexCount(triangles);
  if (indexCount === 0 || alpha <= 0) return;
  const runtime = getWgpuRenderStateRuntime(state);
  runtime.flushPendingDraws?.(state);
  const pass = runtime.renderPass;
  if (pass === null) return;
  const resources = ensureWgpuTrianglesResources(state);
  let indices = triangles.indices;
  if (indexCount < 0) {
    if (resources.compactedIndices.length < triangles.indexCount) {
      resources.compactedIndices = new Uint32Array(triangles.indexCount);
    }
    indexCount = compactRenderTriangleIndices(resources.compactedIndices, triangles);
    if (indexCount === 0) return;
    indices = resources.compactedIndices;
  }

  const vertexCount = triangles.vertexCount;
  const queue = state.device.queue;
  const positionBytes = vertexCount * 8;
  const uvBytes = vertexCount * 12;
  const indexBytes = indexCount * 4;
  ensureWgpuTrianglesStream(state, buffers, 'position', positionBytes, WgpuBufferUsage.VERTEX);
  ensureWgpuTrianglesStream(state, buffers, 'uv', uvBytes, WgpuBufferUsage.VERTEX);
  ensureWgpuTrianglesStream(state, buffers, 'index', indexBytes, WgpuBufferUsage.INDEX);
  queue.writeBuffer(
    buffers.positionBuffer!,
    0,
    triangles.positions.buffer,
    triangles.positions.byteOffset,
    positionBytes,
  );
  queue.writeBuffer(buffers.uvBuffer!, 0, triangles.uvs.buffer, triangles.uvs.byteOffset, uvBytes);
  queue.writeBuffer(buffers.indexBuffer!, 0, indices.buffer, indices.byteOffset, indexBytes);
  const colors = triangles.colors;
  if (colors !== null) {
    ensureWgpuTrianglesStream(state, buffers, 'color', vertexCount * 4, WgpuBufferUsage.VERTEX);
    queue.writeBuffer(buffers.colorBuffer!, 0, colors.buffer, colors.byteOffset, vertexCount * 4);
  }

  writeWgpuTrianglesUniforms(matrix, alpha, colorMatrix, textureBindGroup !== null, straightAlpha, colors !== null);
  if (buffers.uniformBuffer === null) {
    buffers.uniformBuffer = state.device.createBuffer({
      size: TRIANGLES_UNIFORM_BYTES,
      usage: WgpuBufferUsage.UNIFORM | WgpuBufferUsage.COPY_DST,
    });
    buffers.uniformBindGroup = state.device.createBindGroup({
      layout: resources.uniformBindGroupLayout,
      entries: [{ binding: 0, resource: { buffer: buffers.uniformBuffer } }],
    });
  }
  queue.writeBuffer(buffers.uniformBuffer, 0, _uniformScratch.buffer, 0, TRIANGLES_UNIFORM_BYTES);

  const cullFace = resolveRenderTriangleCullFace(triangles.culling, matrix[0] * matrix[4] - matrix[3] * matrix[1]);
  pass.setPipeline(ensureWgpuTrianglesPipeline(state, resources, blendMode, cullFace));
  pass.setStencilReference(runtime.currentMaskDepth);
  pass.setBindGroup(0, buffers.uniformBindGroup!);
  pass.setBindGroup(1, textureBindGroup ?? resources.whiteBindGroup);
  pass.setVertexBuffer(0, buffers.positionBuffer!);
  pass.setVertexBuffer(1, buffers.uvBuffer!);
  // A list without colors binds its uv stream in the color slot (12 bytes per vertex covers the 4-byte
  // reads); the shader ignores it and draws white.
  pass.setVertexBuffer(2, colors !== null ? buffers.colorBuffer! : buffers.uvBuffer!);
  pass.setIndexBuffer(buffers.indexBuffer!, 'uint32');
  pass.drawIndexed(indexCount);
}

/**
 * The triangle shader, layouts, white fallback texture and pipeline cache for the state's device,
 * created on first use.
 */
export function ensureWgpuTrianglesResources(state: WgpuRenderState): WgpuTrianglesResources {
  const context = getWgpuRenderStateRuntime(state).context;
  if (context.trianglesResources !== undefined) return context.trianglesResources;
  const device = state.device;
  const deviceResources = getWgpuRenderStateDeviceResources(state);
  const uniformBindGroupLayout = device.createBindGroupLayout({
    entries: [
      { binding: 0, visibility: WgpuShaderStage.VERTEX | WgpuShaderStage.FRAGMENT, buffer: { type: 'uniform' } },
    ],
  });
  const whiteTexture = device.createTexture({
    size: [1, 1, 1],
    format: 'rgba8unorm',
    usage: WgpuTextureUsage.TEXTURE_BINDING | WgpuTextureUsage.COPY_DST,
  });
  device.queue.writeTexture({ texture: whiteTexture }, WHITE_TEXEL, { bytesPerRow: 4 }, [1, 1, 1]);
  const resources: WgpuTrianglesResources = {
    compactedIndices: new Uint32Array(0),
    module: device.createShaderModule({ code: TRIANGLES_WGSL }),
    pipelineLayout: device.createPipelineLayout({
      bindGroupLayouts: [uniformBindGroupLayout, deviceResources.textureBindGroupLayout],
    }),
    pipelines: new Map(),
    uniformBindGroupLayout,
    whiteBindGroup: device.createBindGroup({
      layout: deviceResources.textureBindGroupLayout,
      entries: [
        { binding: 0, resource: whiteTexture.createView() },
        { binding: 1, resource: deviceResources.nearestSampler },
      ],
    }),
    whiteTexture,
  };
  context.trianglesResources = resources;
  return resources;
}

function ensureWgpuTrianglesPipeline(
  state: WgpuRenderState,
  resources: WgpuTrianglesResources,
  blendMode: BlendMode | null,
  cullFace: RenderTriangleCullFace,
): WgpuRenderPipeline {
  const format = getWgpuRenderStateRuntime(state).currentColorFormat ?? state.format;
  const blend = resolveWgpuBlendRealization(state, blendMode);
  const key = `${format}|${getWgpuBlendRealizationKey(blend)}|${cullFace}`;
  const existing = resources.pipelines.get(key);
  if (existing !== undefined) return existing;
  const module = resources.module;
  const pipeline = state.device.createRenderPipeline({
    layout: resources.pipelineLayout,
    vertex: {
      module,
      entryPoint: 'vs_main',
      buffers: [
        { arrayStride: 8, attributes: [{ shaderLocation: 0, offset: 0, format: 'float32x2' }] },
        { arrayStride: 12, attributes: [{ shaderLocation: 1, offset: 0, format: 'float32x3' }] },
        { arrayStride: 4, attributes: [{ shaderLocation: 2, offset: 0, format: 'uint32' }] },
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
  resources.pipelines.set(key, pipeline);
  return pipeline;
}

function ensureWgpuTrianglesStream(
  state: WgpuRenderState,
  buffers: WgpuTrianglesBuffers,
  stream: 'color' | 'index' | 'position' | 'uv',
  byteLength: number,
  usage: number,
): void {
  const capacityKey = `${stream}Capacity` as const;
  const bufferKey = `${stream}Buffer` as const;
  const existing: WgpuBuffer | null = buffers[bufferKey];
  if (existing !== null && buffers[capacityKey] >= byteLength) return;
  if (existing !== null) retireWgpuBuffer(state, existing);
  const size = Math.max(16, byteLength, buffers[capacityKey] * 2);
  buffers[bufferKey] = state.device.createBuffer({ size, usage: usage | WgpuBufferUsage.COPY_DST });
  buffers[capacityKey] = size;
}

// Uniform layout: mat3x3f matrix as three padded columns (floats 0..11), four color-matrix rows
// (12..27), the color bias (28..31), alpha (32) and a flag word (33: 1 textured, 2 straight texture
// alpha, 4 color matrix, 8 vertex colors), padded to 144 bytes.
function writeWgpuTrianglesUniforms(
  matrix: Readonly<Float32Array>,
  alpha: number,
  colorMatrix: Readonly<Float32Array> | null,
  textured: boolean,
  straightAlpha: boolean,
  colored: boolean,
): void {
  const out = _uniformScratch;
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
  _uniformFlags[33] =
    (textured ? 1 : 0) | (textured && straightAlpha ? 2 : 0) | (colorMatrix !== null ? 4 : 0) | (colored ? 8 : 0);
}

const TRIANGLES_UNIFORM_BYTES = 144;
const WHITE_TEXEL = new Uint8Array([255, 255, 255, 255]);

// The third texture coordinate is carried for the reserved perspective slot and not read yet. The
// texture is sampled unconditionally (uniform control flow); an untextured list samples the white texel.
const TRIANGLES_WGSL = /* wgsl */ `
struct TrianglesUniforms {
  matrix : mat3x3f,
  colorRow0 : vec4f,
  colorRow1 : vec4f,
  colorRow2 : vec4f,
  colorRow3 : vec4f,
  colorBias : vec4f,
  alpha : f32,
  flags : u32,
}
@group(0) @binding(0) var<uniform> u : TrianglesUniforms;
@group(1) @binding(0) var tex : texture_2d<f32>;
@group(1) @binding(1) var smp : sampler;
struct VertexOut {
  @builtin(position) position : vec4f,
  @location(0) uv : vec2f,
  @location(1) color : vec4f,
}
@vertex fn vs_main(@location(0) position : vec2f, @location(1) uvw : vec3f, @location(2) packed : u32) -> VertexOut {
  var out : VertexOut;
  let clip = u.matrix * vec3f(position, 1.0);
  out.position = vec4f(clip.xy, 0.0, 1.0);
  out.uv = uvw.xy;
  out.color = vec4f(1.0);
  if ((u.flags & 8u) != 0u) {
    out.color = vec4f(
      f32((packed >> 24u) & 255u),
      f32((packed >> 16u) & 255u),
      f32((packed >> 8u) & 255u),
      f32(packed & 255u)
    ) / 255.0;
  }
  return out;
}
@fragment fn fs_main(in : VertexOut) -> @location(0) vec4f {
  var sampled = textureSample(tex, smp, in.uv);
  var color = vec4f(in.color.rgb * in.color.a, in.color.a);
  if ((u.flags & 1u) != 0u) {
    if ((u.flags & 2u) != 0u) { sampled = vec4f(sampled.rgb * sampled.a, sampled.a); }
    color = color * sampled;
  }
  if ((u.flags & 4u) != 0u) {
    var straight = vec4f(0.0);
    if (color.a > 0.0) { straight = vec4f(color.rgb / color.a, color.a); }
    straight = clamp(vec4f(dot(u.colorRow0, straight), dot(u.colorRow1, straight), dot(u.colorRow2, straight),
      dot(u.colorRow3, straight)) + u.colorBias, vec4f(0.0), vec4f(1.0));
    color = vec4f(straight.rgb * straight.a, straight.a);
  }
  color = color * clamp(u.alpha, 0.0, 1.0);
  if (color.a <= 0.0) { discard; }
  return color;
}
`;

// One uniform upload's staging, with a uint view over the same bytes for the flag word. Single-threaded
// render loop, written immediately before each writeBuffer.
const _uniformScratch = new Float32Array(TRIANGLES_UNIFORM_BYTES / 4);
const _uniformFlags = new Uint32Array(_uniformScratch.buffer);
