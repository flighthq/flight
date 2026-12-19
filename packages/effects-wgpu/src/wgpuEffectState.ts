import {
  bakeColorLutForRun,
  createColorLutCache,
  fuseColorMatrices,
  getAdjustmentColorMatrix,
  isColorLutAdjustment,
} from '@flighthq/adjustments/contract';
import type { Adjustment } from '@flighthq/adjustments/contract';
import { srgbChannelToLinear } from '@flighthq/color/contract';
import type { Effect, EffectStateOptions } from '@flighthq/effects/contract';
import type { NonEntityCreateResult } from '@flighthq/entity/contract';
import {
  acquireWgpuTextureRenderTarget,
  beginWgpuRenderPass,
  createWgpuTextureRenderTarget,
  createWgpuRenderTargetPool,
  destroyWgpuTextureRenderTarget,
  destroyWgpuRenderTargetPool,
  endWgpuRenderPass,
  getWgpuActiveRenderPass,
  getWgpuRenderStateRuntime,
  resumeWgpuRenderPass,
  releaseWgpuTextureRenderTarget,
  resizeWgpuTextureRenderTarget,
} from '@flighthq/render-wgpu/contract';
import type {
  WgpuRenderPass,
  WgpuRenderState,
  WgpuTexture,
  WgpuTextureRenderTarget,
} from '@flighthq/render-wgpu/contract';
import type { RenderTargetColorSpace } from '@flighthq/render/contract';
import type { RenderTargetClear } from '@flighthq/render/contract';

import type { WgpuEffectState, WgpuEffectStateSampleCountGuard, WgpuEffectStateSkipGuard } from './types.ts';
import { _createWgpuChainInputs } from './wgpuChainInputs.ts';
import { applyColorLutPassToWgpu } from './wgpuColorLutPass.ts';
import { applyColorMatrixPassToWgpu } from './wgpuColorMatrixPass.ts';
import { drawWgpuEffectPass } from './wgpuEffectPass.ts';
import { getWgpuEffectPipeline } from './wgpuEffectProgramCache.ts';
import { getWgpuEffectRunner } from './wgpuEffectRegistry.ts';

// Opt-in post-process pipeline, the Wgpu mirror of effects-gl's effectState. The caller opens a
// pass on the screen, then:
//   beginWgpuEffectPass(pass, …) -> opens a pass into the pipeline's offscreen scene target
//   ...draw the scene tree into the returned pass...
//   endWgpuEffectPass(scenePass, pipeline, effects) -> ends it, runs the agnostic effect list
//     through the per-state registry ping-ponging pooled targets, and presents into the enclosing pass
// The default render loop imports none of this. The effect list is per-frame data; only the scene target
// and pool are retained. Depth/velocity G-buffers are not yet produced (follow-up); depth- and
// velocity-driven recipes receive null and fall back to their color-only paths.

// `clear` is the scene target's clear, given explicitly: the background is what you clear to, a per-pass
// value, not a property the render state carries around. It defaults to transparent black with the depth
// buffer reset, which is what an effect chain compositing over the frame beneath it wants.
export function beginWgpuEffectPass(
  pass: WgpuRenderPass,
  pipeline: WgpuEffectState,
  clear: Readonly<RenderTargetClear> = { color: [0, 0, 0, 0], depth: 1.0 },
  colorSpace: RenderTargetColorSpace = 'srgb',
): WgpuRenderPass {
  const state = pass.state;
  const { height: h, width: w } = pass.viewport;
  const format = pipeline.options.format === 'rgba16f' ? 'rgba16float' : state.format;

  if (pipeline.sceneTarget === null) {
    pipeline.sceneTarget = createWgpuTextureRenderTarget(state, w, h, format, colorSpace, pipeline.options.sampleCount);
  } else {
    resizeWgpuTextureRenderTarget(state, pipeline.sceneTarget, w, h, pipeline.options.sampleCount);
  }
  pipeline.sceneTarget.colorSpace = colorSpace;
  return beginWgpuRenderPass(state, pipeline.sceneTarget, colorSpace === 'linear' ? linearizeClear(clear) : clear);
}

export function createWgpuEffectState(
  state: WgpuRenderState,
  options: Readonly<EffectStateOptions> = {},
): NonEntityCreateResult<WgpuEffectState, 'descriptor'> {
  const requestedSampleCount = options.sampleCount ?? 1;
  const appliedSampleCount = requestedSampleCount > 1 ? 4 : 1;
  if (requestedSampleCount !== appliedSampleCount) {
    _sampleCountGuards.get(state)?.(state, requestedSampleCount, appliedSampleCount);
  }
  return {
    options: { ...options, sampleCount: appliedSampleCount },
    sceneTarget: null,
    pool: createWgpuRenderTargetPool(),
    lutCache: createColorLutCache(),
    lutTexture: { texture: null, size: 0, lut: null },
    velocityTexture: null,
  };
}

