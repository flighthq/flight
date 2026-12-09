import type { RenderTrianglesLike } from '@flighthq/render/contract';
import { describe, expect, it, vi } from 'vitest';

import { getGlRenderStateRuntime } from './glRenderState.ts';
import { createGlState } from './glTestHelper.ts';
import { drawGlTriangles, ensureGlTrianglesResources } from './glTriangles.ts';

// Identity local space over a 200x100 target: x to clip, y flipped (negative determinant).
const MATRIX = new Float32Array([0.01, 0, 0, 0, -0.02, 0, -1, 1, 1]);

function square(overrides: Partial<RenderTrianglesLike> = {}): RenderTrianglesLike {
  return {
    colors: null,
    culling: 'none',
    indexCount: 6,
    indices: new Uint32Array([0, 1, 2, 0, 2, 3]),
    positions: new Float32Array([0, 0, 10, 0, 10, 10, 0, 10]),
    uvs: new Float32Array(12),
    vertexCount: 4,
    ...overrides,
  };
}

describe('drawGlTriangles', () => {
  it('flushes pending draws and issues one 32-bit indexed draw', () => {
    const { state, gl } = createGlState();
    const flush = vi.fn();
    getGlRenderStateRuntime(state).flushPendingDraws = flush;
    drawGlTriangles(state, square(), null, MATRIX, 1, null);
    expect(flush).toHaveBeenCalledWith(state);
    expect(gl.drawElements).toHaveBeenCalledTimes(1);
    expect(gl.drawElements).toHaveBeenCalledWith(gl.TRIANGLES, 6, gl.UNSIGNED_INT, 0);
    expect(getGlRenderStateRuntime(state).context.currentShader?.program).toBe(
      getGlRenderStateRuntime(state).context.trianglesResources!.program,
    );
  });

  it('uploads only the live vertex range and a constant white without colors', () => {
    const { state, gl } = createGlState();
    const triangles = square({ positions: new Float32Array(64), uvs: new Float32Array(96) });
    drawGlTriangles(state, triangles, null, MATRIX, 1, null);
    expect(gl.bufferData).toHaveBeenCalledWith(gl.ARRAY_BUFFER, triangles.positions, gl.STREAM_DRAW, 0, 8);
    expect(gl.bufferData).toHaveBeenCalledWith(gl.ARRAY_BUFFER, triangles.uvs, gl.STREAM_DRAW, 0, 12);
    expect(gl.vertexAttribI4ui).toHaveBeenCalledWith(2, 0xffffffff, 0, 0, 0);
    expect(gl.vertexAttribIPointer).not.toHaveBeenCalled();
  });

  it('streams packed colors through an integer attribute', () => {
    const { state, gl } = createGlState();
    const colors = new Uint32Array([0xff0000ff, 0x00ff00ff, 0x0000ffff, 0xffffffff]);
    drawGlTriangles(state, square({ colors }), null, MATRIX, 1, null);
    expect(gl.bufferData).toHaveBeenCalledWith(gl.ARRAY_BUFFER, colors, gl.STREAM_DRAW, 0, 4);
    expect(gl.vertexAttribIPointer).toHaveBeenCalledWith(2, 1, gl.UNSIGNED_INT, 0, 0);
  });

  it('compacts out-of-range triangles and skips a list with nothing drawable', () => {
    const { state, gl } = createGlState();
    drawGlTriangles(state, square({ indices: new Uint32Array([0, 1, 9, 0, 2, 3]) }), null, MATRIX, 1, null);
    expect(gl.drawElements).toHaveBeenCalledWith(gl.TRIANGLES, 3, gl.UNSIGNED_INT, 0);
    const uploads = vi.mocked(gl.bufferData).mock.calls.filter((call) => call[0] === gl.ELEMENT_ARRAY_BUFFER);
    const uploaded = uploads[uploads.length - 1];
    expect(Array.from((uploaded[1] as Uint32Array).subarray(0, 3))).toEqual([0, 2, 3]);
    vi.mocked(gl.drawElements).mockClear();
    drawGlTriangles(state, square({ indices: new Uint32Array([7, 8, 9, 0, 1, 9]) }), null, MATRIX, 1, null);
    drawGlTriangles(state, square(), null, MATRIX, 0, null);
    drawGlTriangles(state, square({ indexCount: 2 }), null, MATRIX, 1, null);
    expect(gl.drawElements).not.toHaveBeenCalled();
  });

  it('culls through the transform orientation and restores culling off', () => {
    const { state, gl } = createGlState();
    drawGlTriangles(state, square({ culling: 'positive' }), null, MATRIX, 1, null);
    expect(gl.cullFace).toHaveBeenCalledWith(gl.BACK);
    expect(gl.isEnabled(gl.CULL_FACE)).toBe(false);
    drawGlTriangles(state, square({ culling: 'negative' }), null, MATRIX, 1, null);
    expect(gl.cullFace).toHaveBeenLastCalledWith(gl.FRONT);
    vi.mocked(gl.enable).mockClear();
    drawGlTriangles(state, square(), null, MATRIX, 1, null);
    expect(gl.enable).not.toHaveBeenCalledWith(gl.CULL_FACE);
  });

  it('binds a texture realization and reports its alpha interpretation', () => {
    const { state, gl } = createGlState();
    const texture = {} as WebGLTexture;
    drawGlTriangles(state, square(), { straightAlpha: true, texture }, MATRIX, 0.5, null);
    const resources = getGlRenderStateRuntime(state).context.trianglesResources!;
    expect(gl.bindTexture).toHaveBeenCalledWith(gl.TEXTURE_2D, texture);
    expect(gl.uniform1i).toHaveBeenCalledWith(resources.locTextured, 1);
    expect(gl.uniform1i).toHaveBeenCalledWith(resources.locStraightTextureAlpha, 1);
    expect(gl.uniform1f).toHaveBeenCalledWith(resources.locAlpha, 0.5);
  });

  it('uploads a color matrix as four rows and a bias', () => {
    const { state, gl } = createGlState();
    // prettier-ignore
    const matrix = new Float32Array([
      1, 0, 0, 0, 0.5,
      0, 1, 0, 0, 0.25,
      0, 0, 1, 0, 0.125,
      0, 0, 0, 1, 0.75,
    ]);
    drawGlTriangles(state, square(), null, MATRIX, 1, matrix);
    const resources = getGlRenderStateRuntime(state).context.trianglesResources!;
    expect(gl.uniform1i).toHaveBeenCalledWith(resources.locColorMatrixEnabled, 1);
    expect(gl.uniform4f).toHaveBeenCalledWith(resources.locColorRows[1], 0, 1, 0, 0);
    expect(gl.uniform4f).toHaveBeenCalledWith(resources.locColorBias, 0.5, 0.25, 0.125, 0.75);
  });
});

describe('ensureGlTrianglesResources', () => {
  it('creates the program once per context and releases it on teardown', () => {
    const { state, gl } = createGlState();
    const resources = ensureGlTrianglesResources(state);
    expect(ensureGlTrianglesResources(state)).toBe(resources);
    const context = getGlRenderStateRuntime(state).context;
    for (const teardown of context.teardowns) teardown(gl);
    expect(gl.deleteProgram).toHaveBeenCalledWith(resources.program);
    expect(gl.deleteBuffer).toHaveBeenCalledWith(resources.indexBuffer);
    expect(context.trianglesResources).toBeNull();
  });
});
