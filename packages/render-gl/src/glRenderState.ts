import { allocateEntity } from '@flighthq/entity/contract';
import type { EntityConstruction } from '@flighthq/entity/contract';
import { EntityRuntimeKey } from '@flighthq/entity/contract';
import {
  createRenderState as _createRenderState,
  createRenderStateRuntime,
  destroyRenderState,
} from '@flighthq/render/contract';

import type {
  GlColorAdjustmentMaterialFeature,
  GlColorAdjustmentMaterialFeatureGuard,
  GlContextRuntime,
  GlContextState,
  GlRenderRegistries,
  GlRenderState,
  GlRenderStateOptions,
  GlRenderStateRuntime,
} from './contract.render-gl-types.ts';
import type { GlContext } from './types.ts';

export function buildGlRenderRegistries(options: Readonly<GlRenderStateOptions>): GlRenderRegistries {
  const registries = {} as GlRenderRegistries;
  if (options.canvasShapeCommands !== undefined) registries.canvasShapeCommands = new Map(options.canvasShapeCommands);
  if (options.colorAdjustments !== undefined) registries.colorAdjustments = options.colorAdjustments;
  if (options.colorAdjustmentUnsupportedGuard !== undefined)
    registries.colorAdjustmentUnsupportedGuard = options.colorAdjustmentUnsupportedGuard;
  if (options.effectPaddingResolvers !== undefined)
    registries.effectPaddingResolvers = new Map(options.effectPaddingResolvers);
  registries.nodeRenderers = new Map(options.nodeRenderers);
  if (options.renderRootGuard !== undefined) registries.renderRootGuard = options.renderRootGuard;
  registries.strokeTessellator = options.strokeTessellator ?? null;
  registries.blendRealizations = new Map(options.blendRealizations);
  if (options.colorAdjustmentFeature !== undefined) registries.colorAdjustmentFeature = options.colorAdjustmentFeature;
  if (options.colorAdjustmentFeatureGuard !== undefined)
    registries.colorAdjustmentFeatureGuard = options.colorAdjustmentFeatureGuard;
  registries.compressedTextureDecoder = options.compressedTextureDecoder ?? null;
  registries.compressedTextureUpload = options.compressedTextureUpload ?? null;
  registries.customEffectShaders = new Map(options.customEffectShaders);
  registries.customMaterialShaders = new Map(options.customMaterialShaders);
  registries.effects = new Map(options.effects);
  registries.materialRenderers = new Map(options.materialRenderers);
  registries.modifierSnippets = new Map(options.modifierSnippets);
  registries.passes = options.passes == null ? null : [...options.passes];
  registries.pbrExtensions = new Map(options.pbrExtensions);
  registries.shapeRasterizer = options.shapeRasterizer ?? null;
  registries.textureResolvers = new Map(options.textureResolvers);
  registries.velocityWriters = new Map(options.velocityWriters);
  return registries;
}

export function createGlContextState(gl: GlContext): GlContextState {
  const state = allocateEntity<GlContextState>();
  initializeGlContextState(state, gl);
  const result = state;
  _contextStateByGl.set(gl, result);
  return result;
}

export function createGlRenderState(gl: GlContext, options: Readonly<GlRenderStateOptions> = {}): GlRenderState {
  let contextState = _contextStateByGl.get(gl);
  if (contextState === undefined) {
    contextState = createGlContextState(gl);
    _contextStateByGl.set(gl, contextState);
  }
  return _createGlRenderStateFromContext(contextState, options);
}

export function createGlRenderStateRuntime(
  contextState: Readonly<GlContextState>,
  options: Readonly<GlRenderStateOptions>,
): GlRenderStateRuntime {
  const runtime = createRenderStateRuntime() as GlRenderStateRuntime;
  runtime.context = contextState[EntityRuntimeKey] as GlContextRuntime;
  runtime.context.references++;
  runtime.currentPass = null;
  runtime.currentRenderTarget = null;
  runtime.registries = buildGlRenderRegistries(options);
  runtime.modifierSnippetRevision = 0;
  runtime.pbrExtensionRevision = 0;
  runtime.bindingCacheGuard = null;
  runtime.commitCanvasBeforeUpload = options.commitCanvasBeforeUpload ?? false;
  runtime.teardowns = [];
  return runtime;
}

