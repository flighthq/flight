import { createMatrix } from '@flighthq/geometry/contract';
import { getOrCreateRenderProxy2D } from '@flighthq/render/contract';
import { createDisplayObject } from '@flighthq/scene2d/contract';

import type { WgpuColorDict } from './contract.render-wgpu-types.ts';
import type { WgpuCustomRenderTarget, WgpuRenderState } from './contract.render-wgpu-types.ts';
import { createWgpuAttachmentTexture, createWgpuCustomRenderTarget } from './wgpuCustomDrawResources.ts';
import { beginWgpuFrame, submitWgpuFrame } from './wgpuFrame.ts';
import {
  beginWgpuCustomDraw,
  beginWgpuCustomRenderTargetDraw,
  beginWgpuRenderPass,
  endWgpuCustomDraw,
  endWgpuCustomRenderTargetDraw,
  endWgpuRenderPass,
  getWgpuActiveRenderPass,
  getWgpuCustomDrawPass,
  getWgpuCustomDrawTarget,
  getWgpuRenderPassViewport,
  registerWgpuCustomNodeRenderer,
  resumeWgpuRenderPass,
  suspendWgpuRenderPass,
} from './wgpuRenderPass.ts';
import { getWgpuRenderStateRuntime } from './wgpuRenderState.ts';
import { applyWgpuScissorRect, pushWgpuScissorRect, setWgpuRenderPassScissorRect } from './wgpuScissor.ts';
import {
  beginWgpuScreenRenderPassForTest,
  createWgpuRenderStateForTest,
  createWgpuScreenRenderTargetForTest,
  installWgpuMock,
} from './wgpuTestHelper.ts';
import { createWgpuTextureRenderTarget } from './wgpuTextureRenderTarget.ts';

beforeAll(() => {
  installWgpuMock();
});

describe('beginWgpuCustomDraw', () => {
  it('flushes, lends the live encoder, and revokes the loan while preserving the pass', async () => {
    const state = await createWgpuRenderStateForTest();
    expect(beginWgpuCustomDraw(state)).toBeNull();
    const pass = beginWgpuRenderPass(state, createWgpuTextureRenderTarget(state, 32, 16));
    const flush = vi.fn();
    getWgpuRenderStateRuntime(state).flushPendingDraws = flush;
    const encoder = pass.encoder!;
    const scissor = vi.spyOn(encoder, 'setScissorRect');
    const close = vi.spyOn(encoder, 'end');

    const draw = beginWgpuCustomDraw(state)!;
    expect(flush).toHaveBeenCalledTimes(1);
    expect(flush).toHaveBeenCalledWith(state);
    expect(beginWgpuCustomDraw(state)).toBeNull();
    expect(() => endWgpuRenderPass(pass)).toThrow(/custom draw owns this pass/);
    const borrowed = getWgpuCustomDrawPass(draw)!;
    borrowed.setScissorRect(0, 0, 1, 1);
    expect(scissor).toHaveBeenLastCalledWith(0, 0, 1, 1);

    endWgpuCustomDraw(draw);
    expect(close).not.toHaveBeenCalled();
    expect(scissor).toHaveBeenLastCalledWith(0, 0, 32, 16);
    expect(getWgpuActiveRenderPass(state)).toBe(pass);
    expect(getWgpuCustomDrawPass(draw)).toBeNull();
    expect(() => borrowed.draw(3)).toThrow(/custom draw has ended/);
    endWgpuRenderPass(pass);
  });
});

