import { createCustomShaderMaterial } from '@flighthq/materials/contract';
import type { ShaderAttribute } from '@flighthq/materials/contract';
import { getGlRenderStateRuntime } from '@flighthq/render-gl/contract';
import type { GlRenderState } from '@flighthq/render-gl/contract';
import {
  createTriangleBatch,
  resizeTriangleBatch,
  setTriangleBatchIndexRange,
  setTriangleBatchPositionRange,
} from '@flighthq/trianglebatch/contract';
import type { TriangleBatchData } from '@flighthq/trianglebatch/contract';
import { describe, expect, it, vi } from 'vitest';

import {
  composeGlCustomBatchShaderSource,
  drawGlCustomShaderTriangles,
  explainGlCustomShaderBatch,
  registerGlCustomBatchShader,
} from './glCustomShaderBatch.ts';
import { createGlState } from './glTestHelper.ts';

const FRAGMENT = 'vec4 flightCustomFragment(vec4 color) { return color; }';
const IDENTITY = new Float32Array([1, 0, 0, 0, 1, 0, 0, 0, 1]);

function square(): TriangleBatchData {
  const batch = createTriangleBatch();
  resizeTriangleBatch(batch, 4, 6);
  setTriangleBatchPositionRange(batch, 0, [0, 0, 10, 0, 10, 10, 0, 10]);
  setTriangleBatchIndexRange(batch, 0, [0, 1, 2, 0, 2, 3]);
  return batch.data;
}

function draw(
  state: GlRenderState,
  shaderKey: string,
  attributes: Record<string, ShaderAttribute> | null = null,
  extra: Partial<ReturnType<typeof createCustomShaderMaterial>> = {},
): void {
  const material = createCustomShaderMaterial({ shaderKey, ...extra });
  drawGlCustomShaderTriangles(state, square(), attributes, material, null, IDENTITY, 1, null);
}

function requestedUniforms(gl: ReturnType<typeof createGlState>['gl']): string[] {
  return vi.mocked(gl.getUniformLocation).mock.calls.map((call) => call[1] as string);
}

describe('composeGlCustomBatchShaderSource', () => {
  it('writes gl_Position from the geometry after the vertex hook, so the hook cannot move a vertex', () => {
    const { vertex } = composeGlCustomBatchShaderSource(
      {
        fragment: FRAGMENT,
        vertex: 'void flightCustomVertex() { gl_Position = vec4(9.0); }',
      },
      [['wave', 2]],
      [],
    );
    expect(vertex).toContain('layout(location = 3) in vec2 a_wave;');
    expect(vertex).toContain('out vec2 v_wave;');
    const hook = vertex.indexOf('  flightCustomVertex();');
    const position = vertex.indexOf('  gl_Position = vec4(clip.xy, 0.0, 1.0);');
    expect(hook).toBeGreaterThan(0);
    expect(position).toBeGreaterThan(hook);
  });

  it('omits the vertex hook call when no vertex source is given', () => {
    const { vertex } = composeGlCustomBatchShaderSource({ fragment: FRAGMENT }, [], []);
    expect(vertex).not.toContain('flightCustomVertex');
  });

  it('gives the fragment hook samplers for the node texture and each named texture at any UV', () => {
    const { fragment } = composeGlCustomBatchShaderSource({ fragment: FRAGMENT }, [['glow', 1]], ['mask']);
    expect(fragment).toContain('vec4 flightSampleNodeTexture(vec2 uv)');
    expect(fragment).toContain('vec4 flightSampleTexture_mask(vec2 uv)');
    expect(fragment).toContain('uniform sampler2D u_mask;');
    expect(fragment).toContain('in float v_glow;');
    // The hook sees the convenience color first; the node adjustment and alpha apply after it.
    expect(fragment.indexOf('color = flightCustomFragment(color);')).toBeLessThan(
      fragment.indexOf('if (u_colorMatrixEnabled)'),
    );
    expect(fragment.indexOf(FRAGMENT)).toBeLessThan(fragment.indexOf('void main()'));
  });
});

