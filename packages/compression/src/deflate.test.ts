import {
  copyDeflateDecodeData,
  decodeDeflateMember,
  decompressDeflate,
  decompressDeflateMember,
  explainDeflateDecompress,
  sdkHostDecompressDeflate,
} from './deflate.ts';
import { Compression, CompressionFraming, DeflateDecodeFailureReason } from './types.ts';

// The compressed fixtures below are precomputed with Node's zlib and embedded as base64 rather than
// generated at test time: `scene-formats` is a browser-clean package whose build carries no `@types/node`,
// so a `node:zlib` import fails the `tsc -b` build. Provenance — generated once with node v22.22.1:
//   const b64 = (u8) => Buffer.from(u8).toString('base64');
//   const enc = (s) => new TextEncoder().encode(s);
//   b64(deflateSync(new Uint8Array(0)))                                         // EMPTY
//   b64(deflateSync(enc('flighthq scene-formats')))                            // LITERAL (zlib)
//   b64(deflateRawSync(enc('flighthq scene-formats')))                         // RAW_LITERAL (headerless)
//   b64(deflateSync(enc('abcABC123'.repeat(600))))                            // REPETITIVE
//   b64(deflateSync(enc('Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore. '.repeat(12)))) // LOREM (genuine dynamic-Huffman block)
//   b64(deflateSync(enc('the quick brown fox jumps over the lazy dog'), { level: 0 }))  // STORED_L0
// The round-trip assertions still verify the vendored inflater reproduces the original bytes EXACTLY.
const LOREM = 'Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore. ';
const FIXTURES = {
  EMPTY: 'eJwDAAAAAAE=',
  // 64 KB of a repeating byte run, zlib-deflated: 124 bytes expanding 528x — a high but honest ratio.
  HIGH_RATIO:
    'eJztxbEBADAEADC0/H+yQyRLIuv9npAkSZIkSZIkSZIkSZIkSZIkSZIkSZIkSZIkSZIkSZIkSZIkSZIkSZIkSZIkSZIkSZIkSZIkSZIkSZIkSZIkSZIkSZIkSZIkSZIkSZIkSZIkSZIkSZIkSZIkSZIkSZIk3W4BATsAKQ==',
  LITERAL: 'eJxLy8lMzyjJKFQoTk7NS9VNyy/KTSwpBgBjVQiv',
  RAW_LITERAL: 'S8vJTM8oyShUKE5OzUvVTcsvyk0sKQYA',
  REPETITIVE: 'eJztxjEBACAIALBMYgIxCdC/g0HcrlXPybtil4iIiIiIiIiIiMgfeU6Y4Pw=',
  LOREM:
    'eJztzdENQyEMQ9FVPEDVSd4SlESVJUIQSfYvQ/STb+v6PL7VwBVlEB++EUw003yh+wztqVkbTbgYnfMLHTxjqJwAygpzQaqtE3N2CqVmohKjfc79G89FLnKRi/wX+QG1gr9k',
  STORED_L0: 'eAEBKwDU/3RoZSBxdWljayBicm93biBmb3gganVtcHMgb3ZlciB0aGUgbGF6eSBkb2dhPA/6',
} as const;

// Decodes a base64 string to bytes with no external dependency (no `atob`/`Buffer`) so the test stays
// browser-clean. The embedded fixtures are canonical base64 (no whitespace, standard alphabet).
function decodeBase64(input: string): Uint8Array {
  const alphabet = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/';
  const lookup = new Uint8Array(128);
  for (let i = 0; i < alphabet.length; i++) lookup[alphabet.charCodeAt(i)] = i;
  const clean = input.replace(/=+$/, '');
  const out = new Uint8Array((clean.length * 3) >> 2);
  let accumulator = 0;
  let bits = 0;
  let o = 0;
  for (let i = 0; i < clean.length; i++) {
    accumulator = (accumulator << 6) | lookup[clean.charCodeAt(i)];
    bits += 6;
    if (bits >= 8) {
      bits -= 8;
      out[o++] = (accumulator >> bits) & 0xff;
    }
  }
  return out;
}

const encode = (s: string): Uint8Array => new TextEncoder().encode(s);

function decodeHex(input: string): Uint8Array {
  const out = new Uint8Array(input.length / 2);
  for (let i = 0; i < out.length; i++) out[i] = Number.parseInt(input.slice(i * 2, i * 2 + 2), 16);
  return out;
}

function packDeflateBits(bits: readonly number[]): Uint8Array {
  const out = new Uint8Array(Math.ceil(bits.length / 8));
  for (let i = 0; i < bits.length; i++) out[i >> 3] |= bits[i] << (i & 7);
  return out;
}

function pushLsbValue(bits: number[], value: number, count: number): void {
  for (let i = 0; i < count; i++) bits.push((value >> i) & 1);
}

