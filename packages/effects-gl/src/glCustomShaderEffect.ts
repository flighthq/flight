import { resolveCustomShaderEffectBitmapInput } from '@flighthq/effects/contract';
import type { CustomShaderEffect, Effect } from '@flighthq/effects/contract';
import { withKindMapEntry } from '@flighthq/registry/contract';
import { bindGlBitmapTexture, drawGlFullscreenPass, getGlRenderStateRuntime } from '@flighthq/render-gl/contract';
import type { GlRenderState, GlTextureRenderTarget } from '@flighthq/render-gl/contract';

import { getGlEffectProgram, getGlEffectUniformLocation } from './glEffectProgramCache.ts';
import { registerGlEffect } from './glEffectRegistry.ts';
import type { GlCustomShaderSourceGuard, GlEffectRunner } from './types.ts';

// Runs a user-authored fragment shader as a fullscreen post-process pass. The descriptor carries a
// `shaderKey` — a reference into the per-state custom-shader registry populated by
// registerGlCustomShaderSource — plus a flat `uniforms` bag and named `bitmapInputs`. The referenced
// fragment source reads the primary input as `u_texture0`, reads each bitmap through its declared
// sampler name, and writes `o_color`, matching the built-in effect shaders. If the key is unregistered
// the pass copies the input through unchanged, so a missing shader degrades to identity rather than a
// blank or a GL error.
export function applyCustomShaderEffectToGl(
  state: GlRenderState,
  source: Readonly<GlTextureRenderTarget>,
  dest: Readonly<GlTextureRenderTarget>,
  effect: Readonly<CustomShaderEffect>,
  chainInputs?: ReadonlyMap<string, Readonly<GlTextureRenderTarget>>,
): void {
  const fragmentSource = getGlCustomShaderSource(state, effect.shaderKey);
  const chain = Object.entries(effect.chainInputs ?? {});
  if (fragmentSource === null || chain.some(([, step]) => !chainInputs?.has(step))) {
    const passthrough = getGlEffectProgram(state, 'custom.passthrough', PASSTHROUGH_FRAGMENT_SRC);
    drawGlFullscreenPass(state, passthrough, [source.texture], dest, NO_UNIFORMS);
    return;
  }

  const program = getGlEffectProgram(state, 'custom.' + effect.shaderKey, fragmentSource);
  const names = [''];
  const inputs: WebGLTexture[] = [source.texture];
  const bitmapUniforms: { location: WebGLUniformLocation; unit: number }[] = [];
  const bitmapInputs = effect.bitmapInputs;
  if (bitmapInputs !== undefined) {
    for (const name of Object.keys(bitmapInputs)) {
      const location = getGlEffectUniformLocation(state, program, name);
      if (location === null) continue;
      const unit = inputs.length;
      names.push(name);
      inputs.push(bindGlBitmapTexture(state, resolveCustomShaderEffectBitmapInput(effect, name, bitmapInputs[name])));
      bitmapUniforms.push({ location, unit });
    }
  }
  for (const [name, step] of chain) {
    const location = getGlEffectUniformLocation(state, program, name);
    if (location === null) continue;
    bitmapUniforms.push({ location, unit: inputs.length });
    names.push(name);
    inputs.push(chainInputs!.get(step)!.texture);
  }
  const uniforms = effect.uniforms;
  const overrides: { unit: number; previous: WebGLSampler | null; sampler: WebGLSampler }[] = [];
  try {
    drawGlFullscreenPass(state, program, inputs, dest, (gl, p) => {
      switch (effect.blendPreset) {
        case 'replace':
          gl.blendFunc(gl.ONE, gl.ZERO);
          break;
        case 'add':
          gl.blendFunc(gl.ONE, gl.ONE);
          break;
        case 'erase':
          gl.blendFunc(gl.ZERO, gl.ONE_MINUS_SRC_ALPHA);
          break;
        case 'normal':
        case 'premultiplied-alpha':
        case 'premul':
          gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
          break;
        case 'straight-alpha':
          gl.blendFuncSeparate(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA, gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
          break;
        case 'multiply':
          gl.blendFunc(gl.DST_COLOR, gl.ONE_MINUS_SRC_ALPHA);
          break;
        case 'screen':
          gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_COLOR);
          break;
        case 'darken':
        case 'lighten':
        case 'subtract':
          gl.blendFunc(gl.ONE, gl.ONE);
          gl.blendEquation(
            effect.blendPreset === 'darken'
              ? gl.MIN
              : effect.blendPreset === 'lighten'
                ? gl.MAX
                : gl.FUNC_REVERSE_SUBTRACT,
          );
          break;
      }
      names.forEach((name, unit) => {
        const mode = effect.inputAddressModes?.[name];
        const filter = effect.inputFilters?.[name];
        if (!mode && !filter) return;
        const sampler = gl.createSampler();
        if (!sampler) throw new Error('Unable to allocate effect sampler');
        const wrap = mode === 'repeat' ? gl.REPEAT : mode === 'mirror-repeat' ? gl.MIRRORED_REPEAT : gl.CLAMP_TO_EDGE;
        const value = filter === 'nearest' ? gl.NEAREST : gl.LINEAR;
        gl.activeTexture(gl.TEXTURE0 + unit);
        const previous = gl.getParameter(0x8919 /* SAMPLER_BINDING */) as WebGLSampler | null;
        gl.activeTexture(gl.TEXTURE0);
        overrides.push({ unit, previous, sampler });
        gl.samplerParameteri(sampler, gl.TEXTURE_WRAP_S, wrap);
        gl.samplerParameteri(sampler, gl.TEXTURE_WRAP_T, wrap);
        gl.samplerParameteri(sampler, gl.TEXTURE_MIN_FILTER, value);
        gl.samplerParameteri(sampler, gl.TEXTURE_MAG_FILTER, value);
        gl.bindSampler(unit, sampler);
      });
      if (uniforms !== undefined) {
        for (const name of Object.keys(uniforms)) {
          const location = getGlEffectUniformLocation(state, p, name);
          if (location === null) continue;
          const value = uniforms[name];
          if (typeof value === 'number') {
            gl.uniform1f(location, value);
            continue;
          }
          // Vector uniforms by component count; any other length uploads as a float array (float[]).
          // Matrix uniforms are intentionally out of scope for this dynamic path — a mat3/mat4 needs a
          // uniformMatrix upload, so author a dedicated effect for those rather than passing 9/16 floats.
          switch (value.length) {
            case 1:
              gl.uniform1f(location, value[0]);
              break;
            case 2:
              gl.uniform2fv(location, value);
              break;
            case 3:
              gl.uniform3fv(location, value);
              break;
            case 4:
              gl.uniform4fv(location, value);
              break;
            default:
              gl.uniform1fv(location, value);
              break;
          }
        }
      }
      for (const { location, unit } of bitmapUniforms) gl.uniform1i(location, unit);
    });
  } finally {
    for (const { unit, previous, sampler } of overrides) {
      state.gl.bindSampler(unit, previous);
      state.gl.deleteSampler(sampler);
    }
  }
}

