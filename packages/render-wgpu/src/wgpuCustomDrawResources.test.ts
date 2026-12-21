import type {
  WgpuCustomDrawRecorder,
  WgpuCustomTextureDescriptor,
  WgpuBuffer,
  WgpuCustomBindGroup,
  WgpuCustomBindGroupLayout,
  WgpuCustomDrawRange,
  WgpuCustomIndexedDrawRange,
  WgpuCustomRenderPipelineDescriptor,
  WgpuCustomRenderTarget,
  WgpuRenderPassEncoder,
  WgpuRenderState,
  WgpuTexture,
  WgpuTextureFormat,
  WgpuTextureViewDimension,
} from './contract.render-wgpu-types.ts';
import {
  WgpuColorWrite,
  WgpuCustomBufferUsage,
  WgpuShaderStage,
  WgpuTextureUsage,
} from './contract.render-wgpu-types.ts';
import {
  appendWgpuBindGroupBuffer,
  appendWgpuBindGroupLayoutBuffer,
  appendWgpuBindGroupLayoutSampler,
  appendWgpuBindGroupLayoutTexture,
  appendWgpuBindGroupSampler,
  appendWgpuBindGroupTextureView,
  appendWgpuRenderPipelineBindGroupLayout,
  appendWgpuRenderPipelineVertexAttribute,
  appendWgpuRenderPipelineVertexBuffer,
  copyWgpuTextureToTexture,
  createWgpuAttachmentTexture,
  createWgpuBindGroup,
  createWgpuBindGroupDescriptor,
  createWgpuBindGroupLayout,
  createWgpuBindGroupLayoutDescriptor,
  createWgpuBuffer,
  createWgpuCustomDrawRenderPipeline,
  createWgpuCustomRenderTarget,
  createWgpuRenderPipelineDescriptor,
  createWgpuSampler,
  createWgpuSamplerDescriptor,
  createWgpuShaderModule,
  createWgpuTexture,
  createWgpuTextureDescriptor,
  createWgpuTextureView,
  drawWgpuCustom,
  drawWgpuCustomBatch,
  drawWgpuCustomIndexed,
  drawWgpuCustomIndexedBatch,
  drawWgpuCustomTriangles,
  explainWgpuCustomDrawBatch,
  explainWgpuCustomIndexedDrawBatch,
  explainWgpuImmediateData,
  explainWgpuSamplerLodBias,
  explainWgpuTexture,
  generateWgpuTextureMipmaps,
  readWgpuTexture,
  setWgpuCustomDrawBindGroup,
  setWgpuCustomDrawImmediates,
  setWgpuCustomDrawIndexBuffer,
  setWgpuCustomDrawPipeline,
  setWgpuCustomDrawBlendConstant,
  setWgpuCustomDrawScissorRect,
  setWgpuCustomDrawStencilReference,
  setWgpuCustomDrawVertexBuffer,
  setWgpuCustomDrawViewport,
  setWgpuRenderPipelineBlend,
  setWgpuRenderPipelineBlendComponents,
  setWgpuRenderPipelineColorWriteMask,
  setWgpuRenderPipelineDepth,
  setWgpuRenderPipelineImmediateSize,
  setWgpuRenderPipelinePrimitive,
  setWgpuRenderPipelineStencilFace,
  setWgpuRenderPipelineStencilMasks,
  setWgpuSamplerDescriptorAddressModes,
  setWgpuSamplerDescriptorFilters,
  setWgpuSamplerDescriptorLodBias,
  setWgpuSamplerDescriptorLodClamps,
  setWgpuSamplerDescriptorMaxAnisotropy,
  setWgpuTextureDescriptorDepthOrArrayLayers,
  setWgpuTextureDescriptorDimension,
  setWgpuTextureDescriptorFormat,
  setWgpuTextureDescriptorMipLevelCount,
  writeWgpuBuffer,
  writeWgpuTexture,
  createWgpuCustomDrawRecorder,
  createWgpuCustomDrawRecorderRenderPipeline,
  createWgpuCustomRenderTargetRecorder,
  drawWgpuCustomDrawRecorder,
  drawWgpuCustomDrawRecorderBatch,
  drawWgpuCustomDrawRecorderIndexed,
  drawWgpuCustomDrawRecorderIndexedBatch,
  drawWgpuCustomDrawRecorderTriangles,
  encodeWgpuCustomDrawRecorder,
  setWgpuCustomDrawRecorderBindGroup,
  setWgpuCustomDrawRecorderBlendConstant,
  setWgpuCustomDrawRecorderImmediates,
  setWgpuCustomDrawRecorderIndexBuffer,
  setWgpuCustomDrawRecorderPipeline,
  setWgpuCustomDrawRecorderScissorRect,
  setWgpuCustomDrawRecorderStencilReference,
  setWgpuCustomDrawRecorderVertexBuffer,
  setWgpuCustomDrawRecorderViewport,
} from './wgpuCustomDrawResources.ts';
import type { WgpuCustomDraw } from './wgpuRenderPass.ts';
import {
  beginWgpuCustomDraw,
  beginWgpuCustomRenderTargetDraw,
  beginWgpuRenderPass,
  endWgpuCustomDraw,
  endWgpuCustomRenderTargetDraw,
  endWgpuRenderPass,
  getWgpuCustomDrawPass,
} from './wgpuRenderPass.ts';
import { getWgpuRenderStateRuntime } from './wgpuRenderState.ts';
import { createWgpuRenderStateForTest, installWgpuMock } from './wgpuTestHelper.ts';
import { createWgpuTextureRenderTarget } from './wgpuTextureRenderTarget.ts';

beforeAll(() => {
  installWgpuMock();
});

function uniformLayout(state: WgpuRenderState, dynamic = false): WgpuCustomBindGroupLayout {
  const descriptor = createWgpuBindGroupLayoutDescriptor();
  appendWgpuBindGroupLayoutBuffer(descriptor, 0, WgpuShaderStage.VERTEX, false, dynamic);
  return createWgpuBindGroupLayout(state, descriptor)!;
}

function uniformGroup(
  state: WgpuRenderState,
  layout: WgpuCustomBindGroupLayout,
  buffer: WgpuBuffer,
): WgpuCustomBindGroup {
  const descriptor = createWgpuBindGroupDescriptor(layout);
  appendWgpuBindGroupBuffer(descriptor, 0, buffer, 0, 16);
  return createWgpuBindGroup(state, descriptor)!;
}

function quadDescriptor(state: WgpuRenderState, layout: WgpuCustomBindGroupLayout): WgpuCustomRenderPipelineDescriptor {
  const descriptor = createWgpuRenderPipelineDescriptor(createWgpuShaderModule(state, ''), 'vs', 'fs');
  appendWgpuRenderPipelineBindGroupLayout(descriptor, layout);
  appendWgpuRenderPipelineVertexBuffer(descriptor, 8, 'vertex');
  appendWgpuRenderPipelineVertexAttribute(descriptor, 'float32x2', 0, 0);
  return descriptor;
}

async function withDraw(check: (draw: WgpuCustomDraw, state: WgpuRenderState) => void): Promise<void> {
  const state = await createWgpuRenderStateForTest();
  const pass = beginWgpuRenderPass(state, createWgpuTextureRenderTarget(state, 32, 16));
  const draw = beginWgpuCustomDraw(state)!;
  check(draw, state);
  endWgpuCustomDraw(draw);
  endWgpuRenderPass(pass);
}

// A draw with a pipeline, its uniform group and a 48-byte vertex buffer bound: six vertices fit.
function bindQuad(draw: WgpuCustomDraw, state: WgpuRenderState): WgpuBuffer {
  const layout = uniformLayout(state);
  const uniform = createWgpuBuffer(state, 16, WgpuCustomBufferUsage.UNIFORM)!;
  const vertices = createWgpuBuffer(state, 48, WgpuCustomBufferUsage.VERTEX)!;
  const pipeline = createWgpuCustomDrawRenderPipeline(draw, quadDescriptor(state, layout))!;
  expect(setWgpuCustomDrawPipeline(draw, pipeline)).toBe(true);
  expect(setWgpuCustomDrawBindGroup(draw, 0, uniformGroup(state, layout, uniform), new Uint32Array())).toBe(true);
  expect(setWgpuCustomDrawVertexBuffer(draw, 0, vertices, 0)).toBe(true);
  return vertices;
}

// Records into a recorder created from one custom draw on a 32x16 texture target, then encodes it into a second
// draw on the same pass, spying on that pass's encoder. Returns whether the encode took the recording.
async function recordAndEncode(
  record: (recorder: WgpuCustomDrawRecorder, state: WgpuRenderState) => void,
  check: (pass: WgpuRenderPassEncoder) => void = () => {},
): Promise<boolean> {
  const state = await createWgpuRenderStateForTest();
  const pass = beginWgpuRenderPass(state, createWgpuTextureRenderTarget(state, 32, 16));
  const first = beginWgpuCustomDraw(state)!;
  const recorder = createWgpuCustomDrawRecorder(first)!;
  endWgpuCustomDraw(first);
  record(recorder, state);
  const draw = beginWgpuCustomDraw(state)!;
  const encoder = getWgpuRenderStateRuntime(state).renderPass!;
  for (const method of ['draw', 'drawIndexed', 'setBindGroup', 'setPipeline', 'setStencilReference'] as const) {
    vi.spyOn(encoder, method);
  }
  const encoded = encodeWgpuCustomDrawRecorder(draw, recorder);
  check(encoder);
  endWgpuCustomDraw(draw);
  endWgpuRenderPass(pass);
  return encoded;
}

// Records a pipeline, its uniform group and a 48-byte vertex buffer, like bindQuad; with `dynamic` the uniform
// binding is dynamic over a 768-byte buffer, so each draw can read it at offset 0, 256 or 512.
function recordQuad(recorder: WgpuCustomDrawRecorder, state: WgpuRenderState, dynamic = false): void {
  const layout = uniformLayout(state, dynamic);
  const uniform = createWgpuBuffer(state, dynamic ? 768 : 16, WgpuCustomBufferUsage.UNIFORM)!;
  const vertices = createWgpuBuffer(state, 48, WgpuCustomBufferUsage.VERTEX)!;
  const pipeline = createWgpuCustomDrawRecorderRenderPipeline(recorder, quadDescriptor(state, layout))!;
  const offsets = dynamic ? new Uint32Array([0]) : new Uint32Array();
  expect(setWgpuCustomDrawRecorderPipeline(recorder, pipeline)).toBe(true);
  expect(setWgpuCustomDrawRecorderBindGroup(recorder, 0, uniformGroup(state, layout, uniform), offsets)).toBe(true);
  expect(setWgpuCustomDrawRecorderVertexBuffer(recorder, 0, vertices, 0)).toBe(true);
}

describe('appendWgpuBindGroupBuffer', () => {
  it('appends a buffer range', () => {
    const state = { device: {} } as WgpuRenderState;
    const descriptor = createWgpuBindGroupDescriptor({} as WgpuCustomBindGroupLayout);
    const buffer = {} as WgpuBuffer;
    expect(appendWgpuBindGroupBuffer(descriptor, 2, buffer, 16, 32)).toBe(true);
    expect(descriptor.entries).toEqual([[2, { kind: 'buffer', buffer, offset: 16, size: 32 }]]);
    expect(state.device).toBeDefined();
  });
});

describe('appendWgpuBindGroupLayoutBuffer', () => {
  it('appends vertex and fragment bindings and refuses other stages', () => {
    const descriptor = createWgpuBindGroupLayoutDescriptor();
    const both = WgpuShaderStage.VERTEX | WgpuShaderStage.FRAGMENT;
    expect(appendWgpuBindGroupLayoutBuffer(descriptor, 0, both, true, false)).toBe(true);
    expect(appendWgpuBindGroupLayoutBuffer(descriptor, 1, WgpuShaderStage.COMPUTE, false, false)).toBe(false);
    expect(appendWgpuBindGroupLayoutBuffer(descriptor, 1, 0, false, false)).toBe(false);
    expect(descriptor.entries).toEqual([
      { binding: 0, kind: { kind: 'buffer', storage: true, dynamic: false }, visibility: both },
    ]);
  });
});

