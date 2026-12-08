import { describe, expect, it } from 'vitest';

import {
  getTiledMapHeight,
  getTiledMapInfinite,
  getTiledMapOptionalBackgroundColor,
  getTiledMapOptionalHexSideLength,
  getTiledMapOptionalStaggerAxis,
  getTiledMapOptionalStaggerIndex,
  getTiledMapOptionalTiledVersion,
  getTiledMapOrientation,
  getTiledMapRenderOrder,
  getTiledMapTileHeight,
  getTiledMapTileWidth,
  getTiledMapVersion,
  getTiledMapWidth,
  getTiledTilesetColumns,
  getTiledTilesetImageHeight,
  getTiledTilesetImageWidth,
  getTiledTilesetMargin,
  getTiledTilesetName,
  getTiledTilesetObjectAlignment,
  getTiledTilesetOptionalImage,
  getTiledTilesetRefFirstGid,
  getTiledTilesetRefOptionalSource,
  getTiledTilesetRefOptionalTileset,
  getTiledTilesetSpacing,
  getTiledTilesetTileCount,
  getTiledTilesetTileHeight,
  getTiledTilesetTileOffsetX,
  getTiledTilesetTileOffsetY,
  getTiledTilesetTileWidth,
} from './types.ts';
import type { TiledMap, TiledTileset, TiledTilesetRef } from './types.ts';

describe('getTiledMapHeight', () => {
  it('returns the height in tiles', () => {
    expect(getTiledMapHeight(hexMap)).toBe(20);
  });
});

describe('getTiledMapInfinite', () => {
  it('returns whether the map is infinite', () => {
    expect(getTiledMapInfinite(hexMap)).toBe(true);
    expect(getTiledMapInfinite(plainMap)).toBe(false);
  });
});

describe('getTiledMapOptionalBackgroundColor', () => {
  it('returns the packed background color, or null when absent', () => {
    expect(getTiledMapOptionalBackgroundColor(hexMap)).toBe(0x336699ff);
    expect(getTiledMapOptionalBackgroundColor(plainMap)).toBeNull();
  });
});

describe('getTiledMapOptionalHexSideLength', () => {
  it('returns the hex side length, or null when absent', () => {
    expect(getTiledMapOptionalHexSideLength(hexMap)).toBe(7);
    expect(getTiledMapOptionalHexSideLength(plainMap)).toBeNull();
  });
});

describe('getTiledMapOptionalStaggerAxis', () => {
  it('returns the stagger axis, or null when absent', () => {
    expect(getTiledMapOptionalStaggerAxis(hexMap)).toBe('y');
    expect(getTiledMapOptionalStaggerAxis(plainMap)).toBeNull();
  });
});

describe('getTiledMapOptionalStaggerIndex', () => {
  it('returns the stagger index, or null when absent', () => {
    expect(getTiledMapOptionalStaggerIndex(hexMap)).toBe('odd');
    expect(getTiledMapOptionalStaggerIndex(plainMap)).toBeNull();
  });
});

describe('getTiledMapOptionalTiledVersion', () => {
  it('returns the editor version, or null when absent', () => {
    expect(getTiledMapOptionalTiledVersion(hexMap)).toBe('1.10.2');
    expect(getTiledMapOptionalTiledVersion(plainMap)).toBeNull();
  });
});

describe('getTiledMapOrientation', () => {
  it('returns the orientation', () => {
    expect(getTiledMapOrientation(hexMap)).toBe('hexagonal');
  });
});

describe('getTiledMapRenderOrder', () => {
  it('returns the render order', () => {
    expect(getTiledMapRenderOrder(hexMap)).toBe('left-up');
  });
});

describe('getTiledMapTileHeight', () => {
  it('returns the tile height in pixels', () => {
    expect(getTiledMapTileHeight(hexMap)).toBe(14);
  });
});

describe('getTiledMapTileWidth', () => {
  it('returns the tile width in pixels', () => {
    expect(getTiledMapTileWidth(hexMap)).toBe(16);
  });
});

describe('getTiledMapVersion', () => {
  it('returns the format version', () => {
    expect(getTiledMapVersion(hexMap)).toBe('1.10');
  });
});

describe('getTiledMapWidth', () => {
  it('returns the width in tiles', () => {
    expect(getTiledMapWidth(hexMap)).toBe(30);
  });
});

describe('getTiledTilesetColumns', () => {
  it('returns the column count', () => {
    expect(getTiledTilesetColumns(tileset)).toBe(8);
  });
});

