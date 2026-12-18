import { getGlCustomDrawBindings, restoreGlCustomDrawBindings } from './glCustomDrawBindings.ts';
import type { GlCustomDraw } from './glRenderPass.ts';
import { makeGL } from './glTestHelper.ts';

describe('getGlCustomDrawBindings', () => {
  it('creates empty bindings once per draw', () => {
    const draw: GlCustomDraw = { gl: makeGL() };
    const bindings = getGlCustomDrawBindings(draw);
    expect(bindings).toEqual({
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
    });
    expect(getGlCustomDrawBindings(draw)).toBe(bindings);
    expect(getGlCustomDrawBindings({ gl: draw.gl })).not.toBe(bindings);
  });
});

describe('restoreGlCustomDrawBindings', () => {
  it('makes no GL call for a draw whose commands bound nothing', () => {
    const gl = makeGL();
    restoreGlCustomDrawBindings({ gl });
    expect(gl.depthRange).not.toHaveBeenCalled();
  });

  it('unbinds samplers and uniform buffers, restores saved bindings and deletes the vertex array', () => {
    const gl = makeGL();
    const draw: GlCustomDraw = { gl };
    const arrayBuffer = {} as WebGLBuffer;
    const texture = {} as WebGLTexture;
    const vertexArray = {} as WebGLVertexArrayObject;
    vi.mocked(gl.getParameter).mockImplementation((parameter: number) =>
      parameter === gl.ACTIVE_TEXTURE ? gl.TEXTURE2 : undefined,
    );
    const bindings = getGlCustomDrawBindings(draw);
    bindings.touchedSamplerUnits.push(1);
    bindings.touchedUniformBindings.push(4);
    bindings.savedTextureBindings.push([5, gl.TEXTURE_3D, texture]);
    bindings.savedArrayBuffer = arrayBuffer;
    bindings.touchedBlendConstant = true;
    bindings.touchedDepthRange = true;
    bindings.vertexArray = vertexArray;
    restoreGlCustomDrawBindings(draw);
    expect(gl.bindSampler).toHaveBeenCalledWith(1, null);
    expect(gl.bindBufferBase).toHaveBeenCalledWith(gl.UNIFORM_BUFFER, 4, null);
    expect(gl.bindTexture).toHaveBeenCalledWith(gl.TEXTURE_3D, texture);
    expect(gl.activeTexture).toHaveBeenLastCalledWith(gl.TEXTURE2);
    expect(gl.bindBuffer).toHaveBeenCalledWith(gl.ARRAY_BUFFER, arrayBuffer);
    expect(gl.blendColor).toHaveBeenCalledWith(0, 0, 0, 0);
    expect(gl.depthRange).toHaveBeenCalledWith(0, 1);
    expect(gl.deleteVertexArray).toHaveBeenCalledWith(vertexArray);
    expect(getGlCustomDrawBindings(draw).vertexArray).toBeNull();
  });

  it('leaves the blend constant and depth range alone when the draw did not set them', () => {
    const gl = makeGL();
    const draw: GlCustomDraw = { gl };
    getGlCustomDrawBindings(draw).touchedSamplerUnits.push(1);
    restoreGlCustomDrawBindings(draw);
    expect(gl.bindSampler).toHaveBeenCalledWith(1, null);
    expect(gl.blendColor).not.toHaveBeenCalled();
    expect(gl.depthRange).not.toHaveBeenCalled();
  });
});