describe('appendWgpuBindGroupLayoutSampler', () => {
  it('appends a filtering or non-filtering sampler binding', () => {
    const descriptor = createWgpuBindGroupLayoutDescriptor();
    expect(appendWgpuBindGroupLayoutSampler(descriptor, 1, WgpuShaderStage.FRAGMENT, false)).toBe(true);
    expect(descriptor.entries[0].kind).toEqual({ kind: 'sampler', filtering: false });
  });
});

describe('appendWgpuBindGroupLayoutTexture', () => {
  it('refuses a one-dimensional view', () => {
    const descriptor = createWgpuBindGroupLayoutDescriptor();
    expect(appendWgpuBindGroupLayoutTexture(descriptor, 0, WgpuShaderStage.FRAGMENT, 'cube')).toBe(true);
    expect(appendWgpuBindGroupLayoutTexture(descriptor, 1, WgpuShaderStage.FRAGMENT, '1d')).toBe(false);
    expect(descriptor.entries).toHaveLength(1);
  });
});

describe('appendWgpuBindGroupSampler', () => {
  it('appends a sampler', () => {
    const descriptor = createWgpuBindGroupDescriptor({} as WgpuCustomBindGroupLayout);
    const sampler = {} as GPUSampler;
    expect(appendWgpuBindGroupSampler(descriptor, 1, sampler)).toBe(true);
    expect(descriptor.entries).toEqual([[1, { kind: 'sampler', sampler }]]);
  });
});

describe('appendWgpuBindGroupTextureView', () => {
  it('appends a texture view', () => {
    const descriptor = createWgpuBindGroupDescriptor({} as WgpuCustomBindGroupLayout);
    const view = {} as GPUTextureView;
    expect(appendWgpuBindGroupTextureView(descriptor, 3, view)).toBe(true);
    expect(descriptor.entries).toEqual([[3, { kind: 'texture-view', view }]]);
  });
});

describe('appendWgpuRenderPipelineBindGroupLayout', () => {
  it('appends at the next group index', async () => {
    const state = await createWgpuRenderStateForTest();
    const layout = uniformLayout(state);
    const descriptor = createWgpuRenderPipelineDescriptor(createWgpuShaderModule(state, ''), 'vs', 'fs');
    expect(appendWgpuRenderPipelineBindGroupLayout(descriptor, layout)).toBe(true);
    expect(descriptor.bindGroupLayouts).toEqual([layout]);
  });
});

describe('appendWgpuRenderPipelineVertexAttribute', () => {
  it('needs a vertex buffer and keeps attributes inside a strided buffer', async () => {
    const state = await createWgpuRenderStateForTest();
    const descriptor = createWgpuRenderPipelineDescriptor(createWgpuShaderModule(state, ''), 'vs', 'fs');
    expect(appendWgpuRenderPipelineVertexAttribute(descriptor, 'float32x2', 0, 0)).toBe(false);
    appendWgpuRenderPipelineVertexBuffer(descriptor, 8, 'vertex');
    expect(appendWgpuRenderPipelineVertexAttribute(descriptor, 'float32x2', 4, 0)).toBe(false);
    expect(appendWgpuRenderPipelineVertexAttribute(descriptor, 'float32x2', 0, 0)).toBe(true);
    appendWgpuRenderPipelineVertexBuffer(descriptor, 0, 'instance');
    expect(appendWgpuRenderPipelineVertexAttribute(descriptor, 'float32x2', 64, 1)).toBe(true);
  });

  it('refuses an offset off the smaller of 4 and the format size', async () => {
    const state = await createWgpuRenderStateForTest();
    const descriptor = createWgpuRenderPipelineDescriptor(createWgpuShaderModule(state, ''), 'vs', 'fs');
    appendWgpuRenderPipelineVertexBuffer(descriptor, 20, 'vertex');
    expect(appendWgpuRenderPipelineVertexAttribute(descriptor, 'sint8', 7, 0)).toBe(true);
    expect(appendWgpuRenderPipelineVertexAttribute(descriptor, 'unorm8x2', 4, 1)).toBe(true);
    expect(appendWgpuRenderPipelineVertexAttribute(descriptor, 'sint16', 1, 2)).toBe(false);
    expect(appendWgpuRenderPipelineVertexAttribute(descriptor, 'uint16x2', 2, 2)).toBe(false);
    expect(appendWgpuRenderPipelineVertexAttribute(descriptor, 'float16x4', 6, 2)).toBe(false);
    expect(appendWgpuRenderPipelineVertexAttribute(descriptor, 'float16x4', 12, 2)).toBe(true);
    expect(descriptor.vertexBuffers[0].attributes.map((attribute) => attribute.format)).toEqual([
      'sint8',
      'unorm8x2',
      'float16x4',
    ]);
  });
});

describe('appendWgpuRenderPipelineVertexBuffer', () => {
  it('appends an empty layout at the next slot', async () => {
    const state = await createWgpuRenderStateForTest();
    const descriptor = createWgpuRenderPipelineDescriptor(createWgpuShaderModule(state, ''), 'vs', 'fs');
    expect(appendWgpuRenderPipelineVertexBuffer(descriptor, 12, 'instance')).toBe(true);
    expect(descriptor.vertexBuffers).toEqual([{ attributes: [], stepMode: 'instance', stride: 12 }]);
  });
});

describe('copyWgpuTextureToTexture', () => {
  it('copies a region into another texture level and submits it', async () => {
    const state = await createWgpuRenderStateForTest();
    const source = rgbaTexture(state, 1);
    const destination = rgbaTexture(state, 2);
    const encoder = state.device.createCommandEncoder();
    vi.spyOn(state.device, 'createCommandEncoder').mockReturnValue(encoder);
    const copy = vi.spyOn(encoder, 'copyTextureToTexture');
    const submit = vi.spyOn(state.device.queue, 'submit');
    expect(copyWgpuTextureToTexture(state, source, 0, 2, 3, 0, destination, 1, 1, 1, 0, 3, 2, 1)).toBe(true);
    expect(copy.mock.lastCall).toEqual([
      { mipLevel: 0, origin: { x: 2, y: 3, z: 0 }, texture: source },
      { mipLevel: 1, origin: { x: 1, y: 1, z: 0 }, texture: destination },
      { depthOrArrayLayers: 1, height: 2, width: 3 },
    ]);
    expect(submit).toHaveBeenCalledTimes(1);
  });

  it('refuses mismatched, out-of-level and overlapping copies', async () => {
    const state = await createWgpuRenderStateForTest();
    const source = rgbaTexture(state, 1);
    const destination = rgbaTexture(state, 2);
    const copy = (from: WgpuTexture, to: WgpuTexture, mip: number, x: number, width: number): boolean =>
      copyWgpuTextureToTexture(state, from, 0, 0, 0, 0, to, mip, x, 0, 0, width, 4, 1);
    expect(copy(source, destination, 1, 1, 4)).toBe(false);
    expect(copy(source, destination, 0, 0, 0)).toBe(false);
    expect(copy(source, source, 0, 2, 4)).toBe(false);
    const other = createWgpuAttachmentTexture(state, 8, 8, 'rg8unorm', 1)!;
    expect(copy(source, other, 0, 0, 4)).toBe(false);
  });

  it('copies a 2x2 and a 1x1 compressed level as one physical whole block', async () => {
    const state = await stateWithCompression('bc');
    const source = bc1Texture(state, 4);
    const destination = bc1Texture(state, 4);
    const encoder = state.device.createCommandEncoder();
    vi.spyOn(state.device, 'createCommandEncoder').mockReturnValue(encoder);
    const copy = vi.spyOn(encoder, 'copyTextureToTexture');
    expect(copyWgpuTextureToTexture(state, source, 2, 0, 0, 0, destination, 2, 0, 0, 0, 2, 2, 1)).toBe(true);
    expect(copy.mock.lastCall?.[2]).toEqual({ depthOrArrayLayers: 1, height: 4, width: 4 });
    expect(copyWgpuTextureToTexture(state, source, 3, 0, 0, 0, destination, 3, 0, 0, 0, 1, 1, 1)).toBe(true);
    expect(copy.mock.lastCall?.[2]).toEqual({ depthOrArrayLayers: 1, height: 4, width: 4 });
    // Short of whole blocks inside a level of whole blocks, or at the edge on one side only, is refused.
    expect(copyWgpuTextureToTexture(state, source, 1, 0, 0, 0, destination, 1, 0, 0, 0, 2, 2, 1)).toBe(false);
    expect(copyWgpuTextureToTexture(state, source, 2, 0, 0, 0, destination, 1, 0, 0, 0, 2, 2, 1)).toBe(false);
    expect(copy).toHaveBeenCalledTimes(2);
  });
});

describe('createWgpuAttachmentTexture', () => {
  it('creates single and multisampled color and depth-stencil attachments', async () => {
    const state = await createWgpuRenderStateForTest();
    const color = createWgpuAttachmentTexture(state, 8, 4, 'rgba8unorm', 1)!;
    expect([color.width, color.height, color.sampleCount]).toEqual([8, 4, 1]);
    expect(color.usage).toBe(
      WgpuTextureUsage.RENDER_ATTACHMENT | WgpuTextureUsage.TEXTURE_BINDING | WgpuTextureUsage.COPY_SRC,
    );
    expect(createWgpuAttachmentTexture(state, 8, 4, 'rgba8unorm', 4)!.usage).toBe(WgpuTextureUsage.RENDER_ATTACHMENT);
    const depth = createWgpuAttachmentTexture(state, 8, 4, 'depth24plus-stencil8', 1)!;
    expect(depth.usage).toBe(WgpuTextureUsage.RENDER_ATTACHMENT | WgpuTextureUsage.TEXTURE_BINDING);
  });

  it('refuses extents, sample counts and formats it cannot attach', async () => {
    const state = await createWgpuRenderStateForTest();
    expect(createWgpuAttachmentTexture(state, 0, 4, 'rgba8unorm', 1)).toBeNull();
    expect(createWgpuAttachmentTexture(state, 2 ** 20, 4, 'rgba8unorm', 1)).toBeNull();
    expect(createWgpuAttachmentTexture(state, 8, 4, 'rgba8unorm', 2)).toBeNull();
    expect(createWgpuAttachmentTexture(state, 8, 4, 'bc1-rgba-unorm', 1)).toBeNull();
  });
});

describe('createWgpuBindGroup', () => {
  it('needs every binding once with a buffer of the binding use and a range inside it', async () => {
    const state = await createWgpuRenderStateForTest();
    const layout = uniformLayout(state);
    const uniform = createWgpuBuffer(state, 16, WgpuCustomBufferUsage.UNIFORM)!;
    const vertex = createWgpuBuffer(state, 16, WgpuCustomBufferUsage.VERTEX)!;
    const descriptor = createWgpuBindGroupDescriptor(layout);
    expect(createWgpuBindGroup(state, descriptor)).toBeNull();
    appendWgpuBindGroupBuffer(descriptor, 0, uniform, 0, 0);
    const group = createWgpuBindGroup(state, descriptor)!;
    expect(group.layout).toBe(layout);
    for (const [buffer, offset, size] of [
      [vertex, 0, 16],
      [uniform, 0, 32],
      [uniform, 16, 0],
    ] as const) {
      const bad = createWgpuBindGroupDescriptor(layout);
      appendWgpuBindGroupBuffer(bad, 0, buffer, offset, size);
      expect(createWgpuBindGroup(state, bad)).toBeNull();
    }
  });

  it('refuses a layout from another device', async () => {
    const state = await createWgpuRenderStateForTest();
    const other = await createWgpuRenderStateForTest();
    const descriptor = createWgpuBindGroupDescriptor(uniformLayout(other));
    appendWgpuBindGroupBuffer(descriptor, 0, createWgpuBuffer(state, 16, WgpuCustomBufferUsage.UNIFORM)!, 0, 16);
    expect(createWgpuBindGroup(state, descriptor)).toBeNull();
  });
});

describe('createWgpuBindGroupDescriptor', () => {
  it('starts empty for its layout', () => {
    const layout = {} as WgpuCustomBindGroupLayout;
    expect(createWgpuBindGroupDescriptor(layout)).toEqual({ entries: [], layout });
  });
});

