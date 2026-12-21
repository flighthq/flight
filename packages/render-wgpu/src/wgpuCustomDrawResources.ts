// Caller-owned resources and validated commands for a custom draw. Buffers, shader modules, samplers and
// texture views are native WebGPU objects; bind group layouts, bind groups and render pipelines pair the
// native object with the shape a draw is checked against. Every command is checked on the CPU against
// what the draw has bound before it reaches Flight's shared pass encoder.
//
// Browser validation is asynchronous: WebGPU reports a descriptor the device refuses (invalid WGSL, a
// view or sampler a binding does not accept) through its error scopes and `uncapturederror` event, never
// as a return value. These functions return null only for what the CPU checks refuse; wrap creation in
// `device.pushErrorScope('validation')` / `popErrorScope()` to observe the rest. The native Rust backend
// checks the device synchronously and returns its own refusal for both.
import type {
  WgpuBindGroup,
  WgpuBuffer,
  WgpuCustomBindGroup,
  WgpuCustomBindGroupDescriptor,
  WgpuCustomBindGroupLayout,
  WgpuCustomBindGroupLayoutDescriptor,
  WgpuCustomBindingKind,
  WgpuCustomBlendPreset,
  WgpuCustomDrawRange,
  WgpuCustomDrawRecorder,
  WgpuCustomDrawTarget,
  WgpuCustomDynamicBinding,
  WgpuCustomIndexedDrawRange,
  WgpuCustomPipelineShape,
  WgpuCustomRenderPipeline,
  WgpuCustomRenderPipelineDescriptor,
  WgpuCustomRenderTarget,
  WgpuCustomSamplerDescriptor,
  WgpuCustomStencilFace,
  WgpuCustomTextureCompression,
  WgpuCustomTextureDescriptor,
  WgpuCustomTextureExplanation,
  WgpuCustomTextureStatus,
  WgpuIndexFormat,
  WgpuDevice,
  WgpuRenderPassEncoder,
  WgpuRenderPipeline,
  WgpuRenderState,
  WgpuSampler,
  WgpuShaderModule,
  WgpuTexture,
  WgpuTextureFormat,
  WgpuTextureView,
  WgpuTextureViewDimension,
  WgpuAddressMode,
  WgpuBindGroupLayoutEntry,
  WgpuBlendComponent,
  WgpuBlendFactor,
  WgpuBlendOperation,
  WgpuCompareFunction,
  WgpuCullMode,
  WgpuFilterMode,
  WgpuFrontFace,
  WgpuMipmapFilterMode,
  WgpuPrimitiveTopology,
  WgpuStencilOperation,
  WgpuStencilState,
  WgpuVertexFormat,
  WgpuVertexStepMode,
} from './contract.render-wgpu-types.ts';
import {
  WgpuBufferUsage,
  WgpuColorWrite,
  WgpuCustomBufferUsage,
  WgpuMapMode,
  WgpuShaderStage,
  WgpuTextureUsage,
} from './contract.render-wgpu-types.ts';
import { generateWgpuMipmaps, getWgpuMipLevelCount } from './wgpuMipmap.ts';
import { getWgpuCustomDrawTarget } from './wgpuRenderPass.ts';
import type { WgpuCustomDraw } from './wgpuRenderPass.ts';
import { getWgpuRenderStateRuntime } from './wgpuRenderState.ts';

export function appendWgpuBindGroupBuffer(
  descriptor: WgpuCustomBindGroupDescriptor,
  binding: number,
  buffer: WgpuBuffer,
  offset: number,
  size: number,
): boolean {
  descriptor.entries.push([binding, { kind: 'buffer', buffer, offset, size }]);
  return true;
}

export function appendWgpuBindGroupLayoutBuffer(
  descriptor: WgpuCustomBindGroupLayoutDescriptor,
  binding: number,
  visibility: number,
  storage: boolean,
  dynamic: boolean,
): boolean {
  return appendLayoutEntry(descriptor, binding, visibility, { kind: 'buffer', storage, dynamic });
}

export function appendWgpuBindGroupLayoutSampler(
  descriptor: WgpuCustomBindGroupLayoutDescriptor,
  binding: number,
  visibility: number,
  filtering: boolean,
): boolean {
  return appendLayoutEntry(descriptor, binding, visibility, { kind: 'sampler', filtering });
}

// A 1D dimension is refused: custom texture bindings are 2D, 2D array, cube, cube array or 3D.
export function appendWgpuBindGroupLayoutTexture(
  descriptor: WgpuCustomBindGroupLayoutDescriptor,
  binding: number,
  visibility: number,
  viewDimension: WgpuTextureViewDimension,
): boolean {
  if (viewDimension === '1d') return false;
  return appendLayoutEntry(descriptor, binding, visibility, { kind: 'texture', viewDimension });
}

export function appendWgpuBindGroupSampler(
  descriptor: WgpuCustomBindGroupDescriptor,
  binding: number,
  sampler: WgpuSampler,
): boolean {
  descriptor.entries.push([binding, { kind: 'sampler', sampler }]);
  return true;
}

export function appendWgpuBindGroupTextureView(
  descriptor: WgpuCustomBindGroupDescriptor,
  binding: number,
  view: WgpuTextureView,
): boolean {
  descriptor.entries.push([binding, { kind: 'texture-view', view }]);
  return true;
}

export function appendWgpuRenderPipelineBindGroupLayout(
  descriptor: WgpuCustomRenderPipelineDescriptor,
  layout: WgpuCustomBindGroupLayout,
): boolean {
  descriptor.bindGroupLayouts.push(layout);
  return true;
}

// Appends to the last vertex buffer layout. An offset is a multiple of the smaller of 4 and the format's
// size. No layout yet, a misaligned offset, or an attribute past the stride of a strided buffer returns
// false.
export function appendWgpuRenderPipelineVertexAttribute(
  descriptor: WgpuCustomRenderPipelineDescriptor,
  format: WgpuVertexFormat,
  offset: number,
  shaderLocation: number,
): boolean {
  const layout = descriptor.vertexBuffers.at(-1);
  if (layout === undefined) return false;
  const size = _vertexFormatSizes[format];
  if (offset % Math.min(4, size) !== 0) return false;
  if (layout.stride !== 0 && offset + size > layout.stride) return false;
  layout.attributes.push({ format, offset, shaderLocation });
  return true;
}

export function appendWgpuRenderPipelineVertexBuffer(
  descriptor: WgpuCustomRenderPipelineDescriptor,
  stride: number,
  stepMode: WgpuVertexStepMode,
): boolean {
  descriptor.vertexBuffers.push({ attributes: [], stepMode, stride });
  return true;
}

// Every binding of the descriptor's layout must be supplied once with a matching kind of resource: a
// buffer created for that binding's use whose bound range fits it, a texture view, a sampler. The device
// refuses (asynchronously) a view or sampler the layout does not accept.
// A texture a caller-owned target attaches: width by height, one layer and one mip level, in a color or
// depth-stencil format, with sampleCount 1 or 4. A single-sample texture can also be sampled, and a
// single-sample color one copied from; a multisampled one is only attached. A zero or over-limit extent,
// a compressed format or another sample count returns null. The browser validates whether the device can
// render or multisample the format asynchronously, through the device's error scopes.
// Copies a width by height by depthOrLayers region between two textures and submits the copy on the device
// queue, ahead of Flight's open frame. Both textures share one format and are single-sample; the source can be
// copied from and the destination copied to; both regions lie inside their levels, on block boundaries for a
// compressed format; and a copy within one texture does not overlap itself. A depth or stencil format or
// anything else returns false and copies nothing.
export function copyWgpuTextureToTexture(
  state: WgpuRenderState,
  source: WgpuTexture,
  sourceMip: number,
  sourceX: number,
  sourceY: number,
  sourceZ: number,
  destination: WgpuTexture,
  destinationMip: number,
  destinationX: number,
  destinationY: number,
  destinationZ: number,
  width: number,
  height: number,
  depthOrLayers: number,
): boolean {
  const format = source.format;
  const extent = [width, height, depthOrLayers] as const;
  // Both regions move at the same physical, whole-block size, so a region short of whole blocks must reach
  // the level's edge on both sides.
  const physical = getTexturePhysicalRegion(source, sourceMip, sourceX, sourceY, width, height);
  const destinationPhysical = getTexturePhysicalRegion(
    destination,
    destinationMip,
    destinationX,
    destinationY,
    width,
    height,
  );
  const overlaps =
    source === destination &&
    sourceMip === destinationMip &&
    sourceZ < destinationZ + depthOrLayers &&
    destinationZ < sourceZ + depthOrLayers;
  if (
    width <= 0 ||
    height <= 0 ||
    depthOrLayers <= 0 ||
    destination.format !== format ||
    isDepthStencilFormat(format) ||
    source.sampleCount !== 1 ||
    destination.sampleCount !== 1 ||
    (source.usage & WgpuTextureUsage.COPY_SRC) === 0 ||
    (destination.usage & WgpuTextureUsage.COPY_DST) === 0 ||
    !isTextureRegionInside(source, sourceMip, [sourceX, sourceY, sourceZ], extent) ||
    !isTextureRegionInside(destination, destinationMip, [destinationX, destinationY, destinationZ], extent) ||
    physical === null ||
    destinationPhysical === null ||
    physical[0] !== destinationPhysical[0] ||
    physical[1] !== destinationPhysical[1] ||
    overlaps
  ) {
    return false;
  }
  const encoder = state.device.createCommandEncoder();
  encoder.copyTextureToTexture(
    { mipLevel: sourceMip, origin: { x: sourceX, y: sourceY, z: sourceZ }, texture: source },
    { mipLevel: destinationMip, origin: { x: destinationX, y: destinationY, z: destinationZ }, texture: destination },
    { depthOrArrayLayers: depthOrLayers, height: physical[1], width: physical[0] },
  );
  state.device.queue.submit([encoder.finish()]);
  return true;
}

export function createWgpuAttachmentTexture(
  state: WgpuRenderState,
  width: number,
  height: number,
  format: WgpuTextureFormat,
  sampleCount: number,
): WgpuTexture | null {
  const max = state.device.limits.maxTextureDimension2D;
  if (!Number.isInteger(width) || !Number.isInteger(height) || width <= 0 || height <= 0) return null;
  if (width > max || height > max || isCompressedFormat(format)) return null;
  if (sampleCount !== 1 && sampleCount !== 4) return null;
  let usage = WgpuTextureUsage.RENDER_ATTACHMENT;
  if (sampleCount === 1) {
    usage |= WgpuTextureUsage.TEXTURE_BINDING;
    if (!isDepthStencilFormat(format)) usage |= WgpuTextureUsage.COPY_SRC;
  }
  return state.device.createTexture({ dimension: '2d', format, sampleCount, size: [width, height, 1], usage });
}

