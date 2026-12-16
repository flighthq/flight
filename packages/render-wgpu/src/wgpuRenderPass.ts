import { allocateEntity } from '@flighthq/entity/contract';
import type { Kind } from '@flighthq/entity/contract';
import { registerNodeRenderer } from '@flighthq/render/contract';
import type { RenderProxy, RenderTargetClear } from '@flighthq/render/contract';

import type {
  WgpuColor,
  WgpuCustomDrawRecorder,
  WgpuCustomDrawTarget,
  WgpuRenderPass,
  WgpuRenderPassEncoder,
  WgpuRenderPassViewport,
  WgpuRenderState,
  WgpuRenderTarget,
  WgpuSavedPassState,
  WgpuScreenRenderTarget,
  WgpuTextureRenderTarget,
  WgpuTextureView,
} from './contract.render-wgpu-types.ts';
import { beginWgpuFrame, submitWgpuFrame } from './wgpuFrame.ts';
import { getWgpuRenderStateRuntime } from './wgpuRenderState.ts';
import { getWgpuRenderTargetSupersampleScale } from './wgpuRenderTarget.ts';
import { bindWgpuScreenRenderTarget, isWgpuScreenRenderTarget } from './wgpuScreenRenderTarget.ts';

// A custom draw lends Flight's open pass. `recorder` is what its validated commands have bound, created
// on first use; raw calls through getWgpuCustomDrawPass bypass it.
export type WgpuCustomDraw = { readonly state: WgpuRenderState; recorder: WgpuCustomDrawRecorder | null };

// Flushes queued draws before borrowing the active encoder. The pass stays open throughout the
// custom draw. Encoder commands are available through getWgpuCustomDrawPass until end.
export function beginWgpuCustomDraw(state: WgpuRenderState): WgpuCustomDraw | null {
  const runtime = getWgpuRenderStateRuntime(state);
  if (runtime.renderPass === null || runtime.passStack.length === 0 || _customDraws.has(state)) return null;
  runtime.flushPendingDraws?.(state);
  if (runtime.renderPass === null || runtime.passStack.length === 0) return null;
  const draw: WgpuCustomDraw = { state, recorder: null };
  _customDraws.set(state, draw);
  return draw;
}

export type WgpuCustomNodeRenderer = (pass: Omit<WgpuRenderPassEncoder, 'end'>, proxy: RenderProxy) => void;

// Opens a render pass into `target` and returns the handle to draw through. Aspects named in `clear` are
// overwritten with the given values; omitted aspects are preserved (loadOp 'load'). Color values are
// linear float RGBA, in the space the target holds.
//
// The pass — not the state — is what a draw entry point takes, because "which target is being drawn
// into" is a property of the pass and of nothing else:
//
//   const pass = beginWgpuRenderPass(state, screen, { color: [0.1, 0.1, 0.18, 1.0], depth: 1.0 });
//   renderWgpuScene2D(pass, root);
//   endWgpuRenderPass(pass);
//
// Passes nest across targets: an offscreen pass opened inside a screen pass suspends it, and ending the
// inner one resumes the outer with loadOp 'load'. A pass carries no 2D transform — a 2D pass that needs a
// root device transform passes it to renderWgpuScene2D as an explicit parameter.
//
// The handle is pooled: begin claims one, end returns it. Using a handle after its end is a bug, the same
// contract as every other acquire/release bracket.
export function beginWgpuRenderPass(
  state: WgpuRenderState,
  target: WgpuRenderTarget,
  clear?: Readonly<RenderTargetClear>,
): WgpuRenderPass {
  if (_customDraws.has(state)) throw new Error('beginWgpuRenderPass: a custom draw owns this pass');
  const runtime = getWgpuRenderStateRuntime(state);

  // A WebGPU pass encoder cannot be suspended, only ended; the enclosing pass is re-recorded from its
  // saved attachments when this one ends. The live encoder is read from the runtime rather than from the
  // enclosing handle, because a frame borrower shares the owner's encoder before it shares its stack.
  if (runtime.renderPass !== null) {
    runtime.renderPass.end();
    runtime.renderPass = null;
  }
  const enclosing = runtime.passStack.at(-1);
  if (enclosing !== undefined) enclosing.encoder = null;

  const ownsFrame = runtime.commandEncoder === null;
  beginWgpuFrame(state);

  const saved: WgpuSavedPassState = {
    clipForms: runtime.clipForms,
    colorFormat: runtime.currentColorFormat,
    currentMaskDepth: runtime.currentMaskDepth,
    currentScissorRect: runtime.currentScissorRect,
    maskWriteMode: runtime.maskWriteMode,
    renderTarget: runtime.currentRenderTarget,
    renderTargetViewport: runtime.renderTargetViewport,
    scissorStack: runtime.scissorStack,
  };

  const colorView = bindWgpuRenderPassTarget(state, target);
  const pass = acquireWgpuRenderPassHandle(state, target, colorView, saved, ownsFrame);
  const scale = getWgpuRenderTargetSupersampleScale(target);
  pass.viewport = { height: target.height / scale, width: target.width / scale };

  runtime.passStack.push(pass);
  runtime.currentRenderTarget = target;
  runtime.currentColorFormat = target.format;
  runtime.renderTargetViewport = pass.viewport;
  // A pass owns its logical clip unwind state. Inheriting the enclosing entries would let a nested pass
  // pop clips it never pushed, desynchronizing the logical and hardware stacks once the outer resumes.
  runtime.clipForms = [];
  runtime.currentMaskDepth = 0;
  runtime.maskWriteMode = false;
  runtime.currentScissorRect = null;
  runtime.scissorStack = [];

  pass.encoder = recordWgpuRenderPassEncoder(state, target, colorView, clear);
  pass.physicalScissor = [0, 0, target.width, target.height];
  runtime.renderPass = pass.encoder;
  return pass;
}

