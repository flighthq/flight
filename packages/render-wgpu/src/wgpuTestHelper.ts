import type { RenderTargetClear } from '@flighthq/render/contract';

import type {
  WgpuAdapter,
  WgpuBindGroup,
  WgpuBindGroupLayout,
  WgpuBuffer,
  WgpuBufferDescriptor,
  WgpuBufferSource,
  WgpuCanvasContext,
  WgpuCommandBuffer,
  WgpuCommandEncoder,
  WgpuDevice,
  WgpuExtent3D,
  WgpuExtent3DDict,
  WgpuGpu,
  WgpuPipelineLayout,
  WgpuRenderPass,
  WgpuRenderPassEncoder,
  WgpuRenderPipeline,
  WgpuRenderPipelineDescriptor,
  WgpuRenderState,
  WgpuRenderStateOptions,
  WgpuSampler,
  WgpuScreenRenderTarget,
  WgpuScreenRenderTargetOptions,
  WgpuShaderModule,
  WgpuTexelCopyBufferLayout,
  WgpuTexelCopyTextureInfo,
  WgpuTexture,
  WgpuTextureDescriptor,
  WgpuTextureFormat,
  WgpuTextureView,
} from './contract.render-wgpu-types.ts';
import { testWgpuHost, createTestWgpuSurface } from './wgpuHost.ts';

export { testWgpuHost, createTestWgpuSurface };
import { WgpuBufferUsage, WgpuTextureUsage } from './contract.render-wgpu-types.ts';
import { beginWgpuRenderPass } from './wgpuRenderPass.ts';
import { createWgpuAcquisition, createWgpuRenderState } from './wgpuRenderState.ts';
import { enableWgpuScreenRenderTargetAntialias } from './wgpuScreenAntialias.ts';
import { createWgpuScreenRenderTarget } from './wgpuScreenRenderTarget.ts';

// Minimal Wgpu mock for JSDOM test environments.
// Provides enough surface area for state creation and basic draw call recording.

function makeBindGroup(): WgpuBindGroup {
  return {} as WgpuBindGroup;
}

function makeBindGroupLayout(): WgpuBindGroupLayout {
  return {} as WgpuBindGroupLayout;
}

// Maps at once to zeroed contents; a test that needs mapped bytes replaces getMappedRange.
function makeBuffer(descriptor: WgpuBufferDescriptor): WgpuBuffer {
  const contents = new ArrayBuffer(descriptor.size);
  return {
    destroy: () => {},
    getMappedRange: () => contents,
    mapAsync: () => Promise.resolve(),
    size: descriptor.size,
    unmap: () => {},
    usage: descriptor.usage,
  } as unknown as WgpuBuffer;
}

function makeTexture(descriptor?: WgpuTextureDescriptor): WgpuTexture {
  const [width, height, depthOrArrayLayers] = normalizeGpuExtent3D(descriptor?.size ?? [1, 1, 1]);
  return {
    createView: () => ({}) as WgpuTextureView,
    depthOrArrayLayers,
    dimension: descriptor?.dimension ?? '2d',
    destroy: () => {},
    format: descriptor?.format ?? 'bgra8unorm',
    height,
    mipLevelCount: descriptor?.mipLevelCount ?? 1,
    sampleCount: descriptor?.sampleCount ?? 1,
    usage: descriptor?.usage ?? WgpuTextureUsage.RENDER_ATTACHMENT,
    width,
  } as unknown as WgpuTexture;
}

function makeRenderPassEncoder(): WgpuRenderPassEncoder {
  return {
    draw: () => {},
    drawIndexed: () => {},
    end: () => {},
    setBindGroup: () => {},
    setBlendConstant: () => {},
    setIndexBuffer: () => {},
    setPipeline: () => {},
    setScissorRect: () => {},
    setStencilReference: () => {},
    setVertexBuffer: () => {},
    setViewport: () => {},
  } as unknown as WgpuRenderPassEncoder;
}

function makeCommandEncoder(): WgpuCommandEncoder {
  return {
    beginRenderPass: () => makeRenderPassEncoder(),
    copyTextureToBuffer: () => {},
    copyTextureToTexture: () => {},
    finish: () => ({}) as WgpuCommandBuffer,
  } as unknown as WgpuCommandEncoder;
}

