import { computeAdler32, DISTANCE_BASE, DISTANCE_EXTRA, LENGTH_BASE, LENGTH_EXTRA } from './deflateFormat.ts';
import type { DeflateDecodeResult, Decompressor, HostDecompressDeflateCapability } from './types.ts';
import { CompressionFraming, DeflateDecodeFailureReason } from './types.ts';

// Dependency-free, synchronous RFC 1951 (DEFLATE) and RFC 1950 (zlib) decoding. Kept in its own module so
// this stays tree-shakable: a bundle that never references `sdkHostDecompressDeflate` pays nothing for
// this Huffman decoder. Sync because inflate is a straight-line state machine, which keeps every
// synchronous parser that takes a decompress slot synchronous too; a host with a faster native or wasm
// codec supplies that slot instead.
//
// Real containers mix the two framings — SWF's `CWS` body and Away3D's `ByteArray.compress()` are zlib
// (a 2-byte header, the DEFLATE stream, an Adler-32), while other producers emit the bare stream. The
// caller supplies that container-owned fact explicitly because the first raw bytes can also form a valid
// zlib header. A nonzero `uncompressedLength` is a ceiling enforced while bytes are written; callers
// without one pass 0 and retain the package-wide safety cap.

/** Copies the decoded prefix into an independent byte buffer. */
export function copyDeflateDecodeData(result: DeflateDecodeResult): Uint8Array {
  return result.data.slice();
}

/**
 * Decode one member, retaining the bounded prefix even on failure. A stored literal rejected
 * by the limit is left unread. Huffman codes count every byte fetched to decode the symbol.
 */
export function decodeDeflateMember(
  input: Readonly<Uint8Array>,
  uncompressedLength: number,
  framing: CompressionFraming,
): DeflateDecodeResult {
  const declaredLimit = uncompressedLength > 0 ? Math.floor(uncompressedLength) : MAX_INFLATE_BYTES;
  const state = new InflateState(input as Uint8Array, 0, Math.min(declaredLimit, MAX_INFLATE_BYTES));
  let reason: DeflateDecodeFailureReason = DeflateDecodeFailureReason.None;
  try {
    inflateMember(state, framing);
  } catch (error) {
    reason = typeof error === 'string' ? (error as DeflateDecodeFailureReason) : DeflateDecodeFailureReason.Data;
  }
  const data = state.outputLength === state.output.length ? state.output : state.output.slice(0, state.outputLength);
  return { consumedLength: state.position, data, reason };
}

/**
 * Decompresses a DEFLATE or zlib stream, returning null on invalid input.
 * RFC 1950 decoding validates the first stream's Adler-32 trailer and ignores bytes that follow it.
 * `explainDeflateDecompress` names the failure.
 */
export const decompressDeflate: Decompressor = (compressed, uncompressedLength, framing) => {
  const member = decodeDeflateMember(compressed, uncompressedLength, framing);
  return member.reason === DeflateDecodeFailureReason.None ? member.data : null;
};

/**
 * Decompresses the first DEFLATE or zlib member of `compressed` and reports how many input bytes it
 * occupied, so a caller reading a container of concatenated members, or a member followed by other
 * fields, knows where the next one starts. Accepts and refuses exactly what `decompressDeflate` does;
 * `explainDeflateDecompress` names a refusal.
 */
export function decompressDeflateMember(
  compressed: Readonly<Uint8Array>,
  uncompressedLength: number,
  framing: CompressionFraming,
): DeflateDecodeResult | null {
  const member = decodeDeflateMember(compressed, uncompressedLength, framing);
  return member.reason === DeflateDecodeFailureReason.None ? member : null;
}

/**
 * Why `decompressDeflate` and `decompressDeflateMember` refuse these arguments, or `None` when they
 * decode. A truncated member is `Incomplete` wherever the input runs out, including inside the zlib
 * trailer.
 */
export function explainDeflateDecompress(
  compressed: Readonly<Uint8Array>,
  uncompressedLength: number,
  framing: CompressionFraming,
): DeflateDecodeFailureReason {
  const member = decodeDeflateMember(compressed, uncompressedLength, framing);
  return member.reason;
}

// The deflate slot Flight itself can fill, ready to drop into a Host's `decompress` group. A caller
// that wants the portable decoder passes this; a host with a native or wasm codec supplies its own
// slot instead and never bundles this module. Named for the Host slot it fills rather than for the
// registry it used to feed.
export const sdkHostDecompressDeflate: HostDecompressDeflateCapability = { decompress: decompressDeflate };

