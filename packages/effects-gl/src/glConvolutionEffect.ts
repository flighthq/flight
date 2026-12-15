import { unpackColorRgba } from '@flighthq/color/contract';
import type { ConvolutionEffect } from '@flighthq/effects/contract';
import { drawGlFullscreenPass } from '@flighthq/render-gl/contract';
import type { GlRenderState, GlTextureRenderTarget, GlEffectRunner } from '@flighthq/render-gl/contract';

import { getGlEffectProgram } from './glEffectProgramCache.ts';
import { registerGlEffect } from './glEffectRegistry.ts';

// Largest kernel the WebGL path supports (a 15×15). The weights are packed four to a vec4 uniform, so a
// full 15×15 needs 57 uniform vectors, well inside WebGL 2's guaranteed 224.
export const MAX_CONVOLUTION_EFFECT_GL_KERNEL_SIZE = 225;

// Generic matrix-kernel convolution: each output pixel is the weighted sum of its matrixX×matrixY
// neighborhood, normalized by `divisor` (defaults to the matrix sum) and offset by `bias`.
export function applyConvolutionEffectToGl(
  state: GlRenderState,
  source: Readonly<GlTextureRenderTarget>,
  dest: Readonly<GlTextureRenderTarget>,
  effect: Readonly<ConvolutionEffect>,
): void {
  const { matrix, matrixX, matrixY } = effect;
  if (matrixX <= 0 || matrixY <= 0) throw new Error('Convolution matrix dimensions must be positive');
  if (matrixX * matrixY > MAX_CONVOLUTION_EFFECT_GL_KERNEL_SIZE)
    throw new Error(`Convolution kernel exceeds the WebGL maximum of 15×15 (${matrixX}×${matrixY} given)`);
  if (matrix.length < matrixX * matrixY) throw new Error('Convolution matrix does not match its declared dimensions');

  const bias = effect.bias ?? 0;
  const clampEdge = effect.clamp ?? true;
  const preserveAlpha = effect.preserveAlpha ?? true;
  const edgeColor = effect.color ?? 0;
  const divisor = effect.divisor ?? getAutoDivisor(matrix, matrixX * matrixY);

  const matrixData = new Float32Array(GL_CONVOLUTION_MATRIX_VECTORS * 4);
  for (let i = 0; i < matrixX * matrixY; i++) matrixData[i] = matrix[i];

  const program = getGlEffectProgram(state, 'stylization.convolution', CONVOLUTION_FRAGMENT_SRC);
  drawGlFullscreenPass(state, program, [source.texture], dest, (gl, p) => {
    gl.uniform2f(gl.getUniformLocation(p.program, 'u_texelSize'), 1 / source.width, 1 / source.height);
    gl.uniform4fv(gl.getUniformLocation(p.program, 'u_matrix[0]'), matrixData);
    gl.uniform1i(gl.getUniformLocation(p.program, 'u_matrixX'), matrixX);
    gl.uniform1i(gl.getUniformLocation(p.program, 'u_matrixY'), matrixY);
    gl.uniform1f(gl.getUniformLocation(p.program, 'u_divisor'), divisor);
    gl.uniform1f(gl.getUniformLocation(p.program, 'u_bias'), bias);
    gl.uniform1i(gl.getUniformLocation(p.program, 'u_clamp'), clampEdge ? 1 : 0);
    gl.uniform1i(gl.getUniformLocation(p.program, 'u_preserveAlpha'), preserveAlpha ? 1 : 0);
    unpackColorRgba(scratchEdgeColor, edgeColor);
    gl.uniform4f(
      gl.getUniformLocation(p.program, 'u_edgeColor'),
      scratchEdgeColor[0],
      scratchEdgeColor[1],
      scratchEdgeColor[2],
      scratchEdgeColor[3],
    );
  });
}

export const glConvolutionEffectRunner: GlEffectRunner = (ctx, effect) => {
  applyConvolutionEffectToGl(ctx.state, ctx.source, ctx.dest, effect as ConvolutionEffect);
};

export function registerGlConvolutionEffect(state: GlRenderState): void {
  registerGlEffect(state, 'ConvolutionEffect', glConvolutionEffectRunner);
}

// Sums the kernel weights; returns 1 when the sum is 0 (e.g. an edge-detect kernel) so the divide is safe.
function getAutoDivisor(matrix: ReadonlyArray<number>, length: number): number {
  let sum = 0;
  for (let i = 0; i < length; i++) sum += matrix[i];
  return sum === 0 ? 1 : sum;
}

// vec4 uniforms holding MAX_CONVOLUTION_EFFECT_GL_KERNEL_SIZE packed weights. High precision keeps a 225-tap
// weighted sum exact enough that its rounding matches the CPU path.
const GL_CONVOLUTION_MATRIX_VECTORS = Math.ceil(MAX_CONVOLUTION_EFFECT_GL_KERNEL_SIZE / 4);

const CONVOLUTION_FRAGMENT_SRC = `#version 300 es
precision highp float;
in vec2 v_texCoord;
uniform sampler2D u_texture0;
uniform vec2 u_texelSize;
uniform vec4 u_matrix[${GL_CONVOLUTION_MATRIX_VECTORS}];
uniform int u_matrixX;
uniform int u_matrixY;
uniform float u_divisor;
uniform float u_bias;
uniform bool u_clamp;
uniform bool u_preserveAlpha;
uniform vec4 u_edgeColor;
out vec4 fragColor;

vec4 sampleAt(vec2 uv) {
  if (u_clamp) {
    return texture(u_texture0, clamp(uv, vec2(0.0), vec2(1.0)));
  }
  if (uv.x < 0.0 || uv.x > 1.0 || uv.y < 0.0 || uv.y > 1.0) {
    return u_edgeColor;
  }
  return texture(u_texture0, uv);
}

void main() {
  int offsetX = u_matrixX / 2;
  int offsetY = u_matrixY / 2;
  vec4 sum = vec4(0.0);
  for (int ky = 0; ky < u_matrixY; ky++) {
    for (int kx = 0; kx < u_matrixX; kx++) {
      int index = ky * u_matrixX + kx;
      float weight = u_matrix[index / 4][index % 4];
      vec2 off = vec2(float(kx - offsetX), float(ky - offsetY)) * u_texelSize;
      sum += sampleAt(v_texCoord + off) * weight;
    }
  }
  sum /= u_divisor;
  sum += u_bias / 255.0;
  sum = clamp(sum, 0.0, 1.0);
  if (u_preserveAlpha) {
    // Keep the convolved color and restore the source alpha, matching the reference: a zero-sum
    // kernel (e.g. edge-detect) drives the convolved alpha to 0, so overriding only .a leaves the
    // color channels as the non-preserve branch produces them.
    sum.a = texture(u_texture0, v_texCoord).a;
  }
  fragColor = sum;
}`;

// Reused across passes: the unpack writes into it on every draw, so it never escapes this module.
const scratchEdgeColor = new Float32Array(4);