// The descriptor is stashed on the returned pipeline so tests can assert blend/target state the
// real device would consume but the mock otherwise discards.
function makePipeline(descriptor?: WgpuRenderPipelineDescriptor): WgpuRenderPipeline {
  return { __descriptor: descriptor } as unknown as WgpuRenderPipeline;
}

function makeShaderModule(): WgpuShaderModule {
  return {} as WgpuShaderModule;
}

function makeSampler(): WgpuSampler {
  return {} as WgpuSampler;
}

function makePipelineLayout(): WgpuPipelineLayout {
  return {} as WgpuPipelineLayout;
}

function makeDevice(): WgpuDevice {
  const writeBuffer = (
    buffer: WgpuBuffer,
    bufferOffset: number,
    data: unknown,
    dataOffset?: number,
    size?: number,
  ): void => {
    validateWriteBufferDestination(buffer, bufferOffset, data, dataOffset, size);
  };
  const writeTexture = (
    destination: WgpuTexelCopyTextureInfo,
    data: WgpuBufferSource,
    dataLayout: WgpuTexelCopyBufferLayout,
    size: WgpuExtent3D,
  ): void => {
    validateWriteTextureSourceAllocation(destination, data, dataLayout, size);
  };

  return {
    destroy: () => {},
    features: new Set(),
    limits: {
      maxBindGroups: 4,
      maxBufferSize: 268435456,
      maxTextureArrayLayers: 256,
      maxTextureDimension2D: 8192,
      maxTextureDimension3D: 2048,
      maxVertexBuffers: 8,
      minStorageBufferOffsetAlignment: 256,
      minUniformBufferOffsetAlignment: 256,
    },
    createBindGroup: () => makeBindGroup(),
    createBindGroupLayout: () => makeBindGroupLayout(),
    createBuffer: (descriptor: WgpuBufferDescriptor) => makeBuffer(descriptor),
    createCommandEncoder: () => makeCommandEncoder(),
    createPipelineLayout: () => makePipelineLayout(),
    createRenderPipeline: (descriptor: WgpuRenderPipelineDescriptor) => makePipeline(descriptor),
    createSampler: () => makeSampler(),
    createShaderModule: () => makeShaderModule(),
    createTexture: (descriptor: WgpuTextureDescriptor) => makeTexture(descriptor),
    queue: {
      copyExternalImageToTexture: () => {},
      submit: () => {},
      writeBuffer,
      writeTexture,
    },
  } as unknown as WgpuDevice;
}

// Mirror writeBuffer's synchronous BufferSource checks and the destination constraints that a real
// device reports through GPU validation. This mock backs unit paths in three WGPU packages, so the
// validation belongs at their shared fake-device boundary rather than in individual interaction tests.
function validateWriteBufferDestination(
  buffer: WgpuBuffer,
  bufferOffset: number,
  data: unknown,
  dataOffset = 0,
  size?: number,
): void {
  const isArrayBuffer = data instanceof ArrayBuffer;
  const isSharedArrayBuffer = typeof SharedArrayBuffer !== 'undefined' && data instanceof SharedArrayBuffer;
  const isView = ArrayBuffer.isView(data);
  if (!isArrayBuffer && !isSharedArrayBuffer && !isView) {
    throw new TypeError('GPUQueue.writeBuffer: data must be a BufferSource');
  }
  if (!Number.isSafeInteger(bufferOffset) || bufferOffset < 0 || bufferOffset % 4 !== 0) {
    throw new DOMException('GPUQueue.writeBuffer: bufferOffset must be a non-negative multiple of 4', 'OperationError');
  }
  if (
    !Number.isSafeInteger(dataOffset) ||
    dataOffset < 0 ||
    (size !== undefined && (!Number.isSafeInteger(size) || size < 0))
  ) {
    throw new DOMException('GPUQueue.writeBuffer: data range is invalid', 'OperationError');
  }

  const elementByteLength = isView && !(data instanceof DataView) ? getTypedArrayElementByteLength(data) : 1;
  const dataElementLength = data.byteLength / elementByteLength;
  const contentElementLength = size ?? dataElementLength - dataOffset;
  if (contentElementLength < 0 || dataOffset + contentElementLength > dataElementLength) {
    throw new DOMException('GPUQueue.writeBuffer: data range is out of bounds', 'OperationError');
  }

  const contentByteLength = contentElementLength * elementByteLength;
  if (contentByteLength % 4 !== 0) {
    throw new DOMException('GPUQueue.writeBuffer: content byte length must be a multiple of 4', 'OperationError');
  }
  if ((buffer.usage & WgpuBufferUsage.COPY_DST) === 0) {
    throw new Error('Fake GPU validation: GPUQueue.writeBuffer destination buffer must have COPY_DST usage');
  }
  if (bufferOffset + contentByteLength > buffer.size) {
    throw new Error('Fake GPU validation: GPUQueue.writeBuffer destination range exceeds the buffer size');
  }
}