describe('getTiledTilesetImageHeight', () => {
  it('returns the image height in pixels', () => {
    expect(getTiledTilesetImageHeight(tileset)).toBe(96);
  });
});

describe('getTiledTilesetImageWidth', () => {
  it('returns the image width in pixels', () => {
    expect(getTiledTilesetImageWidth(tileset)).toBe(128);
  });
});

describe('getTiledTilesetMargin', () => {
  it('returns the margin in pixels', () => {
    expect(getTiledTilesetMargin(tileset)).toBe(1);
  });
});

describe('getTiledTilesetName', () => {
  it('returns the name', () => {
    expect(getTiledTilesetName(tileset)).toBe('terrain');
  });
});

describe('getTiledTilesetObjectAlignment', () => {
  it('returns the object alignment', () => {
    expect(getTiledTilesetObjectAlignment(tileset)).toBe('bottomright');
  });
});

describe('getTiledTilesetOptionalImage', () => {
  it('returns the image path, or null for an image-collection tileset', () => {
    expect(getTiledTilesetOptionalImage(tileset)).toBe('terrain.png');
    expect(getTiledTilesetOptionalImage({ ...tileset, image: null })).toBeNull();
  });
});

describe('getTiledTilesetRefFirstGid', () => {
  it('returns the first global tile id', () => {
    expect(getTiledTilesetRefFirstGid(embeddedRef)).toBe(9);
  });
});

describe('getTiledTilesetRefOptionalSource', () => {
  it('returns the external source path, or null for an embedded tileset', () => {
    expect(getTiledTilesetRefOptionalSource(externalRef)).toBe('terrain.tsx');
    expect(getTiledTilesetRefOptionalSource(embeddedRef)).toBeNull();
  });
});

describe('getTiledTilesetRefOptionalTileset', () => {
  it('returns the embedded tileset, or null for an external one', () => {
    expect(getTiledTilesetRefOptionalTileset(embeddedRef)).toBe(tileset);
    expect(getTiledTilesetRefOptionalTileset(externalRef)).toBeNull();
  });
});

describe('getTiledTilesetSpacing', () => {
  it('returns the spacing in pixels', () => {
    expect(getTiledTilesetSpacing(tileset)).toBe(2);
  });
});

describe('getTiledTilesetTileCount', () => {
  it('returns the tile count', () => {
    expect(getTiledTilesetTileCount(tileset)).toBe(48);
  });
});

describe('getTiledTilesetTileHeight', () => {
  it('returns the tile height in pixels', () => {
    expect(getTiledTilesetTileHeight(tileset)).toBe(12);
  });
});

describe('getTiledTilesetTileOffsetX', () => {
  it('returns the signed horizontal tile offset', () => {
    expect(getTiledTilesetTileOffsetX(tileset)).toBe(-3);
  });
});

describe('getTiledTilesetTileOffsetY', () => {
  it('returns the signed vertical tile offset', () => {
    expect(getTiledTilesetTileOffsetY(tileset)).toBe(5);
  });
});

describe('getTiledTilesetTileWidth', () => {
  it('returns the tile width in pixels', () => {
    expect(getTiledTilesetTileWidth(tileset)).toBe(10);
  });
});

// Every field holds a distinct value, so each getter is shown to read its own field.
const tileset: TiledTileset = {
  columns: 8,
  image: 'terrain.png',
  imageHeight: 96,
  imageWidth: 128,
  margin: 1,
  name: 'terrain',
  objectAlignment: 'bottomright',
  properties: [],
  spacing: 2,
  tileCount: 48,
  tileHeight: 12,
  tileOffsetX: -3,
  tileOffsetY: 5,
  tileWidth: 10,
  tiles: [],
};

const embeddedRef: TiledTilesetRef = { firstGid: 9, source: null, tileset };
const externalRef: TiledTilesetRef = { firstGid: 1, source: 'terrain.tsx', tileset: null };

const hexMap: TiledMap = {
  backgroundColor: 0x336699ff,
  height: 20,
  hexSideLength: 7,
  infinite: true,
  layers: [],
  orientation: 'hexagonal',
  properties: [],
  renderOrder: 'left-up',
  staggerAxis: 'y',
  staggerIndex: 'odd',
  tileHeight: 14,
  tileWidth: 16,
  tiledVersion: '1.10.2',
  tilesets: [embeddedRef],
  version: '1.10',
  width: 30,
};

const plainMap: TiledMap = {
  ...hexMap,
  backgroundColor: null,
  hexSideLength: null,
  infinite: false,
  orientation: 'orthogonal',
  staggerAxis: null,
  staggerIndex: null,
  tiledVersion: null,
};
