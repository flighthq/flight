//! flight-compiler: target-native

use crate::deflate_format::{
    DISTANCE_BASE, DISTANCE_EXTRA, LENGTH_BASE, LENGTH_EXTRA, compute_adler32,
};
use std::sync::{Arc, LazyLock};

use flight_entity::Uint8Array;

use crate::types::{
    CompressionFraming, DeflateDecodeFailureReason, DeflateDecodeResult,
    HostDecompressDeflateCapability,
};

// Dependency-free, synchronous RFC 1951 (DEFLATE) and RFC 1950 (zlib) decoding. Kept in its own module
// so this stays tree-shakable: a bundle that never references `sdk_host_decompress_deflate` pays
// nothing for this Huffman decoder.

// The order in which the 19 code-length-code lengths are written in a dynamic-Huffman block header.
const CODE_LENGTH_ORDER: [usize; 19] = [
    16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15,
];

// A canonical Huffman decode table built from per-symbol code lengths.
struct HuffmanTree {
    counts: Vec<i32>,
    symbols: Vec<i32>,
}

// An LSB-first bit reader over the DEFLATE stream, plus the growable output buffer.
struct InflateState<'a> {
    input: &'a [u8],
    bit_buffer: u32,
    bit_count: u32,
    output: Vec<u8>,
    output_length: usize,
    output_limit: usize,
    position: usize,
}

fn create_fixed_trees() -> (HuffmanTree, HuffmanTree) {
    let literal_tree = build_fixed_literal_tree();
    let dist_lengths = vec![5i32; 30];
    let distance_tree = build_huffman_tree(&dist_lengths, 30);
    return (literal_tree, distance_tree);
}

/// The deflate slot Flight itself can fill, ready to drop into a Host's `decompress` group.
/// TS `sdkHostDecompressDeflate`.
pub static SDK_HOST_DECOMPRESS_DEFLATE: LazyLock<HostDecompressDeflateCapability> =
    LazyLock::new(|| HostDecompressDeflateCapability {
        decompress: Arc::new(decompress_deflate),
    });

fn build_fixed_literal_tree() -> HuffmanTree {
    let mut lengths = vec![0i32; 288];
    for i in 0..144 {
        lengths[i] = 8;
    }
    for i in 144..256 {
        lengths[i] = 9;
    }
    for i in 256..280 {
        lengths[i] = 7;
    }
    for i in 280..288 {
        lengths[i] = 8;
    }
    return build_huffman_tree(&lengths, 288);
}

fn build_huffman_tree(lengths: &[i32], count: usize) -> HuffmanTree {
    let mut counts = vec![0i32; 16];
    for i in 0..count {
        counts[lengths[i] as usize] += 1;
    }
    counts[0] = 0;

    let mut offsets = vec![0i32; 16];
    for len in 1..16 {
        offsets[len] = offsets[len - 1] + counts[len - 1];
    }

    let mut symbols = vec![0i32; count];
    for i in 0..count {
        if lengths[i] != 0 {
            symbols[offsets[lengths[i] as usize] as usize] = i as i32;
            offsets[lengths[i] as usize] += 1;
        }
    }
    return HuffmanTree { counts, symbols };
}

// Rejects a dynamic table no conforming encoder produces (RFC 1951 section 3.2.2, checked as zlib
// checks it): an over-subscribed length set holds more codes than the code space, and an incomplete one
// leaves code space unused. The one incomplete form allowed is a literal/length or distance table whose
// only code is one bit long, which section 3.2.7 permits for a lone distance code. A table with no codes
// passes, and decoding any symbol from it fails. The fixed tables are constants and are not checked.
fn check_huffman_lengths(
    lengths: &[i32],
    allow_lone_one_bit_code: bool,
) -> Result<(), DeflateDecodeFailureReason> {
    let mut counts = [0i32; 16];
    let mut max_length = 0i32;
    for &length in lengths {
        if length == 0 {
            continue;
        }
        counts[length as usize] += 1;
        max_length = max_length.max(length);
    }
    if max_length == 0 {
        return Ok(());
    }
    let mut left = 1i32;
    for count in &counts[1..] {
        left = (left << 1) - count;
        if left < 0 {
            return Err(DeflateDecodeFailureReason::Data);
        }
    }
    if left > 0 && !(allow_lone_one_bit_code && max_length == 1) {
        return Err(DeflateDecodeFailureReason::Data);
    }
    return Ok(());
}