export function createWgpuBindGroup(
  state: WgpuRenderState,
  descriptor: Readonly<WgpuCustomBindGroupDescriptor>,
): WgpuCustomBindGroup | null {
  const layout = descriptor.layout;
  if (layout.device !== state.device || descriptor.entries.length !== layout.entries.length) return null;
  const limits = state.device.limits;
  const entries: { binding: number; resource: unknown }[] = [];
  const dynamicBindings: WgpuCustomDynamicBinding[] = [];
  const sorted = [...layout.entries].sort((a, b) => a.binding - b.binding);
  for (const entry of sorted) {
    const supplied = descriptor.entries.filter(([binding]) => binding === entry.binding);
    if (supplied.length !== 1) return null;
    const resource = supplied[0][1];
    const kind = entry.kind;
    if (kind.kind === 'buffer' && resource.kind === 'buffer') {
      const usage = kind.storage ? WgpuBufferUsage.STORAGE : WgpuBufferUsage.UNIFORM;
      const alignment = kind.storage ? limits.minStorageBufferOffsetAlignment : limits.minUniformBufferOffsetAlignment;
      const { buffer, offset } = resource;
      const size = resource.size === 0 ? buffer.size - offset : resource.size;
      if ((buffer.usage & usage) === 0 || size <= 0 || offset + size > buffer.size || offset % alignment !== 0) {
        return null;
      }
      if (kind.dynamic) dynamicBindings.push({ alignment, bufferSize: buffer.size, offset, size });
      entries.push({ binding: entry.binding, resource: { buffer, offset, size } });
    } else if (kind.kind === 'texture' && resource.kind === 'texture-view') {
      entries.push({ binding: entry.binding, resource: resource.view });
    } else if (kind.kind === 'sampler' && resource.kind === 'sampler') {
      entries.push({ binding: entry.binding, resource: resource.sampler });
    } else {
      return null;
    }
  }
  const native = state.device.createBindGroup({ layout: layout.native, entries } as Parameters<
    WgpuRenderState['device']['createBindGroup']
  >[0]);
  return { device: state.device, dynamicBindings, layout, native };
}

export function createWgpuBindGroupDescriptor(layout: WgpuCustomBindGroupLayout): WgpuCustomBindGroupDescriptor {
  return { entries: [], layout };
}

// A duplicate binding returns null.
export function createWgpuBindGroupLayout(
  state: WgpuRenderState,
  descriptor: Readonly<WgpuCustomBindGroupLayoutDescriptor>,
): WgpuCustomBindGroupLayout | null {
  const bindings = new Set<number>();
  for (const entry of descriptor.entries) {
    if (bindings.has(entry.binding)) return null;
    bindings.add(entry.binding);
  }
  const entries: WgpuBindGroupLayoutEntry[] = descriptor.entries.map((entry) => {
    const kind = entry.kind;
    const base = { binding: entry.binding, visibility: entry.visibility };
    if (kind.kind === 'buffer') {
      return {
        ...base,
        buffer: { type: kind.storage ? 'read-only-storage' : 'uniform', hasDynamicOffset: kind.dynamic },
      };
    }
    if (kind.kind === 'texture') {
      return { ...base, texture: { sampleType: 'float', viewDimension: kind.viewDimension, multisampled: false } };
    }
    return { ...base, sampler: { type: kind.filtering ? 'filtering' : 'non-filtering' } };
  });
  const native = state.device.createBindGroupLayout({ entries });
  return { device: state.device, entries: descriptor.entries.map((entry) => ({ ...entry })), native };
}

export function createWgpuBindGroupLayoutDescriptor(): WgpuCustomBindGroupLayoutDescriptor {
  return { entries: [] };
}

// `usage` is a bit set of WgpuCustomBufferUsage; every buffer can also be written with writeWgpuBuffer.
// An empty or unknown usage, or a size of 0, not a multiple of 4 or over the device limit, returns null.
export function createWgpuBuffer(state: WgpuRenderState, size: number, usage: number): WgpuBuffer | null {
  if (usage === 0 || (usage & ~0xf) !== 0 || size <= 0 || size % 4 !== 0) return null;
  if (size > state.device.limits.maxBufferSize) return null;
  let bufferUsage: number = WgpuBufferUsage.COPY_DST;
  if (usage & WgpuCustomBufferUsage.VERTEX) bufferUsage |= WgpuBufferUsage.VERTEX;
  if (usage & WgpuCustomBufferUsage.INDEX) bufferUsage |= WgpuBufferUsage.INDEX;
  if (usage & WgpuCustomBufferUsage.UNIFORM) bufferUsage |= WgpuBufferUsage.UNIFORM;
  if (usage & WgpuCustomBufferUsage.STORAGE) bufferUsage |= WgpuBufferUsage.STORAGE;
  return state.device.createBuffer({ size, usage: bufferUsage });
}

// Creates a detached recorder for the draw's device and target. Commands recorded into it are checked as they
// are recorded, exactly as the draw's own commands are, and encoded by encodeWgpuCustomDrawRecorder into this
// draw or a later one on the same target and clip. An ended draw returns null.
export function createWgpuCustomDrawRecorder(draw: WgpuCustomDraw): WgpuCustomDrawRecorder | null {
  const target = getWgpuCustomDrawTarget(draw);
  return target === null ? null : createRecorder(draw.state.device, target);
}

// Creates a render pipeline from `descriptor` for the recorder's target. The pipeline matches the target's
// color and depth-stencil formats and sample count, and tests the stencil against the clip the draw sits
// inside when it is clipped. The module and layouts must come from the recorder's device. A layout from
// another device, an immediate size the device refuses, or a caller stencil test on a target without one
// returns null.
export function createWgpuCustomDrawRecorderRenderPipeline(
  recorder: Readonly<WgpuCustomDrawRecorder>,
  descriptor: Readonly<WgpuCustomRenderPipelineDescriptor>,
): WgpuCustomRenderPipeline | null {
  const device = recorder.device;
  const immediateSize = descriptor.immediateSize ?? 0;
  if (getImmediateDataSupport(device, immediateSize) !== 'available') return null;
  if (descriptor.bindGroupLayouts.some((layout) => layout.device !== device)) return null;
  const target = recorder.target;
  const clipped = target.stencilReference !== 0;
  const stencil = getClipStencilFace(clipped);
  // Flight's pass keeps its stencil for the clip; a caller's own test needs a caller-owned target whose
  // depth-stencil format has a stencil aspect.
  const own = descriptor.stencil;
  if (own !== null && !(target.callerOwned && target.depthStencilFormat.includes('stencil'))) return null;
  const layout = device.createPipelineLayout({
    ...(immediateSize === 0 ? {} : { immediateSize }),
    bindGroupLayouts: descriptor.bindGroupLayouts.map((bindGroupLayout) => bindGroupLayout.native),
  });
  const native = device.createRenderPipeline({
    layout,
    vertex: {
      module: descriptor.module,
      entryPoint: descriptor.vertexEntry,
      buffers: descriptor.vertexBuffers.map((buffer) => ({
        arrayStride: buffer.stride,
        stepMode: buffer.stepMode,
        attributes: buffer.attributes,
      })),
    },
    fragment: {
      module: descriptor.module,
      entryPoint: descriptor.fragmentEntry,
      targets: [
        {
          format: target.colorFormat,
          writeMask: descriptor.colorWriteMask,
          ...(descriptor.blend === null ? {} : { blend: descriptor.blend }),
        },
      ],
    },
    primitive: { topology: descriptor.topology, cullMode: descriptor.cullMode, frontFace: descriptor.frontFace },
    depthStencil: {
      format: target.depthStencilFormat,
      depthWriteEnabled: descriptor.depthWrite,
      depthCompare: descriptor.depthCompare,
      stencilFront: own?.front ?? stencil,
      stencilBack: own?.back ?? stencil,
      stencilReadMask: own?.readMask ?? 0xff,
      stencilWriteMask: own?.writeMask ?? 0,
    },
    multisample: { count: target.sampleCount },
  });
  const shape: WgpuCustomPipelineShape = {
    bindGroupLayouts: [...descriptor.bindGroupLayouts],
    immediateSize,
    callerStencil: own !== null,
    clipped,
    colorFormat: target.colorFormat,
    depthStencilFormat: target.depthStencilFormat,
    sampleCount: target.sampleCount,
    vertexBuffers: descriptor.vertexBuffers.map((buffer) => {
      const end = buffer.attributes.reduce(
        (max, attribute) => Math.max(max, attribute.offset + _vertexFormatSizes[attribute.format]),
        0,
      );
      return [buffer.stride, buffer.stepMode, end] as const;
    }),
  };
  return { device, native, shape };
}

// The pipeline matches the draw's color and depth-stencil formats and sample count, and tests the
// stencil against the clip the draw sits inside when it is clipped. A layout from another device or an
// ended draw returns null.
export function createWgpuCustomDrawRenderPipeline(
  draw: WgpuCustomDraw,
  descriptor: Readonly<WgpuCustomRenderPipelineDescriptor>,
): WgpuCustomRenderPipeline | null {
  const recorder = getRecorder(draw);
  if (recorder === null) return null;
  if ((descriptor.immediateSize ?? 0) !== 0 && !getEncoder(draw).setImmediates) return null;
  return createWgpuCustomDrawRecorderRenderPipeline(recorder, descriptor);
}

// Describes caller-owned attachments for beginWgpuCustomRenderTargetDraw: mip 0, layer 0 of each texture.
// color and depthStencil are render attachments of one 2D extent and sample count, in a color format and a
// depth or depth-stencil format; a multisampled color needs resolve, a single-sample render attachment of
// its format and extent, and a single-sample one takes none. Anything else returns null.
export function createWgpuCustomRenderTarget(
  state: WgpuRenderState,
  color: Readonly<WgpuTexture>,
  depthStencil: Readonly<WgpuTexture>,
  resolve: Readonly<WgpuTexture> | null,
): WgpuCustomRenderTarget | null {
  const attachable = (texture: Readonly<WgpuTexture>): boolean =>
    texture.dimension === '2d' &&
    (texture.usage & WgpuTextureUsage.RENDER_ATTACHMENT) !== 0 &&
    texture.width === color.width &&
    texture.height === color.height;
  const format = color.format;
  const samples = color.sampleCount;
  const resolves =
    resolve === null
      ? samples === 1
      : samples > 1 && attachable(resolve) && resolve.sampleCount === 1 && resolve.format === format;
  if (
    !attachable(color) ||
    !attachable(depthStencil) ||
    isDepthStencilFormat(format) ||
    isCompressedFormat(format) ||
    !isDepthStencilFormat(depthStencil.format) ||
    depthStencil.sampleCount !== samples ||
    !resolves
  ) {
    return null;
  }
  const view = (texture: Readonly<WgpuTexture>): WgpuTextureView =>
    texture.createView({ dimension: '2d', mipLevelCount: 1, arrayLayerCount: 1 });
  return {
    colorView: view(color),
    depthStencilView: view(depthStencil),
    device: state.device,
    resolveView: resolve === null ? null : view(resolve),
    target: {
      callerOwned: true,
      colorFormat: format,
      depthStencilFormat: depthStencil.format,
      height: color.height,
      sampleCount: samples,
      stencilReference: 0,
      width: color.width,
    },
  };
}

// Creates a detached recorder for draws into `target`, encoded into a caller-owned target draw on it. A target
// made on another device returns null.
export function createWgpuCustomRenderTargetRecorder(
  state: WgpuRenderState,
  target: Readonly<WgpuCustomRenderTarget>,
): WgpuCustomDrawRecorder | null {
  return target.device === state.device ? createRecorder(state.device, { ...target.target }) : null;
}

