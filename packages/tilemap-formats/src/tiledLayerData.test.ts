import { describe, expect, it } from 'vitest';

import {
  decodeTiledBase64Layer,
  decodeTiledCsvLayer,
  explainTiledLayerData,
  getTiledLayerDataExplanationPreservedAsZeroGrid,
  getTiledLayerDataExplanationReason,
  setTiledLayerDataGuard,
} from './tiledLayerData.ts';

// GIDs [1, 5, 0x80000001, 6] as little-endian 32-bit ints.
const gids = [1, 5, 0x80000001, 6];
const bytes = new Uint8Array(gids.length * 4);
const view = new DataView(bytes.buffer);
gids.forEach((gid, i) => view.setUint32(i * 4, gid, true));
const base64 = encodeBase64(bytes);

// Portable base64 encoder for fixtures (avoids depending on Node's Buffer in the type-check).
function encodeBase64(input: Readonly<Uint8Array>): string {
  const table = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/';
  let out = '';
  for (let i = 0; i < input.length; i += 3) {
    const b0 = input[i];
    const b1 = i + 1 < input.length ? input[i + 1] : 0;
    const b2 = i + 2 < input.length ? input[i + 2] : 0;
    out += table[b0 >> 2] + table[((b0 & 3) << 4) | (b1 >> 4)];
    out += i + 1 < input.length ? table[((b1 & 15) << 2) | (b2 >> 6)] : '=';
    out += i + 2 < input.length ? table[b2 & 63] : '=';
  }
  return out;
}

describe('decodeTiledBase64Layer', () => {
  it('decodes an uncompressed base64 payload as little-endian GIDs', () => {
    expect(Array.from(decodeTiledBase64Layer(base64, null)!)).toEqual(gids);
  });

  it('agrees with the CSV decode of the same GIDs', () => {
    expect(Array.from(decodeTiledBase64Layer(base64, null)!)).toEqual(
      Array.from(decodeTiledCsvLayer('1,5,2147483649,6')),
    );
  });

  it('returns null when compressed with no inflate seam', () => {
    expect(decodeTiledBase64Layer(base64, 'gzip')).toBeNull();
  });

  it('decodes through an inflate seam when supplied', () => {
    const inflate = (input: Readonly<Uint8Array>) => new Uint8Array(input);
    expect(Array.from(decodeTiledBase64Layer(base64, 'gzip', inflate)!)).toEqual(gids);
  });

  it('returns null when the inflate seam fails', () => {
    expect(decodeTiledBase64Layer(base64, 'zlib', () => null)).toBeNull();
  });
});

describe('decodeTiledCsvLayer', () => {
  it('parses comma-separated GIDs and ignores whitespace', () => {
    expect(Array.from(decodeTiledCsvLayer('\n1, 5,\n2147483649, 6\n'))).toEqual(gids);
  });
});

// Two GIDs, base64-encoded. Compression is named only so the guard/explain paths are reached; no real
// inflate runs, and the failing case needs a seam that returns null rather than real compressed bytes.
const payload = 'AQAAAAIAAAA=';

describe('explainTiledLayerData', () => {
  it('separates the two causes a null decode collapses together', () => {
    expect(explainTiledLayerData(payload, 'zlib')).toEqual({
      preservedAsZeroGrid: true,
      reason: 'compressed-without-inflate',
    });
    expect(explainTiledLayerData(payload, 'gzip', () => null)).toEqual({
      preservedAsZeroGrid: true,
      reason: 'inflate-failed',
    });
  });

  it('reports a decoded payload for the uncompressed and the working-seam cases', () => {
    expect(explainTiledLayerData(payload, null)).toEqual({ preservedAsZeroGrid: false, reason: 'decoded' });
    expect(explainTiledLayerData(payload, 'zlib', (bytes) => bytes)).toEqual({
      preservedAsZeroGrid: false,
      reason: 'decoded',
    });
  });

  it('retains nothing, so asking does not disturb a later decode', () => {
    explainTiledLayerData(payload, 'zlib');
    expect(decodeTiledBase64Layer(payload, null)).not.toBeNull();
  });
});

describe('getTiledLayerDataExplanationPreservedAsZeroGrid', () => {
  it('reports whether the layer fell back to a zero grid', () => {
    expect(getTiledLayerDataExplanationPreservedAsZeroGrid(explainTiledLayerData(payload, 'zlib'))).toBe(true);
    expect(getTiledLayerDataExplanationPreservedAsZeroGrid(explainTiledLayerData(payload, null))).toBe(false);
  });
});

describe('getTiledLayerDataExplanationReason', () => {
  it('returns the cause the explanation names', () => {
    expect(getTiledLayerDataExplanationReason(explainTiledLayerData(payload, 'gzip', () => null))).toBe(
      'inflate-failed',
    );
    expect(getTiledLayerDataExplanationReason(explainTiledLayerData(payload, null))).toBe('decoded');
  });
});

describe('setTiledLayerDataGuard', () => {
  it('routes both failure causes to the installed guard and stops when uninstalled', () => {
    const seen: string[] = [];
    setTiledLayerDataGuard((reason) => seen.push(reason));
    decodeTiledBase64Layer('AQAAAA==', 'zlib');
    decodeTiledBase64Layer('AQAAAA==', 'gzip', () => null);
    setTiledLayerDataGuard(null);
    decodeTiledBase64Layer('AQAAAA==', 'zlib');
    // The core carries the seam and never the message, so what is asserted here is the routing; the
    // wording is enableTilemapFormatsGuards' business and is tested there.
    expect(seen).toEqual(['compressed-without-inflate', 'inflate-failed']);
  });
});