// The order in which the 19 code-length-code lengths are written in a dynamic-Huffman block header.
const CODE_LENGTH_ORDER = [16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15];

// A canonical Huffman decode table built from per-symbol code lengths (tinf-style): `counts[len]` is how
// many symbols use a code of that bit length, and `symbols` lists symbols ordered by (length, symbol).
interface HuffmanTree {
  counts: number[];
  symbols: number[];
}

// An LSB-first bit reader over the DEFLATE stream, plus the growable output buffer. Throwing on overrun
// keeps the decode a straight line; decodeDeflateMember turns the throw into a returned reason.
class InflateState {
  bitBuffer = 0;
  bitCount = 0;
  output: Uint8Array;
  outputLength = 0;

  constructor(
    readonly input: Uint8Array,
    public position: number,
    readonly outputLimit: number,
  ) {
    this.output = new Uint8Array(Math.min(INITIAL_INFLATE_BYTES, outputLimit));
  }

  readBit(): number {
    if (this.bitCount === 0) {
      if (this.position >= this.input.length) fail(DeflateDecodeFailureReason.Incomplete);
      this.bitBuffer = this.input[this.position++];
      this.bitCount = 8;
    }
    const bit = this.bitBuffer & 1;
    this.bitBuffer >>= 1;
    this.bitCount--;
    return bit;
  }

  readBits(count: number, base: number): number {
    let value = 0;
    for (let i = 0; i < count; i++) value |= this.readBit() << i;
    return value + base;
  }

  writeByte(byte: number): void {
    if (this.outputLength >= this.outputLimit) fail(DeflateDecodeFailureReason.OutputLimit);
    if (this.outputLength >= this.output.length) {
      // Every other bound in this package is a field checked against the buffer. This one cannot be:
      // the quantity that sizes the allocation is the COMPRESSION RATIO, which is not in the file, is
      // not bounded by its length, and no per-field check can reach it. A kilobyte of nested maximum-
      // length back-references expands to gigabytes and takes the process with it — unrecoverable, and
      // reachable from any untrusted .awd. Where the file cannot bound the allocation, an explicit cap
      // has to.
      const grown = new Uint8Array(Math.min(this.output.length * 2, this.outputLimit));
      grown.set(this.output);
      this.output = grown;
    }
    this.output[this.outputLength++] = byte;
  }
}

// Stops the decode at its first failure and names it; decodeDeflateMember turns the throw back into a
// returned reason, so no failure escapes the public functions.
function fail(reason: DeflateDecodeFailureReason): never {
  throw reason;
}

function inflateMember(state: InflateState, framing: CompressionFraming): void {
  const input = state.input;
  if (framing === CompressionFraming.Rfc1950) {
    state.position = Math.min(ZLIB_HEADER_BYTES, input.length);
    if (input.length < ZLIB_HEADER_BYTES) fail(DeflateDecodeFailureReason.Incomplete);
    const cmf = input[0];
    const flg = input[1];
    if ((cmf & 0x0f) !== 8 || cmf >> 4 > 7 || ((cmf << 8) | flg) % 31 !== 0) fail(DeflateDecodeFailureReason.Header);
    if ((flg & 0x20) !== 0) fail(DeflateDecodeFailureReason.Dictionary);
  } else if (framing !== CompressionFraming.Raw) fail(DeflateDecodeFailureReason.Header);

  let final = 0;
  do {
    final = state.readBit();
    const type = state.readBits(2, 0);
    if (type === 0) inflateStoredBlock(state);
    else if (type === 1) inflateHuffmanBlock(state, FIXED_LITERAL_TREE, FIXED_DISTANCE_TREE);
    else if (type === 2) inflateDynamicBlock(state);
    else fail(DeflateDecodeFailureReason.Data);
  } while (final === 0);

  if (framing === CompressionFraming.Rfc1950) {
    const trailer = state.position;
    state.position = Math.min(trailer + ZLIB_TRAILER_BYTES, input.length);
    if (state.position - trailer < ZLIB_TRAILER_BYTES) fail(DeflateDecodeFailureReason.Incomplete);
    if (readZlibAdler32(input, trailer) !== computeAdler32(state.output.subarray(0, state.outputLength))) {
      fail(DeflateDecodeFailureReason.Checksum);
    }
  }
}