export function createWgpuRenderPipelineDescriptor(
  module: WgpuShaderModule,
  vertexEntry: string,
  fragmentEntry: string,
): WgpuCustomRenderPipelineDescriptor {
  return {
    bindGroupLayouts: [],
    blend: null,
    colorWriteMask: WgpuColorWrite.ALL,
    cullMode: 'none',
    depthCompare: 'always',
    depthWrite: false,
    fragmentEntry,
    immediateSize: 0,
    frontFace: 'ccw',
    module,
    stencil: null,
    topology: 'triangle-list',
    vertexBuffers: [],
    vertexEntry,
  };
}

// A sampler with a linear filter binds only to filtering bindings. An anisotropy above 1 with any filter
// not linear returns null.
export function createWgpuSampler(
  state: WgpuRenderState,
  descriptor: Readonly<WgpuCustomSamplerDescriptor>,
): WgpuSampler | null {
  const linear =
    descriptor.magFilter === 'linear' && descriptor.minFilter === 'linear' && descriptor.mipmapFilter === 'linear';
  if (descriptor.maxAnisotropy > 1 && !linear) return null;
  return state.device.createSampler({ ...descriptor });
}

// Filters with `filter` at every stage and addresses every axis with `addressMode`, without anisotropy and
// with mip levels 0 to 32 reachable.
export function createWgpuSamplerDescriptor(
  filter: WgpuFilterMode,
  addressMode: WgpuAddressMode,
): WgpuCustomSamplerDescriptor {
  return {
    addressModeU: addressMode,
    addressModeV: addressMode,
    addressModeW: addressMode,
    lodMaxClamp: 32,
    lodMinClamp: 0,
    magFilter: filter,
    maxAnisotropy: 1,
    minFilter: filter,
    mipmapFilter: filter,
  };
}

// The device reports invalid WGSL asynchronously; see the note at the top of this file.
export function createWgpuShaderModule(state: WgpuRenderState, wgsl: string): WgpuShaderModule {
  return state.device.createShaderModule({ code: wgsl });
}

// A 2D texture has exactly 1 layer, a cube exactly 6 square layers and a cube array a positive multiple of
// 6 square layers; the mip level count may not exceed the full chain, and every extent must fit the
// device's limits. 2D, 2D-array and cube textures support sampling, render attachment and copies; a volume
// texture supports sampling and copies. Otherwise null.
// 2D, 2D-array and cube textures in a color format support sampling, render attachment and copies; a volume
// texture, or one in a block-compressed format, supports sampling and copies. A descriptor explainWgpuTexture
// does not find creatable returns null.
export function createWgpuTexture(
  state: WgpuRenderState,
  descriptor: Readonly<WgpuCustomTextureDescriptor>,
): WgpuTexture | null {
  if (explainWgpuTexture(state, descriptor).status !== 'creatable') return null;
  const { depthOrArrayLayers: layers, dimension, height, width } = descriptor;
  const format = descriptor.format ?? state.format;
  const volume = dimension === '3d';
  let usage = WgpuTextureUsage.COPY_SRC | WgpuTextureUsage.COPY_DST | WgpuTextureUsage.TEXTURE_BINDING;
  if (!volume && !isCompressedFormat(format)) usage |= WgpuTextureUsage.RENDER_ATTACHMENT;
  return state.device.createTexture({
    dimension: volume ? '3d' : '2d',
    format,
    mipLevelCount: getTextureDescriptorMipLevelCount(descriptor),
    size: [width, height, layers],
    textureBindingViewDimension: dimension,
    usage,
  });
}

// A zero extent returns null.
export function createWgpuTextureDescriptor(width: number, height: number): WgpuCustomTextureDescriptor | null {
  if (width <= 0 || height <= 0) return null;
  return { depthOrArrayLayers: 1, dimension: '2d', format: null, height, mipLevelCount: 1, width };
}

// The view covers `mipLevelCount` levels from `baseMipLevel` and `arrayLayerCount` layers from
// `baseArrayLayer`; a count of 0 covers the rest. `dimension` must fit the texture and its layer range:
// 2D takes one layer, a cube six square layers and a cube array a multiple of six. Otherwise null.
export function createWgpuTextureView(
  _state: WgpuRenderState,
  texture: WgpuTexture,
  dimension: WgpuTextureViewDimension,
  baseMipLevel: number,
  mipLevelCount: number,
  baseArrayLayer: number,
  arrayLayerCount: number,
): WgpuTextureView | null {
  const volume = texture.dimension === '3d';
  const levels = texture.mipLevelCount;
  const layers = volume ? 1 : texture.depthOrArrayLayers;
  const mips = mipLevelCount === 0 ? Math.max(0, levels - baseMipLevel) : mipLevelCount;
  const arrayLayers = arrayLayerCount === 0 ? Math.max(0, layers - baseArrayLayer) : arrayLayerCount;
  const fits = (base: number, count: number, limit: number): boolean => count > 0 && base + count <= limit;
  const square = texture.width === texture.height;
  const shapeFits =
    dimension === '2d'
      ? !volume && arrayLayers === 1
      : dimension === '2d-array'
        ? !volume
        : dimension === 'cube'
          ? !volume && arrayLayers === 6 && square
          : dimension === 'cube-array'
            ? !volume && arrayLayers % 6 === 0 && square
            : dimension === '3d' && volume;
  if (!fits(baseMipLevel, mips, levels) || !fits(baseArrayLayer, arrayLayers, layers) || !shapeFits) return null;
  return texture.createView({
    dimension,
    baseMipLevel,
    mipLevelCount: mips,
    baseArrayLayer,
    arrayLayerCount: arrayLayers,
  });
}

// A pipeline must be set, a bind group of the matching layout set at every index the pipeline's layout
// uses, and a vertex buffer bound at every slot it reads, large enough for the vertices or instances it
// steps through. Otherwise false, and nothing is encoded.
export function drawWgpuCustom(
  draw: WgpuCustomDraw,
  vertexCount: number,
  instanceCount: number,
  firstVertex: number,
  firstInstance: number,
): boolean {
  const recorder = getRecorder(draw);
  if (recorder === null || !canDrawRange(recorder, { firstInstance, firstVertex, instanceCount, vertexCount })) {
    return false;
  }
  getEncoder(draw).draw(vertexCount, instanceCount, firstVertex, firstInstance);
  return true;
}

// Draws every range with the bound state. The bound state is checked once for the batch and each range
// exactly as drawWgpuCustom checks it; any refused range refuses the whole batch, which then draws nothing.
// `dynamicOffsets` is empty, or holds for every range one offset per dynamic binding of the bound bind
// groups, in group then binding order: before range i draws, each of those groups is rebound at range i's
// offsets, each aligned and keeping its binding inside its buffer. After the batch those groups stay bound at
// the last range's offsets. An empty batch draws nothing and returns true; explainWgpuCustomDrawBatch names the
// first refused range.
export function drawWgpuCustomBatch(
  draw: WgpuCustomDraw,
  ranges: readonly Readonly<WgpuCustomDrawRange>[],
  dynamicOffsets: Readonly<Uint32Array>,
): boolean {
  const recorder = getRecorder(draw);
  if (recorder === null) return false;
  if (findRefusedDraw(recorder, ranges.length, dynamicOffsets, (i) => !canDrawRange(recorder, ranges[i])) !== -1) {
    return false;
  }
  const encoder = getEncoder(draw);
  ranges.forEach((range, i) => {
    bindDynamicOffsets(encoder, recorder, dynamicOffsets, i);
    encoder.draw(range.vertexCount, range.instanceCount, range.firstVertex, range.firstInstance);
  });
  return true;
}

// Records a non-indexed draw into a recorder and returns true when drawWgpuCustom would accept it against the
// commands recorded so far; otherwise returns false and records nothing.
export function drawWgpuCustomDrawRecorder(
  recorder: WgpuCustomDrawRecorder,
  vertexCount: number,
  instanceCount: number,
  firstVertex: number,
  firstInstance: number,
): boolean {
  if (!canDrawRange(recorder, { firstInstance, firstVertex, instanceCount, vertexCount })) return false;
  getRecordedCommands(recorder).push({ firstInstance, firstVertex, instanceCount, kind: 'draw', vertexCount });
  return true;
}

// The pipeline drawWgpuCustomTriangles compiles `wgsl` into for the recorder's target and stencil clip.
function createTrianglePipeline(recorder: Readonly<WgpuCustomDrawRecorder>, wgsl: string): WgpuRenderPipeline {
  const device = recorder.device;
  const target = recorder.target;
  const stencil = getClipStencilFace(target.stencilReference !== 0);
  const module = device.createShaderModule({ code: wgsl });
  return device.createRenderPipeline({
    layout: device.createPipelineLayout({ bindGroupLayouts: [] }),
    vertex: { module, entryPoint: 'vs_main' },
    fragment: { module, entryPoint: 'fs_main', targets: [{ format: target.colorFormat }] },
    depthStencil: {
      format: target.depthStencilFormat,
      depthWriteEnabled: false,
      depthCompare: 'always',
      stencilFront: stencil,
      stencilBack: stencil,
      stencilReadMask: 0xff,
      stencilWriteMask: 0,
    },
    multisample: { count: target.sampleCount },
  });
}

// Records a batch of non-indexed draws for drawWgpuCustomBatch and returns true; a batch it refuses records
// nothing and returns false. Each range's dynamic offsets are recorded as a rebind of the dynamic groups.
export function drawWgpuCustomDrawRecorderBatch(
  recorder: WgpuCustomDrawRecorder,
  ranges: readonly Readonly<WgpuCustomDrawRange>[],
  dynamicOffsets: Readonly<Uint32Array>,
): boolean {
  if (findRefusedDraw(recorder, ranges.length, dynamicOffsets, (i) => !canDrawRange(recorder, ranges[i])) !== -1) {
    return false;
  }
  const commands = getRecordedCommands(recorder);
  ranges.forEach((range, i) => {
    recordDynamicOffsets(recorder, dynamicOffsets, i);
    commands.push({ ...range, kind: 'draw' });
  });
  return true;
}

// Records an indexed draw into a recorder and returns true when drawWgpuCustomIndexed would accept it against
// the commands recorded so far; otherwise returns false and records nothing.
export function drawWgpuCustomDrawRecorderIndexed(
  recorder: WgpuCustomDrawRecorder,
  indexCount: number,
  instanceCount: number,
  firstIndex: number,
  baseVertex: number,
  firstInstance: number,
): boolean {
  const range = { baseVertex, firstIndex, firstInstance, indexCount, instanceCount };
  if (!canDrawIndexedRange(recorder, range)) return false;
  getRecordedCommands(recorder).push({ ...range, kind: 'drawIndexed' });
  return true;
}

// Records a batch of indexed draws for drawWgpuCustomIndexedBatch and returns true; a batch it refuses records
// nothing and returns false.
export function drawWgpuCustomDrawRecorderIndexedBatch(
  recorder: WgpuCustomDrawRecorder,
  ranges: readonly Readonly<WgpuCustomIndexedDrawRange>[],
  dynamicOffsets: Readonly<Uint32Array>,
): boolean {
  if (
    findRefusedDraw(recorder, ranges.length, dynamicOffsets, (i) => !canDrawIndexedRange(recorder, ranges[i])) !== -1
  ) {
    return false;
  }
  const commands = getRecordedCommands(recorder);
  ranges.forEach((range, i) => {
    recordDynamicOffsets(recorder, dynamicOffsets, i);
    commands.push({ ...range, kind: 'drawIndexed' });
  });
  return true;
}

