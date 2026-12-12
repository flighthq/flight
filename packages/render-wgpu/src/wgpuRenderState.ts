import { allocateEntity, EntityRuntimeKey } from '@flighthq/entity/contract';
import type { EntityConstruction } from '@flighthq/entity/contract';
import {
  createRenderState as _createRenderState,
  createRenderStateRuntime,
  destroyRenderState,
} from '@flighthq/render/contract';
import type { Surface } from '@flighthq/surface/contract';
import type { TextureWrap } from '@flighthq/texture/contract';

import type {
  WgpuColorAdjustmentMaterialFeature,
  WgpuColorAdjustmentMaterialFeatureGuard,
  WgpuDevice,
  WgpuDeviceLostInfo,
  WgpuFilterMode,
  WgpuMipmapFilterMode,
  WgpuSampler,
  WgpuSamplerDescriptor,
} from './contract.render-wgpu-types.ts';
import type {
  HostWgpuCapability,
  WgpuDeviceRuntime,
  WgpuDeviceRuntimeResources,
  WgpuDeviceState,
  WgpuHostAcquisition,
  WgpuHostAcquisitionOptions,
  WgpuOffscreenRenderStateResult,
  WgpuRenderRegistries,
  WgpuRenderState,
  WgpuRenderStateOptions,
  WgpuRenderStateRuntime,
} from './contract.render-wgpu-types.ts';
import { WgpuBufferUsage } from './contract.render-wgpu-types.ts';
import { observeWgpuDeviceLoss } from './wgpuDeviceLoss.ts';
import { warmWgpuPipelines } from './wgpuDraw.ts';
import { createWgpuBindGroupLayouts, UNIFORM_BYTE_SIZE } from './wgpuShader.ts';

// Ring buffer: 4096 draw slots per frame. Stride is clamped to at least 256 by the spec.
const RING_SLOT_COUNT = 4096;

export function buildWgpuRenderRegistries(options: Readonly<WgpuRenderStateOptions>): WgpuRenderRegistries {
  const registries = {} as WgpuRenderRegistries;
  if (options.blendRealizations !== undefined) registries.blendRealizations = new Map(options.blendRealizations);
  if (options.canvasShapeCommands !== undefined) registries.canvasShapeCommands = new Map(options.canvasShapeCommands);
  if (options.colorAdjustments !== undefined) registries.colorAdjustments = options.colorAdjustments;
  if (options.colorAdjustmentUnsupportedGuard !== undefined)
    registries.colorAdjustmentUnsupportedGuard = options.colorAdjustmentUnsupportedGuard;
  if (options.effectPaddingResolvers !== undefined)
    registries.effectPaddingResolvers = new Map(options.effectPaddingResolvers);
  registries.nodeRenderers = new Map(options.nodeRenderers);
  if (options.renderRootGuard !== undefined) registries.renderRootGuard = options.renderRootGuard;
  registries.strokeTessellator = options.strokeTessellator ?? null;
  if (options.colorAdjustmentFeature !== undefined) registries.colorAdjustmentFeature = options.colorAdjustmentFeature;
  if (options.colorAdjustmentFeatureGuard !== undefined)
    registries.colorAdjustmentFeatureGuard = options.colorAdjustmentFeatureGuard;
  registries.compressedTextureDecoder = options.compressedTextureDecoder ?? null;
  registries.compressedTextureUpload = options.compressedTextureUpload ?? null;
  registries.customMaterialShaders = new Map(options.customMaterialShaders);
  registries.effects = new Map(options.effects);
  registries.gpuSkinning = options.gpuSkinning ?? null;
  registries.materialRenderers = new Map(options.materialRenderers);
  registries.modifierSnippets = new Map(options.modifierSnippets);
  registries.passes = options.passes == null ? null : [...options.passes];
  registries.shapeRasterizer = options.shapeRasterizer ?? null;
  registries.textureResolvers = new Map(options.textureResolvers);
  registries.velocityWriters = new Map(options.velocityWriters);
  return registries;
}