describe('beginWgpuCustomRenderTargetDraw', () => {
  it('opens its own pass on the caller attachments with the caller clear values', async () => {
    const state = await createWgpuRenderStateForTest();
    const encoder = state.device.createCommandEncoder();
    vi.spyOn(state.device, 'createCommandEncoder').mockReturnValue(encoder);
    const begin = vi.spyOn(encoder, 'beginRenderPass');
    const target = callerTarget(state, 4);
    const draw = beginWgpuCustomRenderTargetDraw(state, target, { color: [0, 0, 0, 1], depth: 0.5, stencil: 3 })!;
    const descriptor = begin.mock.lastCall![0];
    expect(descriptor.colorAttachments[0]!.resolveTarget).toBe(target.resolveView);
    expect(descriptor.colorAttachments[0]!.loadOp).toBe('clear');
    expect(descriptor.depthStencilAttachment).toMatchObject({
      depthClearValue: 0.5,
      depthLoadOp: 'clear',
      depthStoreOp: 'store',
      stencilClearValue: 3,
      stencilLoadOp: 'clear',
      stencilStoreOp: 'store',
    });
    expect(getWgpuCustomDrawTarget(draw)).toEqual(target.target);
    expect(beginWgpuCustomDraw(state)).toBeNull();
    expect(endWgpuCustomRenderTargetDraw(draw)).toBe(true);
  });

  it('refuses a target made on another device', async () => {
    const state = await createWgpuRenderStateForTest();
    const other = await createWgpuRenderStateForTest();
    expect(beginWgpuCustomRenderTargetDraw(state, callerTarget(other, 1))).toBeNull();
  });
});

describe('beginWgpuRenderPass', () => {
  it('reports the target extent as the pass viewport', async () => {
    const state = await createWgpuRenderStateForTest();
    const outer = beginWgpuScreenRenderPassForTest(state);
    const pass = beginWgpuRenderPass(state, createWgpuTextureRenderTarget(state, 64, 64));

    expect(pass.viewport.width).toBe(64);
    expect(getWgpuRenderStateRuntime(state).renderTargetViewport?.width).toBe(64);

    endWgpuRenderPass(pass);
    endWgpuRenderPass(outer);
  });

  // The viewport is LOGICAL, not the storage extent. A supersampled target is allocated at 2x per axis,
  // and a projection that divided by that physical width would map logical x = 800 to NDC 0 — the scene
  // filling a quarter of its own target, which is exactly the defect the derived scale exists to prevent.
  it('reports the logical extent for a supersampled target, not its physical storage', async () => {
    const state = await createWgpuRenderStateForTest();
    const outer = beginWgpuScreenRenderPassForTest(state);
    const target = createWgpuTextureRenderTarget(state, 400, 300, state.format, 'srgb', 4);
    const pass = beginWgpuRenderPass(state, target);

    expect(target.width).toBe(800);
    expect(pass.viewport).toEqual({ height: 300, width: 400 });

    endWgpuRenderPass(pass);
    endWgpuRenderPass(outer);
  });

  it('passes float RGBA clear values through to the GPU color attachment', async () => {
    const state = await createWgpuRenderStateForTest();
    const outer = beginWgpuScreenRenderPassForTest(state);
    const beginRenderPass = vi.spyOn(getWgpuRenderStateRuntime(state).commandEncoder!, 'beginRenderPass');
    const target = createWgpuTextureRenderTarget(state, 32, 32, state.format, 'linear');

    const pass = beginWgpuRenderPass(state, target, { color: [0.25, 0.5, 0.75, 1.0] });

    const attachment = Array.from(beginRenderPass.mock.calls.at(-1)![0].colorAttachments)[0]!;
    const clearValue = attachment.clearValue as WgpuColorDict;
    expect([clearValue.r, clearValue.g, clearValue.b, clearValue.a]).toEqual([0.25, 0.5, 0.75, 1.0]);
    expect(attachment.loadOp).toBe('clear');

    endWgpuRenderPass(pass);
    endWgpuRenderPass(outer);
  });

  it('preserves the target when no clear is given', async () => {
    const state = await createWgpuRenderStateForTest();
    const outer = beginWgpuScreenRenderPassForTest(state);
    const beginRenderPass = vi.spyOn(getWgpuRenderStateRuntime(state).commandEncoder!, 'beginRenderPass');

    const pass = beginWgpuRenderPass(state, createWgpuTextureRenderTarget(state, 32, 32));

    const attachment = Array.from(beginRenderPass.mock.calls.at(-1)![0].colorAttachments)[0]!;
    expect(attachment.loadOp).toBe('load');

    endWgpuRenderPass(pass);
    endWgpuRenderPass(outer);
  });

  it('opens the frame when none is open, and leaves an explicitly opened frame to its owner', async () => {
    const state = await createWgpuRenderStateForTest();
    const owning = beginWgpuScreenRenderPassForTest(state);
    expect(owning.ownsFrame).toBe(true);
    endWgpuRenderPass(owning);
    expect(getWgpuRenderStateRuntime(state).commandEncoder).toBeNull();

    beginWgpuFrame(state);
    const borrowed = beginWgpuScreenRenderPassForTest(state);
    expect(borrowed.ownsFrame).toBe(false);
    endWgpuRenderPass(borrowed);
    // The frame outlives the pass, which is what lets a shadow pass and a screen pass share one submit.
    expect(getWgpuRenderStateRuntime(state).commandEncoder).not.toBeNull();
    submitWgpuFrame(state);
  });
});

