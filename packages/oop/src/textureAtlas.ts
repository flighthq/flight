import type { RectangleLike, Vector2Like } from '@flighthq/geometry/contract';
import type { ImageResource as ImageResourceRaw } from '@flighthq/image/contract';
import type { Texture2D as Texture2DRaw } from '@flighthq/texture/contract';
import type {
  GridSliceOptions,
  TextureAtlas as TextureAtlasRaw,
  TextureAtlasRegion as TextureAtlasRegionRaw,
  TextureAtlasRegionTextureExplanation,
} from '@flighthq/textureatlas/contract';
import {
  addTextureAtlasRegion,
  addTextureAtlasRegionCorners,
  addTextureAtlasRegionRectangle,
  addTextureAtlasRegionVector2,
  buildTextureAtlasRegionIndex,
  clearTextureAtlasRegions,
  createTextureAtlas,
  createTextureAtlasFromGrid,
  createTextureAtlasFromImageResource,
  disposeTextureAtlas,
  explainTextureAtlasRegionTexture,
  getTextureAtlasByteSize,
  getTextureAtlasRegionCount,
  getTextureAtlasRegionSequence,
  getTextureAtlasRegionTexture,
  hasTextureAtlasRegion,
  removeTextureAtlasRegion,
} from '@flighthq/textureatlas/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import type { ImageResource } from './imageResource.ts';
import type { Rectangle } from './rectangle.ts';
import { Texture2D } from './texture2D.ts';
import type { Vector2 } from './vector2.ts';

export class TextureAtlas extends Entity {
  declare readonly raw: TextureAtlasRaw;

  constructor(raw: TextureAtlasRaw = createTextureAtlas()) {
    super(raw);
  }

  static create(obj?: Partial<TextureAtlasRaw>): TextureAtlas {
    return new TextureAtlas(createTextureAtlas(obj));
  }

  static createFromGrid(options: Readonly<GridSliceOptions>, texture?: Texture2D | Texture2DRaw | null): TextureAtlas {
    return TextureAtlas.from(createTextureAtlasFromGrid(options, texture instanceof Entity ? texture.raw : texture));
  }

  static createFromImageResource(resource: ImageResource | ImageResourceRaw): TextureAtlas {
    return TextureAtlas.from(createTextureAtlasFromImageResource(resource instanceof Entity ? resource.raw : resource));
  }

  static override from(raw: TextureAtlasRaw): TextureAtlas {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new TextureAtlas(raw);
    if (wrapper instanceof TextureAtlas) return wrapper;
    throw new TypeError('Cannot create TextureAtlas: the entity already has a different wrapper');
  }

  get byteSize(): number {
    return getTextureAtlasByteSize(this.raw);
  }

  get imageHeight(): number {
    return this.raw.imageHeight;
  }

  set imageHeight(value: number) {
    this.raw.imageHeight = value;
  }

  get imageName(): string | null {
    return this.raw.imageName;
  }

  set imageName(value: string | null) {
    this.raw.imageName = value;
  }

  get imageWidth(): number {
    return this.raw.imageWidth;
  }

  set imageWidth(value: number) {
    this.raw.imageWidth = value;
  }

  get regionCount(): number {
    return getTextureAtlasRegionCount(this.raw);
  }

  get regions(): TextureAtlasRegionRaw[] {
    return this.raw.regions;
  }

  set regions(value: TextureAtlasRegionRaw[]) {
    this.raw.regions = value;
  }

  get scale(): number {
    return this.raw.scale;
  }

  set scale(value: number) {
    this.raw.scale = value;
  }

  get texture(): Texture2D | null {
    const raw = this.raw.texture;
    return raw === null || raw === undefined ? raw : Texture2D.from(raw);
  }

  set texture(value: Texture2D | Texture2DRaw | null) {
    this.raw.texture = value instanceof Entity ? value.raw : value;
  }

  addRegion(
    x: number,
    y: number,
    width: number,
    height: number,
    pivotX?: number,
    pivotY?: number,
    name?: string,
  ): void {
    addTextureAtlasRegion(this.raw, x, y, width, height, pivotX, pivotY, name);
  }

  addRegionCorners(
    ax: number,
    ay: number,
    bx: number,
    by: number,
    pivotX?: number,
    pivotY?: number,
    name?: string,
  ): void {
    addTextureAtlasRegionCorners(this.raw, ax, ay, bx, by, pivotX, pivotY, name);
  }

  addRegionRectangle(
    rect: Rectangle | Readonly<RectangleLike>,
    pivot?: Vector2 | Readonly<Vector2Like>,
    name?: string,
  ): void {
    addTextureAtlasRegionRectangle(
      this.raw,
      rect instanceof Entity ? rect.raw : rect,
      pivot instanceof Entity ? pivot.raw : pivot,
      name,
    );
  }

  addRegionVector2(
    a: Vector2 | Readonly<Vector2Like>,
    b: Vector2 | Readonly<Vector2Like>,
    pivot?: Vector2 | Readonly<Vector2Like>,
    name?: string,
  ): void {
    addTextureAtlasRegionVector2(
      this.raw,
      a instanceof Entity ? a.raw : a,
      b instanceof Entity ? b.raw : b,
      pivot instanceof Entity ? pivot.raw : pivot,
      name,
    );
  }

  buildRegionIndex(): Map<string, TextureAtlasRegionRaw> {
    return buildTextureAtlasRegionIndex(this.raw);
  }

  clearRegions(): void {
    clearTextureAtlasRegions(this.raw);
  }

  dispose(): void {
    disposeTextureAtlas(this.raw);
  }

  explainRegionTexture(regionId: number): TextureAtlasRegionTextureExplanation {
    return explainTextureAtlasRegionTexture(this.raw, regionId);
  }

  getRegionSequence(prefix: string, out: TextureAtlasRegionRaw[]): void {
    getTextureAtlasRegionSequence(this.raw, prefix, out);
  }

  getRegionTexture(regionId: number): Texture2D | null {
    const raw = getTextureAtlasRegionTexture(this.raw, regionId);
    return raw === null || raw === undefined ? raw : Texture2D.from(raw);
  }

  hasRegion(name: string): boolean {
    return hasTextureAtlasRegion(this.raw, name);
  }

  removeRegion(id: number): boolean {
    return removeTextureAtlasRegion(this.raw, id);
  }
}
