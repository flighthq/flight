import { acquireMatrix, multiplyMatrix, releaseMatrix } from '@flighthq/geometry/contract';
import type { Matrix } from '@flighthq/geometry/contract';
import { getGlRenderStateRuntime } from '@flighthq/render-gl/contract';
import type { GlRenderPass, GlRenderState } from '@flighthq/render-gl/contract';
import { getRenderProxy2D, isRenderProxyVisible, noopRendererData } from '@flighthq/render/contract';
import type { RenderProxy2D, Scene2DRenderer } from '@flighthq/render/contract';
import { getNode2DRuntime } from '@flighthq/scene2d/contract';
import type { Node2D } from '@flighthq/scene2d/contract';

import { flushGlQuadBatchWriter } from './glQuadBatchWriter.ts';

export function drawGlScene2D(_state: GlRenderState, _renderProxy: RenderProxy2D): void {
  // Plain display objects have no visual geometry of their own.
}

export function renderGlScene2D(pass: GlRenderPass, source: Node2D, renderTransform?: Readonly<Matrix> | null): void {
  const state = pass.state;
  const gl = state.gl;
  gl.disable(gl.CULL_FACE);
  gl.disable(gl.DEPTH_TEST);
  gl.enable(gl.BLEND);

  const tempStack = getGlRenderStateRuntime(state).tempStack;
  const clipHooks = state.displayObjectClipHooks;
  const hasRenderTransform = renderTransform != null;
  const scratch = hasRenderTransform ? acquireMatrix() : null;

  let stackLength = 1;
  tempStack[0] = source;

  try {
    while (stackLength > 0) {
      const current = tempStack[--stackLength] as Node2D;
      if (!current.enabled) continue;

      const data = getRenderProxy2D(state, current);
      if (data === undefined) continue;

      const savedTransform = data.transform2D;
      try {
        if (hasRenderTransform) {
          multiplyMatrix(scratch!, renderTransform, savedTransform);
          data.transform2D = scratch!;
        }

        clipHooks?.popClip(state, data, current);

        if (!isRenderProxyVisible(data)) continue;

        clipHooks?.pushClip(state, data, current);

        data.renderer?.submit(state, data);
        if (data.traverseChildren) {
          const children = getNode2DRuntime(current).children;
          if (children !== null) {
            for (let i = children.length - 1; i >= 0; i--) {
              tempStack[stackLength++] = children[i] as Node2D;
            }
          }
        }
      } finally {
        if (hasRenderTransform) data.transform2D = savedTransform;
      }
    }
  } finally {
    try {
      if (scratch !== null) releaseMatrix(scratch);
    } finally {
      try {
        flushGlQuadBatchWriter(state);
      } finally {
        clipHooks?.finalize(state);
      }
    }
  }
}

export const glScene2DRenderer: Scene2DRenderer = {
  createData: noopRendererData,
  submit: drawGlScene2D,
};
