import type { Vector2Like } from '@flighthq/geometry/contract';
import type { ImportDiagnostic } from '@flighthq/importdiagnostics/contract';
import type { TilemapData } from '@flighthq/tilemap/contract';

import type { TilemapFormatKind } from './tilemapFormatKind.ts';

export interface TiledGid {
  tileId: number;
  flipHorizontal: boolean;
  flipVertical: boolean;
  flipDiagonal: boolean;
}

export type TiledPropertyType = 'string' | 'int' | 'float' | 'bool' | 'color' | 'file' | 'object';

export interface TiledProperty {
  name: string;
  type: TiledPropertyType;
  value: string | number | boolean;
}

export interface TiledObject {
  id: number;
  name: string;
  type: string;
  x: number;
  y: number;
  width: number;
  height: number;
  gid: number | null;
  point: boolean;
  ellipse: boolean;
  polygon: readonly Vector2Like[] | null;
  polyline: readonly Vector2Like[] | null;
  rotation: number;
  visible: boolean;
  properties: readonly TiledProperty[];
}

export interface TiledLayerBase {
  id: number;
  name: string;
  opacity: number;
  visible: boolean;
  offsetX: number;
  offsetY: number;
  tintColor: number | null;
  parallaxX: number;
  parallaxY: number;
  class: string;
  properties: readonly TiledProperty[];
}

export interface TiledTileLayer extends TiledLayerBase {
  type: 'tilelayer';
  width: number;
  height: number;
  data: Uint32Array;
}

export interface TiledObjectGroup extends TiledLayerBase {
  type: 'objectgroup';
  objects: readonly TiledObject[];
}

export interface TiledImageLayer extends TiledLayerBase {
  type: 'imagelayer';
  image: string;
  repeatX: boolean;
  repeatY: boolean;
}

export interface TiledGroupLayer extends TiledLayerBase {
  type: 'group';
  layers: readonly TiledLayer[];
}

export type TiledLayer = TiledTileLayer | TiledObjectGroup | TiledImageLayer | TiledGroupLayer;

export interface TiledTilesetTileFrame {
  tileId: number;
  duration: number;
}

export interface TiledTilesetTile {
  id: number;
  type: string;
  properties: readonly TiledProperty[];
  animation: readonly TiledTilesetTileFrame[] | null;
  objects: readonly TiledObject[] | null;
  image: string | null;
}

export type TiledObjectAlignment =
  | 'unspecified'
  | 'topleft'
  | 'top'
  | 'topright'
  | 'left'
  | 'center'
  | 'right'
  | 'bottomleft'
  | 'bottom'
  | 'bottomright';

export interface TiledTileset {
  name: string;
  tileWidth: number;
  tileHeight: number;
  tileCount: number;
  columns: number;
  image: string | null;
  imageWidth: number;
  imageHeight: number;
  margin: number;
  spacing: number;
  tileOffsetX: number;
  tileOffsetY: number;
  objectAlignment: TiledObjectAlignment;
  tiles: readonly TiledTilesetTile[];
  properties: readonly TiledProperty[];
}

export interface TiledTilesetRef {
  firstGid: number;
  source: string | null;
  tileset: TiledTileset | null;
}

export type TiledStaggerAxis = 'x' | 'y';
export type TiledStaggerIndex = 'even' | 'odd';
export type TiledOrientation = 'orthogonal' | 'isometric' | 'staggered' | 'hexagonal';
export type TiledRenderOrder = 'right-down' | 'right-up' | 'left-down' | 'left-up';

export interface TiledMap {
  version: string;
  tiledVersion: string | null;
  orientation: TiledOrientation;
  renderOrder: TiledRenderOrder;
  width: number;
  height: number;
  tileWidth: number;
  tileHeight: number;
  infinite: boolean;
  backgroundColor: number | null;
  staggerAxis: TiledStaggerAxis | null;
  staggerIndex: TiledStaggerIndex | null;
  hexSideLength: number | null;
  layers: readonly TiledLayer[];
  tilesets: readonly TiledTilesetRef[];
  properties: readonly TiledProperty[];
}

/** Return the height in tiles recorded in a parsed Tiled map. */
export function getTiledMapHeight(map: Readonly<TiledMap>): number {
  return map.height;
}

/** Return whether a parsed Tiled map is infinite. */
export function getTiledMapInfinite(map: Readonly<TiledMap>): boolean {
  return map.infinite;
}

/** Return the packed RGBA background color when it is recorded in a parsed Tiled map. */
export function getTiledMapOptionalBackgroundColor(map: Readonly<TiledMap>): number | null {
  return map.backgroundColor;
}

/** Return the hex side length in pixels when it is recorded in a parsed Tiled map. */
export function getTiledMapOptionalHexSideLength(map: Readonly<TiledMap>): number | null {
  return map.hexSideLength;
}

/** Return the stagger axis when it is recorded in a parsed Tiled map. */
export function getTiledMapOptionalStaggerAxis(map: Readonly<TiledMap>): TiledStaggerAxis | null {
  return map.staggerAxis;
}

/** Return the stagger index when it is recorded in a parsed Tiled map. */
export function getTiledMapOptionalStaggerIndex(map: Readonly<TiledMap>): TiledStaggerIndex | null {
  return map.staggerIndex;
}

/** Return the Tiled editor version when it is recorded in a parsed Tiled map. */
export function getTiledMapOptionalTiledVersion(map: Readonly<TiledMap>): string | null {
  return map.tiledVersion;
}

/** Return the orientation recorded in a parsed Tiled map. */
export function getTiledMapOrientation(map: Readonly<TiledMap>): TiledOrientation {
  return map.orientation;
}

/** Return the render order recorded in a parsed Tiled map. */
export function getTiledMapRenderOrder(map: Readonly<TiledMap>): TiledRenderOrder {
  return map.renderOrder;
}