describe('endWgpuCustomDraw', () => {
  it('restores the physical scissor previously programmed on a supersampled encoder', async () => {
    const state = await createWgpuRenderStateForTest();
    const target = createWgpuTextureRenderTarget(state, 32, 16, state.format, 'srgb', 4);
    const pass = beginWgpuRenderPass(state, target);
    const encoder = pass.encoder!;
    const scissor = vi.spyOn(encoder, 'setScissorRect');
    setWgpuRenderPassScissorRect(state, encoder, 2, 3, 10, 4);
    const saved = scissor.mock.calls.at(-1);

    const draw = beginWgpuCustomDraw(state)!;
    getWgpuCustomDrawPass(draw)!.setScissorRect(0, 0, 1, 1);
    endWgpuCustomDraw(draw);

    expect(saved).toEqual([4, 6, 20, 8]);
    expect(scissor.mock.calls.at(-1)).toEqual(saved);
    endWgpuRenderPass(pass);
  });
});

describe('endWgpuCustomRenderTargetDraw', () => {
  it('submits the caller pass, leaves Flight state untouched and refuses a Flight or ended draw', async () => {
    const state = await createWgpuRenderStateForTest();
    const submit = vi.spyOn(state.device.queue, 'submit');
    const pass = beginWgpuRenderPass(state, createWgpuTextureRenderTarget(state, 32, 16));
    const flightEncoder = pass.encoder!;
    const draw = beginWgpuCustomRenderTargetDraw(state, callerTarget(state, 1))!;
    expect(draw.encoder).not.toBeNull();
    expect(draw.encoder).not.toBe(flightEncoder);
    expect(endWgpuCustomRenderTargetDraw(draw)).toBe(true);
    expect(submit).toHaveBeenCalledTimes(1);
    expect(endWgpuCustomRenderTargetDraw(draw)).toBe(false);
    expect(getWgpuRenderStateRuntime(state).renderPass).toBe(flightEncoder);
    const flight = beginWgpuCustomDraw(state)!;
    expect(endWgpuCustomRenderTargetDraw(flight)).toBe(false);
    expect(getWgpuCustomDrawTarget(flight)).toBeNull();
    endWgpuRenderPass(pass);
  });
});