// Frees the GPU resources createGlRenderState and the lazy ensure* helpers allocated on the
// state's runtime: the compiled shader programs and the vertex/index/instance buffers. Call when the
// render state is no longer needed. Pass the state returned by createGlRenderState — render-cache
// states derived from it (createGlCacheState) alias these resources and become invalid too.
//
// Two things are intentionally NOT freed here:
//   - User-registered material shaders (materialBitmapShaderMap and setGlShader bindings): their
//     programs may be shared across states, so freeing them is the registrant's responsibility.
//   - textureCache textures: textureCache is a WeakMap and cannot be enumerated. Those textures are
//     freed per-node by the dispose* paths, or by the browser when the GL context is lost.
//
// Deleting an already-deleted Gl program or buffer is a silent no-op, so destroying a screen
// state whose resources a cache state still aliases is safe.
export function destroyGlRenderState(state: GlRenderState): void {
  if (_destroyedStates.has(state)) return;
  _destroyedStates.add(state);
  const runtime = getGlRenderStateRuntime(state);
  for (const teardown of [...runtime.teardowns]) teardown(state);
  runtime.teardowns.length = 0;
  destroyRenderState(state);
  const ctx = runtime.context;
  ctx.references--;
  if (ctx.references !== 0) return;
  const gl = ctx.gl;
  for (const teardown of ctx.teardowns) teardown(gl);
  ctx.teardowns.length = 0;

  const programs = new Set<WebGLProgram>();
  if (runtime.defaultBitmapShader) programs.add(runtime.defaultBitmapShader.program);
  if (ctx.particleResources) programs.add(ctx.particleResources.shader.program);
  if (ctx.quadBatchResources) programs.add(ctx.quadBatchResources.shader.program);
  if (ctx.colorAdjustmentResources) {
    programs.add(ctx.colorAdjustmentResources.scaleBiasInstancedShader.program);
    programs.add(ctx.colorAdjustmentResources.matrixInstancedShader.program);
    programs.add(ctx.colorAdjustmentResources.tintInstancedShader.program);
    programs.add(ctx.colorAdjustmentResources.uniformScaleBiasShader.program);
  }
  if (ctx.shapeMeshResources) {
    if (ctx.shapeMeshResources.colorScaleBiasShader) programs.add(ctx.shapeMeshResources.colorScaleBiasShader.program);
    if (ctx.shapeMeshResources.colorMatrixShader) programs.add(ctx.shapeMeshResources.colorMatrixShader.program);
  }
  for (const program of programs) gl.deleteProgram(program);

  gl.deleteBuffer(ctx.quadVertexBuffer);
  gl.deleteBuffer(ctx.quadIndexBuffer);
  if (ctx.particleResources) {
    gl.deleteBuffer(ctx.particleResources.cornerBuffer);
    gl.deleteBuffer(ctx.particleResources.instanceBuffer);
  }
  if (ctx.quadBatchResources) {
    gl.deleteBuffer(ctx.quadBatchResources.cornerBuffer);
    if (ctx.quadBatchResources.writerInstanceBuffer) gl.deleteBuffer(ctx.quadBatchResources.writerInstanceBuffer);
    if (ctx.quadBatchResources.writerMaterialBuffer) gl.deleteBuffer(ctx.quadBatchResources.writerMaterialBuffer);
    if (ctx.quadBatchResources.writerColorScaleBiasBuffer) {
      gl.deleteBuffer(ctx.quadBatchResources.writerColorScaleBiasBuffer);
    }
  }
}

export function getGlColorAdjustmentMaterialFeature(
  state: GlRenderState,
): Readonly<GlColorAdjustmentMaterialFeature> | null {
  const entry = getGlRenderStateRuntime(state).registries.colorAdjustmentFeature;
  return entry ?? null;
}

export function getGlColorAdjustmentMaterialFeatureGuard(
  state: GlRenderState,
): GlColorAdjustmentMaterialFeatureGuard | null {
  const entry = getGlRenderStateRuntime(state).registries.colorAdjustmentFeatureGuard;
  return entry ?? null;
}

export function getGlContextRuntime(contextState: Readonly<GlContextState>): GlContextRuntime {
  return contextState[EntityRuntimeKey] as GlContextRuntime;
}

// Resolves the package-private GPU runtime attached to a GlRenderState. Mutable by design: the
// render path writes its fields every frame.
export function getGlRenderStateRuntime(state: GlRenderState): GlRenderStateRuntime {
  return state[EntityRuntimeKey] as GlRenderStateRuntime;
}