// Acquires host handles the CALLER owns. Ownership is `caller`, so Flight never releases these: the caller
// ends their life with `releaseWgpuAcquisition`, and a state built on them leaves them intact when it is
// destroyed. Returns `null` rather than throwing, because "this environment has no WebGPU" is an expected
// outcome and not a programmer error.
export async function createWgpuAcquisition(
  hostWgpu: Readonly<HostWgpuCapability>,
  surface: Surface,
  options: Readonly<WgpuHostAcquisitionOptions> = {},
): Promise<WgpuHostAcquisition | null> {
  try {
    const acquired = await hostWgpu.acquire(surface, options);
    const out = allocateEntity<WgpuHostAcquisition>();
    initializeWgpuHostAcquisition(out, acquired, 'caller');
    return out;
  } catch {
    return null;
  }
}

export function createWgpuDeviceState(device: WgpuDevice): WgpuDeviceState {
  const deviceRuntime = createMinimalDeviceRuntime(device);
  const state = allocateEntity<WgpuDeviceState>();
  initializeWgpuDeviceState(state, device);
  state[EntityRuntimeKey] = deviceRuntime;
  return state;
}

/**
 * Creates a device-only render state with its own frame-local resources.
 *
 * The state receives a fresh command encoder, uniform ring, traversal/proxy tree, batch writer, clip
 * stack, and render transform. Immutable pipelines/layouts/samplers plus uploaded textures and render
 * texture realizations share a device tier. Registrations are a creation-time snapshot.
 */
export function createWgpuOffscreenRenderState(source: WgpuRenderState): WgpuOffscreenRenderStateResult;
export function createWgpuOffscreenRenderState(
  deviceState: Readonly<WgpuDeviceState>,
  options?: Readonly<WgpuRenderStateOptions>,
): WgpuRenderState;
export function createWgpuOffscreenRenderState(
  sourceOrDeviceState: WgpuRenderState | Readonly<WgpuDeviceState>,
  options?: Readonly<WgpuRenderStateOptions>,
): WgpuRenderState | WgpuOffscreenRenderStateResult {
  if (!('deviceState' in sourceOrDeviceState))
    return initializeWgpuDeviceRenderState(sourceOrDeviceState, options ?? {});

  const source = sourceOrDeviceState as WgpuRenderState;
  const sourceRuntime = getWgpuRenderStateRuntime(source);
  const lost = sourceRuntime.context.lost;
  if (lost !== null)
    return (() => {
      const out = allocateEntity<Extract<WgpuOffscreenRenderStateResult, { reason: 'device-lost' }>>();
      initializeWgpuOffscreenRenderStateDeviceLostResult(out, lost);
      return out;
    })();

  const state = initializeWgpuDeviceRenderState(source.deviceState, {
    ...sourceRuntime.registries,
    format: source.format,
    imageSmoothingEnabled: source.allowSmoothing,
    pixelRatio: source.pixelRatio,
    roundPixels: source.roundPixels,
    sceneGraphSyncPolicy: source.sceneGraphSyncPolicy,
  });
  const runtime = getWgpuRenderStateRuntime(state);
  runtime.applyBlendModeParent = source;
  runtime.defaultBitmapShader = sourceRuntime.defaultBitmapShader;
  runtime.mipmapDegradedGuard = sourceRuntime.mipmapDegradedGuard;
  runtime.mipmapGenerator = sourceRuntime.mipmapGenerator;
  runtime.webgpuShaderBindingResolver = sourceRuntime.webgpuShaderBindingResolver;
  runtime.wgpuRenderTextureGuard = sourceRuntime.wgpuRenderTextureGuard;
  const out = allocateEntity<Extract<WgpuOffscreenRenderStateResult, { reason: 'ok' }>>();
  initializeWgpuOffscreenRenderStateOkResult(out, state);
  return out;
}

// Takes the driver handle directly: the device is how a state talks to the GPU — shader compilation,
// texture upload, renderer registration — and none of that needs a target. Which surface a frame lands on
// is a per-pass decision, so the screen target is created separately and flows in at beginWgpuRenderPass.
//
// Synchronous, because everything asynchronous (adapter and device discovery) happens before this call:
//   const acquisition = await createWgpuAcquisition(webWgpuHost, canvas);
//   const screen = createWgpuScreenRenderTarget(webWgpuHost, acquisition.device, canvas, { format: acquisition.format });
//   const state = createWgpuRenderState(acquisition.device, { ...pipeline, format: acquisition.format });
export function createWgpuRenderState(
  device: WgpuDevice,
  options: Readonly<WgpuRenderStateOptions> = {},
): WgpuRenderState {
  return initializeWgpuDeviceRenderState(createWgpuDeviceState(device), options);
}