describe('endWgpuRenderPass', () => {
  it('restores the enclosing target, viewport, and clip state', async () => {
    const state = await createWgpuRenderStateForTest();
    const screen = createWgpuScreenRenderTargetForTest(state);
    const outer = beginWgpuRenderPass(state, screen, { color: [0, 0, 0, 0] });
    const runtime = getWgpuRenderStateRuntime(state);
    runtime.currentScissorRect = { height: 10, width: 10, x: 0, y: 0 };

    const inner = beginWgpuRenderPass(state, createWgpuTextureRenderTarget(state, 32, 32));
    expect(runtime.currentScissorRect).toBeNull();
    endWgpuRenderPass(inner);

    expect(runtime.currentRenderTarget).toBe(screen);
    expect(runtime.renderTargetViewport).toEqual({ height: 600, width: 800 });
    expect(runtime.currentScissorRect).toEqual({ height: 10, width: 10, x: 0, y: 0 });

    endWgpuRenderPass(outer);
    expect(runtime.currentRenderTarget).toBeNull();
    expect(runtime.renderTargetViewport).toBeNull();
  });

  it('resumes the enclosing pass with a fresh encoder that preserves its pixels', async () => {
    // A WebGPU pass encoder cannot be reopened, so the enclosing pass is re-recorded — and it must load
    // rather than clear, or every nested offscreen pass would wipe the frame that surrounds it.
    const state = await createWgpuRenderStateForTest();
    const outer = beginWgpuScreenRenderPassForTest(state);
    const runtime = getWgpuRenderStateRuntime(state);
    const suspendedEncoder = outer.encoder;

    const inner = beginWgpuRenderPass(state, createWgpuTextureRenderTarget(state, 32, 32));
    expect(outer.encoder).toBeNull();
    const beginRenderPass = vi.spyOn(runtime.commandEncoder!, 'beginRenderPass');
    endWgpuRenderPass(inner);

    expect(outer.encoder).not.toBeNull();
    expect(outer.encoder).not.toBe(suspendedEncoder);
    expect(runtime.renderPass).toBe(outer.encoder);
    expect(Array.from(beginRenderPass.mock.calls.at(-1)![0].colorAttachments)[0]!.loadOp).toBe('load');

    endWgpuRenderPass(outer);
  });

  it('submits the frame it opened, and only that frame', async () => {
    const state = await createWgpuRenderStateForTest();
    const outer = beginWgpuScreenRenderPassForTest(state);
    const inner = beginWgpuRenderPass(state, createWgpuTextureRenderTarget(state, 16, 16));

    endWgpuRenderPass(inner);
    expect(getWgpuRenderStateRuntime(state).commandEncoder).not.toBeNull();

    endWgpuRenderPass(outer);
    expect(getWgpuRenderStateRuntime(state).commandEncoder).toBeNull();
  });

  it('refuses a pass that is not the innermost open one', async () => {
    const state = await createWgpuRenderStateForTest();
    const outer = beginWgpuScreenRenderPassForTest(state);
    const inner = beginWgpuRenderPass(state, createWgpuTextureRenderTarget(state, 16, 16));

    expect(() => endWgpuRenderPass(outer)).toThrow(/innermost open pass/);

    endWgpuRenderPass(inner);
    endWgpuRenderPass(outer);
  });
});

describe('getWgpuActiveRenderPass', () => {
  it('names the innermost open pass and nothing outside a bracket', async () => {
    const state = await createWgpuRenderStateForTest();
    expect(getWgpuActiveRenderPass(state)).toBeNull();

    const outer = beginWgpuScreenRenderPassForTest(state);
    expect(getWgpuActiveRenderPass(state)).toBe(outer);
    const inner = beginWgpuRenderPass(state, createWgpuTextureRenderTarget(state, 16, 16));
    expect(getWgpuActiveRenderPass(state)).toBe(inner);

    endWgpuRenderPass(inner);
    expect(getWgpuActiveRenderPass(state)).toBe(outer);
    endWgpuRenderPass(outer);
    expect(getWgpuActiveRenderPass(state)).toBeNull();
  });
});

describe('getWgpuCustomDrawPass', () => {
  it('revokes the borrowed commands when the custom draw ends', async () => {
    const state = await createWgpuRenderStateForTest();
    const pass = beginWgpuRenderPass(state, createWgpuTextureRenderTarget(state, 32, 16));
    const draw = beginWgpuCustomDraw(state)!;
    const encoder = getWgpuCustomDrawPass(draw)!;
    expect(encoder).not.toHaveProperty('end');
    endWgpuCustomDraw(draw);
    expect(getWgpuCustomDrawPass(draw)).toBeNull();
    expect(() => encoder.draw(3)).toThrow(/custom draw has ended/);
    endWgpuRenderPass(pass);
  });
});