function pushCanonicalCode(bits: number[], code: number, count: number): void {
  // DEFLATE transmits a Huffman code from its most-significant bit while packing those bits into each
  // byte least-significant first. Keeping those two directions separate makes the malformed fixtures
  // below readable instead of hiding their discriminator in opaque hex.
  for (let i = count - 1; i >= 0; i--) bits.push((code >> i) & 1);
}

function pushFixedLiteralCode(bits: number[], symbol: number): void {
  if (symbol <= 143) pushCanonicalCode(bits, 0x30 + symbol, 8);
  else if (symbol <= 255) pushCanonicalCode(bits, 0x190 + symbol - 144, 9);
  else if (symbol <= 279) pushCanonicalCode(bits, symbol - 256, 7);
  else pushCanonicalCode(bits, 0xc0 + symbol - 280, 8);
}

function createFixedBackReferenceStream(lengthSymbol: number, distanceSymbol?: number): Uint8Array {
  const bits: number[] = [];
  pushLsbValue(bits, 1, 1); // BFINAL
  pushLsbValue(bits, 1, 2); // BTYPE=fixed Huffman
  pushFixedLiteralCode(bits, lengthSymbol);
  if (distanceSymbol !== undefined) pushCanonicalCode(bits, distanceSymbol, 5);
  return packDeflateBits(bits);
}

const CODE_LENGTH_ORDER = [16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15] as const;

function pushDynamicHeader(
  bits: number[],
  literalCount: number,
  distanceCount: number,
  codeLengths: ReadonlyMap<number, number>,
): void {
  pushLsbValue(bits, 1, 1); // BFINAL
  pushLsbValue(bits, 2, 2); // BTYPE=dynamic Huffman
  pushLsbValue(bits, literalCount - 257, 5);
  pushLsbValue(bits, distanceCount - 1, 5);
  let codeLengthCount = 4;
  for (let i = 0; i < CODE_LENGTH_ORDER.length; i++) {
    if ((codeLengths.get(CODE_LENGTH_ORDER[i]) ?? 0) !== 0) codeLengthCount = i + 1;
  }
  pushLsbValue(bits, codeLengthCount - 4, 4);
  for (let i = 0; i < codeLengthCount; i++) pushLsbValue(bits, codeLengths.get(CODE_LENGTH_ORDER[i]) ?? 0, 3);
}

function createDynamicRepeatOverflowStream(symbol: 16 | 17 | 18): Uint8Array {
  const bits: number[] = [];
  // Code-length symbols 0, 1, and the repeat have canonical codes 0, 10, and 11. The table first
  // declares 256 unused literals and an EOB of length one. The repeat then starts at the final distance
  // slot but asks for at least three entries. A truncating decoder turns that into a valid empty block;
  // a conforming decoder rejects the overrun before it can be hidden by the table boundary.
  pushDynamicHeader(
    bits,
    257,
    1,
    new Map([
      [0, 1],
      [1, 2],
      [symbol, 2],
    ]),
  );
  for (let i = 0; i < 256; i++) pushCanonicalCode(bits, 0, 1);
  pushCanonicalCode(bits, 2, 2); // symbol 1: EOB length
  pushCanonicalCode(bits, 3, 2); // repeat symbol
  pushLsbValue(bits, 0, symbol === 16 ? 2 : symbol === 17 ? 3 : 7);
  pushCanonicalCode(bits, 0, 1); // EOB in the block a truncating decoder would accept
  return packDeflateBits(bits);
}

function createValidDynamicRepeatStream(symbol: 16 | 17 | 18): Uint8Array {
  const bits: number[] = [];
  if (symbol === 16) {
    // Symbols 0, 1, 16 use codes 0, 10, 11. After 255 zero lengths, length 1 is declared for literal 255
    // and repeated three times, filling EOB 256 and both distance entries: the repeat ends exactly at
    // the end of the declared table, and every table it leaves is complete.
    pushDynamicHeader(
      bits,
      257,
      2,
      new Map([
        [0, 1],
        [1, 2],
        [16, 2],
      ]),
    );
    for (let i = 0; i < 255; i++) pushCanonicalCode(bits, 0, 1);
    pushCanonicalCode(bits, 2, 2);
    pushCanonicalCode(bits, 3, 2);
    pushLsbValue(bits, 0, 2);
    pushCanonicalCode(bits, 1, 1); // literal 256 is the second one-bit code
  } else {
    // Symbols 0, 1, repeat use codes 0, 10, 11. A legal minimum repeat begins the zero run; explicit
    // zeroes finish literals 0-255, then EOB gets length one and the distance entry stays unused.
    pushDynamicHeader(
      bits,
      257,
      1,
      new Map([
        [0, 1],
        [1, 2],
        [symbol, 2],
      ]),
    );
    pushCanonicalCode(bits, 3, 2);
    pushLsbValue(bits, 0, symbol === 17 ? 3 : 7);
    const repeat = symbol === 17 ? 3 : 11;
    for (let i = repeat; i < 256; i++) pushCanonicalCode(bits, 0, 1);
    pushCanonicalCode(bits, 2, 2);
    pushCanonicalCode(bits, 0, 1);
    pushCanonicalCode(bits, 0, 1); // EOB
  }
  return packDeflateBits(bits);
}