/// Copies the decoded prefix into an independent byte buffer for native bindings.
pub fn copy_deflate_decode_data(result: &DeflateDecodeResult) -> Box<Uint8Array> {
    return result.data.clone();
}

/// Decode one member, retaining the bounded prefix even on failure. A stored literal rejected
/// by the limit is left unread. Huffman codes count every byte fetched to decode the symbol.
pub fn decode_deflate_member(
    input: &Uint8Array,
    uncompressed_length: usize,
    framing: CompressionFraming,
) -> DeflateDecodeResult {
    let declared_limit = if uncompressed_length > 0 {
        uncompressed_length
    } else {
        MAX_INFLATE_BYTES
    };
    let limit = declared_limit.min(MAX_INFLATE_BYTES);
    let mut state = InflateState {
        input,
        bit_buffer: 0,
        bit_count: 0,
        output: vec![0u8; INITIAL_INFLATE_BYTES.min(limit)],
        output_length: 0,
        output_limit: limit,
        position: 0,
    };

    let reason = inflate_member(&mut state, framing)
        .err()
        .unwrap_or_default();
    state.output.truncate(state.output_length);
    return DeflateDecodeResult {
        consumed_length: state.position,
        data: state.output.into_boxed_slice(),
        reason,
    };
}

fn decode_symbol(
    state: &mut InflateState<'_>,
    tree: &HuffmanTree,
) -> Result<i32, DeflateDecodeFailureReason> {
    let mut code: i32 = 0;
    let mut first: i32 = 0;
    let mut index: i32 = 0;
    for len in 1..16 {
        code |= inflate_state_read_bit(state)?;
        let count = tree.counts[len];
        if code - first < count {
            return Ok(tree.symbols[(index + (code - first)) as usize]);
        }
        index += count;
        first += count;
        first <<= 1;
        code <<= 1;
    }
    return Err(DeflateDecodeFailureReason::Data);
}

/// Decompress a DEFLATE or zlib stream. Returns None on any error, invalid input, or checksum mismatch.
/// RFC 1950 decoding validates the first stream's Adler-32 trailer and ignores bytes that follow it.
/// `explain_deflate_decompress` names the failure.
pub fn decompress_deflate(
    compressed: &Uint8Array,
    uncompressed_length: usize,
    framing: CompressionFraming,
) -> Option<Box<Uint8Array>> {
    return decompress_deflate_member(compressed, uncompressed_length, framing)
        .map(|member| member.data);
}

/// Decompresses the first DEFLATE or zlib member of `compressed` and reports how many input bytes it
/// occupied (TS `decompressDeflateMember`), so a caller reading a container of concatenated members,
/// or a member followed by other fields, knows where the next one starts. Accepts and refuses exactly
/// what `decompress_deflate` does; `explain_deflate_decompress` names a refusal.
pub fn decompress_deflate_member(
    compressed: &Uint8Array,
    uncompressed_length: usize,
    framing: CompressionFraming,
) -> Option<DeflateDecodeResult> {
    let member = decode_deflate_member(compressed, uncompressed_length, framing);
    return (member.reason == DeflateDecodeFailureReason::None).then_some(member);
}

/// Why `decompress_deflate` and `decompress_deflate_member` refuse these arguments, or `None` when
/// they decode (TS `explainDeflateDecompress`). A truncated member is `Incomplete` wherever the input
/// runs out, including inside the zlib trailer.
pub fn explain_deflate_decompress(
    compressed: &Uint8Array,
    uncompressed_length: usize,
    framing: CompressionFraming,
) -> DeflateDecodeFailureReason {
    return decode_deflate_member(compressed, uncompressed_length, framing).reason;
}