describe('createWgpuBindGroupLayout', () => {
  it('refuses a duplicate binding and maps each kind to its native entry', async () => {
    const state = await createWgpuRenderStateForTest();
    const create = vi.spyOn(state.device, 'createBindGroupLayout');
    const descriptor = createWgpuBindGroupLayoutDescriptor();
    appendWgpuBindGroupLayoutBuffer(descriptor, 0, WgpuShaderStage.VERTEX, true, true);
    appendWgpuBindGroupLayoutTexture(descriptor, 1, WgpuShaderStage.FRAGMENT, '2d-array');
    appendWgpuBindGroupLayoutSampler(descriptor, 2, WgpuShaderStage.FRAGMENT, false);
    expect(createWgpuBindGroupLayout(state, descriptor)).not.toBeNull();
    expect(create).toHaveBeenLastCalledWith({
      entries: [
        { binding: 0, visibility: 1, buffer: { type: 'read-only-storage', hasDynamicOffset: true } },
        { binding: 1, visibility: 2, texture: { sampleType: 'float', viewDimension: '2d-array', multisampled: false } },
        { binding: 2, visibility: 2, sampler: { type: 'non-filtering' } },
      ],
    });
    appendWgpuBindGroupLayoutSampler(descriptor, 2, WgpuShaderStage.FRAGMENT, true);
    expect(createWgpuBindGroupLayout(state, descriptor)).toBeNull();
  });
});

describe('createWgpuBindGroupLayoutDescriptor', () => {
  it('starts empty', () => {
    expect(createWgpuBindGroupLayoutDescriptor()).toEqual({ entries: [] });
  });
});

describe('createWgpuBuffer', () => {
  it('creates writable buffers of the requested uses and refuses bad sizes or uses', async () => {
    const state = await createWgpuRenderStateForTest();
    const buffer = createWgpuBuffer(state, 64, WgpuCustomBufferUsage.VERTEX | WgpuCustomBufferUsage.INDEX)!;
    expect(buffer.size).toBe(64);
    expect(buffer.usage).toBe(0x0008 | 0x0020 | 0x0010);
    expect(createWgpuBuffer(state, 16, 0)).toBeNull();
    expect(createWgpuBuffer(state, 16, 16)).toBeNull();
    expect(createWgpuBuffer(state, 6, 1)).toBeNull();
    expect(createWgpuBuffer(state, 0, 1)).toBeNull();
    expect(createWgpuBuffer(state, 2 ** 40, 1)).toBeNull();
  });
});

describe('createWgpuCustomDrawRecorder', () => {
  it("checks commands against the draw's target and refuses an ended draw", async () => {
    await withDraw((draw) => {
      const recorder = createWgpuCustomDrawRecorder(draw)!;
      expect(recorder.target).toMatchObject({ height: 16, width: 32 });
      expect(setWgpuCustomDrawRecorderScissorRect(recorder, 0, 0, 32, 16)).toBe(true);
      expect(setWgpuCustomDrawRecorderScissorRect(recorder, 0, 0, 33, 16)).toBe(false);
      endWgpuCustomDraw(draw);
      expect(createWgpuCustomDrawRecorder(draw)).toBeNull();
    });
  });
});

describe('createWgpuCustomDrawRecorderRenderPipeline', () => {
  it("matches the recorder's target and refuses a layout from another device", async () => {
    await withDraw((draw, state) => {
      const recorder = createWgpuCustomDrawRecorder(draw)!;
      const layout = uniformLayout(state);
      const pipeline = createWgpuCustomDrawRecorderRenderPipeline(recorder, quadDescriptor(state, layout))!;
      expect(pipeline.shape).toMatchObject({ colorFormat: recorder.target.colorFormat, clipped: false });
      const foreign = { ...layout, device: {} } as WgpuCustomBindGroupLayout;
      expect(createWgpuCustomDrawRecorderRenderPipeline(recorder, quadDescriptor(state, foreign))).toBeNull();
    });
  });
});

describe('createWgpuCustomDrawRenderPipeline', () => {
  it('builds for the draw target and clip, and refuses a foreign layout or an ended draw', async () => {
    const other = await createWgpuRenderStateForTest();
    await withDraw((draw, state) => {
      const create = vi.spyOn(state.device, 'createRenderPipeline');
      const pipeline = createWgpuCustomDrawRenderPipeline(draw, quadDescriptor(state, uniformLayout(state)))!;
      expect(pipeline.shape.clipped).toBe(false);
      expect(create.mock.lastCall![0].depthStencil!.stencilFront).toEqual({ compare: 'always' });
      expect(create.mock.lastCall![0].vertex.buffers).toEqual([
        { arrayStride: 8, stepMode: 'vertex', attributes: [{ format: 'float32x2', offset: 0, shaderLocation: 0 }] },
      ]);
      expect(createWgpuCustomDrawRenderPipeline(draw, quadDescriptor(state, uniformLayout(other)))).toBeNull();
    });
    const state = await createWgpuRenderStateForTest();
    const pass = beginWgpuRenderPass(state, createWgpuTextureRenderTarget(state, 8, 8));
    const draw = beginWgpuCustomDraw(state)!;
    endWgpuCustomDraw(draw);
    expect(createWgpuCustomDrawRenderPipeline(draw, quadDescriptor(state, uniformLayout(state)))).toBeNull();
    endWgpuRenderPass(pass);
  });
});

describe('createWgpuCustomRenderTarget', () => {
  it('describes matching attachments', async () => {
    const state = await createWgpuRenderStateForTest();
    const color = createWgpuAttachmentTexture(state, 8, 4, 'rgba8unorm', 4)!;
    const depth = createWgpuAttachmentTexture(state, 8, 4, 'depth24plus-stencil8', 4)!;
    const resolve = createWgpuAttachmentTexture(state, 8, 4, 'rgba8unorm', 1)!;
    const target = createWgpuCustomRenderTarget(state, color, depth, resolve)!;
    expect(target.resolveView).not.toBeNull();
    expect(target.target).toEqual({
      callerOwned: true,
      colorFormat: 'rgba8unorm',
      depthStencilFormat: 'depth24plus-stencil8',
      height: 4,
      sampleCount: 4,
      stencilReference: 0,
      width: 8,
    });
  });

  it('refuses mismatched attachments', async () => {
    const state = await createWgpuRenderStateForTest();
    const make = (format: WgpuTextureFormat, width: number, samples: number) =>
      createWgpuAttachmentTexture(state, width, 4, format, samples)!;
    const color = make('rgba8unorm', 8, 1);
    const color4 = make('rgba8unorm', 8, 4);
    const depth1 = make('depth24plus-stencil8', 8, 1);
    const depth4 = make('depth24plus-stencil8', 8, 4);
    for (const [c, d, r] of [
      [color, depth4, null],
      [color, make('depth24plus-stencil8', 16, 1), null],
      [depth1, color, null],
      [color, make('rgba8unorm', 8, 1), null],
      [color4, depth4, null],
      [color4, depth4, make('bgra8unorm', 8, 1)],
      [color4, depth4, color4],
      [color, depth1, make('rgba8unorm', 8, 1)],
    ] as const) {
      expect(createWgpuCustomRenderTarget(state, c, d, r)).toBeNull();
    }
  });
});

describe('createWgpuCustomRenderTargetRecorder', () => {
  it('records for a caller target and encodes into a draw on it', async () => {
    const state = await createWgpuRenderStateForTest();
    const target = stencilTarget(state);
    const recorder = createWgpuCustomRenderTargetRecorder(state, target)!;
    expect(recorder.target.callerOwned).toBe(true);
    expect(setWgpuCustomDrawRecorderStencilReference(recorder, 5)).toBe(true);
    const draw = beginWgpuCustomRenderTargetDraw(state, target)!;
    const set = vi.spyOn(draw.encoder!, 'setStencilReference');
    expect(encodeWgpuCustomDrawRecorder(draw, recorder)).toBe(true);
    expect(set.mock.calls).toEqual([[5]]);
    endWgpuCustomRenderTargetDraw(draw);
    expect(createWgpuCustomRenderTargetRecorder(state, { ...target, device: {} } as WgpuCustomRenderTarget)).toBeNull();
  });
});

describe('createWgpuRenderPipelineDescriptor', () => {
  it('starts from an unblended untested triangle list', async () => {
    const state = await createWgpuRenderStateForTest();
    const module = createWgpuShaderModule(state, '');
    expect(createWgpuRenderPipelineDescriptor(module, 'vs', 'fs')).toEqual({
      bindGroupLayouts: [],
      blend: null,
      colorWriteMask: WgpuColorWrite.ALL,
      cullMode: 'none',
      depthCompare: 'always',
      depthWrite: false,
      fragmentEntry: 'fs',
      frontFace: 'ccw',
      immediateSize: 0,
      module,
      stencil: null,
      topology: 'triangle-list',
      vertexBuffers: [],
      vertexEntry: 'vs',
    });
  });
});

describe('createWgpuSampler', () => {
  it('passes every field of the descriptor to the device', async () => {
    const state = await createWgpuRenderStateForTest();
    const create = vi.spyOn(state.device, 'createSampler');
    const descriptor = createWgpuSamplerDescriptor('linear', 'mirror-repeat');
    setWgpuSamplerDescriptorAddressModes(descriptor, 'clamp-to-edge', 'repeat', 'mirror-repeat');
    setWgpuSamplerDescriptorMaxAnisotropy(descriptor, 8);
    expect(createWgpuSampler(state, descriptor)).not.toBeNull();
    expect(create).toHaveBeenLastCalledWith({ ...descriptor });
  });

  it('refuses anisotropy without every filter linear', async () => {
    const state = await createWgpuRenderStateForTest();
    const descriptor = createWgpuSamplerDescriptor('linear', 'repeat');
    setWgpuSamplerDescriptorMaxAnisotropy(descriptor, 4);
    setWgpuSamplerDescriptorFilters(descriptor, 'linear', 'linear', 'nearest');
    expect(createWgpuSampler(state, descriptor)).toBeNull();
  });
});

describe('createWgpuSamplerDescriptor', () => {
  it('filters every stage and addresses every axis alike', () => {
    expect(createWgpuSamplerDescriptor('linear', 'repeat')).toEqual({
      addressModeU: 'repeat',
      addressModeV: 'repeat',
      addressModeW: 'repeat',
      lodMaxClamp: 32,
      lodMinClamp: 0,
      magFilter: 'linear',
      maxAnisotropy: 1,
      minFilter: 'linear',
      mipmapFilter: 'linear',
    });
  });
});

describe('createWgpuShaderModule', () => {
  it('passes the WGSL to the device', async () => {
    const state = await createWgpuRenderStateForTest();
    const create = vi.spyOn(state.device, 'createShaderModule');
    createWgpuShaderModule(state, '@fragment fn fs() {}');
    expect(create).toHaveBeenLastCalledWith({ code: '@fragment fn fs() {}' });
  });
});

describe('createWgpuTexture', () => {
  it('creates layered, cube and volume textures with their chains', async () => {
    const state = await createWgpuRenderStateForTest();
    const cube = createWgpuTexture(state, textureDescriptor('cube', 6, 0, 'rgba8unorm'))!;
    expect(cube.depthOrArrayLayers).toBe(6);
    expect(cube.mipLevelCount).toBe(4);
    expect(cube.usage & WgpuTextureUsage.RENDER_ATTACHMENT).not.toBe(0);
    const volume = createWgpuTexture(state, textureDescriptor('3d', 4, 0, 'rgba8unorm'))!;
    expect(volume.dimension).toBe('3d');
    expect(volume.mipLevelCount).toBe(4);
    expect(volume.usage & WgpuTextureUsage.RENDER_ATTACHMENT).toBe(0);
    expect(createWgpuTexture(state, textureDescriptor('2d', 1, 1, null))!.format).toBe(state.format);
  });

  it('refuses an inconsistent layer count or a chain longer than the full one', async () => {
    const state = await createWgpuRenderStateForTest();
    expect(createWgpuTexture(state, textureDescriptor('cube', 5, 1, 'rgba8unorm'))).toBeNull();
    expect(createWgpuTexture(state, textureDescriptor('cube-array', 9, 1, 'rgba8unorm'))).toBeNull();
    expect(createWgpuTexture(state, textureDescriptor('2d', 2, 1, 'rgba8unorm'))).toBeNull();
    expect(createWgpuTexture(state, textureDescriptor('cube', 6, 5, 'rgba8unorm'))).toBeNull();
    expect(createWgpuTexture(state, textureDescriptor('cube', 6, 4, 'rgba8unorm'))).not.toBeNull();
  });
});

