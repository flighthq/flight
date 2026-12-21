import type { RenderProxy2D, Scene2DRenderer } from '@flighthq/render/contract';
import { createSpriteRendererData, isSpriteRendererDirty } from '@flighthq/scene2d/contract';
import type { Sprite } from '@flighthq/scene2d/contract';
import { getTextureViewSize } from '@flighthq/texture/contract';

import { drawCanvasScene2D } from './canvasNode2D.ts';
import {
  getCanvasRenderStateTextureResolvers,
  resolveCanvasTextureSmoothing,
  setCanvasGlobalAlpha,
  setCanvasImageSmoothing,
} from './canvasRenderState.ts';
import { resolveCanvasTexture } from './canvasTextureResolver.ts';
import { drawCanvasTextureView } from './canvasTextureView.ts';
import { setCanvasTransform } from './canvasTransform.ts';
import type { CanvasRenderState } from './types/CanvasRenderState.ts';

export function drawCanvasSprite(state: CanvasRenderState, renderProxy: RenderProxy2D): void {
  drawCanvasScene2D(state, renderProxy);
  const texture = (renderProxy.source as Sprite).data.texture;
  if (texture === null || texture.dimension !== '2d') return;
  const drawable = resolveCanvasTexture(getCanvasRenderStateTextureResolvers(state), texture);
  if (drawable === null) return;

  getTextureViewSize(spriteViewSize, texture);
  const viewWidth = spriteViewSize.x;
  const viewHeight = spriteViewSize.y;
  if (viewWidth <= 0 || viewHeight <= 0) return;

  const context = state.context;
  state.applyBlendMode?.(state, renderProxy.blendMode);
  setCanvasGlobalAlpha(state, renderProxy.alpha);
  setCanvasTransform(state, context, renderProxy.transform2D);

  const smoothing = resolveCanvasTextureSmoothing(state, texture.sampler.magFilter);
  if (!smoothing) setCanvasImageSmoothing(state, false);
  drawCanvasTextureView(context, drawable, texture, viewWidth, viewHeight);
  if (!smoothing) setCanvasImageSmoothing(state, true);
}

export const canvasSpriteRenderer: Scene2DRenderer = {
  createData: (_state, source) => createSpriteRendererData(source),
  isDirty: (_state, source, rendererData) => isSpriteRendererDirty(source, rendererData),
  submit: drawCanvasSprite,
};

const spriteViewSize = { x: 0, y: 0 };