// Compiles `wgsl` into a pipeline compatible with the recorder's target and its stencil clip and records a draw
// of `vertexCount` vertices with it, returning true. The WGSL follows drawWgpuCustomTriangles. The pipeline
// replaces the bound one, so later draws need a pipeline again. A count that is not a positive multiple of
// three returns false and records nothing.
export function drawWgpuCustomDrawRecorderTriangles(
  recorder: WgpuCustomDrawRecorder,
  wgsl: string,
  vertexCount: number,
): boolean {
  if (!Number.isInteger(vertexCount) || vertexCount <= 0 || vertexCount % 3 !== 0) return false;
  const pipeline = createTrianglePipeline(recorder, wgsl);
  recorder.pipeline = null;
  const commands = getRecordedCommands(recorder);
  commands.push({ kind: 'pipeline', pipeline });
  commands.push({ firstInstance: 0, firstVertex: 0, instanceCount: 1, kind: 'draw', vertexCount });
  return true;
}

// The descriptor's mip level count, 0 resolved to the full chain of its largest side.
function getTextureDescriptorMipLevelCount(descriptor: Readonly<WgpuCustomTextureDescriptor>): number {
  if (descriptor.mipLevelCount !== 0) return descriptor.mipLevelCount;
  const { depthOrArrayLayers: layers, height, width } = descriptor;
  return descriptor.dimension === '3d'
    ? 1 + Math.floor(Math.log2(Math.max(1, width, height, layers)))
    : getWgpuMipLevelCount(width, height);
}

// Besides the checks of drawWgpuCustom, an index buffer must be bound that holds every index read.
export function drawWgpuCustomIndexed(
  draw: WgpuCustomDraw,
  indexCount: number,
  instanceCount: number,
  firstIndex: number,
  baseVertex: number,
  firstInstance: number,
): boolean {
  const recorder = getRecorder(draw);
  const range = { baseVertex, firstIndex, firstInstance, indexCount, instanceCount };
  if (recorder === null || !canDrawIndexedRange(recorder, range)) return false;
  getEncoder(draw).drawIndexed(indexCount, instanceCount, firstIndex, baseVertex, firstInstance);
  return true;
}

// Draws every indexed range with the bound state. The bound state is checked once for the batch and each range
// exactly as drawWgpuCustomIndexed checks it: the index range against the bound index buffer's size, since its
// contents are not known here, so baseVertex passes through. Any refused range refuses the whole batch.
// `dynamicOffsets` follows drawWgpuCustomBatch. An empty batch draws nothing and returns true;
// explainWgpuCustomIndexedDrawBatch names the first refused range.
export function drawWgpuCustomIndexedBatch(
  draw: WgpuCustomDraw,
  ranges: readonly Readonly<WgpuCustomIndexedDrawRange>[],
  dynamicOffsets: Readonly<Uint32Array>,
): boolean {
  const recorder = getRecorder(draw);
  if (recorder === null) return false;
  if (
    findRefusedDraw(recorder, ranges.length, dynamicOffsets, (i) => !canDrawIndexedRange(recorder, ranges[i])) !== -1
  ) {
    return false;
  }
  const encoder = getEncoder(draw);
  ranges.forEach((range, i) => {
    bindDynamicOffsets(encoder, recorder, dynamicOffsets, i);
    encoder.drawIndexed(range.indexCount, range.instanceCount, range.firstIndex, range.baseVertex, range.firstInstance);
  });
  return true;
}

// Compiles `wgsl` into a pipeline compatible with the draw's target and its stencil clip and draws
// `vertexCount` vertices with it. The WGSL supplies vs_main and fs_main, computes vertices from
// vertex_index, and uses no bindings or vertex buffers. The pipeline replaces the bound one. A count that
// is not a positive multiple of three returns false.
export function drawWgpuCustomTriangles(draw: WgpuCustomDraw, wgsl: string, vertexCount: number): boolean {
  const recorder = getRecorder(draw);
  if (recorder === null || vertexCount <= 0 || vertexCount % 3 !== 0) return false;
  const target = recorder.target;
  const pipeline = createTrianglePipeline(recorder, wgsl);
  recorder.pipeline = null;
  const encoder = getEncoder(draw);
  encoder.setStencilReference(target.stencilReference);
  encoder.setPipeline(pipeline);
  encoder.draw(vertexCount, 1, 0, 0);
  return true;
}

// Encodes a recorder's commands into the draw's pass, in order and under the clip's stencil reference, and
// empties it. A recorder built for another target shape or clip, or for another device, or an ended draw,
// returns false and encodes nothing.
export function encodeWgpuCustomDrawRecorder(draw: WgpuCustomDraw, recorder: WgpuCustomDrawRecorder): boolean {
  const target = getWgpuCustomDrawTarget(draw);
  if (target === null || recorder.device !== draw.state.device || !isSameDrawTarget(recorder.target, target)) {
    return false;
  }
  const commands = _recordedCommands.get(recorder);
  if (commands === undefined || commands.length === 0) return true;
  _recordedCommands.delete(recorder);
  const encoder = getEncoder(draw);
  // Inside Flight's pass the reference is the clip's. A caller-owned target's pass keeps the reference its own
  // commands set, across the draw's encodes.
  if (!target.callerOwned) encoder.setStencilReference(target.stencilReference);
  for (const command of commands) encodeRecordedCommand(encoder, command);
  return true;
}

// The index of the first range drawWgpuCustomBatch refuses, or -1 when the batch draws. A refusal of the whole
// batch (no pipeline, or a dynamic offset count that does not match) names range 0.
export function explainWgpuCustomDrawBatch(
  draw: WgpuCustomDraw,
  ranges: readonly Readonly<WgpuCustomDrawRange>[],
  dynamicOffsets: Readonly<Uint32Array>,
): number {
  const recorder = getRecorder(draw);
  if (recorder === null) return ranges.length === 0 ? -1 : 0;
  return findRefusedDraw(recorder, ranges.length, dynamicOffsets, (i) => !canDrawRange(recorder, ranges[i]));
}

// The index of the first range drawWgpuCustomIndexedBatch refuses, or -1 when the batch draws. A refusal of the
// whole batch, including a missing index buffer, names range 0.
export function explainWgpuCustomIndexedDrawBatch(
  draw: WgpuCustomDraw,
  ranges: readonly Readonly<WgpuCustomIndexedDrawRange>[],
  dynamicOffsets: Readonly<Uint32Array>,
): number {
  const recorder = getRecorder(draw);
  if (recorder === null) return ranges.length === 0 ? -1 : 0;
  return findRefusedDraw(recorder, ranges.length, dynamicOffsets, (i) => !canDrawIndexedRange(recorder, ranges[i]));
}

export function explainWgpuImmediateData(state: WgpuRenderState, size: number): string {
  return getImmediateDataSupport(state.device, size);
}

// Renders every layer's levels 1 and up and submits them on the state's queue. The texture must be a 2D,
// 2D-array or cube texture created with its full mip chain and render attachment use, in a filterable,
// renderable format (rgba32float is neither). A single-level texture returns true without work.
// "available" for zero, "unsupported" for any other finite bias, since WebGPU samplers have no LOD bias
// (shift the LOD clamps, or sample with an explicit bias in WGSL), and "invalid" for a non-finite one.
export function explainWgpuSamplerLodBias(bias: number): string {
  if (!Number.isFinite(bias)) return 'invalid';
  return bias === 0 ? 'available' : 'unsupported';
}

// The first rule `descriptor` breaks on this device, in the order of WgpuCustomTextureStatus, and the
// compression family a block-compressed format the device does not enable needs.
export function explainWgpuTexture(
  state: WgpuRenderState,
  descriptor: Readonly<WgpuCustomTextureDescriptor>,
): WgpuCustomTextureExplanation {
  const explain = (status: WgpuCustomTextureStatus): WgpuCustomTextureExplanation => ({
    missingCompression: 'none',
    status,
  });
  const { depthOrArrayLayers: layers, dimension, height, mipLevelCount, width } = descriptor;
  const square = width === height;
  const shaped =
    dimension === '2d'
      ? layers === 1
      : dimension === 'cube'
        ? square && layers === 6
        : dimension === 'cube-array'
          ? square && layers >= 6 && layers % 6 === 0
          : (dimension === '2d-array' || dimension === '3d') && layers >= 1;
  if (!shaped) return explain('invalid-shape');
  const limits = state.device.limits;
  const volume = dimension === '3d';
  const withinLimits = volume
    ? Math.max(width, height, layers) <= limits.maxTextureDimension3D
    : Math.max(width, height) <= limits.maxTextureDimension2D && layers <= limits.maxTextureArrayLayers;
  if (width <= 0 || height <= 0 || !withinLimits) return explain('invalid-extent');
  const fullChain = volume
    ? 1 + Math.floor(Math.log2(Math.max(1, width, height, layers)))
    : getWgpuMipLevelCount(width, height);
  if (mipLevelCount > fullChain) return explain('invalid-mip-level-count');
  const format = descriptor.format ?? state.format;
  if (isDepthStencilFormat(format)) return explain('attachment-only-format');
  if (!isCompressedFormat(format)) return explain('creatable');
  if (volume) return explain('compressed-dimension');
  const [blockWidth, blockHeight] = getBlockDimensions(format);
  if (width % blockWidth !== 0 || height % blockHeight !== 0) return explain('unaligned-compressed-extent');
  const family: WgpuCustomTextureCompression = format.startsWith('bc')
    ? 'bc'
    : format.startsWith('astc')
      ? 'astc'
      : 'etc2';
  if (!state.device.features.has(`texture-compression-${family}`)) {
    return { missingCompression: family, status: 'missing-compression' };
  }
  return explain('creatable');
}

export function generateWgpuTextureMipmaps(state: WgpuRenderState, texture: WgpuTexture): boolean {
  const { format, height, width } = texture;
  if (
    texture.dimension !== '2d' ||
    texture.mipLevelCount !== getWgpuMipLevelCount(width, height) ||
    format === 'rgba32float' ||
    (texture.usage & WgpuTextureUsage.RENDER_ATTACHMENT) === 0
  ) {
    return false;
  }
  if (texture.mipLevelCount > 1) generateWgpuMipmaps(state, texture, width, height, format);
  return true;
}

