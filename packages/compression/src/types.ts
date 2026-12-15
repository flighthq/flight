// Turns compressed bytes into their uncompressed form, or null when the stream is malformed or the codec
// cannot read it. `uncompressedLength` is the length the container declared, or 0 when it declared none.
// `framing` is explicit because raw algorithm bytes and a wrapper can share a valid-looking prefix; the
// container knows which form its own specification carries, while the decoder cannot infer it safely.
//
// The contract is deliberately container-agnostic — payload bytes in, raw bytes out — so one registered
// implementation serves every format that carries a compressed body.
export type Decompressor = (
  compressed: Readonly<Uint8Array>,
  uncompressedLength: number,
  framing: CompressionFraming,
) => Uint8Array | null;

// Whether the bytes are the compression algorithm's raw stream or use RFC 1950's zlib framing. The
// framing is independent of the algorithm registry key: LZMA and Brotli use Raw, while DEFLATE is carried
// both ways by existing containers.
export const CompressionFraming = {
  Raw: 'Raw',
  Rfc1950: 'Rfc1950',
} as const;

export type CompressionFraming = (typeof CompressionFraming)[keyof typeof CompressionFraming];

// Why a DEFLATE or zlib decode stopped; `None` means the member decoded. `Incomplete` is input that ends
// before the member does, wherever that is. `Header` is a zlib header that does not describe DEFLATE (or a
// framing this decoder does not read), and `Dictionary` one that asks for a preset dictionary.
// `Checksum` is an Adler-32 mismatch. `Data` is invalid DEFLATE: a reserved block type, an
// over-subscribed or incomplete Huffman table, a missing end-of-block code, more than 30 distance codes,
// a code that names no symbol, a stored length whose complement does not match, or a back-reference
// before the start of the output. `OutputLimit` is output past the declared length or the safety cap.
export const DeflateDecodeFailureReason = {
  None: 'none',
  Checksum: 'checksum',
  Data: 'data',
  Dictionary: 'dictionary',
  Header: 'header',
  Incomplete: 'incomplete',
  OutputLimit: 'outputLimit',
} as const;

export type DeflateDecodeFailureReason = (typeof DeflateDecodeFailureReason)[keyof typeof DeflateDecodeFailureReason];

// One decoded DEFLATE or zlib member and the number of input bytes it occupied, counted from the start
// of the input. For zlib that includes the header and the Adler-32 trailer; for a raw stream it ends at
// the byte holding the final block's last bit. Whatever follows starts at `consumedLength`.
export interface DeflateDecodeResult {
  consumedLength: number;
  data: Uint8Array;
}

// The compression algorithms a container can carry, named by algorithm rather than by any one format's
// signature or method byte, because a caller registers an implementation it has rather than a code it
// read. Framing is supplied separately at each decode call, so one `Deflate` registration still serves
// both raw RFC 1951 streams and RFC 1950 zlib wrappers without guessing between them.
export const Compression = {
  // No Brotli implementation ships with Flight, deliberately. The decoder needs a large static
  // dictionary that is data rather than rules, so a caller registers a decompressor they already have —
  // Node's `zlib` carries one, and a browser needs an ordinary package because no browser API exposes
  // one (measured on one engine; other engines untested). Naming the algorithm here is what lets them.
  Brotli: 'brotli',
  Deflate: 'deflate',
  Lzma: 'lzma',
} as const;

export type Compression = (typeof Compression)[keyof typeof Compression];

// One host slot per algorithm. Named per algorithm rather than one slot taking a Compression argument,
// because a host declares exactly what it can actually do: a host with zlib but no Brotli fills
// `deflate` and leaves `brotli` absent, and an absent slot is then a fact a caller can read rather
// than a runtime failure it discovers mid-parse. Each carries the same container-agnostic Decompressor
// contract — payload bytes in, raw bytes out.
export interface HostDecompressBrotliCapability {
  decompress: Decompressor;
}

export interface HostDecompressDeflateCapability {
  decompress: Decompressor;
}

export interface HostDecompressLzmaCapability {
  decompress: Decompressor;
}

// Compression (encoding) the host supplies, one slot per algorithm. Mirrors the decompress slots but
// takes only the bytes and the framing — there is no uncompressedLength because the encoder sees the
// whole input. Plain data, not Entity.
export interface HostCompressDeflateCapability {
  compress(bytes: Readonly<Uint8Array>, framing: CompressionFraming): Uint8Array;
}

export interface HostCompressLzmaCapability {
  compress(bytes: Readonly<Uint8Array>, framing: CompressionFraming): Uint8Array;
}