describe('drawGlCustomShaderTriangles', () => {
  it('draws nothing and reports through the guard when the key has no batch source', () => {
    const { state, gl } = createGlState();
    const guard = vi.fn();
    getGlRenderStateRuntime(state).registries.customBatchShaderGuard = guard;
    draw(state, 'missing');
    draw(state, '');
    expect(gl.drawElements).not.toHaveBeenCalled();
    expect(guard).toHaveBeenCalledWith('missing', 'missing-source');
    expect(guard).toHaveBeenCalledWith('', 'empty-key');
  });

  it('draws once with the stream bound after the stock attributes and the material uniforms set by name', () => {
    const { state, gl } = createGlState();
    registerGlCustomBatchShader(state, 'wave', { fragment: FRAGMENT });
    const attributes = { wave: { components: 2, values: new Float32Array(8) } };
    draw(state, 'wave', attributes, {
      uniforms: { time: 2, tint: [1, 0.5, 0.25] },
    });
    expect(gl.drawElements).toHaveBeenCalledWith(gl.TRIANGLES, 6, gl.UNSIGNED_INT, 0);
    expect(gl.vertexAttribPointer).toHaveBeenCalledWith(3, 2, gl.FLOAT, false, 0, 0);
    expect(gl.uniform1f).toHaveBeenCalledWith(expect.anything(), 2);
    expect(gl.uniform3fv).toHaveBeenCalledWith(expect.anything(), [1, 0.5, 0.25]);
    expect(requestedUniforms(gl)).toEqual(expect.arrayContaining(['u_time', 'u_tint', 'u_flightAlphaCutoff']));
  });

  it('compiles once per key and layout', () => {
    const { state, gl } = createGlState();
    registerGlCustomBatchShader(state, 'wave', { fragment: FRAGMENT });
    draw(state, 'wave');
    draw(state, 'wave');
    expect(gl.createProgram).toHaveBeenCalledTimes(2); // the stock triangle program, then the batch program
  });

  it('draws nothing for a stream too short for the vertices', () => {
    const { state, gl } = createGlState();
    registerGlCustomBatchShader(state, 'wave', { fragment: FRAGMENT });
    draw(state, 'wave', {
      wave: { components: 2, values: new Float32Array(2) },
    });
    expect(gl.drawElements).not.toHaveBeenCalled();
  });
});

describe('explainGlCustomShaderBatch', () => {
  it('names the first blocking reason as plain data', () => {
    const { state } = createGlState();
    const material = createCustomShaderMaterial({ shaderKey: 'k' });
    expect(explainGlCustomShaderBatch(state, material, null, 3).status).toBe('missing-source');
    registerGlCustomBatchShader(state, 'k', { fragment: FRAGMENT });
    expect(explainGlCustomShaderBatch(state, material, null, 3).status).toBe('ready');
    const bad = { 'not-glsl': { components: 1, values: new Float32Array(3) } };
    expect(explainGlCustomShaderBatch(state, material, bad, 3).status).toBe('invalid-attribute');
    const wide = { wave: { components: 5, values: new Float32Array(15) } };
    expect(explainGlCustomShaderBatch(state, material, wide, 3).status).toBe('invalid-attribute');
    const many: Record<string, ShaderAttribute> = {};
    for (let i = 0; i < 14; i++) many[`s${i}`] = { components: 1, values: new Float32Array(3) };
    expect(explainGlCustomShaderBatch(state, material, many, 3).status).toBe('too-many-attributes');
    expect(explainGlCustomShaderBatch(state, createCustomShaderMaterial(), null, 3).status).toBe('empty-key');
  });
});

describe('registerGlCustomBatchShader', () => {
  it('creates the batch source table on first registration only', () => {
    const { state } = createGlState();
    const registries = getGlRenderStateRuntime(state).registries;
    expect(registries.customBatchShaders ?? null).toBeNull();
    registerGlCustomBatchShader(state, 'a', { fragment: FRAGMENT });
    registerGlCustomBatchShader(state, 'b', {
      fragment: FRAGMENT,
      vertex: 'void flightCustomVertex() {}',
    });
    expect([...registries.customBatchShaders!.keys()]).toEqual(['a', 'b']);
  });
});