function createReservedDynamicDistanceStream(): Uint8Array {
  const bits: number[] = [];
  // Literal 256 (EOB) and 257 (length 3) are the two one-bit literal codes. Distance 30 is the only
  // distance code. It is representable in the dynamic alphabet but reserved by RFC 1951.
  pushDynamicHeader(
    bits,
    258,
    31,
    new Map([
      [0, 1],
      [1, 1],
    ]),
  );
  for (let i = 0; i < 256; i++) pushCanonicalCode(bits, 0, 1);
  pushCanonicalCode(bits, 1, 1);
  pushCanonicalCode(bits, 1, 1);
  for (let i = 0; i < 30; i++) pushCanonicalCode(bits, 0, 1);
  pushCanonicalCode(bits, 1, 1);
  pushCanonicalCode(bits, 1, 1); // literal 257
  pushCanonicalCode(bits, 0, 1); // reserved distance 30
  return packDeflateBits(bits);
}

// Canonical codes for per-symbol lengths, as RFC 1951 section 3.2.2 assigns them.
function canonicalCodes(lengths: readonly number[]): number[] {
  const counts = new Array<number>(16).fill(0);
  for (const length of lengths) if (length !== 0) counts[length]++;
  const next = new Array<number>(16).fill(0);
  let code = 0;
  for (let bits = 1; bits < 16; bits++) {
    code = (code + counts[bits - 1]) << 1;
    next[bits] = code;
  }
  return lengths.map((length) => (length === 0 ? 0 : next[length]++));
}

// A whole dynamic block: the code-length table, every literal/length and distance length sent one
// symbol at a time, then `body`, a list of [symbol, table] pairs (and raw extra bits as [value, -count]).
function createDynamicStream(
  literalLengths: ReadonlyMap<number, number>,
  literalCount: number,
  distanceLengths: ReadonlyMap<number, number>,
  distanceCount: number,
  body: readonly (readonly [number, 'literal' | 'distance' | number])[],
): Uint8Array {
  const all = new Array<number>(literalCount + distanceCount).fill(0);
  for (const [symbol, length] of literalLengths) all[symbol] = length;
  for (const [symbol, length] of distanceLengths) all[literalCount + symbol] = length;
  // Code-length symbols 0-15 at length 4 form a complete code over the lengths used here.
  const codeLengthLengths = new Map<number, number>();
  for (let symbol = 0; symbol < 16; symbol++) codeLengthLengths.set(symbol, 4);
  const codeLengthCodes = canonicalCodes(Array.from({ length: 19 }, (_, symbol) => (symbol < 16 ? 4 : 0)));
  const bits: number[] = [];
  pushDynamicHeader(bits, literalCount, distanceCount, codeLengthLengths);
  for (const length of all) pushCanonicalCode(bits, codeLengthCodes[length], 4);
  const literalTable = all.slice(0, literalCount);
  const distanceTable = all.slice(literalCount);
  const literalCodes = canonicalCodes(literalTable);
  const distanceCodes = canonicalCodes(distanceTable);
  for (const [value, kind] of body) {
    if (kind === 'literal') pushCanonicalCode(bits, literalCodes[value], literalTable[value]);
    else if (kind === 'distance') pushCanonicalCode(bits, distanceCodes[value], distanceTable[value]);
    else pushLsbValue(bits, value, -kind);
  }
  return packDeflateBits(bits);
}

// Literal 65 'A', a length-3 back-reference at distance 1, then end of block: "AAAA" when the tables
// let it decode.
const BACK_REFERENCE_BODY = [
  [65, 'literal'],
  [257, 'literal'],
  [0, 'distance'],
  [256, 'literal'],
] as const;

function createRawStoredStreamStartingWithZlibHeader(): { payload: Uint8Array; stream: Uint8Array } {
  const payload = new Uint8Array(156);
  for (let i = 0; i < payload.length; i++) payload[i] = i;

  const stream = new Uint8Array(1 + 4 + payload.length + 5);
  // 0x78 has BFINAL=0/BTYPE=00 in its low three bits. The remaining padding bits are ignored; the next
  // byte is LEN=0x009c, so the valid raw stream deliberately begins with the common zlib header 78 9c.
  stream.set([0x78, 0x9c, 0x00, 0x63, 0xff]);
  stream.set(payload, 5);
  stream.set([0x01, 0x00, 0x00, 0xff, 0xff], 5 + payload.length);
  return { payload, stream };
}

