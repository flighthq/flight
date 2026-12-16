import type { Rectangle as RectangleRaw, Vector2Like } from '@flighthq/geometry/contract';
import type { TextureAtlas as TextureAtlasRaw } from '@flighthq/textureatlas/contract';
import type { Tilemap as TilemapRaw, TilemapData, TilemapSignals } from '@flighthq/tilemap/contract';
import {
  TilemapKind,
  clearTilemap,
  cloneTilemap,
  computeTilemapLocalBoundsRectangle,
  createTilemap,
  enableTilemapSignals,
  fillTilemapTiles,
  getTilemapColumnAtX,
  getTilemapColumnRowAtPoint,
  getTilemapRowAtY,
  getTilemapSignals,
  getTilemapTile,
  getTilemapTileAtPoint,
  getTilemapTileAtPointXY,
  getTilemapTileRect,
  resizeTilemap,
  setTilemapTile,
  setTilemapTileTint,
  setTilemapTiles,
} from '@flighthq/tilemap/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import { Node2D } from './node2D.ts';
import type { Rectangle } from './rectangle.ts';
import { TextureAtlas } from './textureAtlas.ts';
import type { Vector2 } from './vector2.ts';

export class Tilemap extends Node2D {
  static {
    registerEntityClass(TilemapKind, Tilemap);
  }

  declare readonly raw: TilemapRaw;

  constructor(raw: TilemapRaw = createTilemap()) {
    super(raw);
  }

  static override create(): Tilemap {
    return new Tilemap(createTilemap());
  }

