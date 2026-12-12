import { createGlRenderState } from '@flighthq/render-gl/contract';
import type { GlContext, GlRenderState } from '@flighthq/render-gl/contract';

export function createGlState(options?: { allowSmoothing?: boolean; pixelRatio?: number }): {
  state: GlRenderState;
  gl: GlContext;
  canvas: HTMLCanvasElement;
} {
  const canvas = document.createElement('canvas');
  canvas.width = 200;
  canvas.height = 100;
  const gl = canvas.getContext('webgl2')!;
  const getParameter = vi.mocked(gl.getParameter).getMockImplementation();
  vi.mocked(gl.getParameter).mockImplementation((parameter) =>
    parameter === gl.STENCIL_BITS ? 8 : getParameter?.(parameter),
  );
  Object.defineProperties(gl, {
    drawingBufferHeight: { configurable: true, value: canvas.height },
    drawingBufferWidth: { configurable: true, value: canvas.width },
  });
  const state = createGlRenderState(gl, {
    imageSmoothingEnabled: options?.allowSmoothing ?? true,
    pixelRatio: options?.pixelRatio,
  });
  return { state, gl: state.gl, canvas };
}