function initializeWgpuDeviceRenderState(
  deviceState: Readonly<WgpuDeviceState>,
  options: Readonly<WgpuRenderStateOptions>,
): WgpuRenderState {
  const device = deviceState.device;
  const format = options.format ?? 'bgra8unorm';
  const deviceRuntime = getWgpuDeviceRuntime(deviceState);
  const deviceResources = ensureWgpuDeviceRuntimeResources(deviceRuntime);

  const uniformStride = Math.max(256, device.limits.minUniformBufferOffsetAlignment, UNIFORM_BYTE_SIZE);
  const ringByteSize = uniformStride * RING_SLOT_COUNT;
  const uniformBuffer = device.createBuffer({
    size: ringByteSize,
    usage: WgpuBufferUsage.UNIFORM | WgpuBufferUsage.COPY_DST,
  });
  const uniformData = new Float32Array(ringByteSize / 4);
  const uniformBindGroup = device.createBindGroup({
    layout: deviceResources.uniformBindGroupLayout,
    entries: [{ binding: 0, resource: { buffer: uniformBuffer, size: UNIFORM_BYTE_SIZE } }],
  });

  const state = _createRenderState({
    allowSmoothing: options.imageSmoothingEnabled ?? true,
    pixelRatio: options.pixelRatio ?? 1,
    canvasHost: options.canvasHost ?? null,
    imageHost: options.imageHost ?? null,
    roundPixels: options.roundPixels ?? false,
    sceneGraphSyncPolicy: options.sceneGraphSyncPolicy,
  }) as WgpuRenderState;

  const runtime = createWgpuRenderStateRuntime(deviceState, options);
  state.applyBlendMode = null;
  Object.assign(state, { deviceState, device, format, registries: runtime.registries });
  state[EntityRuntimeKey] = runtime;

  runtime.currentBlendMode = null;
  runtime.currentRenderTarget = null;
  runtime.uniformBuffer = uniformBuffer;
  runtime.uniformData = uniformData;
  // Host byte order: validated on little-endian only (see explainWgpuUniformEndianness).
  runtime.uniformDataU32 = new Uint32Array(uniformData.buffer);
  runtime.uniformOffset = 0;
  runtime.uniformStride = uniformStride;
  runtime.uniformBindGroup = uniformBindGroup;
  runtime.matrixArray = new Float32Array(9);
  runtime.mipmapDegradedGuard = null;
  runtime.mipmapGenerator = null;
  runtime.defaultBitmapShader = null;

  runtime.particleInstanceBuffer = null;
  runtime.particleInstanceData = null;
  runtime.particleInstanceCapacity = 0;

  runtime.quadBatchWriterBlendMode = null;
  runtime.quadBatchWriterMaterial = null;
  runtime.quadBatchWriterMaterialRenderer = null;
  runtime.quadBatchWriterMaterialFloats = 0;
  runtime.quadBatchWriterCount = 0;
  runtime.quadBatchWriterInstanceData = new Float32Array(13 * 256);
  runtime.quadBatchWriterMaterialData = new Float32Array(8 * 256);
  runtime.quadBatchWriterTexture = null;
  runtime.quadBatchWriterSampler = null;
  runtime.quadBatchWriterSmoothing = null;
  runtime.quadBatchWriterBufferPool = [];
  runtime.quadBatchWriterBufferCursor = 0;

  runtime.commandEncoder = null;
  runtime.renderPass = null;
  runtime.frameScreenTarget = null;

  runtime.currentMaskDepth = 0;
  runtime.maskWriteMode = false;
  runtime.clipContourPipelines = undefined;
  runtime.clipContourStack = [];
  runtime.shapeMeshPipelines = undefined;
  runtime.clipForms = [];

  runtime.scissorStack = [];
  runtime.currentScissorRect = null;
  runtime.renderTargetViewport = null;
  runtime.passStack = [];

  warmWgpuPipelines(state);

  return state;
}

