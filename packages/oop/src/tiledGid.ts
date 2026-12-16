import type { TiledGid as TiledGidRaw } from '@flighthq/tilemap-formats/contract';
import {
  decodeTiledGid,
  getTiledGidFlipDiagonal,
  getTiledGidFlipHorizontal,
  getTiledGidFlipVertical,
  getTiledGidTileId,
} from '@flighthq/tilemap-formats/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class TiledGid extends Entity {
  declare readonly raw: TiledGidRaw;

  constructor(raw: TiledGidRaw) {
    super(raw);
  }

  static decode(gid: number): TiledGid {
    return TiledGid.from(decodeTiledGid(gid));
  }

  static override from(raw: TiledGidRaw): TiledGid {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new TiledGid(raw);
    if (wrapper instanceof TiledGid) return wrapper;
    throw new TypeError('Cannot create TiledGid: the entity already has a different wrapper');
  }

  get flipDiagonal(): boolean {
    return this.raw.flipDiagonal;
  }

  set flipDiagonal(value: boolean) {
    this.raw.flipDiagonal = value;
  }

  get flipHorizontal(): boolean {
    return this.raw.flipHorizontal;
  }

  set flipHorizontal(value: boolean) {
    this.raw.flipHorizontal = value;
  }

  get flipVertical(): boolean {
    return this.raw.flipVertical;
  }

  set flipVertical(value: boolean) {
    this.raw.flipVertical = value;
  }

  get tileId(): number {
    return this.raw.tileId;
  }

  set tileId(value: number) {
    this.raw.tileId = value;
  }

  /** Return whether the decoded Tiled global ID has the diagonal flip flag. */
  getFlipDiagonal(): boolean {
    return getTiledGidFlipDiagonal(this.raw);
  }

  /** Return whether the decoded Tiled global ID has the horizontal flip flag. */
  getFlipHorizontal(): boolean {
    return getTiledGidFlipHorizontal(this.raw);
  }

  /** Return whether the decoded Tiled global ID has the vertical flip flag. */
  getFlipVertical(): boolean {
    return getTiledGidFlipVertical(this.raw);
  }

  /** Return the tile ID recorded in a decoded Tiled global ID. */
  getTileId(): number {
    return getTiledGidTileId(this.raw);
  }
}