/** Return the height in pixels of a tile in a parsed Tiled map. */
export function getTiledMapTileHeight(map: Readonly<TiledMap>): number {
  return map.tileHeight;
}

/** Return the width in pixels of a tile in a parsed Tiled map. */
export function getTiledMapTileWidth(map: Readonly<TiledMap>): number {
  return map.tileWidth;
}

/** Return the format version recorded in a parsed Tiled map. */
export function getTiledMapVersion(map: Readonly<TiledMap>): string {
  return map.version;
}

/** Return the width in tiles recorded in a parsed Tiled map. */
export function getTiledMapWidth(map: Readonly<TiledMap>): number {
  return map.width;
}

/** Return the number of columns recorded in a parsed Tiled tileset. */
export function getTiledTilesetColumns(tileset: Readonly<TiledTileset>): number {
  return tileset.columns;
}

/** Return the image height in pixels recorded in a parsed Tiled tileset. */
export function getTiledTilesetImageHeight(tileset: Readonly<TiledTileset>): number {
  return tileset.imageHeight;
}

/** Return the image width in pixels recorded in a parsed Tiled tileset. */
export function getTiledTilesetImageWidth(tileset: Readonly<TiledTileset>): number {
  return tileset.imageWidth;
}

/** Return the margin in pixels recorded in a parsed Tiled tileset. */
export function getTiledTilesetMargin(tileset: Readonly<TiledTileset>): number {
  return tileset.margin;
}

/** Return the name recorded in a parsed Tiled tileset. */
export function getTiledTilesetName(tileset: Readonly<TiledTileset>): string {
  return tileset.name;
}

/** Return the object alignment recorded in a parsed Tiled tileset. */
export function getTiledTilesetObjectAlignment(tileset: Readonly<TiledTileset>): TiledObjectAlignment {
  return tileset.objectAlignment;
}

/** Return the image path when it is recorded in a parsed Tiled tileset. */
export function getTiledTilesetOptionalImage(tileset: Readonly<TiledTileset>): string | null {
  return tileset.image;
}

/** Return the first global tile ID recorded in a parsed Tiled tileset reference. */
export function getTiledTilesetRefFirstGid(tilesetRef: Readonly<TiledTilesetRef>): number {
  return tilesetRef.firstGid;
}

/** Return the source path when it is recorded in a parsed Tiled tileset reference. */
export function getTiledTilesetRefOptionalSource(tilesetRef: Readonly<TiledTilesetRef>): string | null {
  return tilesetRef.source;
}

/** Return the embedded tileset from a parsed Tiled tileset reference, when present. */
export function getTiledTilesetRefOptionalTileset(
  tilesetRef: Readonly<TiledTilesetRef>,
): Readonly<TiledTileset> | null {
  return tilesetRef.tileset;
}

/** Return the spacing in pixels recorded in a parsed Tiled tileset. */
export function getTiledTilesetSpacing(tileset: Readonly<TiledTileset>): number {
  return tileset.spacing;
}

/** Return the tile count recorded in a parsed Tiled tileset. */
export function getTiledTilesetTileCount(tileset: Readonly<TiledTileset>): number {
  return tileset.tileCount;
}

/** Return the tile height in pixels recorded in a parsed Tiled tileset. */
export function getTiledTilesetTileHeight(tileset: Readonly<TiledTileset>): number {
  return tileset.tileHeight;
}

/** Return the signed horizontal tile offset in pixels recorded in a parsed Tiled tileset. */
export function getTiledTilesetTileOffsetX(tileset: Readonly<TiledTileset>): number {
  return tileset.tileOffsetX;
}

/** Return the signed vertical tile offset in pixels recorded in a parsed Tiled tileset. */
export function getTiledTilesetTileOffsetY(tileset: Readonly<TiledTileset>): number {
  return tileset.tileOffsetY;
}

/** Return the tile width in pixels recorded in a parsed Tiled tileset. */
export function getTiledTilesetTileWidth(tileset: Readonly<TiledTileset>): number {
  return tileset.tileWidth;
}

export type TiledLayerDataFailure = 'compressed-without-inflate' | 'inflate-failed';

export interface TiledLayerDataExplanation {
  preservedAsZeroGrid: boolean;
  reason: TiledLayerDataFailure | 'decoded';
}

export type TiledCompression = 'gzip' | 'zlib' | 'zstd';
export type TiledInflate = (bytes: Readonly<Uint8Array>, compression: TiledCompression) => Uint8Array | null;

export interface TiledParseOptions {
  inflate?: TiledInflate;
}

export type TiledTilesetResolver = (
  ref: Readonly<TiledTilesetRef>,
) => Readonly<Pick<TilemapData, 'atlas' | 'tileHeight' | 'tileWidth'>> | null;

export interface TilemapFormatEntry {
  detect: (text: string) => boolean;
  parse: (text: string, options?: Readonly<TiledParseOptions>, diagnostics?: ImportDiagnostic[]) => TiledMap | null;
}

export interface TilemapFormatDescriptor {
  readonly entry: TilemapFormatEntry;
  readonly kind: TilemapFormatKind;
}

export interface TilesetFormatEntry {
  detect: (text: string) => boolean;
  parse: (text: string, options?: Readonly<TiledParseOptions>, diagnostics?: ImportDiagnostic[]) => TiledTileset | null;
}

export interface TilesetFormatDescriptor {
  readonly entry: TilesetFormatEntry;
  readonly kind: TilemapFormatKind;
}

export interface TilemapImportOptions {
  readonly mapFormats?: readonly Readonly<TilemapFormatDescriptor>[];
  readonly tilesetFormats?: readonly Readonly<TilesetFormatDescriptor>[];
}