export function createWgpuRenderStateRuntime(
  deviceStateOrRuntime: Readonly<WgpuDeviceState> | WgpuRenderStateRuntime,
  options: Readonly<WgpuRenderStateOptions> = {},
): WgpuRenderStateRuntime {
  const deviceRuntime =
    EntityRuntimeKey in deviceStateOrRuntime
      ? getWgpuDeviceRuntime(deviceStateOrRuntime as Readonly<WgpuDeviceState>)
      : (deviceStateOrRuntime as WgpuRenderStateRuntime).context;
  return createWgpuRenderStateRuntimeInternal(deviceRuntime, buildWgpuRenderRegistries(options));
}

function createWgpuRenderStateRuntimeInternal(
  deviceRuntime: WgpuDeviceRuntime,
  registries: Readonly<WgpuRenderRegistries>,
): WgpuRenderStateRuntime {
  const runtime = createRenderStateRuntime() as WgpuRenderStateRuntime;
  runtime.applyBlendModeParent = null;
  // Initialized here rather than alongside the presentation-state field block, so every state that
  // reaches an instanced draw — presentation, offscreen, or a test helper's — has the pool to claim from.
  runtime.meshInstanceBufferPool = [];
  runtime.meshInstanceBufferCursor = 0;
  runtime.surfaceAntialiasResolveBindGroupLayout = null;
  runtime.surfaceAntialiasResolvePipeline = null;
  runtime.registries = { ...registries };
  runtime.modifierSnippetRevision = 0;
  runtime.teardowns = [];
  runtime.borrowedSurfaceExtent = null;
  deviceRuntime.references++;
  runtime.context = deviceRuntime;
  return runtime;
}

// Destroys the GPU buffers and textures createWgpuRenderState (and the lazy quad-batch writer/particle
// paths) allocated on `state`: the uniform buffer, particle instance buffer, depth-stencil texture,
// and every quad-batch writer pool slot's instance/material buffers. Call when the render state is no
// longer needed.
//
// GC-managed Wgpu objects with no destroy() (pipelines, bind groups, layouts, samplers, shader
// modules, texture views) are not touched. textureCache is a WeakMap and cannot be enumerated; its
// entries' textures are freed per-node by the dispose* paths. Surface storage belongs to the screen
// render surface, not to a state, so destroyWgpuScreenRenderTarget frees that side.
export function destroyWgpuRenderState(state: WgpuRenderState): void {
  if (_destroyedStates.has(state)) return;
  _destroyedStates.add(state);
  const runtime = getWgpuRenderStateRuntime(state);
  for (const teardown of [...runtime.teardowns]) teardown(state);
  runtime.teardowns.length = 0;
  destroyRenderState(state);
  runtime.uniformBuffer?.destroy();
  runtime.particleInstanceBuffer?.destroy();
  for (const slot of runtime.quadBatchWriterBufferPool) {
    slot.instanceBuffer?.destroy();
    slot.materialBuffer?.destroy();
  }
  for (const slot of runtime.meshInstanceBufferPool) {
    slot.buffer?.destroy();
  }
  const ctx = runtime.context;
  ctx.references--;
  if (ctx.references === 0) {
    const device = ctx.device;
    for (const teardown of ctx.teardowns) teardown(device);
    ctx.teardowns.length = 0;
  }
}

export function getWgpuColorAdjustmentMaterialFeature(
  state: WgpuRenderState,
): Readonly<WgpuColorAdjustmentMaterialFeature> | null {
  const entry = getWgpuRenderStateRuntime(state).registries.colorAdjustmentFeature;
  return entry ?? null;
}

export function getWgpuColorAdjustmentMaterialFeatureGuard(
  state: WgpuRenderState,
): WgpuColorAdjustmentMaterialFeatureGuard | null {
  const entry = getWgpuRenderStateRuntime(state).registries.colorAdjustmentFeatureGuard;
  return entry ?? null;
}

export function getWgpuDeviceRuntime(deviceState: Readonly<WgpuDeviceState>): WgpuDeviceRuntime {
  return deviceState[EntityRuntimeKey] as WgpuDeviceRuntime;
}