// `offsets` gives one offset per dynamic buffer binding in binding order, each aligned and keeping its
// range inside its buffer.
// Reads a width by height by depthOrLayers region of a texture level into `out` as tightly packed rows, layer
// after layer, exactly as writeWgpuTexture takes them, so a write then a read round-trips. Resolves once the
// device has finished the work the queue already has; Flight's open frame is not yet submitted, so its draws
// are not seen. The texture is single-sample, can be copied from, and has an uncompressed color format (read
// a multisampled target through its resolve). A region outside the level, `out` shorter than the region or
// anything else resolves false and leaves `out` as it was.
export async function readWgpuTexture(
  state: WgpuRenderState,
  texture: WgpuTexture,
  mipLevel: number,
  x: number,
  y: number,
  z: number,
  width: number,
  height: number,
  depthOrLayers: number,
  out: Uint8Array,
): Promise<boolean> {
  const texelSize = getTexelByteSize(texture.format);
  if (
    texelSize === null ||
    width <= 0 ||
    height <= 0 ||
    depthOrLayers <= 0 ||
    texture.sampleCount !== 1 ||
    (texture.usage & WgpuTextureUsage.COPY_SRC) === 0 ||
    !isTextureRegionInside(texture, mipLevel, [x, y, z], [width, height, depthOrLayers])
  ) {
    return false;
  }
  const rowLength = width * texelSize;
  const rows = height * depthOrLayers;
  if (out.byteLength < rowLength * rows) return false;
  const paddedRow = Math.ceil(rowLength / 256) * 256;
  const { device } = state;
  const staging = device.createBuffer({
    size: paddedRow * rows,
    usage: WgpuBufferUsage.COPY_DST | WgpuBufferUsage.MAP_READ,
  });
  const encoder = device.createCommandEncoder();
  encoder.copyTextureToBuffer(
    { mipLevel, origin: { x, y, z }, texture },
    { buffer: staging, bytesPerRow: paddedRow, rowsPerImage: height },
    { depthOrArrayLayers: depthOrLayers, height, width },
  );
  device.queue.submit([encoder.finish()]);
  try {
    await staging.mapAsync(WgpuMapMode.READ);
  } catch {
    staging.destroy();
    return false;
  }
  const view = new Uint8Array(staging.getMappedRange());
  for (let row = 0; row < rows; row++) {
    out.set(view.subarray(row * paddedRow, row * paddedRow + rowLength), row * rowLength);
  }
  staging.unmap();
  staging.destroy();
  return true;
}

export function setWgpuCustomDrawBindGroup(
  draw: WgpuCustomDraw,
  index: number,
  group: WgpuCustomBindGroup,
  offsets: Readonly<Uint32Array>,
): boolean {
  const recorder = getRecorder(draw);
  if (recorder === null || group.device !== recorder.device || index >= recorder.maxBindGroups) return false;
  if (!areDynamicOffsetsValid(group.dynamicBindings, offsets)) return false;
  recorder.bindGroups.set(index, group.layout);
  if (group.dynamicBindings.length === 0) recorder.dynamicGroups.delete(index);
  else recorder.dynamicGroups.set(index, group);
  getEncoder(draw).setBindGroup(index, group.native, offsets as Uint32Array);
  return true;
}

// The constant blend factors read this color for later draws; Flight restores its own at the end. A
// non-finite channel returns false and records nothing.
export function setWgpuCustomDrawBlendConstant(
  draw: WgpuCustomDraw,
  red: number,
  green: number,
  blue: number,
  alpha: number,
): boolean {
  if (getRecorder(draw) === null) return false;
  if (![red, green, blue, alpha].every(Number.isFinite)) return false;
  getEncoder(draw).setBlendConstant?.([red, green, blue, alpha]);
  return true;
}

// Writes aligned bytes for subsequent draws. Binding a pipeline resets its range to zero.
export function setWgpuCustomDrawImmediates(draw: WgpuCustomDraw, offset: number, data: Uint8Array): boolean {
  const shape = getRecorder(draw)?.pipeline;
  if (!shape || !isImmediateWriteValid(shape, offset, data)) return false;
  const encoder = getEncoder(draw);
  if (!encoder.setImmediates) return false;
  encoder.setImmediates(offset, data);
  return true;
}

// The buffer must be an index buffer and `offset` aligned to the format and before its end.
export function setWgpuCustomDrawIndexBuffer(
  draw: WgpuCustomDraw,
  buffer: WgpuBuffer,
  format: WgpuIndexFormat,
  offset: number,
): boolean {
  const recorder = getRecorder(draw);
  const alignment = format === 'uint16' ? 2 : 4;
  if (recorder === null || (buffer.usage & WgpuBufferUsage.INDEX) === 0) return false;
  if (offset % alignment !== 0 || offset >= buffer.size) return false;
  recorder.indexBuffer = { format, available: buffer.size - offset };
  getEncoder(draw).setIndexBuffer(buffer, format, offset);
  return true;
}

// The pipeline must come from the draw's device and match its target's formats, sample count and clip
// state.
export function setWgpuCustomDrawPipeline(draw: WgpuCustomDraw, pipeline: WgpuCustomRenderPipeline): boolean {
  const recorder = getRecorder(draw);
  if (recorder === null) return false;
  const shape = pipeline.shape;
  const target = recorder.target;
  if (!isPipelineForRecorder(recorder, pipeline)) return false;
  const encoder = getEncoder(draw);
  if (shape.immediateSize !== 0 && !encoder.setImmediates) return false;
  recorder.pipeline = shape;
  // Inside Flight's pass the reference is the clip's; a caller-owned target keeps the one it set.
  if (!target.callerOwned) encoder.setStencilReference(target.stencilReference);
  encoder.setPipeline(pipeline.native);
  if (shape.immediateSize !== 0) encoder.setImmediates!(0, new Uint8Array(shape.immediateSize));
  return true;
}

// Records `group` at bind group `index` into a recorder and returns true. The group must come from the
// recorder's device, the index must be under the device's bind group limit, and `offsets` must give one offset
// per dynamic binding, each aligned and keeping its binding inside its buffer. Otherwise returns false and
// records nothing.
export function setWgpuCustomDrawRecorderBindGroup(
  recorder: WgpuCustomDrawRecorder,
  index: number,
  group: WgpuCustomBindGroup,
  offsets: Readonly<Uint32Array>,
): boolean {
  if (group.device !== recorder.device || index >= recorder.maxBindGroups) return false;
  if (!areDynamicOffsetsValid(group.dynamicBindings, offsets)) return false;
  recorder.bindGroups.set(index, group.layout);
  if (group.dynamicBindings.length === 0) recorder.dynamicGroups.delete(index);
  else recorder.dynamicGroups.set(index, group);
  getRecordedCommands(recorder).push({ group: group.native, index, kind: 'bindGroup', offsets: offsets.slice() });
  return true;
}

// Records the blend constant for a recorder's later draws and returns true. A non-finite channel returns false
// and records nothing.
export function setWgpuCustomDrawRecorderBlendConstant(
  recorder: WgpuCustomDrawRecorder,
  red: number,
  green: number,
  blue: number,
  alpha: number,
): boolean {
  if (![red, green, blue, alpha].every(Number.isFinite)) return false;
  getRecordedCommands(recorder).push({ color: [red, green, blue, alpha], kind: 'blendConstant' });
  return true;
}

// Records one nonempty, word-aligned write inside the bound pipeline's immediate range and returns true;
// otherwise returns false and records nothing.
export function setWgpuCustomDrawRecorderImmediates(
  recorder: WgpuCustomDrawRecorder,
  offset: number,
  data: Uint8Array,
): boolean {
  const shape = recorder.pipeline;
  if (shape === null || !isImmediateWriteValid(shape, offset, data)) return false;
  getRecordedCommands(recorder).push({ data: data.slice(), kind: 'immediates', offset });
  return true;
}

// Records `buffer` from `offset` as the index buffer of a recorder and returns true. The buffer must be an index
// buffer and `offset` aligned to the format and before its end. Otherwise returns false and records nothing.
export function setWgpuCustomDrawRecorderIndexBuffer(
  recorder: WgpuCustomDrawRecorder,
  buffer: WgpuBuffer,
  format: WgpuIndexFormat,
  offset: number,
): boolean {
  const alignment = format === 'uint16' ? 2 : 4;
  if ((buffer.usage & WgpuBufferUsage.INDEX) === 0 || offset % alignment !== 0 || offset >= buffer.size) {
    return false;
  }
  recorder.indexBuffer = { format, available: buffer.size - offset };
  getRecordedCommands(recorder).push({ buffer, format, kind: 'indexBuffer', offset });
  return true;
}

// Records `pipeline` as the pipeline of a recorder's later draws and returns true. The pipeline must come from
// the recorder's device and match its target's formats, sample count and clip state. Otherwise returns false and
// records nothing. A pipeline with immediates also records its immediate range reset to zero.
export function setWgpuCustomDrawRecorderPipeline(
  recorder: WgpuCustomDrawRecorder,
  pipeline: WgpuCustomRenderPipeline,
): boolean {
  if (!isPipelineForRecorder(recorder, pipeline)) return false;
  const shape = pipeline.shape;
  recorder.pipeline = shape;
  const commands = getRecordedCommands(recorder);
  commands.push({ kind: 'pipeline', pipeline: pipeline.native });
  if (shape.immediateSize !== 0) {
    commands.push({ data: new Uint8Array(shape.immediateSize), kind: 'immediates', offset: 0 });
  }
  return true;
}

// Records a scissor rectangle in physical pixels for a recorder's later draws and returns true. It must lie
// inside the target's extent. Otherwise returns false and records nothing.
export function setWgpuCustomDrawRecorderScissorRect(
  recorder: WgpuCustomDrawRecorder,
  x: number,
  y: number,
  width: number,
  height: number,
): boolean {
  if (x < 0 || y < 0 || width < 0 || height < 0) return false;
  if (x + width > recorder.target.width || y + height > recorder.target.height) return false;
  getRecordedCommands(recorder).push({ height, kind: 'scissorRect', width, x, y });
  return true;
}

// Records the stencil reference for a recorder's later draws and returns true. Only a caller-owned target owns
// its stencil reference; a recorder for Flight's pass, or a reference outside 0 to 2^32 - 1, returns false and
// records nothing.
export function setWgpuCustomDrawRecorderStencilReference(
  recorder: WgpuCustomDrawRecorder,
  reference: number,
): boolean {
  if (!recorder.target.callerOwned) return false;
  if (!Number.isInteger(reference) || reference < 0 || reference > 0xffffffff) return false;
  getRecordedCommands(recorder).push({ kind: 'stencilReference', reference });
  return true;
}

// Records `buffer` from `offset` at vertex buffer `slot` of a recorder and returns true. The buffer must be a
// vertex buffer, `slot` under the device's vertex buffer limit, and `offset` a multiple of 4 before its end.
// Otherwise returns false and records nothing.
export function setWgpuCustomDrawRecorderVertexBuffer(
  recorder: WgpuCustomDrawRecorder,
  slot: number,
  buffer: WgpuBuffer,
  offset: number,
): boolean {
  if ((buffer.usage & WgpuBufferUsage.VERTEX) === 0) return false;
  if (slot >= recorder.maxVertexBuffers || offset % 4 !== 0 || offset >= buffer.size) return false;
  recorder.vertexBuffers.set(slot, buffer.size - offset);
  getRecordedCommands(recorder).push({ buffer, kind: 'vertexBuffer', offset, slot });
  return true;
}

// Records a viewport in physical pixels for a recorder's later draws and returns true. It must lie inside the
// target's extent, with 0 <= minDepth <= maxDepth <= 1. Otherwise returns false and records nothing.
export function setWgpuCustomDrawRecorderViewport(
  recorder: WgpuCustomDrawRecorder,
  x: number,
  y: number,
  width: number,
  height: number,
  minDepth: number,
  maxDepth: number,
): boolean {
  if (!isViewportInside(recorder.target, x, y, width, height, minDepth, maxDepth)) return false;
  getRecordedCommands(recorder).push({ height, kind: 'viewport', maxDepth, minDepth, width, x, y });
  return true;
}

