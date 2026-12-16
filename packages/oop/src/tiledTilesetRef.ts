import type {
  TiledMap as TiledMapRaw,
  TiledTileset as TiledTilesetRaw,
  TiledTilesetRef as TiledTilesetRefRaw,
} from '@flighthq/tilemap-formats/contract';
import {
  getTiledTilesetRefFirstGid,
  getTiledTilesetRefForGid,
  getTiledTilesetRefOptionalSource,
  getTiledTilesetRefOptionalTileset,
} from '@flighthq/tilemap-formats/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import type { TiledMap } from './tiledMap.ts';
import { TiledTileset } from './tiledTileset.ts';

export class TiledTilesetRef extends Entity {
  declare readonly raw: TiledTilesetRefRaw;

  constructor(raw: TiledTilesetRefRaw) {
    super(raw);
  }

  static override from(raw: TiledTilesetRefRaw): TiledTilesetRef {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new TiledTilesetRef(raw);
    if (wrapper instanceof TiledTilesetRef) return wrapper;
    throw new TypeError('Cannot create TiledTilesetRef: the entity already has a different wrapper');
  }

  static getForGid(map: TiledMap | Readonly<TiledMapRaw>, tileId: number): TiledTilesetRef | null {
    const raw = getTiledTilesetRefForGid(map instanceof Entity ? map.raw : map, tileId);
    return raw === null || raw === undefined ? raw : TiledTilesetRef.from(raw);
  }

  get firstGid(): number {
    return this.raw.firstGid;
  }

  set firstGid(value: number) {
    this.raw.firstGid = value;
  }

  /** Return the source path when it is recorded in a parsed Tiled tileset reference. */
  get optionalSource(): string | null {
    return getTiledTilesetRefOptionalSource(this.raw);
  }

  /** Return the embedded tileset from a parsed Tiled tileset reference, when present. */
  get optionalTileset(): Readonly<TiledTileset> | null {
    const raw = getTiledTilesetRefOptionalTileset(this.raw);
    return raw === null || raw === undefined ? raw : TiledTileset.from(raw);
  }

  get source(): string | null {
    return this.raw.source;
  }

  set source(value: string | null) {
    this.raw.source = value;
  }

  get tileset(): TiledTileset | null {
    const raw = this.raw.tileset;
    return raw === null || raw === undefined ? raw : TiledTileset.from(raw);
  }

  set tileset(value: TiledTileset | TiledTilesetRaw | null) {
    this.raw.tileset = value instanceof Entity ? value.raw : value;
  }

  /** Return the first global tile ID recorded in a parsed Tiled tileset reference. */
  getFirstGid(): number {
    return getTiledTilesetRefFirstGid(this.raw);
  }
}