  static override from(raw: TilemapRaw): Tilemap {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof Tilemap ? (new Class(raw) as Tilemap) : new Tilemap(raw);
    }
    if (wrapper instanceof Tilemap) return wrapper;
    throw new TypeError('Cannot create Tilemap: the entity already has a different wrapper');
  }

  get atlas(): TextureAtlas | null {
    const raw = this.raw.data.atlas;
    return raw === null || raw === undefined ? raw : TextureAtlas.from(raw);
  }

  set atlas(value: TextureAtlas | TextureAtlasRaw | null) {
    this.raw.data.atlas = value instanceof Entity ? value.raw : value;
  }

  get columns(): number {
    return this.raw.data.columns;
  }

  set columns(value: number) {
    this.raw.data.columns = value;
  }

  override get data(): TilemapData {
    return this.raw.data;
  }

  override set data(value: TilemapData) {
    this.raw.data = value;
  }

  get rows(): number {
    return this.raw.data.rows;
  }

  set rows(value: number) {
    this.raw.data.rows = value;
  }

  /** Returns the {@link TilemapSignals} attached to `source`, or `null` if not yet enabled. */
  get signals(): TilemapSignals | null {
    return getTilemapSignals(this.raw);
  }

  get tileHeight(): number {
    return this.raw.data.tileHeight;
  }

  set tileHeight(value: number) {
    this.raw.data.tileHeight = value;
  }

  get tiles(): Int16Array {
    return this.raw.data.tiles;
  }

  set tiles(value: Int16Array) {
    this.raw.data.tiles = value;
  }

  get tileWidth(): number {
    return this.raw.data.tileWidth;
  }

  set tileWidth(value: number) {
    this.raw.data.tileWidth = value;
  }

  /** Fills all cells with -1 (empty). Equivalent to `fillTilemapTiles(tilemap, -1)`. Fires `onCleared` when signals are enabled. */
  clear(): void {
    clearTilemap(this.raw);
  }

  /**
   * Deep-copies `source` into a new `Tilemap` with an independent `Int16Array` tiles buffer and a
   * fresh runtime. The new tilemap has the same atlas, cell layout, grid, and `materialData`
   * (shallow copy of the materialData array), but its `tiles` are a cloned typed array.
   */
  clone(): Tilemap {
    return Tilemap.from(cloneTilemap(this.raw));
  }

  computeLocalBoundsRectangle(out: Rectangle | RectangleRaw): void {
    computeTilemapLocalBoundsRectangle(out instanceof Entity ? out.raw : out, this.raw);
  }

  /**
   * Opt-in signals for a `Tilemap` node. Returns the {@link TilemapSignals} group attached to
   * `target`, creating it on the first call. Zero cost until enabled — honors the `enable*` convention.
   * Use `getTilemapSignals` to read without creating.
   */
  enableSignals(): TilemapSignals {
    return enableTilemapSignals(this.raw);
  }

  fillTiles(id: number): void {
    fillTilemapTiles(this.raw, id);
  }

  /**
   * Returns the column index for a local-space x coordinate, or -1 when the atlas is null or
   * `x` is outside the tilemap bounds. The result is a floored column index.
   */
  getColumnAtX(x: number): number {
    return getTilemapColumnAtX(this.raw, x);
  }

  /**
   * Writes the column and row for a local-space point `(x, y)` into `out.x`/`out.y`.
   * Returns false when the atlas is null or the point is outside the tilemap bounds.
   * On a false return, `out` is not modified.
   */
  getColumnRowAtPoint(x: number, y: number, out: Vector2 | Vector2Like): boolean {
    return getTilemapColumnRowAtPoint(out instanceof Entity ? out.raw : out, this.raw, x, y);
  }

  /**
   * Returns the row index for a local-space y coordinate, or -1 when the atlas is null or
   * `y` is outside the tilemap bounds. The result is a floored row index.
   */
  getRowAtY(y: number): number {
    return getTilemapRowAtY(this.raw, y);
  }

  getTile(column: number, row: number): number {
    return getTilemapTile(this.raw, column, row);
  }

  /**
   * Returns the cell value at local-space point `(x, y)`, or -1 when the atlas is null, the
   * point is outside the tilemap, or the cell is empty. Delegates to `getTilemapColumnAtX`,
   * `getTilemapRowAtY`, and `getTilemapTile`.
   */
  getTileAtPoint(point: Vector2 | Readonly<Vector2Like>): number {
    return getTilemapTileAtPoint(this.raw, point instanceof Entity ? point.raw : point);
  }

  /**
   * XY variant of `getTilemapTileAtPoint`. Returns the cell value or -1.
   */
  getTileAtPointXY(x: number, y: number): number {
    return getTilemapTileAtPointXY(this.raw, x, y);
  }

  /**
   * Writes the local-space rectangle for the cell at `(column, row)` into `out`.
   * Returns false and does not modify `out` when the atlas is null or the column/row is out of bounds.
   */
  getTileRect(column: number, row: number, out: Rectangle | RectangleRaw): boolean {
    return getTilemapTileRect(out instanceof Entity ? out.raw : out, this.raw, column, row);
  }

  resize(columns: number, rows: number): void {
    resizeTilemap(this.raw, columns, rows);
  }

  /** Sets the tile at `(column, row)`. Fires `onTileChanged` when signals are enabled. */
  setTile(column: number, row: number, id: number): void {
    setTilemapTile(this.raw, column, row, id);
  }

  /**
   * Blits a sub-grid of tile ids from `ids` into `tilemap` starting at (`offsetColumn`, `offsetRow`),
   * reading `width × height` tiles from `ids` in row-major order. Clips the write to the tilemap bounds —
   * out-of-range cells in the target are silently skipped. The `ids` array is read in row-major order:
   * row `r` starts at `r * width`. Fires `onTilesChanged` when signals are enabled.
   */
  setTiles(ids: ArrayLike<number>, offsetColumn: number, offsetRow: number, width: number, height: number): void {
    setTilemapTiles(this.raw, ids, offsetColumn, offsetRow, width, height);
  }

  setTileTint(column: number, row: number, rgba: number): void {
    setTilemapTileTint(this.raw, column, row, rgba);
  }
}