// The rectangle is in physical pixels inside the target's extent and replaces the scissor of the clip the
// draw sits inside; the clip's stencil test still applies. Flight restores its own scissor at the end.
export function setWgpuCustomDrawScissorRect(
  draw: WgpuCustomDraw,
  x: number,
  y: number,
  width: number,
  height: number,
): boolean {
  const recorder = getRecorder(draw);
  if (recorder === null || x < 0 || y < 0 || width < 0 || height < 0) return false;
  if (x + width > recorder.target.width || y + height > recorder.target.height) return false;
  getEncoder(draw).setScissorRect(x, y, width, height);
  return true;
}

// The buffer must be a vertex buffer, `slot` under the device's vertex buffer limit, and `offset` a
// multiple of 4 before its end.
// Sets the reference a caller stencil test compares and replaces with. Only a caller-owned target owns its
// stencil reference; inside Flight's pass the reference is the clip's, so a draw lent from Flight's pass, an
// ended draw, or a reference outside 0 to 2^32 - 1 returns false.
export function setWgpuCustomDrawStencilReference(draw: WgpuCustomDraw, reference: number): boolean {
  const recorder = getRecorder(draw);
  if (recorder === null || !recorder.target.callerOwned) return false;
  if (!Number.isInteger(reference) || reference < 0 || reference > 0xffffffff) return false;
  getEncoder(draw).setStencilReference(reference);
  return true;
}

export function setWgpuCustomDrawVertexBuffer(
  draw: WgpuCustomDraw,
  slot: number,
  buffer: WgpuBuffer,
  offset: number,
): boolean {
  const recorder = getRecorder(draw);
  if (recorder === null || (buffer.usage & WgpuBufferUsage.VERTEX) === 0) return false;
  if (slot >= recorder.maxVertexBuffers || offset % 4 !== 0 || offset >= buffer.size) return false;
  recorder.vertexBuffers.set(slot, buffer.size - offset);
  getEncoder(draw).setVertexBuffer(slot, buffer, offset);
  return true;
}

// The viewport is in physical pixels inside the target's extent, with 0 <= minDepth <= maxDepth <= 1.
// Flight restores its own viewport at the end.
export function setWgpuCustomDrawViewport(
  draw: WgpuCustomDraw,
  x: number,
  y: number,
  width: number,
  height: number,
  minDepth: number,
  maxDepth: number,
): boolean {
  const recorder = getRecorder(draw);
  if (recorder === null || !isViewportInside(recorder.target, x, y, width, height, minDepth, maxDepth)) return false;
  getEncoder(draw).setViewport(x, y, width, height, minDepth, maxDepth);
  return true;
}

// A recorder with nothing bound, checking commands against `device`'s limits and `target`.
function createRecorder(device: WgpuDevice, target: Readonly<WgpuCustomDrawTarget>): WgpuCustomDrawRecorder {
  return {
    bindGroups: new Map(),
    device,
    dynamicGroups: new Map(),
    indexBuffer: null,
    maxBindGroups: device.limits.maxBindGroups,
    maxVertexBuffers: device.limits.maxVertexBuffers,
    pipeline: null,
    target: { ...target },
    vertexBuffers: new Map(),
  };
}

// Encodes one recorded command, already checked when it was recorded.
function encodeRecordedCommand(encoder: WgpuRenderPassEncoder, command: Readonly<WgpuRecordedCommand>): void {
  switch (command.kind) {
    case 'bindGroup':
      encoder.setBindGroup(command.index, command.group, command.offsets);
      return;
    case 'blendConstant':
      encoder.setBlendConstant?.(command.color);
      return;
    case 'draw':
      encoder.draw(command.vertexCount, command.instanceCount, command.firstVertex, command.firstInstance);
      return;
    case 'drawIndexed':
      encoder.drawIndexed(
        command.indexCount,
        command.instanceCount,
        command.firstIndex,
        command.baseVertex,
        command.firstInstance,
      );
      return;
    case 'immediates':
      encoder.setImmediates?.(command.offset, command.data);
      return;
    case 'indexBuffer':
      encoder.setIndexBuffer(command.buffer, command.format, command.offset);
      return;
    case 'pipeline':
      encoder.setPipeline(command.pipeline);
      return;
    case 'scissorRect':
      encoder.setScissorRect(command.x, command.y, command.width, command.height);
      return;
    case 'stencilReference':
      encoder.setStencilReference(command.reference);
      return;
    case 'vertexBuffer':
      encoder.setVertexBuffer(command.slot, command.buffer, command.offset);
      return;
    case 'viewport':
      encoder.setViewport(command.x, command.y, command.width, command.height, command.minDepth, command.maxDepth);
      return;
  }
}

// Why a device refuses an immediate range of `size` bytes, or 'available'; zero needs no feature.
function getImmediateDataSupport(device: WgpuDevice, size: number): string {
  if (!Number.isInteger(size) || size < 0 || size > 0xffffffff) return 'invalid-size';
  if (size % 4 !== 0) return 'unaligned-size';
  if (size === 0) return 'available';
  if (!device.features.has('immediates')) return 'feature-unavailable';
  if (size > (device.limits.maxImmediateSize ?? 0)) return 'limit-exceeded';
  return 'available';
}

// The commands a recorder holds, created on the first one.
function getRecordedCommands(recorder: WgpuCustomDrawRecorder): WgpuRecordedCommand[] {
  let commands = _recordedCommands.get(recorder);
  if (commands === undefined) {
    commands = [];
    _recordedCommands.set(recorder, commands);
  }
  return commands;
}

// Whether a write of `data` at `offset` is nonempty, word-aligned and inside the pipeline's immediate range.
function isImmediateWriteValid(shape: Readonly<WgpuCustomPipelineShape>, offset: number, data: Uint8Array): boolean {
  if (!Number.isInteger(offset) || offset < 0 || offset % 4 !== 0) return false;
  return data.byteLength !== 0 && data.byteLength % 4 === 0 && offset + data.byteLength <= shape.immediateSize;
}

// Whether `pipeline` comes from the recorder's device and matches its target's formats, sample count and clip.
function isPipelineForRecorder(
  recorder: Readonly<WgpuCustomDrawRecorder>,
  pipeline: Readonly<WgpuCustomRenderPipeline>,
): boolean {
  const shape = pipeline.shape;
  const target = recorder.target;
  return (
    pipeline.device === recorder.device &&
    shape.colorFormat === target.colorFormat &&
    shape.depthStencilFormat === target.depthStencilFormat &&
    shape.sampleCount === target.sampleCount &&
    shape.clipped === (target.stencilReference !== 0) &&
    (!shape.callerStencil || target.callerOwned)
  );
}

// Whether two draw targets have one shape and clip, so commands checked against one are valid in the other.
function isSameDrawTarget(a: Readonly<WgpuCustomDrawTarget>, b: Readonly<WgpuCustomDrawTarget>): boolean {
  return (
    a.callerOwned === b.callerOwned &&
    a.colorFormat === b.colorFormat &&
    a.depthStencilFormat === b.depthStencilFormat &&
    a.height === b.height &&
    a.sampleCount === b.sampleCount &&
    a.stencilReference === b.stencilReference &&
    a.width === b.width
  );
}

// Whether a viewport lies inside `target` with 0 <= minDepth <= maxDepth <= 1.
function isViewportInside(
  target: Readonly<WgpuCustomDrawTarget>,
  x: number,
  y: number,
  width: number,
  height: number,
  minDepth: number,
  maxDepth: number,
): boolean {
  const inside =
    x >= 0 && y >= 0 && width > 0 && height > 0 && x + width <= target.width && y + height <= target.height;
  return inside && minDepth >= 0 && maxDepth <= 1 && minDepth <= maxDepth;
}

// Before range `index` of a recorded batch, records a rebind of each dynamic group at that range's offsets.
function recordDynamicOffsets(
  recorder: WgpuCustomDrawRecorder,
  dynamicOffsets: Readonly<Uint32Array>,
  index: number,
): void {
  if (dynamicOffsets.length === 0) return;
  const commands = getRecordedCommands(recorder);
  let at = index * getDynamicOffsetCount(recorder);
  for (const [group, bound] of getSortedDynamicGroups(recorder)) {
    const count = bound.dynamicBindings.length;
    commands.push({
      group: bound.native,
      index: group,
      kind: 'bindGroup',
      offsets: dynamicOffsets.slice(at, at + count),
    });
    at += count;
  }
}

function appendLayoutEntry(
  descriptor: WgpuCustomBindGroupLayoutDescriptor,
  binding: number,
  visibility: number,
  kind: WgpuCustomBindingKind,
): boolean {
  const stages = WgpuShaderStage.VERTEX | WgpuShaderStage.FRAGMENT;
  if (visibility === 0 || (visibility & ~stages) !== 0) return false;
  descriptor.entries.push({ binding, kind, visibility });
  return true;
}

// Whether `offsets`, from `start`, holds one offset per dynamic binding, each aligned and keeping its binding
// inside its buffer; with no `start`, `offsets` must hold exactly one per binding.
function areDynamicOffsetsValid(
  bindings: readonly WgpuCustomDynamicBinding[],
  offsets: Readonly<Uint32Array>,
  start: number | null = null,
): boolean {
  if (start === null && offsets.length !== bindings.length) return false;
  const from = start ?? 0;
  return bindings.every((binding, i) => {
    const offset = offsets[from + i];
    return offset % binding.alignment === 0 && binding.offset + offset + binding.size <= binding.bufferSize;
  });
}

// Before range `index` of a batch, rebinds each bound group with dynamic bindings at that range's offsets;
// nothing when the batch keeps the bound offsets.
function bindDynamicOffsets(
  encoder: WgpuRenderPassEncoder,
  recorder: Readonly<WgpuCustomDrawRecorder>,
  dynamicOffsets: Readonly<Uint32Array>,
  index: number,
): void {
  if (dynamicOffsets.length === 0) return;
  let at = index * getDynamicOffsetCount(recorder);
  for (const [group, bound] of getSortedDynamicGroups(recorder)) {
    const count = bound.dynamicBindings.length;
    encoder.setBindGroup(group, bound.native, dynamicOffsets.subarray(at, at + count) as Uint32Array);
    at += count;
  }
}

function canDraw(recorder: Readonly<WgpuCustomDrawRecorder>, vertexEnd: number | null, instanceEnd: number): boolean {
  const pipeline = recorder.pipeline;
  if (pipeline === null) return false;
  for (let index = 0; index < pipeline.bindGroupLayouts.length; index++) {
    if (recorder.bindGroups.get(index) !== pipeline.bindGroupLayouts[index]) return false;
  }
  for (let slot = 0; slot < pipeline.vertexBuffers.length; slot++) {
    const available = recorder.vertexBuffers.get(slot);
    if (available === undefined) return false;
    const [stride, stepMode, attributesEnd] = pipeline.vertexBuffers[slot];
    const end = stepMode === 'vertex' ? vertexEnd : instanceEnd;
    if (end === null || end <= 0) continue;
    if ((end - 1) * stride + attributesEnd > available) return false;
  }
  return true;
}