describe('createWgpuTextureDescriptor', () => {
  it('describes a one-level, one-layer 2D texture in the state format', () => {
    expect(createWgpuTextureDescriptor(8, 4)).toEqual({
      depthOrArrayLayers: 1,
      dimension: '2d',
      format: null,
      height: 4,
      mipLevelCount: 1,
      width: 8,
    });
    expect(createWgpuTextureDescriptor(0, 4)).toBeNull();
    expect(createWgpuTextureDescriptor(8, 0)).toBeNull();
  });
});

describe('createWgpuTextureView', () => {
  it('views a level and layer range of a compatible dimension', async () => {
    const state = await createWgpuRenderStateForTest();
    const cube = state.device.createTexture({
      size: [4, 4, 6],
      format: 'rgba8unorm',
      mipLevelCount: 3,
      usage: 0x04,
    }) as WgpuTexture;
    expect(createWgpuTextureView(state, cube, 'cube', 0, 0, 0, 0)).not.toBeNull();
    expect(createWgpuTextureView(state, cube, '2d', 2, 1, 5, 1)).not.toBeNull();
    expect(createWgpuTextureView(state, cube, '2d', 0, 0, 0, 0)).toBeNull();
    expect(createWgpuTextureView(state, cube, '2d', 3, 1, 0, 1)).toBeNull();
    expect(createWgpuTextureView(state, cube, '2d', 0, 1, 6, 1)).toBeNull();
    expect(createWgpuTextureView(state, cube, '3d', 0, 0, 0, 0)).toBeNull();
    expect(createWgpuTextureView(state, cube, '1d', 0, 0, 0, 1)).toBeNull();
  });
});

describe('drawWgpuCustom', () => {
  it('draws only once the pipeline, group and vertex buffers cover it', async () => {
    await withDraw((draw, state) => {
      expect(drawWgpuCustom(draw, 6, 1, 0, 0)).toBe(false);
      bindQuad(draw, state);
      const encode = vi.spyOn(getWgpuRenderStateRuntime(state).renderPass!, 'draw');
      expect(drawWgpuCustom(draw, 7, 1, 0, 0)).toBe(false);
      expect(drawWgpuCustom(draw, 6, 1, 0, 0)).toBe(true);
      expect(encode).toHaveBeenCalledTimes(1);
      expect(encode).toHaveBeenLastCalledWith(6, 1, 0, 0);
    });
  });

  it('needs the validated state again after the raw pass is lent', async () => {
    await withDraw((draw, state) => {
      bindQuad(draw, state);
      getWgpuCustomDrawPass(draw);
      expect(drawWgpuCustom(draw, 6, 1, 0, 0)).toBe(false);
    });
  });
});

describe('drawWgpuCustomBatch', () => {
  it("draws every range, rebinding the dynamic group at each range's offsets", async () => {
    await withDraw((draw, state) => {
      bindDynamicQuad(draw, state);
      const pass = getWgpuRenderStateRuntime(state).renderPass!;
      const encode = vi.spyOn(pass, 'draw');
      const rebind = vi.spyOn(pass, 'setBindGroup');
      expect(drawWgpuCustomBatch(draw, drawRanges([6, 3, 6]), new Uint32Array([0, 256, 512]))).toBe(true);
      expect(encode.mock.calls).toEqual([
        [6, 1, 0, 0],
        [3, 1, 0, 0],
        [6, 1, 0, 0],
      ]);
      expect(rebind.mock.calls.map((call) => [call[0], [...(call[2] as Uint32Array)]])).toEqual([
        [0, [0]],
        [0, [256]],
        [0, [512]],
      ]);
      expect(drawWgpuCustomBatch(draw, [], new Uint32Array())).toBe(true);
      expect(drawWgpuCustomBatch(draw, drawRanges([6, 6]), new Uint32Array())).toBe(true);
    });
  });

  it('refuses the whole batch for any refused range or offset', async () => {
    await withDraw((draw, state) => {
      expect(drawWgpuCustomBatch(draw, drawRanges([3]), new Uint32Array())).toBe(false);
      bindDynamicQuad(draw, state);
      const encode = vi.spyOn(getWgpuRenderStateRuntime(state).renderPass!, 'draw');
      expect(drawWgpuCustomBatch(draw, drawRanges([6, 7]), new Uint32Array([0, 0]))).toBe(false);
      expect(drawWgpuCustomBatch(draw, drawRanges([6, 3]), new Uint32Array([0]))).toBe(false);
      expect(drawWgpuCustomBatch(draw, drawRanges([6, 3]), new Uint32Array([0, 4]))).toBe(false);
      expect(drawWgpuCustomBatch(draw, drawRanges([6, 3]), new Uint32Array([0, 768]))).toBe(false);
      expect(encode).not.toHaveBeenCalled();
    });
  });
});

describe('drawWgpuCustomDrawRecorder', () => {
  it('records only draws the recorded state covers and draws them when encoded', async () => {
    const encoded = await recordAndEncode(
      (recorder, state) => {
        expect(drawWgpuCustomDrawRecorder(recorder, 6, 1, 0, 0)).toBe(false);
        recordQuad(recorder, state);
        expect(drawWgpuCustomDrawRecorder(recorder, 7, 1, 0, 0)).toBe(false);
        expect(drawWgpuCustomDrawRecorder(recorder, 6, 1, 0, 0)).toBe(true);
      },
      (pass) => expect(vi.mocked(pass.draw).mock.calls).toEqual([[6, 1, 0, 0]]),
    );
    expect(encoded).toBe(true);
  });
});

describe('drawWgpuCustomDrawRecorderBatch', () => {
  it("records every range, rebinding the dynamic group at each range's offsets", async () => {
    await recordAndEncode(
      (recorder, state) => {
        recordQuad(recorder, state, true);
        expect(drawWgpuCustomDrawRecorderBatch(recorder, drawRanges([6, 7]), new Uint32Array([0, 0]))).toBe(false);
        expect(drawWgpuCustomDrawRecorderBatch(recorder, drawRanges([6, 3]), new Uint32Array([0]))).toBe(false);
        expect(drawWgpuCustomDrawRecorderBatch(recorder, drawRanges([6, 3]), new Uint32Array([0, 256]))).toBe(true);
      },
      (pass) => {
        expect(vi.mocked(pass.draw).mock.calls).toEqual([
          [6, 1, 0, 0],
          [3, 1, 0, 0],
        ]);
        // The bind group recorded with its own offset, then one rebind per range.
        expect(vi.mocked(pass.setBindGroup).mock.calls.map((call) => [...(call[2] as Uint32Array)])).toEqual([
          [0],
          [0],
          [256],
        ]);
      },
    );
  });
});

describe('drawWgpuCustomDrawRecorderIndexed', () => {
  it('needs an index buffer that holds every index read', async () => {
    await recordAndEncode(
      (recorder, state) => {
        recordQuad(recorder, state);
        const indices = createWgpuBuffer(state, 12, WgpuCustomBufferUsage.INDEX)!;
        expect(drawWgpuCustomDrawRecorderIndexed(recorder, 6, 1, 0, 0, 0)).toBe(false);
        expect(setWgpuCustomDrawRecorderIndexBuffer(recorder, indices, 'uint16', 0)).toBe(true);
        expect(drawWgpuCustomDrawRecorderIndexed(recorder, 7, 1, 0, 0, 0)).toBe(false);
        expect(drawWgpuCustomDrawRecorderIndexed(recorder, 6, 1, 0, -1, 0)).toBe(true);
      },
      (pass) => expect(vi.mocked(pass.drawIndexed).mock.calls).toEqual([[6, 1, 0, -1, 0]]),
    );
  });
});

describe('drawWgpuCustomDrawRecorderIndexedBatch', () => {
  it('records each index range checked against the bound index buffer', async () => {
    await recordAndEncode(
      (recorder, state) => {
        recordQuad(recorder, state, true);
        const indices = createWgpuBuffer(state, 12, WgpuCustomBufferUsage.INDEX)!;
        expect(drawWgpuCustomDrawRecorderIndexedBatch(recorder, indexedRanges([3]), new Uint32Array())).toBe(false);
        expect(setWgpuCustomDrawRecorderIndexBuffer(recorder, indices, 'uint32', 0)).toBe(true);
        const ranges = indexedRanges([3, 4]);
        expect(drawWgpuCustomDrawRecorderIndexedBatch(recorder, ranges, new Uint32Array([0, 256]))).toBe(false);
        expect(drawWgpuCustomDrawRecorderIndexedBatch(recorder, indexedRanges([3, 3]), new Uint32Array())).toBe(true);
      },
      (pass) => expect(pass.drawIndexed).toHaveBeenCalledTimes(2),
    );
  });
});

describe('drawWgpuCustomDrawRecorderTriangles', () => {
  it('records a multiple of three vertices and replaces the bound pipeline', async () => {
    await recordAndEncode(
      (recorder, state) => {
        recordQuad(recorder, state);
        expect(drawWgpuCustomDrawRecorderTriangles(recorder, '', 4)).toBe(false);
        expect(drawWgpuCustomDrawRecorderTriangles(recorder, '', 3)).toBe(true);
        expect(drawWgpuCustomDrawRecorder(recorder, 6, 1, 0, 0)).toBe(false);
      },
      (pass) => {
        expect(vi.mocked(pass.draw).mock.calls).toEqual([[3, 1, 0, 0]]);
        expect(pass.setPipeline).toHaveBeenCalledTimes(2);
      },
    );
  });
});

describe('drawWgpuCustomIndexed', () => {
  it('needs an index buffer that holds every index read', async () => {
    await withDraw((draw, state) => {
      const vertices = bindQuad(draw, state);
      const indices = createWgpuBuffer(state, 12, WgpuCustomBufferUsage.INDEX)!;
      expect(drawWgpuCustomIndexed(draw, 6, 1, 0, 0, 0)).toBe(false);
      expect(setWgpuCustomDrawIndexBuffer(draw, vertices, 'uint16', 0)).toBe(false);
      expect(setWgpuCustomDrawIndexBuffer(draw, indices, 'uint16', 0)).toBe(true);
      expect(drawWgpuCustomIndexed(draw, 7, 1, 0, 0, 0)).toBe(false);
      expect(drawWgpuCustomIndexed(draw, 6, 1, 0, 0, 0)).toBe(true);
    });
  });
});

describe('drawWgpuCustomIndexedBatch', () => {
  it('checks each index range against the bound index buffer', async () => {
    await withDraw((draw, state) => {
      bindDynamicQuad(draw, state);
      const ranges = indexedRanges([3, 3]);
      expect(drawWgpuCustomIndexedBatch(draw, ranges, new Uint32Array())).toBe(false);
      const indices = createWgpuBuffer(state, 12, WgpuCustomBufferUsage.INDEX)!;
      expect(setWgpuCustomDrawIndexBuffer(draw, indices, 'uint32', 0)).toBe(true);
      const encode = vi.spyOn(getWgpuRenderStateRuntime(state).renderPass!, 'drawIndexed');
      expect(drawWgpuCustomIndexedBatch(draw, ranges, new Uint32Array([0, 256]))).toBe(true);
      expect(encode).toHaveBeenCalledTimes(2);
      // A negative base vertex passes through: the index contents are not known here.
      expect(drawWgpuCustomIndexedBatch(draw, [{ ...ranges[0], baseVertex: -2 }], new Uint32Array())).toBe(true);
      expect(drawWgpuCustomIndexedBatch(draw, indexedRanges([3, 4]), new Uint32Array([0, 256]))).toBe(false);
    });
  });
});

describe('drawWgpuCustomTriangles', () => {
  it('draws a multiple of three vertices and replaces the bound pipeline', async () => {
    await withDraw((draw, state) => {
      bindQuad(draw, state);
      expect(drawWgpuCustomTriangles(draw, '', 4)).toBe(false);
      const encode = vi.spyOn(getWgpuRenderStateRuntime(state).renderPass!, 'draw');
      expect(drawWgpuCustomTriangles(draw, '', 3)).toBe(true);
      expect(encode).toHaveBeenLastCalledWith(3, 1, 0, 0);
      expect(drawWgpuCustom(draw, 6, 1, 0, 0)).toBe(false);
    });
  });
});