export function initializeGlContextState(state: EntityConstruction<GlContextState>, gl: GlContext): void {
  const quadIndexBuffer = gl.createBuffer()!;
  gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, quadIndexBuffer);
  gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, new Uint16Array([0, 1, 2, 0, 2, 3]), gl.STATIC_DRAW);
  const quadVertexBuffer = gl.createBuffer()!;
  gl.bindBuffer(gl.ARRAY_BUFFER, quadVertexBuffer);
  gl.bufferData(gl.ARRAY_BUFFER, 64, gl.DYNAMIC_DRAW);
  const contextRuntime: GlContextRuntime = {
    binding: null,
    colorAdjustmentResources: null,
    currentBlendSignature: null,
    currentShader: null,
    currentTextureRealization: null,
    gl,
    particleResources: null,
    quadBatchResources: null,
    quadIndexBuffer,
    quadVertexBuffer,
    references: 0,
    shapeMeshResources: null,
    teardowns: [],
    trianglesResources: null,
    textureCache: new WeakMap(),
    textureSourcePremultipliedSrgbTextureCache: new WeakMap(),
    textureSourcePremultipliedTextureCache: new WeakMap(),
    textureSourceStraightSrgbTextureCache: new WeakMap(),
    textureSourceStraightTextureCache: new WeakMap(),
  };
  state.gl = gl;
  state[EntityRuntimeKey] = contextRuntime;
}

// Discards render-gl's cached GL binding state (bound program, texture, framebuffer, blend mode,
// scissor, viewport) so the next render-gl draw re-binds everything from scratch. render-gl's draw
// paths skip redundant `useProgram`/`bindTexture`/`bindFramebuffer` calls by trusting these cached
// slots, which is only sound while render-gl is the *sole* writer of GL state on the context.
//
// A sibling renderer that issues raw GL commands against the same context — scene-gl's mesh,
// skybox, shadow, and IBL passes all call `gl.useProgram`/`gl.blendFunc`/`gl.bindFramebuffer`
// directly — leaves those cached slots pointing at bindings that are no longer current. The next
// render-gl operation (a 2D draw or the effect-pipeline present pass) then skips a bind it needed,
// e.g. setting a uniform against a program that is not the one actually bound, which GL rejects with
// `INVALID_OPERATION: uniform...: location is not from the associated program`. Any such guest
// renderer must call this before returning control to render-gl.
export function invalidateGlRenderStateCache(state: GlRenderState): void {
  const runtime = getGlRenderStateRuntime(state);
  runtime.context.currentBlendSignature = null;
  runtime.currentFramebuffer = null;
  runtime.currentMaskDepth = 0;
  runtime.context.currentShader = null;
  runtime.currentScissorRect = null;
  runtime.context.currentTextureRealization = null;
  runtime.renderTargetViewport = null;
}

export function registerGlContextTeardown(
  contextState: Readonly<GlContextState>,
  teardown: (gl: GlContext) => void,
): void {
  getGlContextRuntime(contextState).teardowns.push(teardown);
}

function _createGlRenderStateFromContext(
  contextState: Readonly<GlContextState>,
  options: Readonly<GlRenderStateOptions>,
): GlRenderState {
  const gl = contextState.gl;

  const state = _createRenderState({
    allowSmoothing: options.imageSmoothingEnabled ?? options.allowSmoothing ?? true,
    pixelRatio: options.pixelRatio ?? 1,
    canvasHost: options.canvasHost ?? null,
    imageHost: options.imageHost ?? null,
    roundPixels: options.roundPixels ?? false,
    sceneGraphSyncPolicy: options.sceneGraphSyncPolicy,
  }) as GlRenderState;

  const runtime = createGlRenderStateRuntime(contextState, options);
  state.applyBlendMode = null;
  Object.assign(state, { contextState, gl, registries: runtime.registries });
  state[EntityRuntimeKey] = runtime;
  runtime.currentFramebuffer = null;
  runtime.currentMaskDepth = 0;
  runtime.currentScissorRect = null;
  runtime.flushPendingDraws = null;
  runtime.renderTargetViewport = null;
  runtime.defaultBitmapShader = null;
  runtime.quadBatchWriterBlendMode = null;
  runtime.quadBatchWriterMaterial = null;
  runtime.quadBatchWriterMaterialRenderer = null;
  runtime.quadBatchWriterMaterialFloats = 0;
  runtime.quadBatchWriterMaterialData = new Float32Array(8 * 256);
  runtime.quadBatchWriterCount = 0;
  runtime.quadBatchWriterInstanceData = new Float32Array(13 * 256);
  runtime.quadBatchWriterTexture = null;
  runtime.quadBatchWriterSampler = null;
  runtime.quadBatchWriterStraightAlpha = false;
  runtime.quadBatchWriterSmoothing = null;
  runtime.quadVertexData = new Float32Array(16);
  runtime.matrixArray = new Float32Array(9);
  runtime.scissorStack = [];
  runtime.clipForms = [];

  gl.enable(gl.BLEND);
  gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
  gl.disable(gl.DEPTH_TEST);

  return state;
}

export function registerGlRenderStateTeardown(state: GlRenderState, teardown: (state: GlRenderState) => void): void {
  getGlRenderStateRuntime(state).teardowns.push(teardown);
}

const _contextStateByGl = new WeakMap<GlContext, GlContextState>();
const _destroyedStates = new WeakSet<GlRenderState>();