export function setWgpuRenderPipelineBlend(
  descriptor: WgpuCustomRenderPipelineDescriptor,
  preset: WgpuCustomBlendPreset,
): boolean {
  descriptor.blend =
    preset === 'replace'
      ? null
      : preset === 'premultiplied-alpha'
        ? {
            color: { srcFactor: 'one', dstFactor: 'one-minus-src-alpha', operation: 'add' },
            alpha: { srcFactor: 'one', dstFactor: 'one-minus-src-alpha', operation: 'add' },
          }
        : {
            color: { srcFactor: 'src-alpha', dstFactor: 'one-minus-src-alpha', operation: 'add' },
            alpha: { srcFactor: 'one', dstFactor: 'one-minus-src-alpha', operation: 'add' },
          };
  return true;
}

// The constant factors read the custom draw's blend constant. Min and max take no factors, so both
// factors of such a component must be one. A dual-source factor (it needs a device feature Flight does
// not request) or a min or max component with another factor returns false and leaves the descriptor
// unchanged.
export function setWgpuRenderPipelineBlendComponents(
  descriptor: WgpuCustomRenderPipelineDescriptor,
  colorSrcFactor: WgpuBlendFactor,
  colorDstFactor: WgpuBlendFactor,
  colorOperation: WgpuBlendOperation,
  alphaSrcFactor: WgpuBlendFactor,
  alphaDstFactor: WgpuBlendFactor,
  alphaOperation: WgpuBlendOperation,
): boolean {
  const color = { srcFactor: colorSrcFactor, dstFactor: colorDstFactor, operation: colorOperation };
  const alpha = { srcFactor: alphaSrcFactor, dstFactor: alphaDstFactor, operation: alphaOperation };
  if (!isBlendComponentValid(color) || !isBlendComponentValid(alpha)) return false;
  descriptor.blend = { color, alpha };
  return true;
}

// The stencil test a descriptor's first stencil setter starts from: always passing, keeping every value,
// both masks 0xff.
function createCallerStencilStart(): WgpuStencilState {
  const ignore = { compare: 'always', failOp: 'keep', depthFailOp: 'keep', passOp: 'keep' } as const;
  return { back: { ...ignore }, front: { ...ignore }, readMask: 0xff, writeMask: 0xff };
}

// Whether the recorder accepts an indexed draw of `range`: its index range fits the bound index buffer and its
// instances the bound vertex buffers. The index contents are not known, so baseVertex is not checked.
function canDrawIndexedRange(
  recorder: Readonly<WgpuCustomDrawRecorder>,
  range: Readonly<WgpuCustomIndexedDrawRange>,
): boolean {
  if (recorder.indexBuffer === null) return false;
  const indexSize = recorder.indexBuffer.format === 'uint16' ? 2 : 4;
  if ((range.firstIndex + range.indexCount) * indexSize > recorder.indexBuffer.available) return false;
  return canDraw(recorder, null, range.firstInstance + range.instanceCount);
}

// Whether the recorder accepts a non-indexed draw of `range` under the bound pipeline, groups and buffers.
function canDrawRange(recorder: Readonly<WgpuCustomDrawRecorder>, range: Readonly<WgpuCustomDrawRange>): boolean {
  return canDraw(recorder, range.firstVertex + range.vertexCount, range.firstInstance + range.instanceCount);
}

// The first range of a batch `refuses`, or whose dynamic offsets the bound groups refuse; a refusal of the whole
// batch (no pipeline, or a dynamic offset count that does not match) names range 0. -1 when every range passes,
// an empty batch included.
function findRefusedDraw(
  recorder: Readonly<WgpuCustomDrawRecorder>,
  count: number,
  dynamicOffsets: Readonly<Uint32Array>,
  refuses: (index: number) => boolean,
): number {
  if (count === 0) return -1;
  const perDraw = getDynamicOffsetCount(recorder);
  if (recorder.pipeline === null || (dynamicOffsets.length !== 0 && dynamicOffsets.length !== perDraw * count)) {
    return 0;
  }
  const groups = getSortedDynamicGroups(recorder);
  for (let index = 0; index < count; index++) {
    if (refuses(index)) return index;
    if (dynamicOffsets.length === 0) continue;
    let at = index * perDraw;
    for (const [, bound] of groups) {
      if (!areDynamicOffsetsValid(bound.dynamicBindings, dynamicOffsets, at)) return index;
      at += bound.dynamicBindings.length;
    }
  }
  return -1;
}

function getClipStencilFace(clipped: boolean): { compare: WgpuCompareFunction } {
  return { compare: clipped ? 'equal' : 'always' };
}

function getEncoder(draw: WgpuCustomDraw): WgpuRenderPassEncoder {
  return draw.encoder ?? getWgpuRenderStateRuntime(draw.state).renderPass!;
}

// The draw's recorder, created on first use; null for an ended draw.
// The number of dynamic offsets one draw of a batch takes: every dynamic binding of the bound groups.
function getDynamicOffsetCount(recorder: Readonly<WgpuCustomDrawRecorder>): number {
  let count = 0;
  for (const group of recorder.dynamicGroups.values()) count += group.dynamicBindings.length;
  return count;
}

function getRecorder(draw: WgpuCustomDraw): WgpuCustomDrawRecorder | null {
  const target = getWgpuCustomDrawTarget(draw);
  if (target === null) return null;
  if (draw.recorder === null) {
    const limits = draw.state.device.limits;
    draw.recorder = {
      bindGroups: new Map(),
      device: draw.state.device,
      dynamicGroups: new Map(),
      indexBuffer: null,
      maxBindGroups: limits.maxBindGroups,
      maxVertexBuffers: limits.maxVertexBuffers,
      pipeline: null,
      target,
      vertexBuffers: new Map(),
    };
  }
  return draw.recorder;
}

// A component the device accepts without an optional feature: no dual-source factor, and min and max with
// both factors one. Omitted fields take the WebGPU defaults (src one, dst zero, add).
function isBlendComponentValid(component: Readonly<WgpuBlendComponent>): boolean {
  const srcFactor = component.srcFactor ?? 'one';
  const dstFactor = component.dstFactor ?? 'zero';
  if (srcFactor.includes('src1') || dstFactor.includes('src1')) return false;
  const factorless = component.operation === 'min' || component.operation === 'max';
  return !factorless || (srcFactor === 'one' && dstFactor === 'one');
}

const _vertexFormatSizes: Readonly<Record<WgpuVertexFormat, number>> = {
  float16: 2,
  float16x2: 4,
  float16x4: 8,
  float32: 4,
  float32x2: 8,
  float32x3: 12,
  float32x4: 16,
  sint16: 2,
  sint16x2: 4,
  sint16x4: 8,
  sint32: 4,
  sint32x2: 8,
  sint32x3: 12,
  sint32x4: 16,
  sint8: 1,
  sint8x2: 2,
  sint8x4: 4,
  snorm16: 2,
  snorm16x2: 4,
  snorm16x4: 8,
  snorm8: 1,
  snorm8x2: 2,
  snorm8x4: 4,
  uint16: 2,
  uint16x2: 4,
  uint16x4: 8,
  uint32: 4,
  uint32x2: 8,
  uint32x3: 12,
  uint32x4: 16,
  uint8: 1,
  uint8x2: 2,
  uint8x4: 4,
  'unorm10-10-10-2': 4,
  unorm16: 2,
  unorm16x2: 4,
  unorm16x4: 8,
  unorm8: 1,
  unorm8x2: 2,
  unorm8x4: 4,
  'unorm8x4-bgra': 4,
};

// Draws share the depth of Flight's pass, so a depth test sees what earlier draws in the pass wrote.
// Sets the color channels the pipeline writes, as WgpuColorWrite bits; zero writes none. Refuses an
// unknown bit without a change.
export function setWgpuRenderPipelineColorWriteMask(
  descriptor: WgpuCustomRenderPipelineDescriptor,
  mask: number,
): boolean {
  if (!Number.isInteger(mask) || mask < 0 || mask > WgpuColorWrite.ALL) return false;
  descriptor.colorWriteMask = mask;
  return true;
}

export function setWgpuRenderPipelineDepth(
  descriptor: WgpuCustomRenderPipelineDescriptor,
  write: boolean,
  compare: WgpuCompareFunction,
): boolean {
  descriptor.depthCompare = compare;
  descriptor.depthWrite = write;
  return true;
}

export function setWgpuRenderPipelineImmediateSize(
  descriptor: WgpuCustomRenderPipelineDescriptor,
  size: number,
): boolean {
  if (!Number.isInteger(size) || size < 0 || size > 0xffffffff || size % 4 !== 0) return false;
  descriptor.immediateSize = size;
  return true;
}

export function setWgpuRenderPipelinePrimitive(
  descriptor: WgpuCustomRenderPipelineDescriptor,
  topology: WgpuPrimitiveTopology,
  cullMode: WgpuCullMode,
  frontFace: WgpuFrontFace,
): boolean {
  descriptor.topology = topology;
  descriptor.cullMode = cullMode;
  descriptor.frontFace = frontFace;
  return true;
}

// Zero returns false without a change.
// Sets the compare function and the operations on stencil failure, depth failure and pass for `face` of the
// descriptor's own stencil test. The first stencil setter gives the descriptor a stencil test of its own,
// which runs only on a caller-owned target, starting from an always-passing test that keeps every value,
// both masks 0xff.
export function setWgpuRenderPipelineStencilFace(
  descriptor: WgpuCustomRenderPipelineDescriptor,
  face: WgpuCustomStencilFace,
  compare: WgpuCompareFunction,
  failOperation: WgpuStencilOperation,
  depthFailOperation: WgpuStencilOperation,
  passOperation: WgpuStencilOperation,
): boolean {
  const stencil = (descriptor.stencil ??= createCallerStencilStart());
  const state = { compare, failOp: failOperation, depthFailOp: depthFailOperation, passOp: passOperation };
  if (face !== 'back') stencil.front = { ...state };
  if (face !== 'front') stencil.back = { ...state };
  return true;
}

// Sets the read and write masks of the descriptor's own stencil test; see setWgpuRenderPipelineStencilFace.
// A mask outside 0 to 2^32 - 1 returns false without a change.
export function setWgpuRenderPipelineStencilMasks(
  descriptor: WgpuCustomRenderPipelineDescriptor,
  readMask: number,
  writeMask: number,
): boolean {
  const valid = (mask: number) => Number.isInteger(mask) && mask >= 0 && mask <= 0xffffffff;
  if (!valid(readMask) || !valid(writeMask)) return false;
  const stencil = (descriptor.stencil ??= createCallerStencilStart());
  stencil.readMask = readMask;
  stencil.writeMask = writeMask;
  return true;
}

export function setWgpuSamplerDescriptorAddressModes(
  descriptor: WgpuCustomSamplerDescriptor,
  u: WgpuAddressMode,
  v: WgpuAddressMode,
  w: WgpuAddressMode,
): boolean {
  descriptor.addressModeU = u;
  descriptor.addressModeV = v;
  descriptor.addressModeW = w;
  return true;
}

export function setWgpuSamplerDescriptorFilters(
  descriptor: WgpuCustomSamplerDescriptor,
  magFilter: WgpuFilterMode,
  minFilter: WgpuFilterMode,
  mipmapFilter: WgpuMipmapFilterMode,
): boolean {
  descriptor.magFilter = magFilter;
  descriptor.minFilter = minFilter;
  descriptor.mipmapFilter = mipmapFilter;
  return true;
}