function getTypedArrayElementByteLength(data: ArrayBufferView): number {
  return (data as ArrayBufferView & { readonly BYTES_PER_ELEMENT: number }).BYTES_PER_ELEMENT;
}

function getWriteTextureBytesPerTexel(format: WgpuTextureFormat): number | null {
  if (
    format === 'rgba8unorm' ||
    format === 'rgba8unorm-srgb' ||
    format === 'bgra8unorm' ||
    format === 'bgra8unorm-srgb'
  ) {
    return 4;
  }
  if (format === 'rgba32float') return 16;
  return null;
}

function normalizeGpuExtent3D(size: WgpuExtent3D): [number, number, number] {
  if (Symbol.iterator in Object(size)) {
    const values = Array.from(size as Iterable<number>);
    return [values[0] ?? 1, values[1] ?? 1, values[2] ?? 1];
  }
  const dictionary = size as WgpuExtent3DDict;
  return [dictionary.width, dictionary.height ?? 1, dictionary.depthOrArrayLayers ?? 1];
}

// writeTexture imports the caller's BufferSource synchronously. Model the exact source-allocation
// requirement for the uncompressed formats exercised through this reusable fake; block-compressed
// formats remain record-only until their block geometry is modeled deliberately.
function validateWriteTextureSourceAllocation(
  destination: WgpuTexelCopyTextureInfo,
  data: WgpuBufferSource,
  dataLayout: WgpuTexelCopyBufferLayout,
  size: WgpuExtent3D,
): void {
  const isArrayBuffer = data instanceof ArrayBuffer;
  const isSharedArrayBuffer = typeof SharedArrayBuffer !== 'undefined' && data instanceof SharedArrayBuffer;
  const isView = ArrayBuffer.isView(data);
  if (!isArrayBuffer && !isSharedArrayBuffer && !isView) {
    throw new TypeError('GPUQueue.writeTexture: data must be a BufferSource');
  }

  const bytesPerTexel = getWriteTextureBytesPerTexel(destination.texture.format);
  if (bytesPerTexel === null) return;
  const [width, height, depthOrArrayLayers] = normalizeGpuExtent3D(size);
  if (width === 0 || height === 0 || depthOrArrayLayers === 0) return;
  const bytesInLastRow = width * bytesPerTexel;
  const bytesPerRow = Math.max(bytesInLastRow, dataLayout.bytesPerRow ?? bytesInLastRow);
  const rowsPerImage = Math.max(height, dataLayout.rowsPerImage ?? height);
  const requiredByteLength =
    (dataLayout.offset ?? 0) +
    bytesPerRow * rowsPerImage * (depthOrArrayLayers - 1) +
    bytesPerRow * (height - 1) +
    bytesInLastRow;
  if (requiredByteLength > data.byteLength) {
    throw new DOMException(
      `GPUQueue.writeTexture: data byte length ${data.byteLength} is smaller than the ${requiredByteLength} bytes required by the copy`,
      'OperationError',
    );
  }
}

function makeAdapter(): WgpuAdapter {
  return {
    // A real GPUAdapter always exposes `.limits`; the forward-lit pipeline's device request reads
    // maxBindGroups off it. Report 8 (the common desktop cap) so the 5-group request path is exercised.
    limits: { maxBindGroups: 8, minUniformBufferOffsetAlignment: 256 },
    features: new Set(),
    requestDevice: () => Promise.resolve(makeDevice()),
  } as unknown as WgpuAdapter;
}