export function destroyWgpuEffectState(state: WgpuRenderState, pipeline: WgpuEffectState): void {
  if (pipeline.sceneTarget) {
    destroyWgpuTextureRenderTarget(pipeline.sceneTarget);
    pipeline.sceneTarget = null;
  }
  destroyWgpuRenderTargetPool(pipeline.pool);
  pipeline.lutTexture.texture?.destroy();
  pipeline.lutTexture.texture = null;
  pipeline.lutTexture.size = 0;
  pipeline.lutTexture.lut = null;
  pipeline.lutCache.signature = null;
  pipeline.lutCache.lut = null;
}

export function endWgpuEffectPass(
  scenePass: WgpuRenderPass,
  pipeline: WgpuEffectState,
  operations: ReadonlyArray<Effect | Adjustment>,
): void {
  endWgpuEffectPassToTarget(scenePass, pipeline, operations, null);
}

// Present into a borrowed texture, or the usual presentation surface for null.
export function endWgpuEffectPassToTarget(
  scenePass: WgpuRenderPass,
  pipeline: WgpuEffectState,
  operations: ReadonlyArray<Effect | Adjustment>,
  target: WgpuTextureRenderTarget | null,
): void {
  const state = scenePass.state;
  const scene = pipeline.sceneTarget;
  if (scene === null) return;

  // End the scene pass; the enclosing pass resumes with loadOp 'load' and receives the presented result.
  endWgpuRenderPass(scenePass);

  const format = scene.format;
  const descriptor = { width: scene.width, height: scene.height, format, colorSpace: scene.colorSpace };
  let source: WgpuTextureRenderTarget = scene;
  let scratchA: WgpuTextureRenderTarget | null = null;
  let scratchB: WgpuTextureRenderTarget | null = null;
  // A maximal run of consecutive pointwise adjustments fuses into ONE pass: all matrix-tier → one 4×5
  // matrix (cheaper applyColorMatrixPass); any LUT-tier member → the whole run (matrices folded in) bakes
  // into one ColorLut (applyColorLutPass). An effect (or the end of the stack) breaks the run and flushes
  // it first, preserving stack order.
  let pending: Adjustment[] = [];

  const ensureScratch = (): void => {
    if (scratchA === null) scratchA = acquireWgpuTextureRenderTarget(state, pipeline.pool, descriptor);
    if (scratchB === null) scratchB = acquireWgpuTextureRenderTarget(state, pipeline.pool, descriptor);
  };
  const flushAdjustments = (): void => {
    if (pending.length === 0) return;
    ensureScratch();
    const dest = source === scratchA ? scratchB! : scratchA!;
    if (pending.some(isColorLutAdjustment)) {
      applyColorLutPassToWgpu(state, source, dest, bakeColorLutForRun(pipeline.lutCache, pending), pipeline.lutTexture);
    } else {
      const matrices: Readonly<Float32Array>[] = [];
      for (const op of pending) {
        const matrix = getAdjustmentColorMatrix(op);
        if (matrix !== null) matrices.push(matrix);
      }
      applyColorMatrixPassToWgpu(state, source, dest, Array.from(fuseColorMatrices(matrices)));
    }
    source = dest;
    pending = [];
  };

  const chain = _createWgpuChainInputs(state, pipeline.pool, scene);
  try {
    for (const operation of operations) {
      if (getAdjustmentColorMatrix(operation) !== null || isColorLutAdjustment(operation)) {
        pending.push(operation as Adjustment);
        continue;
      }
      const runner = getWgpuEffectRunner(state, operation.kind);
      if (runner === null) {
        reportWgpuEffectStateSkip(state, operation.kind);
        continue;
      }
      flushAdjustments();
      const name = (operation as Readonly<Effect>).stepName;
      if (!name) ensureScratch();
      const dest = name ? chain.acquire(scene) : source === scratchA ? scratchB! : scratchA!;
      runner(
        {
          state,
          source,
          dest,
          pool: pipeline.pool,
          chainInputs: chain.inputs,
          // Depth/velocity G-buffers are not yet produced for Wgpu; depth/velocity-driven recipes
          // fall back to color-only when null. Wiring them is a follow-up (depth needs a sampleable
          // depth attachment; velocity a separate pass), mirroring the Gl seam.
          sceneDepthTexture: null,
          sceneVelocityTexture: pipeline.velocityTexture,
        },
        operation as Readonly<Effect>,
      );
      chain.save(name, dest);
      source = dest;
    }
    flushAdjustments();

    presentWgpuEffectResult(state, source, target);
    // The effect chain recorded its fullscreen passes beside the enclosing pass; hand that pass its
    // encoder back so the caller's own end closes a live bracket.
    const enclosing = getWgpuActiveRenderPass(state);
    if (enclosing !== null && enclosing.encoder === null) resumeWgpuRenderPass(enclosing);
  } finally {
    chain.release();
  }
  if (scratchA !== null) releaseWgpuTextureRenderTarget(pipeline.pool, scratchA);
  if (scratchB !== null) releaseWgpuTextureRenderTarget(pipeline.pool, scratchB);
}

// The diagnostics seam for sample-count substitutions. Core stays free of warning strings and
// @flighthq/log; the separately-importable guard module installs the reporter when wanted.
export function setWgpuEffectStateSampleCountGuard(
  state: WgpuRenderState,
  guard: WgpuEffectStateSampleCountGuard | null,
): void {
  if (guard === null) _sampleCountGuards.delete(state);
  else _sampleCountGuards.set(state, guard);
}