// A raw stored block holding "ABC", and the same bytes wrapped in zlib (header 78 01, Adler-32 of "ABC").
const STORED_ABC = new Uint8Array([0x01, 0x03, 0x00, 0xfc, 0xff, 0x41, 0x42, 0x43]);

function zlibAbc(): Uint8Array {
  return new Uint8Array([0x78, 0x01, ...STORED_ABC, 0x01, 0x8d, 0x00, 0xc7]);
}

const ABC = new TextEncoder().encode('ABC');

describe('copyDeflateDecodeData', () => {
  it('keeps the prefix independent of the result', () => {
    const member = decodeDeflateMember(STORED_ABC, 2, CompressionFraming.Raw);
    const copy = copyDeflateDecodeData(member);
    member.data.fill(0);
    expect(copy).toEqual(new Uint8Array([65, 66]));
  });
});

describe('decodeDeflateMember', () => {
  it('stops inside a back-reference after growing the output buffer', () => {
    const result = decodeDeflateMember(decodeBase64(FIXTURES.HIGH_RATIO), 1025, CompressionFraming.Rfc1950);
    expect(result.reason).toBe(DeflateDecodeFailureReason.OutputLimit);
    expect(result.consumedLength).toBe(24);
    expect(result.data).toEqual(Uint8Array.from({ length: 1025 }, (_, i) => i % 7));
  });

  it('retains only the bounded prefix and counts bytes through the failure', () => {
    const { Raw, Rfc1950 } = CompressionFraming;
    const { None, Incomplete, Data, Header, Dictionary, Checksum, OutputLimit } = DeflateDecodeFailureReason;
    const corrupt = zlibAbc();
    corrupt[13] ^= 1;
    function check(
      input: Uint8Array,
      limit: number,
      framing: CompressionFraming,
      reason: DeflateDecodeFailureReason,
      consumedLength: number,
      prefix: string,
    ) {
      const result = decodeDeflateMember(input, limit, framing);
      const data = new TextEncoder().encode(prefix);
      expect(result).toEqual({ consumedLength, data, reason });
      expect(explainDeflateDecompress(input, limit, framing)).toBe(reason);
      expect(decompressDeflate(input, limit, framing)).toEqual(reason === None ? data : null);
    }
    check(new Uint8Array([1, 4, 0, 251, 255, 65, 66]), 0, Raw, Incomplete, 7, 'AB');
    check(new Uint8Array([1, 4, 0, 251, 255, 65, 66]), 1, Raw, Incomplete, 7, 'A');
    check(new Uint8Array([0, 2, 0, 253, 255, 65, 66, 7, 99]), 0, Raw, Data, 8, 'AB');
    check(STORED_ABC, 2, Raw, OutputLimit, 7, 'AB');
    check(new Uint8Array([0x78]), 0, Rfc1950, Incomplete, 1, '');
    check(new Uint8Array([0x77, 9, 99]), 0, Rfc1950, Header, 2, '');
    check(new Uint8Array([0x78, 0x20, 99]), 0, Rfc1950, Dictionary, 2, '');
    check(corrupt.subarray(0, 12), 0, Rfc1950, Incomplete, 12, 'ABC');
    check(corrupt, 0, Rfc1950, Checksum, 14, 'ABC');
    check(zlibAbc(), 3, Rfc1950, None, 14, 'ABC');
  });
});