// Accepts only a zero bias, which leaves the descriptor as it is: WebGPU samplers have no LOD bias.
// explainWgpuSamplerLodBias says why another value is refused.
export function setWgpuSamplerDescriptorLodBias(_descriptor: WgpuCustomSamplerDescriptor, bias: number): boolean {
  return bias === 0;
}

// A negative or non-finite minimum, or a maximum that is NaN or below the minimum, returns false without a
// change; an infinite maximum is allowed.
export function setWgpuSamplerDescriptorLodClamps(
  descriptor: WgpuCustomSamplerDescriptor,
  min: number,
  max: number,
): boolean {
  if (!Number.isFinite(min) || min < 0 || Number.isNaN(max) || max < min) return false;
  descriptor.lodMinClamp = min;
  descriptor.lodMaxClamp = max;
  return true;
}

// 1 to 16; above 1 the sampler needs every filter linear when it is created. Any other value returns false
// without a change.
export function setWgpuSamplerDescriptorMaxAnisotropy(
  descriptor: WgpuCustomSamplerDescriptor,
  maxAnisotropy: number,
): boolean {
  if (!Number.isInteger(maxAnisotropy) || maxAnisotropy < 1 || maxAnisotropy > 16) return false;
  descriptor.maxAnisotropy = maxAnisotropy;
  return true;
}

export function setWgpuTextureDescriptorDepthOrArrayLayers(
  descriptor: WgpuCustomTextureDescriptor,
  depthOrArrayLayers: number,
): boolean {
  if (depthOrArrayLayers <= 0) return false;
  descriptor.depthOrArrayLayers = depthOrArrayLayers;
  return true;
}

// A 1D dimension returns false without a change.
export function setWgpuTextureDescriptorDimension(
  descriptor: WgpuCustomTextureDescriptor,
  dimension: WgpuTextureViewDimension,
): boolean {
  if (dimension === '1d') return false;
  descriptor.dimension = dimension;
  return true;
}

// Null uses the render state's format. explainWgpuTexture says whether a texture in it can be created: a
// depth or stencil format only attaches to a caller-owned target, and a block-compressed one needs its family
// on the device.
export function setWgpuTextureDescriptorFormat(
  descriptor: WgpuCustomTextureDescriptor,
  format: WgpuTextureFormat | null,
): boolean {
  descriptor.format = format;
  return true;
}

// 0 requests the full chain; a count longer than the full chain is refused when a texture is created.
export function setWgpuTextureDescriptorMipLevelCount(
  descriptor: WgpuCustomTextureDescriptor,
  mipLevelCount: number,
): boolean {
  descriptor.mipLevelCount = mipLevelCount;
  return true;
}

// The write is ordered before the state's next submission. `offset` and the byte length are multiples of
// 4 and stay inside the buffer; anything else returns false and writes nothing.
export function writeWgpuBuffer(
  state: WgpuRenderState,
  buffer: WgpuBuffer,
  offset: number,
  bytes: Readonly<Uint8Array>,
): boolean {
  const length = bytes.byteLength;
  if (length === 0 || offset % 4 !== 0 || length % 4 !== 0 || offset + length > buffer.size) return false;
  state.device.queue.writeBuffer(buffer, offset, bytes as Uint8Array<ArrayBuffer>);
  return true;
}

// The region starts at x, y and layer or depth slice z and spans width by height texels over depthOrLayers
// slices; bytesPerRow and rowsPerImage give the source layout, and bytes must reach the last texel. The
// upload is ordered before the state's next submission. An empty or out-of-bounds region, a missing mip
// level or a short layout or byte length returns false and writes nothing.
export function writeWgpuTexture(
  state: WgpuRenderState,
  texture: WgpuTexture,
  mipLevel: number,
  x: number,
  y: number,
  z: number,
  width: number,
  height: number,
  depthOrLayers: number,
  bytes: Readonly<Uint8Array>,
  bytesPerRow: number,
  rowsPerImage: number,
): boolean {
  if (mipLevel >= texture.mipLevelCount || width <= 0 || height <= 0 || depthOrLayers <= 0) return false;
  const blockSize = getTexelByteSize(texture.format) ?? getCompressedBlockByteSize(texture.format);
  if (blockSize === null) return false;
  if (!isTextureRegionInside(texture, mipLevel, [x, y, z], [width, height, depthOrLayers])) return false;
  // Compressed data is laid out in blocks: the region starts on a block and covers whole blocks, except where
  // it reaches the level's edge; rows and images count rows of blocks.
  const physical = getTexturePhysicalRegion(texture, mipLevel, x, y, width, height);
  if (physical === null) return false;
  const [blockWidth, blockHeight] = getBlockDimensions(texture.format);
  const blockRows = Math.ceil(height / blockHeight);
  const rowLength = Math.ceil(width / blockWidth) * blockSize;
  if (bytesPerRow < rowLength || rowsPerImage < blockRows) return false;
  const required = bytesPerRow * (rowsPerImage * (depthOrLayers - 1) + (blockRows - 1)) + rowLength;
  if (bytes.byteLength < required) return false;
  state.device.queue.writeTexture(
    { mipLevel, origin: { x, y, z }, texture },
    bytes as Uint8Array<ArrayBuffer>,
    { bytesPerRow, offset: 0, rowsPerImage },
    { depthOrArrayLayers: depthOrLayers, height: physical[1], width: physical[0] },
  );
  return true;
}

// The texel block a format copies in: 4x4 for BC, ETC2 and EAC, the spelled size for ASTC, 1x1 otherwise.
function getBlockDimensions(format: WgpuTextureFormat): readonly [width: number, height: number] {
  const astc = /^astc-(\d+)x(\d+)/.exec(format);
  if (astc !== null) return [Number(astc[1]), Number(astc[2])];
  return isCompressedFormat(format) ? [4, 4] : [1, 1];
}

// The bytes one block of a block-compressed format occupies: 8 for BC1, BC4, ETC2 RGB8, ETC2 RGB8A1 and EAC
// R11; 16 for every other BC, ETC2, EAC and ASTC format; null for an uncompressed one.
function getCompressedBlockByteSize(format: WgpuTextureFormat): number | null {
  if (!isCompressedFormat(format)) return null;
  return /^(bc1-|bc4-|etc2-rgb8unorm|etc2-rgb8a1unorm|eac-r11)/.test(format) ? 8 : 16;
}

// The bytes one texel of an uncompressed color format occupies; null for depth, stencil and
// block-compressed formats.
// The bound groups with dynamic bindings in group order.
function getSortedDynamicGroups(
  recorder: Readonly<WgpuCustomDrawRecorder>,
): readonly (readonly [number, WgpuCustomBindGroup])[] {
  return [...recorder.dynamicGroups].sort(([a], [b]) => a - b);
}

function getTexelByteSize(format: WgpuTextureFormat): number | null {
  for (const [prefix, size] of TEXEL_BYTE_SIZES) if (format.startsWith(prefix)) return size;
  return null;
}

// The size a 2D region of a block-compressed level moves at: its own size when it covers whole blocks, rounded
// up to whole blocks on an axis where it reaches the level's edge (a 2x2 or 1x1 level is one physical 4x4
// block), or null when it starts off a block or stops short of one elsewhere. Uncompressed formats have 1x1
// blocks and always move at their own size.
function getTexturePhysicalRegion(
  texture: Readonly<WgpuTexture>,
  mipLevel: number,
  x: number,
  y: number,
  width: number,
  height: number,
): readonly [width: number, height: number] | null {
  const [blockWidth, blockHeight] = getBlockDimensions(texture.format);
  const physical = (origin: number, extent: number, block: number, limit: number): number | null => {
    if (origin % block !== 0) return null;
    if (extent % block === 0) return extent;
    return origin + extent === limit ? Math.ceil(extent / block) * block : null;
  };
  const physicalWidth = physical(x, width, blockWidth, Math.max(1, texture.width >> mipLevel));
  const physicalHeight = physical(y, height, blockHeight, Math.max(1, texture.height >> mipLevel));
  return physicalWidth === null || physicalHeight === null ? null : [physicalWidth, physicalHeight];
}

function isCompressedFormat(format: WgpuTextureFormat): boolean {
  return /^(bc|etc2|eac|astc)/.test(format);
}

function isDepthStencilFormat(format: WgpuTextureFormat): boolean {
  return format.startsWith('depth') || format === 'stencil8';
}

// Whether the region at `origin` of `extent` lies inside `mipLevel` of `texture`; a volume's depth shrinks
// with the level, an array's layer count does not.
function isTextureRegionInside(
  texture: Readonly<WgpuTexture>,
  mipLevel: number,
  origin: readonly [number, number, number],
  extent: readonly [number, number, number],
): boolean {
  if (!Number.isInteger(mipLevel) || mipLevel < 0 || mipLevel >= texture.mipLevelCount) return false;
  const levelDepth =
    texture.dimension === '3d' ? Math.max(1, texture.depthOrArrayLayers >> mipLevel) : texture.depthOrArrayLayers;
  const limits = [Math.max(1, texture.width >> mipLevel), Math.max(1, texture.height >> mipLevel), levelDepth];
  return [0, 1, 2].every(
    (axis) =>
      Number.isInteger(origin[axis]) &&
      Number.isInteger(extent[axis]) &&
      origin[axis] >= 0 &&
      origin[axis] + extent[axis] <= limits[axis],
  );
}

// Uncompressed color formats by spelling prefix, longest-first where prefixes overlap.
const TEXEL_BYTE_SIZES: readonly (readonly [prefix: string, size: number])[] = [
  ['rgba32', 16],
  ['rgba16', 8],
  ['rg32', 8],
  ['rgba8', 4],
  ['bgra8', 4],
  ['rgb10a2', 4],
  ['rgb9e5', 4],
  ['rg11b10', 4],
  ['rg16', 4],
  ['r32', 4],
  ['rg8', 2],
  ['r16', 2],
  ['r8', 1],
];

// One command a detached recorder holds, encoded as it was recorded.
type WgpuRecordedCommand =
  | { kind: 'bindGroup'; group: WgpuBindGroup; index: number; offsets: Uint32Array }
  | { kind: 'blendConstant'; color: [red: number, green: number, blue: number, alpha: number] }
  | ({ kind: 'draw' } & WgpuCustomDrawRange)
  | ({ kind: 'drawIndexed' } & WgpuCustomIndexedDrawRange)
  | { kind: 'immediates'; data: Uint8Array; offset: number }
  | { kind: 'indexBuffer'; buffer: WgpuBuffer; format: WgpuIndexFormat; offset: number }
  | { kind: 'pipeline'; pipeline: WgpuRenderPipeline }
  | { kind: 'scissorRect'; height: number; width: number; x: number; y: number }
  | { kind: 'stencilReference'; reference: number }
  | { kind: 'vertexBuffer'; buffer: WgpuBuffer; offset: number; slot: number }
  | { kind: 'viewport'; height: number; maxDepth: number; minDepth: number; width: number; x: number; y: number };

const _recordedCommands = new WeakMap<WgpuCustomDrawRecorder, WgpuRecordedCommand[]>();