// Sets the velocity G-buffer the pipeline feeds to velocity-driven effects this frame, or null to
// clear it. The Wgpu mirror of setGlEffectVelocityTexture.
// The diagnostics seam. Core stays message-free; enableWgpuEffectGuards installs the reporter that
// turns a dropped effect into a caller-facing warning. Mirrors setWgpuEffectApplicationGuard, which
// covers the render-texture path — this one covers the pipeline path, where the drop is a bare `continue`.
export function setWgpuEffectStateSkipGuard(state: WgpuRenderState, guard: WgpuEffectStateSkipGuard | null): void {
  if (guard === null) _skipGuards.delete(state);
  else _skipGuards.set(state, guard);
}

export function setWgpuEffectVelocityTexture(pipeline: WgpuEffectState, texture: WgpuTexture | null): void {
  pipeline.velocityTexture = texture;
}

// Presents the final effect result into the enclosing pass. Draws source into that pass's color
// attachment (dest null → the active pass's colorView) with replace blend, overwriting its pixels.
//
// REPLACE, not premultiplied compositing, and the difference is visible. The scene target already holds
// the finished frame; compositing it over the enclosing attachment lets that attachment's clear show
// through wherever the frame's own alpha is zero. A fixed-function Darken (MIN with ONE/ONE) drives a
// zero-coverage pixel to (0,0,0,0) by design, so a premultiplied present turned the black it had just
// computed back into the enclosing clear — tracking the clear colour exactly, 0x10 reading 16 and 0x40
// reading 64, while WebGL wrote black. Canvas clears then draws 1:1 and Gl presents unblended; this is
// the same contract.
function presentWgpuEffectResult(
  state: WgpuRenderState,
  source: Readonly<WgpuTextureRenderTarget>,
  target: WgpuTextureRenderTarget | null,
): void {
  const runtime = getWgpuRenderStateRuntime(state);
  if (runtime.commandEncoder === null) return;
  const linear = source.colorSpace === 'linear';
  const pipeline = getWgpuEffectPipeline(
    state,
    linear ? 'effect.present.linear' : 'effect.present',
    linear ? LINEAR_PRESENT_FRAGMENT_WGSL : PRESENT_FRAGMENT_WGSL,
    'replace',
  );
  drawWgpuEffectPass(state, source as WgpuTextureRenderTarget, target, pipeline, () => {});
}

const PRESENT_FRAGMENT_WGSL = /* wgsl */ `
struct Uniforms { _u : f32, _pad0 : f32, _pad1 : f32, _pad2 : f32, }
@group(0) @binding(0) var<uniform> uni : Uniforms;
@group(1) @binding(0) var tex : texture_2d<f32>;
@group(1) @binding(1) var smp : sampler;

@fragment
fn fs_main(@location(0) uv : vec2f) -> @location(0) vec4f {
  return textureSampleLevel(tex, smp, uv, 0.0);
}`;

const LINEAR_PRESENT_FRAGMENT_WGSL = /* wgsl */ `
struct Uniforms { _u : f32, _pad0 : f32, _pad1 : f32, _pad2 : f32, }
@group(0) @binding(0) var<uniform> uni : Uniforms;
@group(1) @binding(0) var tex : texture_2d<f32>;
@group(1) @binding(1) var smp : sampler;

fn linearToSrgb(c0 : vec3f) -> vec3f {
  let c = max(c0, vec3f(0.0));
  let low = c * 12.92;
  let high = 1.055 * pow(c, vec3f(1.0 / 2.4)) - 0.055;
  return mix(low, high, step(vec3f(0.0031308), c));
}

@fragment
fn fs_main(@location(0) uv : vec2f) -> @location(0) vec4f {
  let linear = textureSampleLevel(tex, smp, uv, 0.0);
  return vec4f(linearToSrgb(linear.rgb), linear.a);
}`;

function reportWgpuEffectStateSkip(state: WgpuRenderState, kind: string): void {
  _skipGuards.get(state)?.(state, kind);
}

function linearizeClear(clear: Readonly<RenderTargetClear>): RenderTargetClear {
  const out: RenderTargetClear = {};
  if (clear.color !== undefined) {
    const [r, g, b, a] = clear.color;
    out.color = [srgbChannelToLinear(r), srgbChannelToLinear(g), srgbChannelToLinear(b), a];
  }
  if (clear.colors !== undefined) {
    out.colors = clear.colors.map((c) =>
      c === undefined
        ? undefined
        : [srgbChannelToLinear(c[0]), srgbChannelToLinear(c[1]), srgbChannelToLinear(c[2]), c[3]],
    );
  }
  if (clear.depth !== undefined) out.depth = clear.depth;
  if (clear.stencil !== undefined) out.stencil = clear.stencil;
  return out;
}

const _skipGuards = new WeakMap<WgpuRenderState, WgpuEffectStateSkipGuard>();
const _sampleCountGuards = new WeakMap<WgpuRenderState, WgpuEffectStateSampleCountGuard>();