// Opens a screen pass over a fresh 800x600 test surface — the shape of an ordinary frame, in one line,
// for the many tests whose subject is what happens INSIDE a pass rather than the bracket itself.
export function beginWgpuScreenRenderPassForTest(
  state: WgpuRenderState,
  clear: Readonly<RenderTargetClear> = { color: [0, 0, 0, 0], depth: 1.0 },
  options: Readonly<WgpuScreenRenderTargetOptions & { antialias?: boolean }> = {},
): WgpuRenderPass {
  const screen = createWgpuScreenRenderTargetForTest(state, options);
  if (options.antialias === true) enableWgpuScreenRenderTargetAntialias(screen);
  return beginWgpuRenderPass(state, screen, clear);
}

// JSDOM does not decode image elements, so a bare <img> remains incomplete even when its layout
// width and height are assigned. Use this fixture when a test needs to exercise a successful external
// image upload; readiness-failure tests should keep constructing the incomplete element directly.
export function createReadyImageElementForTest(width = 1, height = 1): HTMLImageElement {
  const image = document.createElement('img');
  image.width = width;
  image.height = height;
  Object.defineProperties(image, {
    complete: { configurable: true, value: true },
    naturalHeight: { configurable: true, value: height },
    naturalWidth: { configurable: true, value: width },
  });
  return image;
}

export async function createWgpuRenderStateForTest(options: WgpuRenderStateOptions = {}): Promise<WgpuRenderState> {
  const canvas = document.createElement('canvas');
  canvas.width = 800;
  canvas.height = 600;
  const target = createTestWgpuSurface(canvas);
  const acquisition = await createWgpuAcquisition(_testWgpuBackend, target);
  if (acquisition === null) throw new Error('createWgpuRenderStateForTest: the mock adapter refused a device');
  return createWgpuRenderState(acquisition.device, { ..._testWgpuPipeline, format: acquisition.format, ...options });
}

// The screen half of the test rig. A state and a screen target are independent, so a test that only
// compiles shaders or uploads textures takes the state alone and never allocates a surface.
export function createWgpuScreenRenderTargetForTest(
  state: WgpuRenderState,
  options: Readonly<WgpuScreenRenderTargetOptions & { antialias?: boolean }> = {},
  width = 800,
  height = 600,
): WgpuScreenRenderTarget {
  const canvas = document.createElement('canvas');
  canvas.width = width;
  canvas.height = height;
  const target = createTestWgpuSurface(canvas);
  const screen = createWgpuScreenRenderTarget(_testWgpuBackend, state.device, target, {
    format: state.format,
    ...options,
  });
  if (options.antialias === true) enableWgpuScreenRenderTargetAntialias(screen);
  return screen;
}

const _testWgpuBackend = testWgpuHost;
const _testWgpuPipeline = {};

export function installWgpuMock(): void {
  const gpu: WgpuGpu = {
    getPreferredCanvasFormat: () => 'bgra8unorm' as WgpuTextureFormat,
    requestAdapter: () => Promise.resolve(makeAdapter()),
  } as unknown as WgpuGpu;

  // A shared (isolate:false) worker may reach this helper with no navigator present; defineProperty
  // on a missing navigator throws, so ensure one exists before attaching the mock GPU.
  if (globalThis.navigator == null) {
    Object.defineProperty(globalThis, 'navigator', { value: {}, configurable: true, writable: true });
  }
  Object.defineProperty(globalThis.navigator, 'gpu', {
    value: gpu,
    configurable: true,
    writable: true,
  });

  const origGetContext = HTMLCanvasElement.prototype.getContext;
  (HTMLCanvasElement.prototype as { getContext: unknown }).getContext = function (
    this: HTMLCanvasElement,
    contextId: string,
    options?: unknown,
  ) {
    if (contextId === 'webgpu') {
      // A canvas has ONE WebGPU context: getContext hands back the same object every call. Minting a new
      // one per call let a test configure a context nothing else would ever see.
      const existing = _mockCanvasContexts.get(this);
      if (existing !== undefined) return existing;
      const context = {
        configure: () => {},
        getCurrentTexture: () => makeTexture(),
        unconfigure: () => {},
      } as unknown as WgpuCanvasContext;
      _mockCanvasContexts.set(this, context);
      return context;
    }
    // eslint-disable-next-line @typescript-eslint/no-explicit-any
    return (origGetContext as any).call(this, contextId, options);
  };
}

const _mockCanvasContexts = new WeakMap<HTMLCanvasElement, WgpuCanvasContext>();