describe('decompressDeflate', () => {
  it('round-trips empty input', () => {
    expect(decompressDeflate(decodeBase64(FIXTURES.EMPTY), 0, CompressionFraming.Rfc1950)).toEqual(new Uint8Array(0));
  });

  it('keeps inflating a stream whose expansion ratio is large but bounded', () => {
    // The inflate cap must not fire on real content. AWD bodies are float arrays with long repeating
    // runs, so a high ratio is ORDINARY here — the cap is for a ratio that is unbounded, not merely
    // large, and one that rejected honest compression would be worse than the bomb it prevents. This
    // fixture is 124 bytes expanding 528x to 64 KB, and must still round-trip byte for byte.
    const source = new Uint8Array(64 * 1024);
    for (let i = 0; i < source.length; i++) source[i] = i % 7;
    expect(decompressDeflate(decodeBase64(FIXTURES.HIGH_RATIO), 0, CompressionFraming.Rfc1950)).toEqual(source);
  });

  it('stops expansion at the container-declared output bound', () => {
    const compressed = decodeBase64(FIXTURES.HIGH_RATIO);
    expect(decompressDeflate(compressed, 64 * 1024, CompressionFraming.Rfc1950)).toHaveLength(64 * 1024);
    expect(decompressDeflate(compressed, 64 * 1024 - 1, CompressionFraming.Rfc1950)).toBeNull();
  });

  it('round-trips a short literal run (zlib-wrapped)', () => {
    expect(decompressDeflate(decodeBase64(FIXTURES.LITERAL), 0, CompressionFraming.Rfc1950)).toEqual(
      encode('flighthq scene-formats'),
    );
  });

  it('round-trips a headerless raw DEFLATE stream when explicitly requested', () => {
    expect(decompressDeflate(decodeBase64(FIXTURES.RAW_LITERAL), 0, CompressionFraming.Raw)).toEqual(
      encode('flighthq scene-formats'),
    );
  });

  it('does not mistake a valid raw stream beginning 78 9c for zlib framing', () => {
    const { payload, stream } = createRawStoredStreamStartingWithZlibHeader();
    expect(decompressDeflate(stream, payload.length, CompressionFraming.Raw)).toEqual(payload);
    expect(decompressDeflate(stream, payload.length, CompressionFraming.Rfc1950)).toBeNull();
  });

  it('round-trips highly repetitive data through back-references and grows the output buffer', () => {
    // 5400 bytes out — past the 1024-byte initial buffer, exercising the grow path.
    expect(decompressDeflate(decodeBase64(FIXTURES.REPETITIVE), 0, CompressionFraming.Rfc1950)).toEqual(
      encode('abcABC123'.repeat(600)),
    );
  });

  it('round-trips prose through a genuine dynamic-Huffman block', () => {
    // Verified offline that zlib emits BTYPE=2 (dynamic Huffman) for this input, exercising the
    // dynamic literal/length + distance code-length decode path.
    expect(decompressDeflate(decodeBase64(FIXTURES.LOREM), 0, CompressionFraming.Rfc1950)).toEqual(
      encode(LOREM.repeat(12)),
    );
  });

  it('round-trips a stored (level 0) block', () => {
    expect(decompressDeflate(decodeBase64(FIXTURES.STORED_L0), 0, CompressionFraming.Rfc1950)).toEqual(
      encode('the quick brown fox jumps over the lazy dog'),
    );
  });

  it('returns null on a truncated stream rather than throwing', () => {
    expect(
      decompressDeflate(decodeBase64(FIXTURES.REPETITIVE).subarray(0, 6), 0, CompressionFraming.Rfc1950),
    ).toBeNull();
  });

  it('returns null on a corrupt (invalid block type) stream', () => {
    // 0x78 0x9c is a valid zlib header; 0xff 0xff after it decodes an invalid block type.
    expect(
      decompressDeflate(new Uint8Array([0x78, 0x9c, 0xff, 0xff, 0, 0, 0, 0]), 0, CompressionFraming.Rfc1950),
    ).toBeNull();
  });

  it('rejects undersized zlib wrappers and unknown framing values', () => {
    expect(decompressDeflate(new Uint8Array([0x78, 0x9c, 0, 0, 0]), 0, CompressionFraming.Rfc1950)).toBeNull();
    expect(decompressDeflate(decodeBase64(FIXTURES.RAW_LITERAL), 0, 'Unknown' as never)).toBeNull();
  });

  it('rejects truncated stored-block headers and payloads', () => {
    expect(decompressDeflate(new Uint8Array([0x01, 0, 0]), 0, CompressionFraming.Raw)).toBeNull();
    expect(decompressDeflate(new Uint8Array([0x01, 0x02, 0, 0xfd, 0xff, 0x41]), 0, CompressionFraming.Raw)).toBeNull();
  });

  it('rejects reserved fixed length symbols and back-references before the output', () => {
    expect(decompressDeflate(createFixedBackReferenceStream(286), 0, CompressionFraming.Raw)).toBeNull();
    expect(decompressDeflate(createFixedBackReferenceStream(257, 0), 0, CompressionFraming.Raw)).toBeNull();
  });

  it('rejects a reserved dynamic distance symbol', () => {
    expect(decompressDeflate(createReservedDynamicDistanceStream(), 0, CompressionFraming.Raw)).toBeNull();
  });

  it('rejects a missing or corrupt zlib Adler-32 trailer', () => {
    const valid = decodeBase64(FIXTURES.LITERAL);
    const corrupt = valid.slice();
    corrupt[corrupt.length - 1] ^= 1;
    for (let missing = 1; missing <= 4; missing++) {
      expect(decompressDeflate(valid.subarray(0, valid.length - missing), 0, CompressionFraming.Rfc1950)).toBeNull();
    }
    expect(decompressDeflate(corrupt, 0, CompressionFraming.Rfc1950)).toBeNull();
    const corruptWithSuffix = new Uint8Array([...corrupt, 0xde, 0xad]);
    expect(decompressDeflate(corruptWithSuffix, 0, CompressionFraming.Rfc1950)).toBeNull();
  });

  it('rejects bytes between the final deflate block and zlib checksum', () => {
    const valid = decodeBase64(FIXTURES.LITERAL);
    const trailer = valid.length - 4;
    const separated = new Uint8Array(valid.length + 2);
    separated.set(valid.subarray(0, trailer));
    separated.set([0xde, 0xad], trailer);
    separated.set(valid.subarray(trailer), trailer + 2);
    expect(decompressDeflate(separated, 0, CompressionFraming.Rfc1950)).toBeNull();
  });

  it('accepts bytes after the validated zlib trailer', () => {
    const valid = decodeBase64(FIXTURES.LITERAL);
    const expected = encode('flighthq scene-formats');

    for (const suffix of [new Uint8Array([0xde, 0xad]), decodeBase64(FIXTURES.REPETITIVE)]) {
      const extended = new Uint8Array(valid.length + suffix.length);
      extended.set(valid);
      extended.set(suffix, valid.length);
      expect(decompressDeflate(extended, 0, CompressionFraming.Rfc1950)).toEqual(expected);
    }
  });

  it('rejects illegal zlib methods, window sizes, check bits, and preset dictionaries', () => {
    const illegalMethod = decodeBase64(FIXTURES.LITERAL);
    illegalMethod[0] = 0x77;
    illegalMethod[1] = 0x09; // FCHECK-valid for CM=7, so only the forbidden compression method rejects it.
    expect(decompressDeflate(illegalMethod, 0, CompressionFraming.Rfc1950)).toBeNull();

    const illegalWindow = decodeBase64(FIXTURES.LITERAL);
    illegalWindow[0] = 0xf8;
    illegalWindow[1] = 0x00;
    expect(decompressDeflate(illegalWindow, 0, CompressionFraming.Rfc1950)).toBeNull();

    const illegalCheck = decodeBase64(FIXTURES.LITERAL);
    illegalCheck[1] ^= 1;
    expect(decompressDeflate(illegalCheck, 0, CompressionFraming.Rfc1950)).toBeNull();

    const presetDictionary = decodeBase64(FIXTURES.LITERAL);
    presetDictionary[1] = 0xbb;
    expect(decompressDeflate(presetDictionary, 0, CompressionFraming.Rfc1950)).toBeNull();
  });

  it('rejects a dynamic code-length repeat that exceeds the declared table', () => {
    expect(decompressDeflate(decodeHex('05c0050900000000a0ffaf15'), 0, CompressionFraming.Raw)).toEqual(
      new Uint8Array(),
    );
    expect(decompressDeflate(decodeHex('05c0050900000000a0ffaf0d'), 0, CompressionFraming.Raw)).toBeNull();
  });

  it.each([16, 17, 18] as const)('rejects dynamic repeat symbol %i when it exceeds the declared table', (symbol) => {
    expect(decompressDeflate(createDynamicRepeatOverflowStream(symbol), 0, CompressionFraming.Raw)).toBeNull();
  });

  it('accepts every dynamic repeat form when it ends inside the declared table', () => {
    for (const symbol of [16, 17, 18] as const) {
      expect(decompressDeflate(createValidDynamicRepeatStream(symbol), 0, CompressionFraming.Raw)).toEqual(
        new Uint8Array(),
      );
    }
  });

  it('accepts complete tables and the lone one-bit literal or distance code RFC 1951 allows', () => {
    const literals = new Map([
      [65, 2],
      [256, 2],
      [257, 1],
    ]);
    const expected = new TextEncoder().encode('AAAA');
    const twoDistances = createDynamicStream(
      literals,
      258,
      new Map([
        [0, 1],
        [1, 1],
      ]),
      2,
      BACK_REFERENCE_BODY,
    );
    expect(decompressDeflate(twoDistances, 0, CompressionFraming.Raw)).toEqual(expected);
    const loneDistance = createDynamicStream(literals, 258, new Map([[0, 1]]), 1, BACK_REFERENCE_BODY);
    expect(decompressDeflate(loneDistance, 0, CompressionFraming.Raw)).toEqual(expected);
    // No distance codes at all is valid for a block of literals only.
    const literalsOnly = createDynamicStream(
      new Map([
        [65, 1],
        [256, 1],
      ]),
      257,
      new Map(),
      1,
      [
        [65, 'literal'],
        [256, 'literal'],
      ],
    );
    expect(decompressDeflate(literalsOnly, 0, CompressionFraming.Raw)).toEqual(new TextEncoder().encode('A'));
  });

  it('rejects over-subscribed and incomplete dynamic Huffman tables', () => {
    // Each stream decodes to bytes under a decoder that builds whatever canonical table it is handed.
    const overSubscribedLiterals = createDynamicStream(
      new Map([
        [256, 1],
        [65, 2],
        [66, 2],
        [67, 2],
      ]),
      257,
      new Map(),
      1,
      [
        [65, 'literal'],
        [256, 'literal'],
      ],
    );
    const incompleteLiterals = createDynamicStream(
      new Map([
        [256, 1],
        [65, 2],
      ]),
      257,
      new Map(),
      1,
      [
        [65, 'literal'],
        [256, 'literal'],
      ],
    );
    const literals = new Map([
      [65, 2],
      [256, 2],
      [257, 1],
    ]);
    const overSubscribedDistances = createDynamicStream(
      literals,
      258,
      new Map([
        [0, 1],
        [1, 1],
        [2, 1],
      ]),
      3,
      BACK_REFERENCE_BODY,
    );
    const incompleteDistances = createDynamicStream(literals, 258, new Map([[0, 2]]), 1, BACK_REFERENCE_BODY);
    for (const stream of [overSubscribedLiterals, incompleteLiterals, overSubscribedDistances, incompleteDistances]) {
      expect(decompressDeflate(stream, 0, CompressionFraming.Raw)).toBeNull();
    }
  });

  it('rejects an incomplete code-length code', () => {
    // Code-length symbols 0 and 1 hold codes 0 and 10; code 11 is left unused.
    const bits: number[] = [];
    pushDynamicHeader(
      bits,
      257,
      1,
      new Map([
        [0, 1],
        [1, 2],
      ]),
    );
    for (let i = 0; i < 256; i++) pushCanonicalCode(bits, 0, 1);
    pushCanonicalCode(bits, 2, 2); // EOB 256 has length one
    pushCanonicalCode(bits, 0, 1); // the distance entry is unused
    pushCanonicalCode(bits, 0, 1); // EOB
    expect(decompressDeflate(packDeflateBits(bits), 0, CompressionFraming.Raw)).toBeNull();
  });

  it('rejects more than 30 distance codes', () => {
    for (const distanceCount of [31, 32]) {
      const stream = createDynamicStream(
        new Map([
          [65, 1],
          [256, 1],
        ]),
        257,
        new Map(),
        distanceCount,
        [
          [65, 'literal'],
          [256, 'literal'],
        ],
      );
      expect(decompressDeflate(stream, 0, CompressionFraming.Raw)).toBeNull();
    }
    const thirty = createDynamicStream(
      new Map([
        [65, 1],
        [256, 1],
      ]),
      257,
      new Map(),
      30,
      [
        [65, 'literal'],
        [256, 'literal'],
      ],
    );
    expect(decompressDeflate(thirty, 0, CompressionFraming.Raw)).toEqual(new TextEncoder().encode('A'));
  });

  it('rejects a previous-length repeat before any length has been declared', () => {
    const bits: number[] = [];
    pushDynamicHeader(
      bits,
      257,
      1,
      new Map([
        [0, 1],
        [1, 2],
        [16, 2],
      ]),
    );
    pushCanonicalCode(bits, 3, 2);
    expect(decompressDeflate(packDeflateBits(bits), 0, CompressionFraming.Raw)).toBeNull();
  });

  it('rejects forbidden dynamic literal counts without rejecting the maximum valid count', () => {
    expect(decompressDeflate(decodeHex('edc0210900000000a0ffaf5d22'), 0, CompressionFraming.Raw)).toEqual(
      new Uint8Array(),
    );
    expect(decompressDeflate(decodeHex('f5c0210900000000a0ffaf7d22'), 0, CompressionFraming.Raw)).toBeNull();
    expect(decompressDeflate(decodeHex('fdc0210900000000a0ffaf9d22'), 0, CompressionFraming.Raw)).toBeNull();
  });
});