export function getWgpuRenderStateDeviceResources(state: WgpuRenderState): WgpuDeviceRuntimeResources {
  return ensureWgpuDeviceRuntimeResources(getWgpuRenderStateRuntime(state).context);
}

// Resolves the package-private GPU runtime attached to a WgpuRenderState. Mutable by design: the
// render path writes its fields every frame.
export function getWgpuRenderStateRuntime(state: WgpuRenderState): WgpuRenderStateRuntime {
  return state[EntityRuntimeKey] as WgpuRenderStateRuntime;
}

// Returns a cached GPUSampler for a filter + wrap + mip-filter + anisotropy combination, creating it on
// first use. A GPUSampler's address mode, mip filter, and anisotropy are all immutable, so a tiling or
// mipmapped material selects the matching sampler at bind-group creation rather than mutating the shared
// clamp sampler. TextureWrap values ('clamp-to-edge'/'repeat'/'mirror-repeat') are exactly the
// GPUAddressMode strings, so they pass through untranslated. mipmapFilter undefined means no mip
// sampling (the historical wrap-only behavior). WebGPU requires linear min/mag/mip filtering whenever
// maxAnisotropy > 1, so an anisotropy request forces all three to linear. The clamp-to-edge defaults
// keep their own pre-created linear/nearest samplers; this backs every non-default combination.
export function getWgpuSampler(
  state: WgpuRenderState,
  minFilter: WgpuFilterMode,
  magFilter: WgpuFilterMode,
  wrapU: TextureWrap,
  wrapV: TextureWrap,
  mipmapFilter?: WgpuMipmapFilterMode,
  maxAnisotropy = 1,
): WgpuSampler {
  const runtime = getWgpuRenderStateRuntime(state);
  const anisotropy = Math.max(1, Math.floor(maxAnisotropy));
  const effectiveMinFilter: WgpuFilterMode = anisotropy > 1 ? 'linear' : minFilter;
  const effectiveMagFilter: WgpuFilterMode = anisotropy > 1 ? 'linear' : magFilter;
  const effectiveMipmapFilter = anisotropy > 1 ? 'linear' : mipmapFilter;
  // Pack the sampler config into a single NUMBER key rather than a template string — this runs on every
  // material bind (per frame), so a per-call string allocation would be hidden GC pressure in the hot
  // loop. min (1 bit) | mag (1) | wrapU (2) | wrapV (2) | mipmap (2) | anisotropy above them.
  const key =
    SAMPLER_FILTER_BITS[effectiveMinFilter] |
    (SAMPLER_FILTER_BITS[effectiveMagFilter] << 1) |
    (SAMPLER_WRAP_BITS[wrapU] << 2) |
    (SAMPLER_WRAP_BITS[wrapV] << 4) |
    ((effectiveMipmapFilter === undefined ? 0 : SAMPLER_MIPMAP_BITS[effectiveMipmapFilter]) << 6) |
    (anisotropy << 8);
  const cache = runtime.context.samplerCache;
  let sampler = cache.get(key);
  if (sampler === undefined) {
    const descriptor: WgpuSamplerDescriptor = {
      minFilter: effectiveMinFilter,
      magFilter: effectiveMagFilter,
      addressModeU: wrapU,
      addressModeV: wrapV,
    };
    if (effectiveMipmapFilter !== undefined) descriptor.mipmapFilter = effectiveMipmapFilter;
    if (anisotropy > 1) descriptor.maxAnisotropy = anisotropy;
    sampler = state.device.createSampler(descriptor);
    cache.set(key, sampler);
  }
  return sampler;
}

export function initializeWgpuDeviceState(
  out: EntityConstruction<WgpuDeviceState>,
  device: WgpuDeviceState['device'],
): void {
  out.device = device;
}

export function initializeWgpuHostAcquisition(
  out: EntityConstruction<WgpuHostAcquisition>,
  acquired: Partial<WgpuHostAcquisition>,
  ownership: WgpuHostAcquisition['ownership'],
): void {
  Object.assign(out, acquired);
  out.ownership = ownership;
}

export function initializeWgpuOffscreenRenderStateDeviceLostResult(
  out: EntityConstruction<Extract<WgpuOffscreenRenderStateResult, { reason: 'device-lost' }>>,
  info: WgpuDeviceLostInfo,
): void {
  out.info = info;
  out.reason = 'device-lost';
}