describe('encodeWgpuCustomDrawRecorder', () => {
  it("encodes in order under the clip's stencil reference and empties the recording", async () => {
    const state = await createWgpuRenderStateForTest();
    const pass = beginWgpuRenderPass(state, createWgpuTextureRenderTarget(state, 32, 16));
    const draw = beginWgpuCustomDraw(state)!;
    const recorder = createWgpuCustomDrawRecorder(draw)!;
    recordQuad(recorder, state);
    expect(drawWgpuCustomDrawRecorder(recorder, 6, 1, 0, 0)).toBe(true);
    const encoder = getWgpuRenderStateRuntime(state).renderPass!;
    const order: string[] = [];
    for (const method of ['draw', 'setBindGroup', 'setPipeline', 'setStencilReference', 'setVertexBuffer'] as const) {
      vi.spyOn(encoder, method).mockImplementation((() => order.push(method)) as never);
    }
    expect(encodeWgpuCustomDrawRecorder(draw, recorder)).toBe(true);
    expect(order).toEqual(['setStencilReference', 'setPipeline', 'setBindGroup', 'setVertexBuffer', 'draw']);
    expect(encodeWgpuCustomDrawRecorder(draw, recorder)).toBe(true);
    expect(order).toHaveLength(5);
    endWgpuCustomDraw(draw);
    endWgpuRenderPass(pass);
  });

  it('encodes nothing into a draw on another target shape', async () => {
    const state = await createWgpuRenderStateForTest();
    const pass = beginWgpuRenderPass(state, createWgpuTextureRenderTarget(state, 32, 16));
    const first = beginWgpuCustomDraw(state)!;
    const recorder = createWgpuCustomDrawRecorder(first)!;
    endWgpuCustomDraw(first);
    endWgpuRenderPass(pass);
    expect(setWgpuCustomDrawRecorderScissorRect(recorder, 0, 0, 4, 4)).toBe(true);
    const other = beginWgpuRenderPass(state, createWgpuTextureRenderTarget(state, 64, 16));
    const draw = beginWgpuCustomDraw(state)!;
    const scissor = vi.spyOn(getWgpuRenderStateRuntime(state).renderPass!, 'setScissorRect');
    expect(encodeWgpuCustomDrawRecorder(draw, recorder)).toBe(false);
    expect(scissor).not.toHaveBeenCalled();
    endWgpuCustomDraw(draw);
    endWgpuRenderPass(other);
  });
});

describe('explainWgpuCustomDrawBatch', () => {
  it('names the first refused range, range 0 for the whole batch, and -1 when it draws', async () => {
    await withDraw((draw, state) => {
      expect(explainWgpuCustomDrawBatch(draw, drawRanges([3]), new Uint32Array())).toBe(0);
      bindDynamicQuad(draw, state);
      const ranges = drawRanges([6, 6, 7]);
      expect(explainWgpuCustomDrawBatch(draw, ranges, new Uint32Array())).toBe(2);
      expect(explainWgpuCustomDrawBatch(draw, ranges.slice(0, 2), new Uint32Array([0, 4]))).toBe(1);
      expect(explainWgpuCustomDrawBatch(draw, ranges.slice(0, 2), new Uint32Array([0]))).toBe(0);
      expect(explainWgpuCustomDrawBatch(draw, ranges.slice(0, 2), new Uint32Array([0, 256]))).toBe(-1);
      expect(explainWgpuCustomDrawBatch(draw, [], new Uint32Array())).toBe(-1);
    });
  });
});

describe('explainWgpuCustomIndexedDrawBatch', () => {
  it('names range 0 without an index buffer and then the first refused range', async () => {
    await withDraw((draw, state) => {
      bindQuad(draw, state);
      const ranges = indexedRanges([3, 3, 4]);
      expect(explainWgpuCustomIndexedDrawBatch(draw, ranges, new Uint32Array())).toBe(0);
      const indices = createWgpuBuffer(state, 12, WgpuCustomBufferUsage.INDEX)!;
      expect(setWgpuCustomDrawIndexBuffer(draw, indices, 'uint32', 0)).toBe(true);
      expect(explainWgpuCustomIndexedDrawBatch(draw, ranges, new Uint32Array())).toBe(2);
      expect(explainWgpuCustomIndexedDrawBatch(draw, ranges.slice(0, 2), new Uint32Array())).toBe(-1);
    });
  });
});

describe('explainWgpuImmediateData', () => {
  it('explains missing support and rejects a nonzero range before pipeline creation', async () => {
    await withDraw((draw, state) => {
      const descriptor = quadDescriptor(state, uniformLayout(state));
      expect(explainWgpuImmediateData(state, 0)).toBe('available');
      expect(explainWgpuImmediateData(state, 2)).toBe('unaligned-size');
      expect(explainWgpuImmediateData(state, 4)).toBe('feature-unavailable');
      expect(setWgpuRenderPipelineImmediateSize(descriptor, 4)).toBe(true);
      expect(createWgpuCustomDrawRenderPipeline(draw, descriptor)).toBeNull();
    });
  });
});

describe('explainWgpuSamplerLodBias', () => {
  it('explains that WebGPU samplers take no bias', () => {
    expect(explainWgpuSamplerLodBias(0)).toBe('available');
    expect(explainWgpuSamplerLodBias(-0.5)).toBe('unsupported');
    expect(explainWgpuSamplerLodBias(Number.NaN)).toBe('invalid');
  });
});

describe('explainWgpuTexture', () => {
  it('names the first rule a descriptor breaks', async () => {
    const state = await stateWithCompression('bc');
    const explain = (
      width: number,
      dimension: WgpuTextureViewDimension,
      layers: number,
      levels: number,
      format: WgpuTextureFormat,
    ): string =>
      explainWgpuTexture(state, {
        depthOrArrayLayers: layers,
        dimension,
        format,
        height: width,
        mipLevelCount: levels,
        width,
      }).status;
    expect(explain(8, '2d', 1, 0, 'rgba8unorm')).toBe('creatable');
    expect(explain(8, '2d', 2, 1, 'rgba8unorm')).toBe('invalid-shape');
    expect(explain(0, '2d', 1, 1, 'rgba8unorm')).toBe('invalid-extent');
    expect(explain(2 ** 20, '2d', 1, 1, 'rgba8unorm')).toBe('invalid-extent');
    expect(explain(8, '2d', 1, 5, 'rgba8unorm')).toBe('invalid-mip-level-count');
    expect(explain(8, '2d', 1, 1, 'depth32float')).toBe('attachment-only-format');
    expect(explain(8, '2d', 1, 4, 'bc1-rgba-unorm')).toBe('creatable');
    expect(explain(8, '3d', 4, 1, 'bc1-rgba-unorm')).toBe('compressed-dimension');
    expect(explain(6, '2d', 1, 1, 'bc1-rgba-unorm')).toBe('unaligned-compressed-extent');
  });

  it('names the compression family the device lacks', async () => {
    const state = await stateWithCompression('bc');
    const descriptor = createWgpuTextureDescriptor(8, 8)!;
    setWgpuTextureDescriptorFormat(descriptor, 'etc2-rgb8unorm');
    expect(explainWgpuTexture(state, descriptor)).toEqual({
      missingCompression: 'etc2',
      status: 'missing-compression',
    });
    setWgpuTextureDescriptorFormat(descriptor, 'astc-4x4-unorm');
    expect(explainWgpuTexture(state, descriptor).missingCompression).toBe('astc');
    setWgpuTextureDescriptorFormat(descriptor, 'bc7-rgba-unorm');
    expect(explainWgpuTexture(await createWgpuRenderStateForTest(), descriptor).missingCompression).toBe('bc');
    expect(createWgpuTexture(await createWgpuRenderStateForTest(), descriptor)).toBeNull();
  });
});

describe('generateWgpuTextureMipmaps', () => {
  it('renders a full chain and refuses a partial one or an unfilterable format', async () => {
    const state = await createWgpuRenderStateForTest();
    const full = createWgpuTexture(state, textureDescriptor('cube', 6, 0, 'rgba8unorm'))!;
    const submit = vi.spyOn(state.device.queue, 'submit');
    expect(generateWgpuTextureMipmaps(state, full)).toBe(true);
    expect(submit).toHaveBeenCalledTimes(1);
    const partial = createWgpuTexture(state, textureDescriptor('cube', 6, 2, 'rgba8unorm'))!;
    expect(generateWgpuTextureMipmaps(state, partial)).toBe(false);
    const float = createWgpuTexture(state, textureDescriptor('cube', 6, 0, 'rgba32float'))!;
    expect(generateWgpuTextureMipmaps(state, float)).toBe(false);
    const volume = createWgpuTexture(state, textureDescriptor('3d', 8, 0, null))!;
    expect(generateWgpuTextureMipmaps(state, volume)).toBe(false);
    expect(submit).toHaveBeenCalledTimes(1);
  });
});

describe('readWgpuTexture', () => {
  it('packs the padded staging rows tightly into out', async () => {
    const state = await createWgpuRenderStateForTest();
    const texture = rgbaTexture(state, 1);
    const create = vi.spyOn(state.device, 'createBuffer');
    const out = new Uint8Array(24);
    const read = readWgpuTexture(state, texture, 0, 5, 6, 0, 3, 2, 1, out);
    // Two 12-byte rows, each padded to 256 in the staging buffer.
    const staging = create.mock.results.at(-1)!.value as WgpuBuffer;
    expect(staging.size).toBe(512);
    const padded = new Uint8Array(512);
    padded.set([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12], 0);
    padded.set([13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24], 256);
    vi.spyOn(staging, 'getMappedRange').mockReturnValue(padded.buffer);
    expect(await read).toBe(true);
    expect([...out]).toEqual(Array.from({ length: 24 }, (_, index) => index + 1));
  });

  it('refuses regions, formats and buffers it cannot read without touching out', async () => {
    const state = await createWgpuRenderStateForTest();
    const texture = rgbaTexture(state, 1);
    const out = new Uint8Array(64).fill(7);
    expect(await readWgpuTexture(state, texture, 0, 6, 0, 0, 4, 4, 1, out)).toBe(false);
    expect(await readWgpuTexture(state, texture, 1, 0, 0, 0, 1, 1, 1, out)).toBe(false);
    expect(await readWgpuTexture(state, texture, 0, 0, 0, 0, 4, 4, 1, out.subarray(0, 63))).toBe(false);
    const depth = createWgpuAttachmentTexture(state, 8, 8, 'depth24plus-stencil8', 1)!;
    expect(await readWgpuTexture(state, depth, 0, 0, 0, 0, 4, 4, 1, out)).toBe(false);
    const multisampled = createWgpuAttachmentTexture(state, 8, 8, 'rgba8unorm', 4)!;
    expect(await readWgpuTexture(state, multisampled, 0, 0, 0, 0, 4, 4, 1, out)).toBe(false);
    expect(out.every((byte) => byte === 7)).toBe(true);
  });
});

describe('setWgpuCustomDrawBindGroup', () => {
  it('checks dynamic offsets against their alignment and buffer', async () => {
    const other = await createWgpuRenderStateForTest();
    const foreignLayout = uniformLayout(other, true);
    const foreign = uniformGroup(other, foreignLayout, createWgpuBuffer(other, 512, WgpuCustomBufferUsage.UNIFORM)!);
    await withDraw((draw, state) => {
      const layout = uniformLayout(state, true);
      const group = uniformGroup(state, layout, createWgpuBuffer(state, 512, WgpuCustomBufferUsage.UNIFORM)!);
      expect(setWgpuCustomDrawBindGroup(draw, 0, group, new Uint32Array([]))).toBe(false);
      expect(setWgpuCustomDrawBindGroup(draw, 0, group, new Uint32Array([4]))).toBe(false);
      expect(setWgpuCustomDrawBindGroup(draw, 0, group, new Uint32Array([512]))).toBe(false);
      expect(setWgpuCustomDrawBindGroup(draw, 0, foreign, new Uint32Array([0]))).toBe(false);
      expect(setWgpuCustomDrawBindGroup(draw, 4, group, new Uint32Array([0]))).toBe(false);
      expect(setWgpuCustomDrawBindGroup(draw, 0, group, new Uint32Array([256]))).toBe(true);
    });
  });
});