fn inflate_dynamic_block(state: &mut InflateState<'_>) -> Result<(), DeflateDecodeFailureReason> {
    let literal_count = inflate_state_read_bits(state, 5, 257)?;
    let distance_count = inflate_state_read_bits(state, 5, 1)?;
    let code_length_count = inflate_state_read_bits(state, 4, 4)?;
    if literal_count > 286 {
        return Err(DeflateDecodeFailureReason::Data);
    }
    if distance_count > 30 {
        return Err(DeflateDecodeFailureReason::Data);
    }

    let mut code_length_lengths = vec![0i32; 19];
    for i in 0..code_length_count as usize {
        code_length_lengths[CODE_LENGTH_ORDER[i]] = inflate_state_read_bits(state, 3, 0)?;
    }
    check_huffman_lengths(&code_length_lengths, false)?;
    let code_length_tree = build_huffman_tree(&code_length_lengths, 19);

    // Decode the literal+distance code lengths as one run, honoring the repeat codes 16 (copy
    // previous 3-6x), 17 (zero 3-10x), and 18 (zero 11-138x).
    let total = (literal_count + distance_count) as usize;
    let mut lengths = vec![0i32; total];
    let mut i: usize = 0;
    while i < lengths.len() {
        let symbol = decode_symbol(state, &code_length_tree)?;
        if symbol < 16 {
            lengths[i] = symbol;
            i += 1;
        } else if symbol == 16 {
            if i == 0 {
                return Err(DeflateDecodeFailureReason::Data);
            }
            let repeat = inflate_state_read_bits(state, 2, 3)? as usize;
            if i + repeat > lengths.len() {
                return Err(DeflateDecodeFailureReason::Data);
            }
            let previous = lengths[i - 1];
            for _ in 0..repeat {
                lengths[i] = previous;
                i += 1;
            }
        } else if symbol == 17 {
            let repeat = inflate_state_read_bits(state, 3, 3)? as usize;
            if i + repeat > lengths.len() {
                return Err(DeflateDecodeFailureReason::Data);
            }
            for _ in 0..repeat {
                lengths[i] = 0;
                i += 1;
            }
        } else {
            // The code-length alphabet has exactly symbols 0-18, so after the cases above this is 18.
            let repeat = inflate_state_read_bits(state, 7, 11)? as usize;
            if i + repeat > lengths.len() {
                return Err(DeflateDecodeFailureReason::Data);
            }
            for _ in 0..repeat {
                lengths[i] = 0;
                i += 1;
            }
        }
    }

    if lengths[256] == 0 {
        return Err(DeflateDecodeFailureReason::Data);
    }
    let (literal_lengths, distance_lengths) = lengths.split_at(literal_count as usize);
    check_huffman_lengths(literal_lengths, true)?;
    check_huffman_lengths(distance_lengths, true)?;
    let literal_tree = build_huffman_tree(literal_lengths, literal_count as usize);
    let distance_tree = build_huffman_tree(distance_lengths, distance_count as usize);
    inflate_huffman_block(state, &literal_tree, &distance_tree)?;
    return Ok(());
}

fn inflate_huffman_block(
    state: &mut InflateState<'_>,
    literal_tree: &HuffmanTree,
    distance_tree: &HuffmanTree,
) -> Result<(), DeflateDecodeFailureReason> {
    loop {
        let symbol = decode_symbol(state, literal_tree)?;
        if symbol == 256 {
            return Ok(());
        } // end of block
        if symbol < 256 {
            inflate_state_write_byte(state, symbol as u8)?;
            continue;
        }
        let length_index = symbol - 257;
        if length_index >= LENGTH_BASE.len() as i32 {
            return Err(DeflateDecodeFailureReason::Data);
        }
        let length = inflate_state_read_bits(
            state,
            LENGTH_EXTRA[length_index as usize],
            LENGTH_BASE[length_index as usize],
        )?;
        let distance_symbol = decode_symbol(state, distance_tree)?;
        if distance_symbol >= DISTANCE_BASE.len() as i32 {
            return Err(DeflateDecodeFailureReason::Data);
        }
        let distance = inflate_state_read_bits(
            state,
            DISTANCE_EXTRA[distance_symbol as usize],
            DISTANCE_BASE[distance_symbol as usize],
        )?;
        let mut source = state.output_length as i32 - distance;
        if source < 0 {
            return Err(DeflateDecodeFailureReason::Data);
        }
        for _ in 0..length {
            let byte = state.output[source as usize];
            inflate_state_write_byte(state, byte)?;
            source += 1;
        }
    }
}

fn inflate_state_read_bit(state: &mut InflateState<'_>) -> Result<i32, DeflateDecodeFailureReason> {
    if state.bit_count == 0 {
        if state.position >= state.input.len() {
            return Err(DeflateDecodeFailureReason::Incomplete);
        }
        state.bit_buffer = state.input[state.position] as u32;
        state.position += 1;
        state.bit_count = 8;
    }
    let bit = (state.bit_buffer & 1) as i32;
    state.bit_buffer >>= 1;
    state.bit_count -= 1;
    return Ok(bit);
}

fn inflate_state_read_bits(
    state: &mut InflateState<'_>,
    count: i32,
    base: i32,
) -> Result<i32, DeflateDecodeFailureReason> {
    let mut value = 0i32;
    for i in 0..count {
        value |= inflate_state_read_bit(state)? << i;
    }
    return Ok(value + base);
}