// A stored (uncompressed) block: align to the next byte, read the 16-bit LEN and its one's-complement
// NLEN, then copy LEN literal bytes.
function inflateStoredBlock(state: InflateState): void {
  state.bitBuffer = 0;
  state.bitCount = 0;
  if (state.position + 4 > state.input.length) {
    state.position = state.input.length;
    fail(DeflateDecodeFailureReason.Incomplete);
  }
  const len = state.input[state.position] | (state.input[state.position + 1] << 8);
  const nlen = state.input[state.position + 2] | (state.input[state.position + 3] << 8);
  state.position += 4;
  if ((len ^ 0xffff) !== nlen) fail(DeflateDecodeFailureReason.Data);
  // A short stored payload is Incomplete even when its available prefix exceeds the limit.
  const available = state.input.length - state.position;
  const truncated = available < len;
  const count = truncated ? Math.min(available, state.outputLimit - state.outputLength) : len;
  for (let i = 0; i < count; i++) {
    state.writeByte(state.input[state.position]);
    state.position++;
  }
  if (truncated) {
    state.position = state.input.length;
    fail(DeflateDecodeFailureReason.Incomplete);
  }
}

// Decodes one Huffman-coded block against the given literal/length and distance trees, emitting literals
// and resolving <length, distance> back-references against the bytes already written.
function inflateHuffmanBlock(state: InflateState, literalTree: HuffmanTree, distanceTree: HuffmanTree): void {
  for (;;) {
    const symbol = decodeSymbol(state, literalTree);
    if (symbol === 256) return; // end of block
    if (symbol < 256) {
      state.writeByte(symbol);
      continue;
    }
    const lengthIndex = symbol - 257;
    if (lengthIndex >= LENGTH_BASE.length) fail(DeflateDecodeFailureReason.Data);
    const length = state.readBits(LENGTH_EXTRA[lengthIndex], LENGTH_BASE[lengthIndex]);
    const distanceSymbol = decodeSymbol(state, distanceTree);
    if (distanceSymbol >= DISTANCE_BASE.length) fail(DeflateDecodeFailureReason.Data);
    const distance = state.readBits(DISTANCE_EXTRA[distanceSymbol], DISTANCE_BASE[distanceSymbol]);
    let source = state.outputLength - distance;
    if (source < 0) fail(DeflateDecodeFailureReason.Data);
    for (let i = 0; i < length; i++) state.writeByte(state.output[source++]);
  }
}

// Builds the dynamic literal/length and distance Huffman trees from the block header (their code lengths
// are themselves Huffman-coded by a code-length code), then decodes the block.
function inflateDynamicBlock(state: InflateState): void {
  const literalCount = state.readBits(5, 257);
  const distanceCount = state.readBits(5, 1);
  const codeLengthCount = state.readBits(4, 4);
  if (literalCount > 286) fail(DeflateDecodeFailureReason.Data);
  if (distanceCount > 30) fail(DeflateDecodeFailureReason.Data);

  const codeLengthLengths = new Array<number>(19).fill(0);
  for (let i = 0; i < codeLengthCount; i++) codeLengthLengths[CODE_LENGTH_ORDER[i]] = state.readBits(3, 0);
  checkHuffmanLengths(codeLengthLengths, false);
  const codeLengthTree = buildHuffmanTree(codeLengthLengths, 19);

  // Decode the literal+distance code lengths as one run, honoring the repeat codes 16 (copy previous
  // 3-6×), 17 (zero 3-10×), and 18 (zero 11-138×).
  const lengths = new Array<number>(literalCount + distanceCount).fill(0);
  let i = 0;
  while (i < lengths.length) {
    const symbol = decodeSymbol(state, codeLengthTree);
    if (symbol < 16) {
      lengths[i++] = symbol;
    } else if (symbol === 16) {
      if (i === 0) fail(DeflateDecodeFailureReason.Data);
      const repeat = state.readBits(2, 3);
      if (i + repeat > lengths.length) fail(DeflateDecodeFailureReason.Data);
      const previous = lengths[i - 1];
      for (let r = 0; r < repeat; r++) lengths[i++] = previous;
    } else if (symbol === 17) {
      const repeat = state.readBits(3, 3);
      if (i + repeat > lengths.length) fail(DeflateDecodeFailureReason.Data);
      for (let r = 0; r < repeat; r++) lengths[i++] = 0;
    } else {
      // The code-length alphabet has exactly symbols 0-18, so after the cases above this is 18.
      const repeat = state.readBits(7, 11);
      if (i + repeat > lengths.length) fail(DeflateDecodeFailureReason.Data);
      for (let r = 0; r < repeat; r++) lengths[i++] = 0;
    }
  }

  if (lengths[256] === 0) fail(DeflateDecodeFailureReason.Data);
  const literalLengths = lengths.slice(0, literalCount);
  const distanceLengths = lengths.slice(literalCount);
  checkHuffmanLengths(literalLengths, true);
  checkHuffmanLengths(distanceLengths, true);
  const literalTree = buildHuffmanTree(literalLengths, literalCount);
  const distanceTree = buildHuffmanTree(distanceLengths, distanceCount);
  inflateHuffmanBlock(state, literalTree, distanceTree);
}

