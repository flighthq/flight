import type { RectangleLike } from '@flighthq/geometry/contract';
import type {
  TextureAtlas as TextureAtlasRaw,
  TextureAtlasRegion as TextureAtlasRegionRaw,
  TextureAtlasRegionLike,
  TextureAtlasRotation,
} from '@flighthq/textureatlas/contract';
import {
  createTextureAtlasRegion,
  getTextureAtlasRegionById,
  getTextureAtlasRegionByName,
  getTextureAtlasRegionByOrdinal,
  getTextureAtlasRegionFrame,
  getTextureAtlasRegionOrdinal,
  getTextureAtlasRegionUv,
  getTextureAtlasRegionUvQuad,
  setTextureAtlasRegion,
} from '@flighthq/textureatlas/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import type { Rectangle } from './rectangle.ts';
import type { TextureAtlas } from './textureAtlas.ts';

export class TextureAtlasRegion extends Entity {
  declare readonly raw: TextureAtlasRegionRaw;

  constructor(raw: TextureAtlasRegionRaw = createTextureAtlasRegion()) {
    super(raw);
  }

  static create(obj?: Partial<TextureAtlasRegionLike>): TextureAtlasRegion {
    return new TextureAtlasRegion(createTextureAtlasRegion(obj));
  }

  static override from(raw: TextureAtlasRegionRaw): TextureAtlasRegion {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new TextureAtlasRegion(raw);
    if (wrapper instanceof TextureAtlasRegion) return wrapper;
    throw new TypeError('Cannot create TextureAtlasRegion: the entity already has a different wrapper');
  }

  static getById(atlas: TextureAtlas | Readonly<TextureAtlasRaw>, id: number): TextureAtlasRegion | null {
    const raw = getTextureAtlasRegionById(atlas instanceof Entity ? atlas.raw : atlas, id);
    return raw === null || raw === undefined ? raw : TextureAtlasRegion.from(raw);
  }

  static getByName(atlas: TextureAtlas | Readonly<TextureAtlasRaw>, name: string): TextureAtlasRegion | null {
    const raw = getTextureAtlasRegionByName(atlas instanceof Entity ? atlas.raw : atlas, name);
    return raw === null || raw === undefined ? raw : TextureAtlasRegion.from(raw);
  }

  static getByOrdinal(
    atlas: TextureAtlas | Readonly<TextureAtlasRaw>,
    prefix: string,
    ordinal: number,
  ): TextureAtlasRegion | null {
    const raw = getTextureAtlasRegionByOrdinal(atlas instanceof Entity ? atlas.raw : atlas, prefix, ordinal);
    return raw === null || raw === undefined ? raw : TextureAtlasRegion.from(raw);
  }

  get height(): number {
    return this.raw.height;
  }

  set height(value: number) {
    this.raw.height = value;
  }

  get id(): number {
    return this.raw.id;
  }

  set id(value: number) {
    this.raw.id = value;
  }

  get name(): string | null {
    return this.raw.name;
  }

  set name(value: string | null) {
    this.raw.name = value;
  }

  get ordinal(): number {
    return getTextureAtlasRegionOrdinal(this.raw);
  }

  get originalHeight(): number | null {
    return this.raw.originalHeight;
  }

  set originalHeight(value: number | null) {
    this.raw.originalHeight = value;
  }

  get originalWidth(): number | null {
    return this.raw.originalWidth;
  }

  set originalWidth(value: number | null) {
    this.raw.originalWidth = value;
  }

  get pageName(): string | null {
    return this.raw.pageName;
  }

  set pageName(value: string | null) {
    this.raw.pageName = value;
  }

  get pivotX(): number | null {
    return this.raw.pivotX;
  }

  set pivotX(value: number | null) {
    this.raw.pivotX = value;
  }

  get pivotY(): number | null {
    return this.raw.pivotY;
  }

  set pivotY(value: number | null) {
    this.raw.pivotY = value;
  }

  get rotation(): TextureAtlasRotation {
    return this.raw.rotation;
  }

  set rotation(value: TextureAtlasRotation) {
    this.raw.rotation = value;
  }

  get sourceX(): number {
    return this.raw.sourceX;
  }

  set sourceX(value: number) {
    this.raw.sourceX = value;
  }

  get sourceY(): number {
    return this.raw.sourceY;
  }

  set sourceY(value: number) {
    this.raw.sourceY = value;
  }

  get trimmed(): boolean {
    return this.raw.trimmed;
  }

  set trimmed(value: boolean) {
    this.raw.trimmed = value;
  }

  get width(): number {
    return this.raw.width;
  }

  set width(value: number) {
    this.raw.width = value;
  }

  get x(): number {
    return this.raw.x;
  }

  set x(value: number) {
    this.raw.x = value;
  }

  get y(): number {
    return this.raw.y;
  }

  set y(value: number) {
    this.raw.y = value;
  }

  getFrame(out: Rectangle | RectangleLike): void {
    getTextureAtlasRegionFrame(this.raw, out instanceof Entity ? out.raw : out);
  }

  getUv(imageWidth: number, imageHeight: number, out: Rectangle | RectangleLike): void {
    getTextureAtlasRegionUv(this.raw, imageWidth, imageHeight, out instanceof Entity ? out.raw : out);
  }

  getUvQuad(imageWidth: number, imageHeight: number, out: number[]): void {
    getTextureAtlasRegionUvQuad(this.raw, imageWidth, imageHeight, out);
  }

  set(source: Readonly<Partial<TextureAtlasRegionLike>>): this {
    setTextureAtlasRegion(this.raw, source);
    return this;
  }
}