// Returns the fragment source registered under `shaderKey` for this state, or null when none is
// registered. Doubles as the introspection query for the identity-passthrough fallback in
// applyCustomShaderEffectToGl.
export function getGlCustomShaderSource(state: GlRenderState, shaderKey: string): string | null {
  const entry = getGlRenderStateRuntime(state).registries.customEffectShaders.get(shaderKey);
  return entry ?? null;
}

export const glCustomShaderEffectRunner: GlEffectRunner = (ctx, effect) => {
  applyCustomShaderEffectToGl(ctx.state, ctx.source, ctx.dest, effect as CustomShaderEffect, ctx.chainInputs);
};

// Whether this CustomShaderEffect names a shaderKey that has source registered for the state. An
// effect that does not still RUNS — it copies the input through unchanged — so this is the query that
// separates "the shader ran" from "the pass did nothing".
export function isGlCustomShaderEffectResolvable(state: GlRenderState, effect: Readonly<Effect>): boolean {
  return getGlCustomShaderSource(state, (effect as Readonly<CustomShaderEffect>).shaderKey) !== null;
}

export function registerGlCustomShaderEffect(state: GlRenderState): void {
  // The resolver is what makes the identity-passthrough fallback visible: without it a chain naming an
  // unregistered shaderKey reports 'complete' while copying its input through untouched.
  registerGlEffect(state, 'CustomShaderEffect', glCustomShaderEffectRunner, isGlCustomShaderEffectResolvable);
}

// Registers a fragment shader source under `shaderKey` for this state, so a CustomShaderEffect naming
// that key runs it. The source is a complete WebGL2 fragment shader: it declares `uniform sampler2D
// u_texture0;` for the input, reads texcoords from `in vec2 v_texCoord;`, writes `out vec4 o_color;`,
// and may declare any float/vec uniforms it wants supplied through the effect's `uniforms` bag.
// Last write wins for the source lookup, while the compiled program is cached by the shaderKey — so
// the two disagree after a re-registration. enableGlEffectGuards reports that divergence.
export function registerGlCustomShaderSource(state: GlRenderState, shaderKey: string, fragmentSource: string): void {
  const runtime = getGlRenderStateRuntime(state);
  // The seam, not a message: core carries no warning strings, and an unguarded state pays one map
  // read. Fires only when the key already holds DIFFERENT source, since re-registering identical
  // source is a no-op the caller cannot be harmed by and warning on it would train readers to ignore
  // the crumb.
  const previousSource = getGlCustomShaderSource(state, shaderKey);
  if (previousSource !== null && previousSource !== fragmentSource) {
    _sourceGuards.get(state)?.(state, shaderKey, previousSource, fragmentSource);
  }
  runtime.registries.customEffectShaders = withKindMapEntry(
    runtime.registries.customEffectShaders,
    shaderKey,
    fragmentSource,
  );
}

// Installs (or clears) the re-registration guard for this state. Separate from registration itself so
// an app that never imports the guard module carries no logging dependency and no warning strings.
export function setGlCustomShaderSourceGuard(state: GlRenderState, guard: GlCustomShaderSourceGuard | null): void {
  if (guard === null) _sourceGuards.delete(state);
  else _sourceGuards.set(state, guard);
}

const _sourceGuards = new WeakMap<GlRenderState, GlCustomShaderSourceGuard>();

const NO_UNIFORMS = () => {};

const PASSTHROUGH_FRAGMENT_SRC = `#version 300 es
precision highp float;
in vec2 v_texCoord;
uniform sampler2D u_texture0;
out vec4 o_color;
void main() {
  o_color = texture(u_texture0, v_texCoord);
}`;