describe('setWgpuCustomDrawBlendConstant', () => {
  it('sets a finite constant on the pass and refuses a non-finite channel', async () => {
    await withDraw((draw, state) => {
      const pass = getWgpuRenderStateRuntime(state).renderPass!;
      const setBlendConstant = vi.spyOn(pass, 'setBlendConstant');
      expect(setWgpuCustomDrawBlendConstant(draw, 0.25, 0.5, 0.75, 1)).toBe(true);
      expect(setWgpuCustomDrawBlendConstant(draw, Number.NaN, 0, 0, 1)).toBe(false);
      expect(setWgpuCustomDrawBlendConstant(draw, 0, Number.POSITIVE_INFINITY, 0, 1)).toBe(false);
      expect(setBlendConstant.mock.calls).toEqual([[[0.25, 0.5, 0.75, 1]]]);
    });
  });
});

describe('setWgpuCustomDrawImmediates', () => {
  it('resets the range on bind and passes only aligned writes inside it', async () => {
    await withDraw((draw, state) => {
      const descriptor = quadDescriptor(state, uniformLayout(state));
      const data = new Uint8Array([1, 2, 3, 4]);
      expect(setWgpuCustomDrawImmediates(draw, 0, data)).toBe(false);
      Object.assign(state.device, {
        features: new Set(['immediates']),
        limits: { ...state.device.limits, maxImmediateSize: 8 },
      });
      expect(explainWgpuImmediateData(state, 12)).toBe('limit-exceeded');
      setWgpuRenderPipelineImmediateSize(descriptor, 8);
      const writes: [number, Uint8Array][] = [];
      const encoder = getWgpuRenderStateRuntime(state).renderPass!;
      expect(createWgpuCustomDrawRenderPipeline(draw, descriptor)).toBeNull();
      encoder.setImmediates = (offset, bytes) => {
        writes.push([offset, bytes]);
      };
      const pipeline = createWgpuCustomDrawRenderPipeline(draw, descriptor)!;
      expect(setWgpuCustomDrawPipeline(draw, pipeline)).toBe(true);
      for (const offset of [-4, 2, 8, NaN]) expect(setWgpuCustomDrawImmediates(draw, offset, data)).toBe(false);
      expect(setWgpuCustomDrawImmediates(draw, 0, data.subarray(1))).toBe(false);
      expect(setWgpuCustomDrawImmediates(draw, 0, data.subarray(4))).toBe(false);
      expect(setWgpuCustomDrawImmediates(draw, 4, data)).toBe(true);
      expect(writes).toEqual([
        [0, new Uint8Array(8)],
        [4, data],
      ]);
    });
  });
});

describe('setWgpuCustomDrawIndexBuffer', () => {
  it('needs an aligned offset inside an index buffer', async () => {
    await withDraw((draw, state) => {
      const indices = createWgpuBuffer(state, 12, WgpuCustomBufferUsage.INDEX)!;
      expect(setWgpuCustomDrawIndexBuffer(draw, indices, 'uint32', 2)).toBe(false);
      expect(setWgpuCustomDrawIndexBuffer(draw, indices, 'uint16', 12)).toBe(false);
      expect(setWgpuCustomDrawIndexBuffer(draw, indices, 'uint32', 4)).toBe(true);
    });
  });
});

describe('setWgpuCustomDrawPipeline', () => {
  it('refuses a pipeline built for another clip state', async () => {
    const state = await createWgpuRenderStateForTest();
    const descriptor = quadDescriptor(state, uniformLayout(state));
    const pass = beginWgpuRenderPass(state, createWgpuTextureRenderTarget(state, 32, 16));
    let draw = beginWgpuCustomDraw(state)!;
    const unclipped = createWgpuCustomDrawRenderPipeline(draw, descriptor)!;
    expect(setWgpuCustomDrawPipeline(draw, unclipped)).toBe(true);
    endWgpuCustomDraw(draw);
    getWgpuRenderStateRuntime(state).currentMaskDepth = 1;
    draw = beginWgpuCustomDraw(state)!;
    expect(setWgpuCustomDrawPipeline(draw, unclipped)).toBe(false);
    endWgpuCustomDraw(draw);
    getWgpuRenderStateRuntime(state).currentMaskDepth = 0;
    endWgpuRenderPass(pass);
  });
});

describe('setWgpuCustomDrawRecorderBindGroup', () => {
  it('needs a group from the device under the limit with one valid offset per dynamic binding', async () => {
    await withDraw((draw, state) => {
      const recorder = createWgpuCustomDrawRecorder(draw)!;
      const layout = uniformLayout(state, true);
      const group = uniformGroup(state, layout, createWgpuBuffer(state, 768, WgpuCustomBufferUsage.UNIFORM)!);
      expect(setWgpuCustomDrawRecorderBindGroup(recorder, 0, group, new Uint32Array())).toBe(false);
      expect(setWgpuCustomDrawRecorderBindGroup(recorder, 0, group, new Uint32Array([4]))).toBe(false);
      expect(setWgpuCustomDrawRecorderBindGroup(recorder, recorder.maxBindGroups, group, new Uint32Array([0]))).toBe(
        false,
      );
      expect(setWgpuCustomDrawRecorderBindGroup(recorder, 0, group, new Uint32Array([256]))).toBe(true);
      expect(recorder.bindGroups.get(0)).toBe(layout);
    });
  });
});

describe('setWgpuCustomDrawRecorderBlendConstant', () => {
  it('records a finite constant and refuses a non-finite channel', async () => {
    await recordAndEncode((recorder) => {
      expect(setWgpuCustomDrawRecorderBlendConstant(recorder, 0, Number.NaN, 0, 1)).toBe(false);
      expect(setWgpuCustomDrawRecorderBlendConstant(recorder, 0.5, 0.25, 1, 0.75)).toBe(true);
    });
  });
});

describe('setWgpuCustomDrawRecorderImmediates', () => {
  it("needs a word-aligned write inside the bound pipeline's immediate range", async () => {
    await withDraw((draw, state) => {
      const recorder = createWgpuCustomDrawRecorder(draw)!;
      expect(setWgpuCustomDrawRecorderImmediates(recorder, 0, new Uint8Array(4))).toBe(false);
      recorder.pipeline = {
        ...createWgpuCustomDrawRecorderRenderPipeline(recorder, quadDescriptor(state, uniformLayout(state)))!.shape,
        immediateSize: 8,
      };
      expect(setWgpuCustomDrawRecorderImmediates(recorder, 4, new Uint8Array(4))).toBe(true);
      expect(setWgpuCustomDrawRecorderImmediates(recorder, 2, new Uint8Array(4))).toBe(false);
      expect(setWgpuCustomDrawRecorderImmediates(recorder, 4, new Uint8Array(8))).toBe(false);
      expect(setWgpuCustomDrawRecorderImmediates(recorder, 0, new Uint8Array(0))).toBe(false);
    });
  });
});

describe('setWgpuCustomDrawRecorderIndexBuffer', () => {
  it('needs an index buffer and an aligned offset before its end', async () => {
    await withDraw((draw, state) => {
      const recorder = createWgpuCustomDrawRecorder(draw)!;
      const indices = createWgpuBuffer(state, 12, WgpuCustomBufferUsage.INDEX)!;
      const vertices = createWgpuBuffer(state, 12, WgpuCustomBufferUsage.VERTEX)!;
      expect(setWgpuCustomDrawRecorderIndexBuffer(recorder, vertices, 'uint16', 0)).toBe(false);
      expect(setWgpuCustomDrawRecorderIndexBuffer(recorder, indices, 'uint32', 2)).toBe(false);
      expect(setWgpuCustomDrawRecorderIndexBuffer(recorder, indices, 'uint16', 12)).toBe(false);
      expect(setWgpuCustomDrawRecorderIndexBuffer(recorder, indices, 'uint16', 2)).toBe(true);
      expect(recorder.indexBuffer).toEqual({ available: 10, format: 'uint16' });
    });
  });
});

describe('setWgpuCustomDrawRecorderPipeline', () => {
  it("needs a pipeline matching the recorder's target and device", async () => {
    await withDraw((draw, state) => {
      const recorder = createWgpuCustomDrawRecorder(draw)!;
      const pipeline = createWgpuCustomDrawRecorderRenderPipeline(
        recorder,
        quadDescriptor(state, uniformLayout(state)),
      )!;
      expect(setWgpuCustomDrawRecorderPipeline(recorder, { ...pipeline, device: {} } as typeof pipeline)).toBe(false);
      expect(
        setWgpuCustomDrawRecorderPipeline(recorder, { ...pipeline, shape: { ...pipeline.shape, sampleCount: 4 } }),
      ).toBe(false);
      expect(setWgpuCustomDrawRecorderPipeline(recorder, pipeline)).toBe(true);
      expect(recorder.pipeline).toBe(pipeline.shape);
    });
  });
});

describe('setWgpuCustomDrawRecorderScissorRect', () => {
  it("records a rectangle inside the target's extent", async () => {
    await recordAndEncode((recorder) => {
      expect(setWgpuCustomDrawRecorderScissorRect(recorder, 30, 0, 4, 4)).toBe(false);
      expect(setWgpuCustomDrawRecorderScissorRect(recorder, -1, 0, 4, 4)).toBe(false);
      expect(setWgpuCustomDrawRecorderScissorRect(recorder, 2, 3, 4, 5)).toBe(true);
    });
  });
});

describe('setWgpuCustomDrawRecorderStencilReference', () => {
  it("refuses Flight's clip reference and a reference outside 32 bits", async () => {
    await recordAndEncode((recorder) => {
      expect(setWgpuCustomDrawRecorderStencilReference(recorder, 1)).toBe(false);
    });
    const state = await createWgpuRenderStateForTest();
    const recorder = createWgpuCustomRenderTargetRecorder(state, stencilTarget(state))!;
    expect(setWgpuCustomDrawRecorderStencilReference(recorder, -1)).toBe(false);
    expect(setWgpuCustomDrawRecorderStencilReference(recorder, 2 ** 32)).toBe(false);
    expect(setWgpuCustomDrawRecorderStencilReference(recorder, 3)).toBe(true);
  });
});

describe('setWgpuCustomDrawRecorderVertexBuffer', () => {
  it('needs a vertex buffer, a slot under the limit and an aligned offset before its end', async () => {
    await withDraw((draw, state) => {
      const recorder = createWgpuCustomDrawRecorder(draw)!;
      const vertices = createWgpuBuffer(state, 16, WgpuCustomBufferUsage.VERTEX)!;
      const uniform = createWgpuBuffer(state, 16, WgpuCustomBufferUsage.UNIFORM)!;
      expect(setWgpuCustomDrawRecorderVertexBuffer(recorder, 0, uniform, 0)).toBe(false);
      expect(setWgpuCustomDrawRecorderVertexBuffer(recorder, 0, vertices, 2)).toBe(false);
      expect(setWgpuCustomDrawRecorderVertexBuffer(recorder, recorder.maxVertexBuffers, vertices, 0)).toBe(false);
      expect(setWgpuCustomDrawRecorderVertexBuffer(recorder, 1, vertices, 4)).toBe(true);
      expect(recorder.vertexBuffers.get(1)).toBe(12);
    });
  });
});

describe('setWgpuCustomDrawRecorderViewport', () => {
  it('needs a viewport inside the target with ordered depths in 0 to 1', async () => {
    await recordAndEncode((recorder) => {
      expect(setWgpuCustomDrawRecorderViewport(recorder, 0, 0, 33, 16, 0, 1)).toBe(false);
      expect(setWgpuCustomDrawRecorderViewport(recorder, 0, 0, 8, 6, 0.8, 0.2)).toBe(false);
      expect(setWgpuCustomDrawRecorderViewport(recorder, 1, 2, 8, 6, 0.25, 0.75)).toBe(true);
    });
  });
});

describe('setWgpuCustomDrawScissorRect', () => {
  it('keeps the rectangle inside the target', async () => {
    await withDraw((draw) => {
      expect(setWgpuCustomDrawScissorRect(draw, 0, 0, 32, 16)).toBe(true);
      expect(setWgpuCustomDrawScissorRect(draw, 1, 0, 32, 16)).toBe(false);
      expect(setWgpuCustomDrawScissorRect(draw, -1, 0, 1, 1)).toBe(false);
    });
  });
});