describe('decompressDeflateMember', () => {
  it('reports the zlib member length through its trailer and leaves what follows', () => {
    const two = new Uint8Array([...zlibAbc(), ...zlibAbc(), 0xaa, 0xbb]);
    const first = decompressDeflateMember(two, 0, CompressionFraming.Rfc1950)!;
    expect(first.data).toEqual(ABC);
    expect(first.consumedLength).toBe(14);
    const second = decompressDeflateMember(two.subarray(first.consumedLength), 0, CompressionFraming.Rfc1950)!;
    expect(second.data).toEqual(ABC);
    expect(second.consumedLength).toBe(14);
    expect(Array.from(two.subarray(28))).toEqual([0xaa, 0xbb]);
  });

  it('reports a raw member through the byte holding its last bit', () => {
    // Fixed block: 3 header bits, literal 'A' (8 bits), EOB (7 bits) = 18 bits in 3 bytes.
    const bits: number[] = [];
    pushLsbValue(bits, 1, 1);
    pushLsbValue(bits, 1, 2);
    pushFixedLiteralCode(bits, 65);
    pushFixedLiteralCode(bits, 256);
    const packed = packDeflateBits(bits);
    expect(packed.length).toBe(3);
    const member = decompressDeflateMember(new Uint8Array([...packed, 0xff, 0xff]), 0, CompressionFraming.Raw)!;
    expect(member.data).toEqual(new TextEncoder().encode('A'));
    expect(member.consumedLength).toBe(3);
    expect(decompressDeflateMember(STORED_ABC, 0, CompressionFraming.Raw)!.consumedLength).toBe(STORED_ABC.length);
  });

  it('refuses exactly what decompressDeflate refuses', () => {
    const corrupt = zlibAbc();
    corrupt[13] ^= 1;
    for (const input of [corrupt, zlibAbc().subarray(0, 10), new Uint8Array([0x78, 0x20])]) {
      expect(decompressDeflate(input, 0, CompressionFraming.Rfc1950)).toBeNull();
      expect(decompressDeflateMember(input, 0, CompressionFraming.Rfc1950)).toBeNull();
    }
  });
});