export function endWgpuCustomDraw(draw: WgpuCustomDraw): void {
  const { state } = draw;
  if (_customDraws.get(state) !== draw) return;
  _customDraws.delete(state);
  const runtime = getWgpuRenderStateRuntime(state);
  const pass = runtime.renderPass!;
  const record = runtime.passStack.at(-1)!;
  const { width, height } = record.target;
  pass.setViewport(0, 0, width, height, 0, 1);
  pass.setStencilReference(runtime.currentMaskDepth);
  pass.setBlendConstant?.([0, 0, 0, 0]);
  pass.setScissorRect(...record.physicalScissor);
}

// Ends the pass: closes its encoder, restores the enclosing pass state, and resumes the enclosing pass
// (re-recorded with loadOp 'load') if there is one. When this pass opened the frame, its end also submits
// it — a caller that opened the frame itself with beginWgpuFrame submits it itself, which is how a
// multi-pass recipe still costs one submit. Ending a pass twice, or out of order, throws: an unbalanced
// bracket is a programmer error, and accepting it silently hides a leaked pass.
export function endWgpuRenderPass(pass: WgpuRenderPass): void {
  const state = pass.state;
  if (_customDraws.has(state)) throw new Error('endWgpuRenderPass: a custom draw owns this pass');
  const runtime = getWgpuRenderStateRuntime(state);
  if (runtime.passStack.at(-1) !== pass) {
    throw new Error('endWgpuRenderPass: this pass is not the innermost open pass');
  }
  runtime.passStack.pop();

  if (pass.encoder !== null) {
    pass.encoder.end();
    pass.encoder = null;
  }
  runtime.renderPass = null;

  const saved = pass.saved;
  runtime.currentRenderTarget = saved.renderTarget;
  runtime.currentColorFormat = saved.colorFormat;
  runtime.renderTargetViewport = saved.renderTargetViewport;
  runtime.clipForms = saved.clipForms;
  runtime.currentMaskDepth = saved.currentMaskDepth;
  runtime.maskWriteMode = saved.maskWriteMode;
  runtime.currentScissorRect = saved.currentScissorRect;
  runtime.scissorStack = saved.scissorStack;

  const enclosing = runtime.passStack.at(-1);
  if (enclosing !== undefined) resumeWgpuRenderPass(enclosing);

  const ownsFrame = pass.ownsFrame;
  releaseWgpuRenderPassHandle(pass);
  if (ownsFrame) submitWgpuFrame(state);
}

// The pass a draw entered through, when a caller holds the state rather than the handle: a registered
// renderer is dispatched with the state, and the active pass is what tells it where its draw lands.
// Null outside any pass.
export function getWgpuActiveRenderPass(state: WgpuRenderState): WgpuRenderPass | null {
  return getWgpuRenderStateRuntime(state).passStack.at(-1) ?? null;
}