describe('setWgpuCustomDrawStencilReference', () => {
  it("sets the caller target reference and refuses Flight's clip reference", async () => {
    const state = await createWgpuRenderStateForTest();
    const draw = beginWgpuCustomRenderTargetDraw(state, stencilTarget(state))!;
    const set = vi.spyOn(draw.encoder!, 'setStencilReference');
    expect(setWgpuCustomDrawStencilReference(draw, 3)).toBe(true);
    expect(setWgpuCustomDrawStencilReference(draw, -1)).toBe(false);
    expect(setWgpuCustomDrawStencilReference(draw, 2 ** 32)).toBe(false);
    expect(set.mock.calls).toEqual([[3]]);
    endWgpuCustomRenderTargetDraw(draw);
    await withDraw((flight) => {
      expect(setWgpuCustomDrawStencilReference(flight, 1)).toBe(false);
    });
  });
});

describe('setWgpuCustomDrawVertexBuffer', () => {
  it('needs an aligned offset inside a vertex buffer', async () => {
    await withDraw((draw, state) => {
      const vertices = createWgpuBuffer(state, 16, WgpuCustomBufferUsage.VERTEX)!;
      const uniform = createWgpuBuffer(state, 16, WgpuCustomBufferUsage.UNIFORM)!;
      expect(setWgpuCustomDrawVertexBuffer(draw, 0, uniform, 0)).toBe(false);
      expect(setWgpuCustomDrawVertexBuffer(draw, 0, vertices, 2)).toBe(false);
      expect(setWgpuCustomDrawVertexBuffer(draw, 0, vertices, 20)).toBe(false);
      expect(setWgpuCustomDrawVertexBuffer(draw, 8, vertices, 0)).toBe(false);
      expect(setWgpuCustomDrawVertexBuffer(draw, 0, vertices, 16)).toBe(false);
      expect(setWgpuCustomDrawVertexBuffer(draw, 0, vertices, 12)).toBe(true);
    });
  });
});

describe('setWgpuCustomDrawViewport', () => {
  it('keeps the viewport inside the target and its depths ordered', async () => {
    await withDraw((draw) => {
      expect(setWgpuCustomDrawViewport(draw, 0, 0, 32, 16, 0, 1)).toBe(true);
      expect(setWgpuCustomDrawViewport(draw, 0, 0, 33, 16, 0, 1)).toBe(false);
      expect(setWgpuCustomDrawViewport(draw, 0, 0, 32, 16, 0.6, 0.5)).toBe(false);
      expect(setWgpuCustomDrawViewport(draw, 0, 0, 0, 16, 0, 1)).toBe(false);
    });
  });
});

describe('setWgpuRenderPipelineBlend', () => {
  it('sets each preset', async () => {
    const state = await createWgpuRenderStateForTest();
    const descriptor = createWgpuRenderPipelineDescriptor(createWgpuShaderModule(state, ''), 'vs', 'fs');
    expect(setWgpuRenderPipelineBlend(descriptor, 'straight-alpha')).toBe(true);
    expect(descriptor.blend!.color.srcFactor).toBe('src-alpha');
    setWgpuRenderPipelineBlend(descriptor, 'premultiplied-alpha');
    expect(descriptor.blend!.color.srcFactor).toBe('one');
    setWgpuRenderPipelineBlend(descriptor, 'replace');
    expect(descriptor.blend).toBeNull();
  });
});

describe('setWgpuRenderPipelineBlendComponents', () => {
  it('sets separate color and alpha components', async () => {
    const state = await createWgpuRenderStateForTest();
    const descriptor = createWgpuRenderPipelineDescriptor(createWgpuShaderModule(state, ''), 'vs', 'fs');
    expect(
      setWgpuRenderPipelineBlendComponents(
        descriptor,
        'constant',
        'one-minus-src',
        'reverse-subtract',
        'one',
        'one',
        'max',
      ),
    ).toBe(true);
    expect(descriptor.blend).toEqual({
      color: { srcFactor: 'constant', dstFactor: 'one-minus-src', operation: 'reverse-subtract' },
      alpha: { srcFactor: 'one', dstFactor: 'one', operation: 'max' },
    });
  });

  it('refuses factors on min or max and dual-source factors without changing the descriptor', async () => {
    const state = await createWgpuRenderStateForTest();
    const descriptor = createWgpuRenderPipelineDescriptor(createWgpuShaderModule(state, ''), 'vs', 'fs');
    setWgpuRenderPipelineBlend(descriptor, 'straight-alpha');
    const before = descriptor.blend;
    expect(setWgpuRenderPipelineBlendComponents(descriptor, 'src', 'one', 'min', 'one', 'one', 'add')).toBe(false);
    expect(setWgpuRenderPipelineBlendComponents(descriptor, 'one', 'one', 'add', 'one', 'zero', 'max')).toBe(false);
    expect(setWgpuRenderPipelineBlendComponents(descriptor, 'src1', 'zero', 'add', 'one', 'zero', 'add')).toBe(false);
    expect(
      setWgpuRenderPipelineBlendComponents(descriptor, 'one', 'one-minus-src1-alpha', 'add', 'one', 'zero', 'add'),
    ).toBe(false);
    expect(descriptor.blend).toBe(before);
  });
});

describe('setWgpuRenderPipelineColorWriteMask', () => {
  it('builds the pipeline with the written channels', async () => {
    await withDraw((draw, state) => {
      const descriptor = quadDescriptor(state, uniformLayout(state));
      expect(setWgpuRenderPipelineColorWriteMask(descriptor, WgpuColorWrite.RED | WgpuColorWrite.ALPHA)).toBe(true);
      const create = vi.spyOn(state.device, 'createRenderPipeline');
      createWgpuCustomDrawRenderPipeline(draw, descriptor);
      expect(create.mock.lastCall![0].fragment!.targets[0]!.writeMask).toBe(9);
      expect(setWgpuRenderPipelineColorWriteMask(descriptor, 0)).toBe(true);
      expect(descriptor.colorWriteMask).toBe(0);
    });
  });

  it('refuses an unknown bit without a change', async () => {
    const state = await createWgpuRenderStateForTest();
    const descriptor = createWgpuRenderPipelineDescriptor(createWgpuShaderModule(state, ''), 'vs', 'fs');
    for (const mask of [16, -1, 1.5, NaN]) expect(setWgpuRenderPipelineColorWriteMask(descriptor, mask)).toBe(false);
    expect(descriptor.colorWriteMask).toBe(WgpuColorWrite.ALL);
  });
});

describe('setWgpuRenderPipelineDepth', () => {
  it('sets the compare and write', async () => {
    const state = await createWgpuRenderStateForTest();
    const descriptor = createWgpuRenderPipelineDescriptor(createWgpuShaderModule(state, ''), 'vs', 'fs');
    expect(setWgpuRenderPipelineDepth(descriptor, true, 'less')).toBe(true);
    expect([descriptor.depthWrite, descriptor.depthCompare]).toEqual([true, 'less']);
  });
});

describe('setWgpuRenderPipelineImmediateSize', () => {
  it('preserves the last valid range on invalid input', async () => {
    await withDraw((_draw, state) => {
      const descriptor = quadDescriptor(state, uniformLayout(state));
      expect(setWgpuRenderPipelineImmediateSize(descriptor, 8)).toBe(true);
      for (const size of [-4, 3, Infinity, 2 ** 32])
        expect(setWgpuRenderPipelineImmediateSize(descriptor, size)).toBe(false);
      expect(descriptor.immediateSize).toBe(8);
    });
  });
});

describe('setWgpuRenderPipelinePrimitive', () => {
  it('sets the topology, culling and front face', async () => {
    const state = await createWgpuRenderStateForTest();
    const descriptor = createWgpuRenderPipelineDescriptor(createWgpuShaderModule(state, ''), 'vs', 'fs');
    expect(setWgpuRenderPipelinePrimitive(descriptor, 'line-strip', 'back', 'cw')).toBe(true);
    expect([descriptor.topology, descriptor.cullMode, descriptor.frontFace]).toEqual(['line-strip', 'back', 'cw']);
  });
});

describe('setWgpuRenderPipelineStencilFace', () => {
  it('sets one or both faces from the always-keep start', async () => {
    const state = await createWgpuRenderStateForTest();
    const descriptor = createWgpuRenderPipelineDescriptor(createWgpuShaderModule(state, ''), 'vs', 'fs');
    expect(setWgpuRenderPipelineStencilFace(descriptor, 'front', 'equal', 'keep', 'keep', 'replace')).toBe(true);
    expect(descriptor.stencil).toEqual({
      back: { compare: 'always', failOp: 'keep', depthFailOp: 'keep', passOp: 'keep' },
      front: { compare: 'equal', failOp: 'keep', depthFailOp: 'keep', passOp: 'replace' },
      readMask: 0xff,
      writeMask: 0xff,
    });
    expect(setWgpuRenderPipelineStencilFace(descriptor, 'both', 'less', 'replace', 'keep', 'keep')).toBe(true);
    expect(descriptor.stencil!.front).toEqual(descriptor.stencil!.back);
  });

  it("builds on a caller stencil target only and is not set in Flight's pass", async () => {
    const state = await createWgpuRenderStateForTest();
    const descriptor = quadDescriptor(state, uniformLayout(state));
    setWgpuRenderPipelineStencilFace(descriptor, 'both', 'equal', 'keep', 'keep', 'keep');
    const draw = beginWgpuCustomRenderTargetDraw(state, stencilTarget(state))!;
    const create = vi.spyOn(state.device, 'createRenderPipeline');
    const pipeline = createWgpuCustomDrawRenderPipeline(draw, descriptor)!;
    expect(create.mock.lastCall![0].depthStencil!.stencilFront).toEqual(descriptor.stencil!.front);
    expect(create.mock.lastCall![0].depthStencil!.stencilWriteMask).toBe(0xff);
    endWgpuCustomRenderTargetDraw(draw);
    // The same device and attachment shape, in Flight's pass.
    const pass = beginWgpuRenderPass(state, createWgpuTextureRenderTarget(state, 32, 16));
    const flight = beginWgpuCustomDraw(state)!;
    expect(createWgpuCustomDrawRenderPipeline(flight, descriptor)).toBeNull();
    expect(setWgpuCustomDrawPipeline(flight, pipeline)).toBe(false);
    endWgpuCustomDraw(flight);
    endWgpuRenderPass(pass);
  });
});

describe('setWgpuRenderPipelineStencilMasks', () => {
  it('sets both masks and refuses one outside 32 bits', async () => {
    const state = await createWgpuRenderStateForTest();
    const descriptor = createWgpuRenderPipelineDescriptor(createWgpuShaderModule(state, ''), 'vs', 'fs');
    expect(setWgpuRenderPipelineStencilMasks(descriptor, 0x0f, 0xf0)).toBe(true);
    expect([descriptor.stencil!.readMask, descriptor.stencil!.writeMask]).toEqual([0x0f, 0xf0]);
    expect(setWgpuRenderPipelineStencilMasks(descriptor, -1, 0)).toBe(false);
    expect(setWgpuRenderPipelineStencilMasks(descriptor, 0, 1.5)).toBe(false);
    expect(descriptor.stencil!.writeMask).toBe(0xf0);
  });
});

describe('setWgpuSamplerDescriptorAddressModes', () => {
  it('sets each axis', () => {
    const descriptor = createWgpuSamplerDescriptor('nearest', 'repeat');
    expect(setWgpuSamplerDescriptorAddressModes(descriptor, 'clamp-to-edge', 'mirror-repeat', 'clamp-to-edge')).toBe(
      true,
    );
    expect([descriptor.addressModeU, descriptor.addressModeV, descriptor.addressModeW]).toEqual([
      'clamp-to-edge',
      'mirror-repeat',
      'clamp-to-edge',
    ]);
  });
});

describe('setWgpuSamplerDescriptorFilters', () => {
  it('sets each stage', () => {
    const descriptor = createWgpuSamplerDescriptor('nearest', 'repeat');
    expect(setWgpuSamplerDescriptorFilters(descriptor, 'linear', 'nearest', 'linear')).toBe(true);
    expect([descriptor.magFilter, descriptor.minFilter, descriptor.mipmapFilter]).toEqual([
      'linear',
      'nearest',
      'linear',
    ]);
  });
});