describe('getWgpuCustomDrawTarget', () => {
  it('reports the live attachments of the active pass, single-sample even when supersampled', async () => {
    const state = await createWgpuRenderStateForTest();
    for (const sampleCount of [1, 4]) {
      const target = createWgpuTextureRenderTarget(state, 32, 16, undefined, undefined, sampleCount);
      const pass = beginWgpuRenderPass(state, target);
      const draw = beginWgpuCustomDraw(state)!;
      // A supersampled target renders at twice the extent.
      const scale = sampleCount > 1 ? 2 : 1;
      expect(getWgpuCustomDrawTarget(draw)).toEqual({
        callerOwned: false,
        colorFormat: target.format,
        depthStencilFormat: 'depth24plus-stencil8',
        height: 16 * scale,
        sampleCount: 1,
        stencilReference: 0,
        width: 32 * scale,
      });
      endWgpuCustomDraw(draw);
      endWgpuRenderPass(pass);
    }
  });

  it('reports the stencil reference of the enclosing clip', async () => {
    const state = await createWgpuRenderStateForTest();
    const pass = beginWgpuRenderPass(state, createWgpuTextureRenderTarget(state, 32, 16));
    getWgpuRenderStateRuntime(state).currentMaskDepth = 2;
    const draw = beginWgpuCustomDraw(state)!;
    expect(getWgpuCustomDrawTarget(draw)!.stencilReference).toBe(2);
    endWgpuCustomDraw(draw);
    getWgpuRenderStateRuntime(state).currentMaskDepth = 0;
    endWgpuRenderPass(pass);
  });

  it('returns null once the custom draw ends', async () => {
    const state = await createWgpuRenderStateForTest();
    const pass = beginWgpuRenderPass(state, createWgpuTextureRenderTarget(state, 32, 16));
    const draw = beginWgpuCustomDraw(state)!;
    endWgpuCustomDraw(draw);
    expect(getWgpuCustomDrawTarget(draw)).toBeNull();
    endWgpuRenderPass(pass);
  });
});

describe('getWgpuRenderPassViewport', () => {
  it('throws outside a pass rather than inventing a canvas-sized default', async () => {
    // A draw with no target bound is API misuse; a default extent would hide it until the picture came
    // out the wrong size, with nothing in the failure naming the missing begin.
    const state = await createWgpuRenderStateForTest();
    expect(() => getWgpuRenderPassViewport(state)).toThrow(/beginWgpuRenderPass/);
  });

  it('reports the innermost pass extent', async () => {
    const state = await createWgpuRenderStateForTest();
    const outer = beginWgpuScreenRenderPassForTest(state);
    expect(getWgpuRenderPassViewport(state)).toEqual({ height: 600, width: 800 });

    const inner = beginWgpuRenderPass(state, createWgpuTextureRenderTarget(state, 40, 20));
    expect(getWgpuRenderPassViewport(state)).toEqual({ height: 20, width: 40 });

    endWgpuRenderPass(inner);
    endWgpuRenderPass(outer);
  });
});

describe('registerWgpuCustomNodeRenderer', () => {
  it('invokes the renderer with the active encoder and the prepared node', async () => {
    const state = await createWgpuRenderStateForTest();
    const node = createDisplayObject();
    node.kind = 'flight.test.CustomWgpuDraw';
    const renderer = vi.fn();
    registerWgpuCustomNodeRenderer(state, node.kind, renderer);
    const proxy = getOrCreateRenderProxy2D(state, node);

    proxy.renderer!.submit(state, proxy);
    expect(renderer).not.toHaveBeenCalled();

    const pass = beginWgpuRenderPass(state, createWgpuTextureRenderTarget(state, 32, 16));
    proxy.renderer!.submit(state, proxy);

    expect(renderer).toHaveBeenCalledTimes(1);
    expect(renderer.mock.calls[0]?.[1]).toBe(proxy);
    expect(() => renderer.mock.calls[0]?.[0].draw(3)).toThrow(/custom draw has ended/);
    endWgpuRenderPass(pass);
  });
});

