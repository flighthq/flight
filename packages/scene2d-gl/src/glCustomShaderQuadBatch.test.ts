import {
  createImageResource,
  registerTestImageDimensionResolver,
  unregisterTestImageDimensionResolver,
} from '@flighthq/image/contract';
import { createCustomShaderMaterial } from '@flighthq/materials/contract';
import { registerGlImageTextureResolver } from '@flighthq/render-gl/contract';
import type { RenderProxy2D } from '@flighthq/render/contract';
import { createTexture } from '@flighthq/texture/contract';
import { TextureAtlasRotation } from '@flighthq/textureatlas/contract';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

import { registerGlCustomBatchShader } from './glCustomShaderBatch.ts';
import { drawGlCustomShaderQuadBatch, glCustomShaderQuadBatchRenderer } from './glCustomShaderQuadBatch.ts';
import { glQuadBatchRenderer } from './glQuadBatch.ts';
import { createGlState } from './glTestHelper.ts';

// The resolver slot is shared by every test file in the process, so this file declares and clears its own.
beforeEach(() => {
  registerTestImageDimensionResolver();
});

afterEach(() => {
  unregisterTestImageDimensionResolver();
});

function makeAtlas(rotation: TextureAtlasRotation = TextureAtlasRotation.None) {
  const image = createImageResource(document.createElement('img'));
  image.width = 64;
  image.height = 64;
  return {
    regions: [{ rotation, x: 0, y: 0, width: 32, height: 16 }],
    texture: createTexture({ dimension: '2d', source: image }),
  };
}

function proxy(data: Record<string, unknown>, material: RenderProxy2D['material']): RenderProxy2D {
  return {
    alpha: 1,
    blendMode: null,
    colorMatrix: null,
    colorScaleBias: null,
    material,
    materialData: null,
    source: {
      data: {
        atlas: makeAtlas(),
        attributes: null,
        ids: new Uint16Array([0, 0]),
        instanceCount: 2,
        materialData: null,
        transforms: new Float32Array([0, 0, 100, 0]),
        transformType: 'vector2',
        ...data,
      },
    },
    transform2D: { a: 1, b: 0, c: 0, d: 1, tx: 0, ty: 0 },
  } as unknown as RenderProxy2D;
}

function customState() {
  const result = createGlState();
  registerGlImageTextureResolver(result.state);
  registerGlCustomBatchShader(result.state, 'quad', { fragment: 'vec4 flightCustomFragment(vec4 c) { return c; }' });
  return result;
}

// The Float32Array the draw uploaded first to ARRAY_BUFFER: the expanded positions.
function uploadedArrays(gl: ReturnType<typeof createGlState>['gl']): Float32Array[] {
  return vi
    .mocked(gl.bufferData)
    .mock.calls.filter((call) => call[0] === gl.ARRAY_BUFFER && call[1] instanceof Float32Array)
    .map((call) => (call[1] as Float32Array).slice(0, (call[4] as number | undefined) ?? undefined));
}

describe('drawGlCustomShaderQuadBatch', () => {
  it('expands each quad into two triangles over its region and draws the batch in one call', () => {
    const { state, gl } = customState();
    drawGlCustomShaderQuadBatch(state, proxy({}, createCustomShaderMaterial({ shaderKey: 'quad' })));
    expect(gl.drawElements).toHaveBeenCalledTimes(1);
    expect(gl.drawElements).toHaveBeenCalledWith(gl.TRIANGLES, 12, gl.UNSIGNED_INT, 0);
    const [positions, uvs] = uploadedArrays(gl);
    expect(Array.from(positions)).toEqual([0, 0, 32, 0, 32, 16, 0, 16, 100, 0, 132, 0, 132, 16, 100, 16]);
    expect(Array.from(uvs.subarray(0, 12))).toEqual([0, 0, 0, 0.5, 0, 0, 0.5, 0.25, 0, 0, 0.25, 0]);
  });

  it("repeats each quad's attribute record on its four vertices", () => {
    const { state, gl } = customState();
    const attributes = { glow: { components: 1, values: new Float32Array([0.25, 0.75]) } };
    drawGlCustomShaderQuadBatch(state, proxy({ attributes }, createCustomShaderMaterial({ shaderKey: 'quad' })));
    const glow = uploadedArrays(gl)[2];
    expect(Array.from(glow)).toEqual([0.25, 0.25, 0.25, 0.25, 0.75, 0.75, 0.75, 0.75]);
    expect(gl.vertexAttribPointer).toHaveBeenCalledWith(3, 1, gl.FLOAT, false, 0, 0);
  });

  it('draws a batch without a custom material through the stock quad renderer', () => {
    const { state } = customState();
    const submit = vi.spyOn(glQuadBatchRenderer, 'submit').mockImplementation(() => {});
    const node = proxy({}, null);
    drawGlCustomShaderQuadBatch(state, node);
    expect(submit).toHaveBeenCalledWith(state, node);
    submit.mockRestore();
  });

  it('draws nothing when the key has no batch source', () => {
    const { state, gl } = customState();
    drawGlCustomShaderQuadBatch(state, proxy({}, createCustomShaderMaterial({ shaderKey: 'absent' })));
    expect(gl.drawElements).not.toHaveBeenCalled();
  });
});

describe('glCustomShaderQuadBatchRenderer', () => {
  it('submits through drawGlCustomShaderQuadBatch in the quad format', () => {
    expect(glCustomShaderQuadBatchRenderer.submit).toBe(drawGlCustomShaderQuadBatch);
    expect(glCustomShaderQuadBatchRenderer.format).toBe(glQuadBatchRenderer.format);
  });
});
