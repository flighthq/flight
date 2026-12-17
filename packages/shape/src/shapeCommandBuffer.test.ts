import { createMatrix } from '@flighthq/geometry/contract';
import { createTexture } from '@flighthq/texture/contract';

import type { ShapeCommandToken } from './contract.shape-types.ts';
import { readShapeCommandBuffer, writeShapeCommandBuffer } from './shapeCommandBuffer.ts';

const packed = new Float64Array([
  9, 3, 2, 0, 1, 2, 3, 4, 5, 6, 1, 120, 7, 1, -2.5, 1, 128640, 2, 1, 3, 1, 2, 3, 4, 5, 6, 0,
]);
const textures = [createTexture({ dimension: '2d' })];
const commands: ShapeCommandToken[] = [
  'x',
  7,
  null,
  true,
  -2.5,
  '🚀',
  [1, 3],
  createMatrix(1, 2, 3, 4, 5, 6),
  textures[0],
];

describe('readShapeCommandBuffer', () => {
  it('decodes all tags and retains texture identity', () => {
    const out: ShapeCommandToken[] = [];
    expect(readShapeCommandBuffer(out, packed, textures)).toBe(true);
    expect(out).toEqual(commands);
    expect(out[8]).toBe(textures[0]);
    expect(readShapeCommandBuffer(out, new Float64Array([0]))).toBe(true);
    expect(out).toEqual([]);
  });
  it('rejects truncation, invalid tags, lengths and unresolved textures atomically', () => {
    const out = [42];
    for (let n = 0; n < packed.length; n++)
      expect(readShapeCommandBuffer(out, packed.subarray(0, n), textures)).toBe(false);
    for (const [index, value] of [
      [0, Infinity],
      [1, 9],
      [10, -1],
      [12, 6],
      [13, 2],
      [16, 55296],
      [17, 0.5],
      [26, 1],
    ]) {
      const data = packed.slice();
      data[index] = value;
      expect(readShapeCommandBuffer(out, data, textures)).toBe(false);
    }
    expect(readShapeCommandBuffer(out, new Float64Array([0, 1]))).toBe(false);
    expect(out).toEqual([42]);
  });
});

describe('writeShapeCommandBuffer', () => {
  it('measures then writes exact slots without partial updates', () => {
    const out = new Float64Array(packed.length + 1).fill(42);
    expect(writeShapeCommandBuffer(new Float64Array(0), commands, textures)).toBe(packed.length);
    expect(writeShapeCommandBuffer(out.subarray(0, 2), commands, textures)).toBe(packed.length);
    expect(writeShapeCommandBuffer(out, commands)).toBe(0);
    expect(writeShapeCommandBuffer(out, commands.slice(0, 4), textures)).toBe(0);
    expect(writeShapeCommandBuffer(out, ['\ud800', 0])).toBe(0);
    expect(out.every((x) => x === 42)).toBe(true);
    expect(writeShapeCommandBuffer(out, commands, textures)).toBe(packed.length);
    expect(out.subarray(0, packed.length)).toEqual(packed);
    expect(out[packed.length]).toBe(42);
  });
});