describe('resumeWgpuRenderPass', () => {
  it('reopens a suspended pass over the same target', async () => {
    const state = await createWgpuRenderStateForTest();
    const pass = beginWgpuScreenRenderPassForTest(state);
    const target = pass.target;
    suspendWgpuRenderPass(pass);

    resumeWgpuRenderPass(pass);

    expect(pass.encoder).not.toBeNull();
    expect(pass.target).toBe(target);
    expect(getWgpuRenderStateRuntime(state).renderPass).toBe(pass.encoder);
    endWgpuRenderPass(pass);
  });

  it('re-issues the open clip scissor after an inner pass ends', async () => {
    const state = await createWgpuRenderStateForTest();
    const outer = beginWgpuScreenRenderPassForTest(state);
    pushWgpuScissorRect(state, { height: 40, width: 30, x: 10, y: 20 });
    applyWgpuScissorRect(state, outer.encoder!);

    const inner = beginWgpuRenderPass(state, createWgpuTextureRenderTarget(state, 32, 32));
    endWgpuRenderPass(inner);

    expect(outer.physicalScissor).toEqual([10, 20, 30, 40]);
    endWgpuRenderPass(outer);
  });

  it('leaves a never-clipped pass at the full-target scissor without a restore', async () => {
    const state = await createWgpuRenderStateForTest();
    const outer = beginWgpuScreenRenderPassForTest(state);
    const runtime = getWgpuRenderStateRuntime(state);
    const inner = beginWgpuRenderPass(state, createWgpuTextureRenderTarget(state, 32, 32));
    endWgpuRenderPass(inner);

    expect(runtime.scissorResume).toBeUndefined();
    expect(outer.physicalScissor).toEqual([0, 0, 800, 600]);
    endWgpuRenderPass(outer);
  });

  it('loads the stencil the suspended encoder stored, so open contour clips still gate draws', async () => {
    const state = await createWgpuRenderStateForTest();
    const pass = beginWgpuScreenRenderPassForTest(state);
    const runtime = getWgpuRenderStateRuntime(state);
    const beginRenderPass = vi.spyOn(runtime.commandEncoder!, 'beginRenderPass');
    suspendWgpuRenderPass(pass);

    resumeWgpuRenderPass(pass);

    const attachment = beginRenderPass.mock.calls.at(-1)![0].depthStencilAttachment!;
    expect([attachment.stencilLoadOp, attachment.stencilStoreOp]).toEqual(['load', 'store']);
    endWgpuRenderPass(pass);
  });
});

describe('suspendWgpuRenderPass', () => {
  it('closes the encoder while leaving the pass open', async () => {
    // The effect pipeline records its own fullscreen passes into the frame, which it can only do while
    // no other pass encoder is recording.
    const state = await createWgpuRenderStateForTest();
    const pass = beginWgpuScreenRenderPassForTest(state);

    suspendWgpuRenderPass(pass);

    expect(pass.encoder).toBeNull();
    expect(getWgpuRenderStateRuntime(state).renderPass).toBeNull();
    expect(getWgpuActiveRenderPass(state)).toBe(pass);

    resumeWgpuRenderPass(pass);
    endWgpuRenderPass(pass);
  });
});

function callerTarget(state: WgpuRenderState, samples: number): WgpuCustomRenderTarget {
  const color = createWgpuAttachmentTexture(state, 8, 4, 'rgba8unorm', samples)!;
  const depth = createWgpuAttachmentTexture(state, 8, 4, 'depth24plus-stencil8', samples)!;
  const resolve = samples > 1 ? createWgpuAttachmentTexture(state, 8, 4, 'rgba8unorm', 1)! : null;
  return createWgpuCustomRenderTarget(state, color, depth, resolve)!;
}