// Lends the live pass encoder: the explicit escape from the validated commands. Raw calls change what the
// pass has bound, so the draw's validated commands forget their pipeline, bind groups and buffers, and
// must set them again before their next draw.
export function getWgpuCustomDrawPass(draw: WgpuCustomDraw): Omit<WgpuRenderPassEncoder, 'end'> | null {
  if (_customDraws.get(draw.state) !== draw) return null;
  const recorder = draw.recorder;
  if (recorder !== null) {
    recorder.pipeline = null;
    recorder.bindGroups.clear();
    recorder.vertexBuffers.clear();
    recorder.indexBuffer = null;
  }
  function pass(): WgpuRenderPassEncoder {
    if (_customDraws.get(draw.state) !== draw) throw new Error('The custom draw has ended');
    return getWgpuRenderStateRuntime(draw.state).renderPass!;
  }
  return {
    draw: (...args) => pass().draw(...args),
    drawIndexed: (...args) => pass().drawIndexed(...args),
    setBindGroup: (...args) => pass().setBindGroup(...args),
    setBlendConstant: (color) => pass().setBlendConstant?.(color),
    setIndexBuffer: (...args) => pass().setIndexBuffer(...args),
    setPipeline: (pipeline) => pass().setPipeline(pipeline),
    setScissorRect: (...args) => pass().setScissorRect(...args),
    setStencilReference: (reference) => pass().setStencilReference(reference),
    setVertexBuffer: (...args) => pass().setVertexBuffer(...args),
    setViewport: (...args) => pass().setViewport(...args),
  };
}

// The formats, sample count and stencil reference a custom draw's pipelines must match, or null for an
// ended draw.
export function getWgpuCustomDrawTarget(draw: WgpuCustomDraw): WgpuCustomDrawTarget | null {
  if (_customDraws.get(draw.state) !== draw) return null;
  const runtime = getWgpuRenderStateRuntime(draw.state);
  const pass = runtime.passStack[runtime.passStack.length - 1];
  // Attachments in one pass share a sample count, so the depth-stencil texture reports the pass's.
  const depthStencil = pass.target.depthStencilTexture;
  return {
    colorFormat: pass.target.format,
    depthStencilFormat: depthStencil.format,
    height: depthStencil.height,
    sampleCount: depthStencil.sampleCount,
    stencilReference: runtime.currentMaskDepth,
    width: depthStencil.width,
  };
}

// The logical extent of the innermost open pass — the space 2D transforms, projections, and scissor
// rectangles are expressed in, whether the pass is supersampled or not. Throws outside a pass: a draw
// with no target bound is API misuse, and inventing a canvas-sized default hides it until the picture
// comes out the wrong size.
export function getWgpuRenderPassViewport(state: WgpuRenderState): Readonly<WgpuRenderPassViewport> {
  const viewport = getWgpuRenderStateRuntime(state).renderTargetViewport;
  if (viewport === null) throw new Error('No Wgpu render pass is open — call beginWgpuRenderPass first');
  return viewport;
}

export function registerWgpuCustomNodeRenderer(
  state: WgpuRenderState,
  kind: Kind,
  renderer: WgpuCustomNodeRenderer,
): void {
  registerNodeRenderer(state, kind, {
    createData: () => null,
    submit(active, proxy) {
      const draw = beginWgpuCustomDraw(active as WgpuRenderState);
      if (draw === null) return;
      try {
        renderer(getWgpuCustomDrawPass(draw)!, proxy);
      } finally {
        endWgpuCustomDraw(draw);
      }
    },
  });
}

// Re-records the pass's GPU encoder over the same attachments with loadOp 'load', after a suspend or an
// inner pass. Pixels already drawn are preserved; a suspended pass is resumed exactly once. A new GPU
// encoder starts with a full-target scissor, so the open clip's scissor is re-issued, and the stencil
// loads what the earlier encoder stored, so contour clips stamped before the break still gate draws.
export function resumeWgpuRenderPass(pass: WgpuRenderPass): void {
  if (_customDraws.has(pass.state)) throw new Error('resumeWgpuRenderPass: a custom draw owns this pass');
  const runtime = getWgpuRenderStateRuntime(pass.state);
  pass.colorView = bindWgpuRenderPassTarget(pass.state, pass.target);
  pass.encoder = recordWgpuRenderPassEncoder(pass.state, pass.target, pass.colorView, undefined, true);
  pass.physicalScissor = [0, 0, pass.target.width, pass.target.height];
  runtime.renderPass = pass.encoder;
  // Only a state that has set a scissor carries the restore, so clip-free scenes shake it out.
  runtime.scissorResume?.(pass.state, pass.encoder);
}

