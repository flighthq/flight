import type { GlCustomDrawBindings } from './contract.render-gl-types.ts';
import type { GlCustomDraw } from './glRenderPass.ts';

// The bindings a custom draw's caller-resource commands made, created on the first command. The
// custom draw bracket reads them back through restoreGlCustomDrawBindings when the draw ends.
export function getGlCustomDrawBindings(draw: GlCustomDraw): GlCustomDrawBindings {
  let bindings = _bindings.get(draw);
  if (bindings === undefined) {
    bindings = {
      indexBuffer: null,
      pipeline: null,
      savedArrayBuffer: undefined,
      savedTextureBindings: [],
      stencilReference: 0,
      touchedBlendConstant: false,
      touchedDepthRange: false,
      touchedSamplerUnits: [],
      touchedUniformBindings: [],
      uniformBuffers: [],
      vertexArray: null,
      vertexBuffers: [],
    };
    _bindings.set(draw, bindings);
  }
  return bindings;
}

// Restores what a custom draw's commands bound outside Flight's tracked bracket — sampler objects,
// uniform buffer bindings, non-2D texture targets, the array buffer, the blend constant and the depth
// range — and deletes the draw's vertex array. Runs before the bracket restores Flight's tracked state. A draw whose
// commands bound nothing makes no GL call.
export function restoreGlCustomDrawBindings(draw: GlCustomDraw): void {
  const bindings = _bindings.get(draw);
  if (bindings === undefined) return;
  _bindings.delete(draw);
  const gl = draw.gl;
  for (const unit of bindings.touchedSamplerUnits) gl.bindSampler(unit, null);
  for (const binding of bindings.touchedUniformBindings) gl.bindBufferBase(gl.UNIFORM_BUFFER, binding, null);
  if (bindings.savedTextureBindings.length > 0) {
    const active = gl.getParameter(gl.ACTIVE_TEXTURE) as number;
    for (const [unit, target, texture] of bindings.savedTextureBindings) {
      gl.activeTexture(gl.TEXTURE0 + unit);
      gl.bindTexture(target, texture);
    }
    gl.activeTexture(active);
  }
  if (bindings.savedArrayBuffer !== undefined) gl.bindBuffer(gl.ARRAY_BUFFER, bindings.savedArrayBuffer);
  if (bindings.touchedBlendConstant) gl.blendColor(0, 0, 0, 0);
  if (bindings.touchedDepthRange) gl.depthRange(0, 1);
  if (bindings.vertexArray !== null) gl.deleteVertexArray(bindings.vertexArray);
}

const _bindings = new WeakMap<GlCustomDraw, GlCustomDrawBindings>();