describe('setWgpuSamplerDescriptorLodBias', () => {
  it('accepts only zero', () => {
    const descriptor = createWgpuSamplerDescriptor('nearest', 'repeat');
    const before = { ...descriptor };
    expect(setWgpuSamplerDescriptorLodBias(descriptor, 0)).toBe(true);
    expect(setWgpuSamplerDescriptorLodBias(descriptor, 1)).toBe(false);
    expect(descriptor).toEqual(before);
  });
});

describe('setWgpuSamplerDescriptorLodClamps', () => {
  it('sets the range and refuses an invalid one without a change', () => {
    const descriptor = createWgpuSamplerDescriptor('nearest', 'repeat');
    expect(setWgpuSamplerDescriptorLodClamps(descriptor, 1, Infinity)).toBe(true);
    for (const [min, max] of [
      [-1, 2],
      [Number.NaN, 2],
      [2, 1],
      [0, Number.NaN],
    ]) {
      expect(setWgpuSamplerDescriptorLodClamps(descriptor, min, max)).toBe(false);
    }
    expect([descriptor.lodMinClamp, descriptor.lodMaxClamp]).toEqual([1, Infinity]);
  });
});

describe('setWgpuSamplerDescriptorMaxAnisotropy', () => {
  it('accepts 1 to 16', () => {
    const descriptor = createWgpuSamplerDescriptor('linear', 'repeat');
    expect(setWgpuSamplerDescriptorMaxAnisotropy(descriptor, 8)).toBe(true);
    for (const value of [0, 17, 2.5]) expect(setWgpuSamplerDescriptorMaxAnisotropy(descriptor, value)).toBe(false);
    expect(descriptor.maxAnisotropy).toBe(8);
  });
});

describe('setWgpuTextureDescriptorDepthOrArrayLayers', () => {
  it('refuses zero without a change', () => {
    const descriptor = createWgpuTextureDescriptor(8, 8)!;
    expect(setWgpuTextureDescriptorDepthOrArrayLayers(descriptor, 6)).toBe(true);
    expect(setWgpuTextureDescriptorDepthOrArrayLayers(descriptor, 0)).toBe(false);
    expect(descriptor.depthOrArrayLayers).toBe(6);
  });
});

describe('setWgpuTextureDescriptorDimension', () => {
  it('refuses one dimension without a change', () => {
    const descriptor = createWgpuTextureDescriptor(8, 8)!;
    expect(setWgpuTextureDescriptorDimension(descriptor, 'cube-array')).toBe(true);
    expect(setWgpuTextureDescriptorDimension(descriptor, '1d')).toBe(false);
    expect(descriptor.dimension).toBe('cube-array');
  });
});

describe('setWgpuTextureDescriptorFormat', () => {
  it('sets any format and leaves creation to explainWgpuTexture', () => {
    const descriptor = createWgpuTextureDescriptor(8, 8)!;
    for (const format of ['rg8unorm', 'depth32float', 'bc1-rgba-unorm'] as const) {
      expect(setWgpuTextureDescriptorFormat(descriptor, format)).toBe(true);
      expect(descriptor.format).toBe(format);
    }
    expect(setWgpuTextureDescriptorFormat(descriptor, null)).toBe(true);
    expect(descriptor.format).toBeNull();
  });
});

describe('setWgpuTextureDescriptorMipLevelCount', () => {
  it('sets any count, and zero requests the full chain', () => {
    const descriptor = createWgpuTextureDescriptor(8, 8)!;
    expect(setWgpuTextureDescriptorMipLevelCount(descriptor, 0)).toBe(true);
    expect(descriptor.mipLevelCount).toBe(0);
  });
});

describe('writeWgpuBuffer', () => {
  it('writes aligned ranges inside the buffer', async () => {
    const state = await createWgpuRenderStateForTest();
    const buffer = createWgpuBuffer(state, 16, WgpuCustomBufferUsage.VERTEX)!;
    expect(writeWgpuBuffer(state, buffer, 0, new Uint8Array(16))).toBe(true);
    expect(writeWgpuBuffer(state, buffer, 12, new Uint8Array(4))).toBe(true);
    expect(writeWgpuBuffer(state, buffer, 4, new Uint8Array(16))).toBe(false);
    expect(writeWgpuBuffer(state, buffer, 2, new Uint8Array(4))).toBe(false);
    expect(writeWgpuBuffer(state, buffer, 0, new Uint8Array(6))).toBe(false);
    expect(writeWgpuBuffer(state, buffer, 0, new Uint8Array(0))).toBe(false);
  });
});

describe('writeWgpuTexture', () => {
  it('writes a region of one level and layer and refuses one outside it', async () => {
    const state = await createWgpuRenderStateForTest();
    const cube = createWgpuTexture(state, textureDescriptor('cube', 6, 0, 'rgba8unorm'))!;
    const write = vi.spyOn(state.device.queue, 'writeTexture');
    const face = new Uint8Array(4 * 4 * 4);
    expect(writeWgpuTexture(state, cube, 1, 0, 0, 3, 4, 4, 1, face, 16, 4)).toBe(true);
    expect(write).toHaveBeenLastCalledWith(
      { mipLevel: 1, origin: { x: 0, y: 0, z: 3 }, texture: cube },
      face,
      { bytesPerRow: 16, offset: 0, rowsPerImage: 4 },
      { depthOrArrayLayers: 1, height: 4, width: 4 },
    );
    expect(writeWgpuTexture(state, cube, 1, 1, 0, 3, 4, 4, 1, face, 16, 4)).toBe(false);
    expect(writeWgpuTexture(state, cube, 0, 0, 0, 5, 4, 4, 2, face, 16, 4)).toBe(false);
    expect(writeWgpuTexture(state, cube, 4, 0, 0, 0, 1, 1, 1, face, 4, 1)).toBe(false);
    expect(writeWgpuTexture(state, cube, 1, 0, 0, 3, 4, 4, 1, face, 12, 4)).toBe(false);
    expect(writeWgpuTexture(state, cube, 1, 0, 0, 3, 4, 4, 1, face.subarray(1), 16, 4)).toBe(false);
    expect(write).toHaveBeenCalledTimes(1);
  });

  it('writes whole blocks of a compressed texture', async () => {
    const state = await stateWithCompression('bc');
    const descriptor = createWgpuTextureDescriptor(8, 8)!;
    setWgpuTextureDescriptorFormat(descriptor, 'bc1-rgba-unorm');
    const texture = createWgpuTexture(state, descriptor)!;
    expect(texture.usage & WgpuTextureUsage.RENDER_ATTACHMENT).toBe(0);
    // 2x2 blocks of 8 bytes: rows of 16 bytes, 2 block rows.
    const blocks = new Uint8Array(32);
    expect(writeWgpuTexture(state, texture, 0, 0, 0, 0, 8, 8, 1, blocks, 16, 2)).toBe(true);
    expect(writeWgpuTexture(state, texture, 0, 4, 4, 0, 4, 4, 1, blocks, 8, 1)).toBe(true);
    expect(writeWgpuTexture(state, texture, 0, 2, 0, 0, 4, 4, 1, blocks, 8, 1)).toBe(false);
    expect(writeWgpuTexture(state, texture, 0, 0, 0, 0, 6, 4, 1, blocks, 16, 1)).toBe(false);
    expect(writeWgpuTexture(state, texture, 0, 0, 0, 0, 8, 8, 1, blocks, 16, 1)).toBe(false);
    expect(writeWgpuTexture(state, texture, 0, 0, 0, 0, 8, 8, 1, blocks.subarray(0, 24), 16, 2)).toBe(false);
  });

  it('writes a 2x2 and a 1x1 compressed level as one physical whole block', async () => {
    const state = await stateWithCompression('bc');
    const texture = bc1Texture(state, 4);
    const write = vi.spyOn(state.device.queue, 'writeTexture');
    const block = new Uint8Array(8);
    expect(writeWgpuTexture(state, texture, 2, 0, 0, 0, 2, 2, 1, block, 8, 1)).toBe(true);
    expect(write.mock.lastCall?.[3]).toEqual({ depthOrArrayLayers: 1, height: 4, width: 4 });
    expect(writeWgpuTexture(state, texture, 3, 0, 0, 0, 1, 1, 1, block, 8, 1)).toBe(true);
    expect(write.mock.lastCall?.[3]).toEqual({ depthOrArrayLayers: 1, height: 4, width: 4 });
    // A level of whole blocks still refuses a region that stops short of its edge.
    expect(writeWgpuTexture(state, texture, 1, 0, 0, 0, 2, 2, 1, block, 8, 1)).toBe(false);
    expect(write).toHaveBeenCalledTimes(2);
  });
});

function textureDescriptor(
  dimension: WgpuCustomTextureDescriptor['dimension'],
  layers: number,
  levels: number,
  format: WgpuCustomTextureDescriptor['format'],
): WgpuCustomTextureDescriptor {
  const descriptor = createWgpuTextureDescriptor(8, 8)!;
  setWgpuTextureDescriptorDimension(descriptor, dimension);
  setWgpuTextureDescriptorDepthOrArrayLayers(descriptor, layers);
  setWgpuTextureDescriptorMipLevelCount(descriptor, levels);
  setWgpuTextureDescriptorFormat(descriptor, format);
  return descriptor;
}

// A single-sample caller target 32x16 in the state's format, as Flight's texture target is, over a
// depth24plus-stencil8 attachment.
function stencilTarget(state: WgpuRenderState): WgpuCustomRenderTarget {
  const color = createWgpuAttachmentTexture(state, 32, 16, state.format, 1)!;
  const depth = createWgpuAttachmentTexture(state, 32, 16, 'depth24plus-stencil8', 1)!;
  return createWgpuCustomRenderTarget(state, color, depth, null)!;
}

// An 8x8 rgba8unorm texture with `levels` mip levels.
function rgbaTexture(state: WgpuRenderState, levels: number): WgpuTexture {
  const descriptor = createWgpuTextureDescriptor(8, 8)!;
  setWgpuTextureDescriptorFormat(descriptor, 'rgba8unorm');
  setWgpuTextureDescriptorMipLevelCount(descriptor, levels);
  return createWgpuTexture(state, descriptor)!;
}

// An 8x8 BC1 texture with `levels` mip levels: levels 2 and 3 are 2x2 and 1x1 texels in one 4x4 block each.
function bc1Texture(state: WgpuRenderState, levels: number): WgpuTexture {
  const descriptor = createWgpuTextureDescriptor(8, 8)!;
  setWgpuTextureDescriptorFormat(descriptor, 'bc1-rgba-unorm');
  setWgpuTextureDescriptorMipLevelCount(descriptor, levels);
  return createWgpuTexture(state, descriptor)!;
}

// A render state whose mock device enables the `family` block-compression feature.
async function stateWithCompression(family: string): Promise<WgpuRenderState> {
  const state = await createWgpuRenderStateForTest();
  (state.device.features as Set<string>).add(`texture-compression-${family}`);
  return state;
}

// Binds a quad like bindQuad but with a dynamic 16-byte uniform binding over a 768-byte buffer, so each draw
// can read the uniform at offset 0, 256 or 512.
function bindDynamicQuad(draw: WgpuCustomDraw, state: WgpuRenderState): void {
  const layout = uniformLayout(state, true);
  const uniform = createWgpuBuffer(state, 768, WgpuCustomBufferUsage.UNIFORM)!;
  const vertices = createWgpuBuffer(state, 48, WgpuCustomBufferUsage.VERTEX)!;
  const pipeline = createWgpuCustomDrawRenderPipeline(draw, quadDescriptor(state, layout))!;
  expect(setWgpuCustomDrawPipeline(draw, pipeline)).toBe(true);
  expect(setWgpuCustomDrawBindGroup(draw, 0, uniformGroup(state, layout, uniform), new Uint32Array([0]))).toBe(true);
  expect(setWgpuCustomDrawVertexBuffer(draw, 0, vertices, 0)).toBe(true);
}

function drawRanges(counts: readonly number[]): WgpuCustomDrawRange[] {
  return counts.map((vertexCount) => ({ firstInstance: 0, firstVertex: 0, instanceCount: 1, vertexCount }));
}

function indexedRanges(counts: readonly number[]): WgpuCustomIndexedDrawRange[] {
  return counts.map((indexCount) => ({ baseVertex: 0, firstIndex: 0, firstInstance: 0, indexCount, instanceCount: 1 }));
}
