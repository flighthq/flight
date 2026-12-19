import type { ImageResource } from '@flighthq/image/contract';

import {
  commitGlTextureElement,
  uploadGlTextureData,
  uploadGlTextureElement,
  uploadGlTextureImageResource,
} from './glTextureUpload.ts';

// The GL enums the primitives read; texImage2D is a spy so a test can assert which overload was driven.
function makeGl(): WebGL2RenderingContext {
  return {
    RGBA: 0x1908,
    UNSIGNED_BYTE: 0x1401,
    TEXTURE_2D: 0x0de1,
    texImage2D: vi.fn(),
  } as unknown as WebGL2RenderingContext;
}

describe('commitGlTextureElement', () => {
  it('reads one pixel from a canvas through its 2D context', () => {
    const context = { getImageData: vi.fn() };
    const canvas = { width: 8, height: 4, getContext: vi.fn(() => context) };
    commitGlTextureElement(canvas as unknown as HTMLCanvasElement);
    expect(canvas.getContext).toHaveBeenCalledWith('2d');
    expect(context.getImageData).toHaveBeenCalledWith(0, 0, 1, 1);
  });

  it('leaves a source that is not a canvas alone', () => {
    expect(() => commitGlTextureElement({ width: 4, height: 4 } as unknown as ImageBitmap)).not.toThrow();
  });

  it('reads nothing from a canvas without a 2D context', () => {
    const canvas = { width: 4, height: 4, getContext: vi.fn(() => null) };
    commitGlTextureElement(canvas as unknown as HTMLCanvasElement);
    expect(canvas.getContext).toHaveBeenCalledWith('2d');
  });

  it('reads nothing from an empty canvas', () => {
    const context = { getImageData: vi.fn() };
    const canvas = { width: 0, height: 4, getContext: vi.fn(() => context) };
    commitGlTextureElement(canvas as unknown as HTMLCanvasElement);
    expect(context.getImageData).not.toHaveBeenCalled();
  });
});

describe('uploadGlTextureData', () => {
  it('drives the raw-pixel overload with width/height/border and the data buffer', () => {
    const gl = makeGl();
    const data = new Uint8Array(2 * 2 * 4);
    uploadGlTextureData(gl, gl.TEXTURE_2D, 2, 2, data);
    expect(gl.texImage2D).toHaveBeenCalledWith(gl.TEXTURE_2D, 0, gl.RGBA, 2, 2, 0, gl.RGBA, gl.UNSIGNED_BYTE, data);
  });
});

describe('uploadGlTextureElement', () => {
  it('drives the element overload with the TexImageSource', () => {
    const gl = makeGl();
    const source = {} as TexImageSource;
    uploadGlTextureElement(gl, gl.TEXTURE_2D, source);
    expect(gl.texImage2D).toHaveBeenCalledWith(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, source);
  });
});

describe('uploadGlTextureImageResource', () => {
  it('takes the element path when the resource carries a source', () => {
    const gl = makeGl();
    const source = {} as TexImageSource;
    const image = { source, width: 4, height: 4 } as unknown as ImageResource;
    uploadGlTextureImageResource(gl, gl.TEXTURE_2D, image);
    expect(gl.texImage2D).toHaveBeenCalledWith(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, source);
  });
});