// Ends the pass's GPU encoder while leaving the pass open, so a caller can record its own render passes
// into the same frame (the effect pipeline's fullscreen passes). Pair with resumeWgpuRenderPass.
export function suspendWgpuRenderPass(pass: WgpuRenderPass): void {
  if (_customDraws.has(pass.state)) throw new Error('suspendWgpuRenderPass: a custom draw owns this pass');
  if (pass.encoder === null) return;
  pass.encoder.end();
  pass.encoder = null;
  getWgpuRenderStateRuntime(pass.state).renderPass = null;
}

const _customDraws = new WeakMap<WgpuRenderState, WgpuCustomDraw>();

function acquireWgpuRenderPassHandle(
  state: WgpuRenderState,
  target: WgpuRenderTarget,
  colorView: WgpuTextureView,
  saved: WgpuSavedPassState,
  ownsFrame: boolean,
): WgpuRenderPass {
  const pooled = _passPool.pop();
  if (pooled !== undefined) {
    pooled.colorView = colorView;
    pooled.encoder = null;
    pooled.ownsFrame = ownsFrame;
    pooled.saved = saved;
    pooled.state = state;
    pooled.target = target;
    return pooled;
  }
  const out = allocateEntity<WgpuRenderPass>();
  out.colorView = colorView;
  out.encoder = null;
  out.ownsFrame = ownsFrame;
  out.saved = saved;
  out.state = state;
  out.target = target;
  out.viewport = { height: 0, width: 0 };
  return out;
}

// Resolves the color view to attach: the swap-chain (or supersample) view for a screen target, the
// target's own view for a texture target. Screen storage is sized to its surface here, which is why a
// caller never announces a canvas resize.
function bindWgpuRenderPassTarget(state: WgpuRenderState, target: WgpuRenderTarget): WgpuTextureView {
  if (isWgpuScreenRenderTarget(target)) {
    const view = bindWgpuScreenRenderTarget(state, target);
    getWgpuRenderStateRuntime(state).frameScreenTarget = target as WgpuScreenRenderTarget;
    return view;
  }
  return (target as WgpuTextureRenderTarget).view;
}

function recordWgpuRenderPassEncoder(
  state: WgpuRenderState,
  target: Readonly<WgpuRenderTarget>,
  colorView: WgpuTextureView,
  clear: Readonly<RenderTargetClear> | undefined,
  resume: boolean = false,
): WgpuRenderPassEncoder {
  const runtime = getWgpuRenderStateRuntime(state);
  const hasColor = clear !== undefined && (clear.color !== undefined || clear.colors !== undefined);
  const encoder = runtime.commandEncoder!.beginRenderPass({
    colorAttachments: [
      {
        view: colorView,
        clearValue: resolveWgpuClearColor(clear),
        loadOp: hasColor ? 'clear' : 'load',
        storeOp: 'store',
      },
    ],
    depthStencilAttachment: {
      view: target.depthStencilView,
      depthClearValue: clear?.depth ?? 1.0,
      depthLoadOp: clear?.depth !== undefined ? 'clear' : 'load',
      depthStoreOp: 'discard',
      stencilClearValue: clear?.stencil ?? 0,
      // The stencil holds the open contour clips, so it survives a suspend or an inner pass: stored
      // by every encoder and loaded by a resumed one.
      stencilLoadOp: resume ? 'load' : 'clear',
      stencilStoreOp: 'store',
    },
  });
  encoder.setViewport(0, 0, target.width, target.height, 0, 1);
  return encoder;
}

// A released handle keeps its state/target references until the next acquire overwrites them: they are
// plain references to objects the caller still owns, and nulling them would cost the non-null field types
// that make a live handle safe to read.
function releaseWgpuRenderPassHandle(pass: WgpuRenderPass): void {
  pass.encoder = null;
  _passPool.push(pass);
}

// One color value broadcasts to every attachment; `colors` selects per attachment. WebGPU takes the
// clear through the attachment's load operation, so only attachment 0 is expressible today — the
// broadcast and the first per-attachment entry resolve to the same thing here.
function resolveWgpuClearColor(clear: Readonly<RenderTargetClear> | undefined): WgpuColor {
  const rgba = clear?.colors?.[0] ?? clear?.color;
  if (rgba === undefined) return { r: 0, g: 0, b: 0, a: 0 };
  return { r: rgba[0], g: rgba[1], b: rgba[2], a: rgba[3] };
}

// Pass handles are per-frame scaffolding, so a render loop must not allocate one per frame. The pool is
// module-scoped rather than per-state: a handle carries no device resource, only references cleared on
// release, so two states on one thread can share the free list.
const _passPool: WgpuRenderPass[] = [];