// Builds a canonical Huffman decode tree from per-symbol code lengths (0 = unused). Symbols are bucketed
// by length so decodeSymbol can walk the code space one bit at a time.
function buildHuffmanTree(lengths: readonly number[], count: number): HuffmanTree {
  const counts = new Array<number>(16).fill(0);
  for (let i = 0; i < count; i++) counts[lengths[i]]++;
  counts[0] = 0;

  const offsets = new Array<number>(16).fill(0);
  for (let len = 1; len < 16; len++) offsets[len] = offsets[len - 1] + counts[len - 1];

  const symbols = new Array<number>(count).fill(0);
  for (let i = 0; i < count; i++) {
    if (lengths[i] !== 0) symbols[offsets[lengths[i]]++] = i;
  }
  return { counts, symbols };
}

// Rejects a dynamic table no conforming encoder produces (RFC 1951 section 3.2.2, checked as zlib
// checks it): an over-subscribed length set holds more codes than the code space, and an incomplete one
// leaves code space unused. The one incomplete form allowed is a literal/length or distance table whose
// only code is one bit long, which section 3.2.7 permits for a lone distance code. A table with no codes
// passes, and decoding any symbol from it fails. The fixed tables are constants and are not checked.
function checkHuffmanLengths(lengths: readonly number[], allowLoneOneBitCode: boolean): void {
  const counts = new Array<number>(16).fill(0);
  let maxLength = 0;
  for (const length of lengths) {
    if (length === 0) continue;
    counts[length]++;
    if (length > maxLength) maxLength = length;
  }
  if (maxLength === 0) return;
  let left = 1;
  for (let length = 1; length < 16; length++) {
    left = (left << 1) - counts[length];
    if (left < 0) fail(DeflateDecodeFailureReason.Data);
  }
  if (left > 0 && !(allowLoneOneBitCode && maxLength === 1)) fail(DeflateDecodeFailureReason.Data);
}

// Reads bits until they identify one canonical Huffman symbol (the tinf decode: extend the code one bit
// at a time, subtracting each length's code count until the code falls within a bucket).
function decodeSymbol(state: InflateState, tree: HuffmanTree): number {
  let code = 0;
  let first = 0;
  let index = 0;
  for (let len = 1; len < 16; len++) {
    code |= state.readBit();
    const count = tree.counts[len];
    if (code - first < count) return tree.symbols[index + (code - first)];
    index += count;
    first += count;
    first <<= 1;
    code <<= 1;
  }
  fail(DeflateDecodeFailureReason.Data);
}

function readZlibAdler32(input: Uint8Array, offset: number): number {
  return ((input[offset] << 24) | (input[offset + 1] << 16) | (input[offset + 2] << 8) | input[offset + 3]) >>> 0;
}

// The RFC 1951 fixed Huffman trees: literals/lengths 0-287 (lengths 8/9/7/8 by range) and 5-bit distances.
const FIXED_LITERAL_TREE = buildFixedLiteralTree();
const FIXED_DISTANCE_TREE = buildHuffmanTree(new Array<number>(30).fill(5), 30);

function buildFixedLiteralTree(): HuffmanTree {
  const lengths = new Array<number>(288);
  for (let i = 0; i < 144; i++) lengths[i] = 8;
  for (let i = 144; i < 256; i++) lengths[i] = 9;
  for (let i = 256; i < 280; i++) lengths[i] = 7;
  for (let i = 280; i < 288; i++) lengths[i] = 8;
  return buildHuffmanTree(lengths, 288);
}

// The ceiling on a single inflate. Generous for any real AWD body — a 256 MB scene is far past what
// this importer is used for — and small enough that hitting it fails a parse instead of the process.
const MAX_INFLATE_BYTES = 256 * 1024 * 1024;
const INITIAL_INFLATE_BYTES = 1024;
const ZLIB_HEADER_BYTES = 2;
const ZLIB_TRAILER_BYTES = 4;