export function initializeWgpuOffscreenRenderStateOkResult(
  out: EntityConstruction<Extract<WgpuOffscreenRenderStateResult, { reason: 'ok' }>>,
  state: WgpuRenderState,
): void {
  out.reason = 'ok';
  out.state = state;
}

export function isWgpuSupported(hostWgpu: Readonly<HostWgpuCapability>): boolean {
  return hostWgpu.isSupported();
}

export function registerWgpuDeviceTeardown(state: WgpuRenderState, teardown: (device: WgpuDevice) => void): void {
  getWgpuRenderStateRuntime(state).context.teardowns.push(teardown);
}

// Small-integer codes for the sampler-cache numeric key (see getWgpuSampler). Module-level so the key
// packing reads a field instead of allocating — no per-call table construction.
const SAMPLER_FILTER_BITS: Record<WgpuFilterMode, number> = { nearest: 0, linear: 1 };
const SAMPLER_WRAP_BITS: Record<TextureWrap, number> = { 'clamp-to-edge': 0, 'mirror-repeat': 1, repeat: 2 };
const SAMPLER_MIPMAP_BITS: Record<WgpuMipmapFilterMode, number> = { nearest: 1, linear: 2 };

function ensureWgpuDeviceRuntimeResources(runtime: WgpuDeviceRuntime): WgpuDeviceRuntimeResources {
  if (runtime.resources !== null) return runtime.resources;
  const device = runtime.device;
  const { uniformBindGroupLayout, textureBindGroupLayout } = createWgpuBindGroupLayouts(device);
  const linearSampler = device.createSampler({
    minFilter: 'linear',
    magFilter: 'linear',
    addressModeU: 'clamp-to-edge',
    addressModeV: 'clamp-to-edge',
  });
  const nearestSampler = device.createSampler({
    minFilter: 'nearest',
    magFilter: 'nearest',
    addressModeU: 'clamp-to-edge',
    addressModeV: 'clamp-to-edge',
  });
  return (runtime.resources = {
    linearSampler,
    nearestSampler,
    textureBindGroupLayout,
    uniformBindGroupLayout,
  });
}

export function registerWgpuRenderStateTeardown(
  state: WgpuRenderState,
  teardown: (state: WgpuRenderState) => void,
): void {
  getWgpuRenderStateRuntime(state).teardowns.push(teardown);
}

function createMinimalDeviceRuntime(device: WgpuDevice): WgpuDeviceRuntime {
  const runtime: WgpuDeviceRuntime = {
    binding: null,
    device,
    lost: null,
    signals: null,
    references: 0,
    teardowns: [],
    resources: null,
    pipelineCache: new Map(),
    samplerCache: new Map(),
    mipmapPipelineCache: new Map(),
    textureCache: new WeakMap(),
    textureSourcePremultipliedTextureCache: new WeakMap(),
    textureSourcePremultipliedSrgbTextureCache: new WeakMap(),
    textureSourceStraightTextureCache: new WeakMap(),
    textureSourceStraightSrgbTextureCache: new WeakMap(),
  };
  observeWgpuDeviceLoss(runtime);
  return runtime;
}

// The caller's own teardown for an acquisition they own. Unconditional by design: the caller is asking.
export function releaseWgpuAcquisition(
  hostWgpu: Readonly<HostWgpuCapability>,
  acquisition: Readonly<WgpuHostAcquisition>,
): void {
  hostWgpu.release(acquisition);
}

const _destroyedStates = new WeakSet<WgpuRenderState>();

// Resolve the blend hook at the draw seam rather than hiding derived-state delegation behind an
// entity accessor. A locally installed hook wins; otherwise walk toward the screen pipeline so
// support enabled after derivation is visible to long-lived offscreen and cache states.
export function resolveWgpuApplyBlendMode(state: WgpuRenderState): WgpuRenderState['applyBlendMode'] {
  let current = state;
  while (current.applyBlendMode === null) {
    const parent = getWgpuRenderStateRuntime(current).applyBlendModeParent;
    if (parent === null) return null;
    current = parent;
  }
  return current.applyBlendMode;
}