fn inflate_state_write_byte(
    state: &mut InflateState<'_>,
    byte: u8,
) -> Result<(), DeflateDecodeFailureReason> {
    if state.output_length >= state.output_limit {
        return Err(DeflateDecodeFailureReason::OutputLimit);
    }
    if state.output_length >= state.output.len() {
        let new_len = (state.output.len() * 2).min(state.output_limit);
        state.output.resize(new_len, 0);
    }
    state.output[state.output_length] = byte;
    state.output_length += 1;
    return Ok(());
}

fn inflate_stored_block(state: &mut InflateState<'_>) -> Result<(), DeflateDecodeFailureReason> {
    state.bit_buffer = 0;
    state.bit_count = 0;
    if state.position + 4 > state.input.len() {
        state.position = state.input.len();
        return Err(DeflateDecodeFailureReason::Incomplete);
    }
    let len = state.input[state.position] as u32 | ((state.input[state.position + 1] as u32) << 8);
    let nlen =
        state.input[state.position + 2] as u32 | ((state.input[state.position + 3] as u32) << 8);
    state.position += 4;
    if (len ^ 0xffff) != nlen {
        return Err(DeflateDecodeFailureReason::Data);
    }
    // A short stored payload is Incomplete even when its available prefix exceeds the limit.
    let available = state.input.len() - state.position;
    let truncated = available < len as usize;
    let count = if truncated {
        available.min(state.output_limit - state.output_length)
    } else {
        len as usize
    };
    for _ in 0..count {
        inflate_state_write_byte(state, state.input[state.position])?;
        state.position += 1;
    }
    if truncated {
        state.position = state.input.len();
        return Err(DeflateDecodeFailureReason::Incomplete);
    }
    return Ok(());
}

fn inflate_member(
    state: &mut InflateState<'_>,
    framing: CompressionFraming,
) -> Result<(), DeflateDecodeFailureReason> {
    if framing == CompressionFraming::Rfc1950 {
        state.position = ZLIB_HEADER_BYTES.min(state.input.len());
        if state.position < ZLIB_HEADER_BYTES {
            return Err(DeflateDecodeFailureReason::Incomplete);
        }
        let cmf = state.input[0];
        let flg = state.input[1];
        if (cmf & 0x0f) != 8 || cmf >> 4 > 7 || ((cmf as u16) << 8 | flg as u16) % 31 != 0 {
            return Err(DeflateDecodeFailureReason::Header);
        }
        if (flg & 0x20) != 0 {
            return Err(DeflateDecodeFailureReason::Dictionary);
        }
    }

    let (fixed_literal_tree, fixed_distance_tree) = create_fixed_trees();

    let mut final_flag;
    loop {
        final_flag = inflate_state_read_bit(state)?;
        let block_type = inflate_state_read_bits(state, 2, 0)?;
        if block_type == 0 {
            inflate_stored_block(state)?;
        } else if block_type == 1 {
            inflate_huffman_block(state, &fixed_literal_tree, &fixed_distance_tree)?;
        } else if block_type == 2 {
            inflate_dynamic_block(state)?;
        } else {
            return Err(DeflateDecodeFailureReason::Data);
        }
        if final_flag != 0 {
            break;
        }
    }

    if framing == CompressionFraming::Rfc1950 {
        let trailer = state.position;
        state.position = (trailer + ZLIB_TRAILER_BYTES).min(state.input.len());
        if state.position - trailer < ZLIB_TRAILER_BYTES {
            return Err(DeflateDecodeFailureReason::Incomplete);
        }
        if read_zlib_adler32(state.input, trailer)
            != compute_adler32(&state.output[..state.output_length])
        {
            return Err(DeflateDecodeFailureReason::Checksum);
        }
    }
    return Ok(());
}

fn read_zlib_adler32(input: &[u8], offset: usize) -> u32 {
    return ((input[offset] as u32) << 24)
        | ((input[offset + 1] as u32) << 16)
        | ((input[offset + 2] as u32) << 8)
        | (input[offset + 3] as u32);
}

const MAX_INFLATE_BYTES: usize = 256 * 1024 * 1024;
const INITIAL_INFLATE_BYTES: usize = 1024;
const ZLIB_HEADER_BYTES: usize = 2;
const ZLIB_TRAILER_BYTES: usize = 4;
