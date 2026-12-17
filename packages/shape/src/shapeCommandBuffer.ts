import { createMatrix } from '@flighthq/geometry/contract';
import type { Texture } from '@flighthq/texture/contract';

import type { ShapeCommandToken } from './contract.shape-types.ts';

/** Replaces out only for a complete buffer in writeShapeCommandBuffer format. */
export function readShapeCommandBuffer(
  out: ShapeCommandToken[],
  source: ArrayLike<number>,
  textures: readonly Texture[] = [],
): boolean {
  const count = source[0];
  if (!Number.isInteger(count) || count < 0 || count >= source.length) return false;
  let cursor = count + 1;
  const tokens: ShapeCommandToken[] = [];
  for (let i = 1; i <= count; i++) {
    switch (source[i]) {
      case 0:
        tokens.push(null);
        break;
      case 1: {
        const value = source[cursor++];
        if (value !== 0 && value !== 1) return false;
        tokens.push(value === 1);
        break;
      }
      case 2:
        if (cursor >= source.length) return false;
        tokens.push(source[cursor++]);
        break;
      case 3:
      case 4: {
        const length = source[cursor++];
        if (!Number.isInteger(length) || length < 0 || length > source.length - cursor) return false;
        const end = cursor + length;
        if (source[i] === 4) {
          const values: number[] = [];
          while (cursor < end) values.push(source[cursor++]);
          tokens.push(values);
        } else {
          let text = '';
          while (cursor < end) {
            const code = source[cursor++];
            if (!Number.isInteger(code) || code < 0 || code > 0x10ffff || (code >= 0xd800 && code <= 0xdfff))
              return false;
            text += String.fromCodePoint(code);
          }
          tokens.push(text);
        }
        break;
      }
      case 5:
        if (cursor + 6 > source.length) return false;
        tokens.push(
          createMatrix(
            source[cursor],
            source[cursor + 1],
            source[cursor + 2],
            source[cursor + 3],
            source[cursor + 4],
            source[cursor + 5],
          ),
        );
        cursor += 6;
        break;
      case 6: {
        const index = source[cursor++];
        if (!Number.isInteger(index) || index < 0 || index >= textures.length) return false;
        tokens.push(textures[index]);
        break;
      }
      default:
        return false;
    }
  }
  if (cursor !== source.length || !validCommands(tokens)) return false;
  out.length = 0;
  for (const token of tokens) out.push(token);
  return true;
}

function validCommands(tokens: readonly ShapeCommandToken[]): boolean {
  let i = 0;
  while (i < tokens.length) {
    const key = tokens[i++];
    const argc = tokens[i++];
    if (
      typeof key !== 'string' ||
      typeof argc !== 'number' ||
      !Number.isInteger(argc) ||
      argc < 0 ||
      argc > tokens.length - i
    )
      return false;
    i += argc;
  }
  return true;
}

/**
 * Writes token count, one tag per token, then consecutive payloads in double slots.
 * Tags are 0 null, 1 boolean (0/1), 2 number, 3 string (length + Unicode scalars),
 * 4 numbers (length + values), 5 matrix (a,b,c,d,tx,ty), 6 zero-based texture table index.
 * Returns required slots without modifying a short output, or 0 for invalid commands
 * or missing textures. Pass an empty output to measure.
 */
export function writeShapeCommandBuffer(
  out: Float64Array,
  source: readonly ShapeCommandToken[],
  textures: readonly Texture[] = [],
): number {
  if (!validCommands(source)) return 0;
  let size = 1 + source.length;
  for (const token of source) {
    if (token === null) continue;
    if (typeof token === 'string') {
      size++;
      for (const ch of token) {
        const code = ch.codePointAt(0)!;
        if (code >= 0xd800 && code <= 0xdfff) return 0;
        size++;
      }
    } else if (typeof token !== 'object') size++;
    else if ('length' in token) size += 1 + token.length;
    else if ('a' in token) size += 6;
    else {
      if (!textures.includes(token)) return 0;
      size++;
    }
  }
  if (out.length < size) return size;
  out[0] = source.length;
  let cursor = 1 + source.length;
  let tag = 1;
  for (const token of source) {
    if (token === null) out[tag++] = 0;
    else if (typeof token === 'boolean') {
      out[tag++] = 1;
      out[cursor++] = token ? 1 : 0;
    } else if (typeof token === 'number') {
      out[tag++] = 2;
      out[cursor++] = token;
    } else if (typeof token === 'string') {
      out[tag++] = 3;
      const start = cursor++;
      for (const ch of token) out[cursor++] = ch.codePointAt(0)!;
      out[start] = cursor - start - 1;
    } else if ('length' in token) {
      out[tag++] = 4;
      out[cursor++] = token.length;
      out.set(token, cursor);
      cursor += token.length;
    } else if ('a' in token) {
      out[tag++] = 5;
      out[cursor++] = token.a;
      out[cursor++] = token.b;
      out[cursor++] = token.c;
      out[cursor++] = token.d;
      out[cursor++] = token.tx;
      out[cursor++] = token.ty;
    } else {
      out[tag++] = 6;
      out[cursor++] = textures.indexOf(token);
    }
  }
  return size;
}