describe('explainDeflateDecompress', () => {
  it('names each failure category and none for a member that decodes', () => {
    const zlib = CompressionFraming.Rfc1950;
    const raw = CompressionFraming.Raw;
    const Reason = DeflateDecodeFailureReason;
    expect(explainDeflateDecompress(zlibAbc(), 0, zlib)).toBe(Reason.None);
    expect(explainDeflateDecompress(STORED_ABC, 0, raw)).toBe(Reason.None);

    // Input that ends early, wherever it ends.
    expect(explainDeflateDecompress(new Uint8Array([0x78]), 0, zlib)).toBe(Reason.Incomplete);
    expect(explainDeflateDecompress(zlibAbc().subarray(0, 9), 0, zlib)).toBe(Reason.Incomplete);
    expect(explainDeflateDecompress(zlibAbc().subarray(0, 12), 0, zlib)).toBe(Reason.Incomplete);
    expect(explainDeflateDecompress(STORED_ABC.subarray(0, 6), 0, raw)).toBe(Reason.Incomplete);

    // Headers that are not DEFLATE (method 7; window 2^16; bad check bits), then a preset dictionary.
    expect(explainDeflateDecompress(new Uint8Array([0x77, 0x09, 0, 0, 0, 0]), 0, zlib)).toBe(Reason.Header);
    expect(explainDeflateDecompress(new Uint8Array([0x88, 0x1c, 0, 0, 0, 0]), 0, zlib)).toBe(Reason.Header);
    expect(explainDeflateDecompress(new Uint8Array([0x78, 0x02, 0, 0, 0, 0]), 0, zlib)).toBe(Reason.Header);
    expect(explainDeflateDecompress(new Uint8Array([0x78, 0x20, 0, 0, 0, 0]), 0, zlib)).toBe(Reason.Dictionary);
    expect(explainDeflateDecompress(STORED_ABC, 0, 'Gzip' as CompressionFraming)).toBe(Reason.Header);

    const corrupt = zlibAbc();
    corrupt[13] ^= 1;
    expect(explainDeflateDecompress(corrupt, 0, zlib)).toBe(Reason.Checksum);
    expect(explainDeflateDecompress(STORED_ABC, 2, raw)).toBe(Reason.OutputLimit);
    expect(explainDeflateDecompress(STORED_ABC, 3, raw)).toBe(Reason.None);

    // Reserved block type 3, then an over-subscribed literal table.
    expect(explainDeflateDecompress(new Uint8Array([0x07, 0, 0]), 0, raw)).toBe(Reason.Data);
    const overSubscribed = createDynamicStream(
      new Map([
        [256, 1],
        [65, 2],
        [66, 2],
        [67, 2],
      ]),
      257,
      new Map(),
      1,
      [
        [65, 'literal'],
        [256, 'literal'],
      ],
    );
    expect(explainDeflateDecompress(overSubscribed, 0, raw)).toBe(Reason.Data);
  });

  it('calls a literal table without an end-of-block code data, not truncation', () => {
    // Without the end-of-block check this block decodes 'A' and then runs out of input.
    const noEnd = createDynamicStream(
      new Map([
        [65, 1],
        [66, 1],
      ]),
      257,
      new Map(),
      1,
      [[65, 'literal']],
    );
    expect(explainDeflateDecompress(noEnd, 0, CompressionFraming.Raw)).toBe(DeflateDecodeFailureReason.Data);
  });
});

describe('sdkHostDecompressDeflate', () => {
  it('is a ready-made deflate slot carrying the portable inflater', () => {
    // What a caller drops into a Host's decompress group when it wants Flight's own decoder rather
    // than a native or wasm one. There is no registration step and no import-order dependence: the
    // slot IS the value.
    expect(sdkHostDecompressDeflate.decompress).toBe(decompressDeflate);
  });

  it('inflates through the slot exactly as the bare function does', () => {
    expect(sdkHostDecompressDeflate.decompress(decodeBase64(FIXTURES.LITERAL), 0, CompressionFraming.Rfc1950)).toEqual(
      encode('flighthq scene-formats'),
    );
  });
});
