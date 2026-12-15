//! flight-compiler: target-native

use flight_compression::*;

fn decode_base64(input: &str) -> Vec<u8> {
    let alphabet = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut lookup = [0u8; 128];
    for (i, &ch) in alphabet.iter().enumerate() {
        lookup[ch as usize] = i as u8;
    }
    let clean: Vec<u8> = input.bytes().filter(|&b| b != b'=').collect();
    let mut out = vec![0u8; (clean.len() * 3) >> 2];
    let mut accumulator: u32 = 0;
    let mut bits: u32 = 0;
    let mut o: usize = 0;
    for &ch in &clean {
        accumulator = (accumulator << 6) | lookup[ch as usize] as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out[o] = ((accumulator >> bits) & 0xff) as u8;
            o += 1;
        }
    }
    return out;
}

fn decode_hex(input: &str) -> Vec<u8> {
    let mut out = vec![0u8; input.len() / 2];
    for i in 0..out.len() {
        out[i] = u8::from_str_radix(&input[i * 2..i * 2 + 2], 16).unwrap();
    }
    return out;
}

fn pack_deflate_bits(bits: &[u8]) -> Vec<u8> {
    let mut out = vec![0u8; (bits.len() + 7) / 8];
    for i in 0..bits.len() {
        out[i >> 3] |= bits[i] << (i & 7);
    }
    return out;
}

fn push_lsb_value(bits: &mut Vec<u8>, value: u32, count: u32) {
    for i in 0..count {
        bits.push(((value >> i) & 1) as u8);
    }
}

fn push_canonical_code(bits: &mut Vec<u8>, code: u32, count: u32) {
    for i in (0..count).rev() {
        bits.push(((code >> i) & 1) as u8);
    }
}

fn push_fixed_literal_code(bits: &mut Vec<u8>, symbol: u32) {
    if symbol <= 143 {
        push_canonical_code(bits, 0x30 + symbol, 8);
    } else if symbol <= 255 {
        push_canonical_code(bits, 0x190 + symbol - 144, 9);
    } else if symbol <= 279 {
        push_canonical_code(bits, symbol - 256, 7);
    } else {
        push_canonical_code(bits, 0xc0 + symbol - 280, 8);
    }
}

fn create_fixed_back_reference_stream(length_symbol: u32, distance_symbol: Option<u32>) -> Vec<u8> {
    let mut bits: Vec<u8> = Vec::new();
    push_lsb_value(&mut bits, 1, 1); // BFINAL
    push_lsb_value(&mut bits, 1, 2); // BTYPE=fixed Huffman
    push_fixed_literal_code(&mut bits, length_symbol);
    if let Some(ds) = distance_symbol {
        push_canonical_code(&mut bits, ds, 5);
    }
    return pack_deflate_bits(&bits);
}

const CODE_LENGTH_ORDER: [usize; 19] = [
    16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15,
];

fn push_dynamic_header(
    bits: &mut Vec<u8>,
    literal_count: u32,
    distance_count: u32,
    code_lengths: &[(usize, u32)],
) {
    push_lsb_value(bits, 1, 1); // BFINAL
    push_lsb_value(bits, 2, 2); // BTYPE=dynamic Huffman
    push_lsb_value(bits, literal_count - 257, 5);
    push_lsb_value(bits, distance_count - 1, 5);

    let get_cl = |idx: usize| -> u32 {
        for &(k, v) in code_lengths {
            if k == idx {
                return v;
            }
        }
        return 0;
    };

    let mut code_length_count: usize = 4;
    for i in 0..CODE_LENGTH_ORDER.len() {
        if get_cl(CODE_LENGTH_ORDER[i]) != 0 {
            code_length_count = i + 1;
        }
    }
    push_lsb_value(bits, (code_length_count - 4) as u32, 4);
    for i in 0..code_length_count {
        push_lsb_value(bits, get_cl(CODE_LENGTH_ORDER[i]), 3);
    }
}

fn create_dynamic_repeat_overflow_stream(symbol: u32) -> Vec<u8> {
    let mut bits: Vec<u8> = Vec::new();
    push_dynamic_header(&mut bits, 257, 1, &[(0, 1), (1, 2), (symbol as usize, 2)]);
    for _ in 0..256 {
        push_canonical_code(&mut bits, 0, 1);
    }
    push_canonical_code(&mut bits, 2, 2); // symbol 1: EOB length
    push_canonical_code(&mut bits, 3, 2); // repeat symbol
    let extra_bits = if symbol == 16 {
        2
    } else if symbol == 17 {
        3
    } else {
        7
    };
    push_lsb_value(&mut bits, 0, extra_bits);
    push_canonical_code(&mut bits, 0, 1); // EOB
    return pack_deflate_bits(&bits);
}

fn create_valid_dynamic_repeat_stream(symbol: u32) -> Vec<u8> {
    let mut bits: Vec<u8> = Vec::new();
    if symbol == 16 {
        // Symbols 0, 1, 16 use codes 0, 10, 11. After 255 zero lengths, length 1 is declared for
        // literal 255 and repeated three times, filling EOB 256 and both distance entries: the repeat
        // ends exactly at the end of the declared table, and every table it leaves is complete.
        push_dynamic_header(&mut bits, 257, 2, &[(0, 1), (1, 2), (16, 2)]);
        for _ in 0..255 {
            push_canonical_code(&mut bits, 0, 1);
        }
        push_canonical_code(&mut bits, 2, 2);
        push_canonical_code(&mut bits, 3, 2);
        push_lsb_value(&mut bits, 0, 2);
        push_canonical_code(&mut bits, 1, 1); // literal 256 is the second one-bit code
    } else {
        push_dynamic_header(&mut bits, 257, 1, &[(0, 1), (1, 2), (symbol as usize, 2)]);
        push_canonical_code(&mut bits, 3, 2);
        let extra_bits = if symbol == 17 { 3 } else { 7 };
        push_lsb_value(&mut bits, 0, extra_bits);
        let repeat = if symbol == 17 { 3 } else { 11 };
        for _ in repeat..256 {
            push_canonical_code(&mut bits, 0, 1);
        }
        push_canonical_code(&mut bits, 2, 2);
        push_canonical_code(&mut bits, 0, 1);
        push_canonical_code(&mut bits, 0, 1); // EOB
    }
    return pack_deflate_bits(&bits);
}

fn create_reserved_dynamic_distance_stream() -> Vec<u8> {
    let mut bits: Vec<u8> = Vec::new();
    push_dynamic_header(&mut bits, 258, 31, &[(0, 1), (1, 1)]);
    for _ in 0..256 {
        push_canonical_code(&mut bits, 0, 1);
    }
    push_canonical_code(&mut bits, 1, 1);
    push_canonical_code(&mut bits, 1, 1);
    for _ in 0..30 {
        push_canonical_code(&mut bits, 0, 1);
    }
    push_canonical_code(&mut bits, 1, 1);
    push_canonical_code(&mut bits, 1, 1); // literal 257
    push_canonical_code(&mut bits, 0, 1); // reserved distance 30
    return pack_deflate_bits(&bits);
}

// Canonical codes for per-symbol lengths, as RFC 1951 section 3.2.2 assigns them.
fn canonical_codes(lengths: &[u32]) -> Vec<u32> {
    let mut counts = [0u32; 16];
    for &length in lengths {
        if length != 0 {
            counts[length as usize] += 1;
        }
    }
    let mut next = [0u32; 16];
    let mut code = 0u32;
    for bits in 1..16 {
        code = (code + counts[bits - 1]) << 1;
        next[bits] = code;
    }
    return lengths
        .iter()
        .map(|&length| {
            if length == 0 {
                return 0;
            }
            let code = next[length as usize];
            next[length as usize] += 1;
            return code;
        })
        .collect();
}

enum Body {
    Literal(usize),
    Distance(usize),
}

// A whole dynamic block: the code-length table (symbols 0-15 at length four), every literal/length and
// distance length sent one symbol at a time, then the body symbols.
fn create_dynamic_stream(
    literal_lengths: &[(usize, u32)],
    literal_count: u32,
    distance_lengths: &[(usize, u32)],
    distance_count: u32,
    body: &[Body],
) -> Vec<u8> {
    let mut all = vec![0u32; (literal_count + distance_count) as usize];
    for &(symbol, length) in literal_lengths {
        all[symbol] = length;
    }
    for &(symbol, length) in distance_lengths {
        all[literal_count as usize + symbol] = length;
    }
    let code_length_lengths: Vec<(usize, u32)> = (0..16).map(|symbol| (symbol, 4)).collect();
    let code_length_codes = canonical_codes(
        &(0..19)
            .map(|symbol| if symbol < 16 { 4 } else { 0 })
            .collect::<Vec<_>>(),
    );
    let mut bits: Vec<u8> = Vec::new();
    push_dynamic_header(
        &mut bits,
        literal_count,
        distance_count,
        &code_length_lengths,
    );
    for &length in &all {
        push_canonical_code(&mut bits, code_length_codes[length as usize], 4);
    }
    let (literal_table, distance_table) = all.split_at(literal_count as usize);
    let literal_codes = canonical_codes(literal_table);
    let distance_codes = canonical_codes(distance_table);
    for item in body {
        match *item {
            Body::Literal(symbol) => {
                push_canonical_code(&mut bits, literal_codes[symbol], literal_table[symbol]);
            }
            Body::Distance(symbol) => {
                push_canonical_code(&mut bits, distance_codes[symbol], distance_table[symbol]);
            }
        }
    }
    return pack_deflate_bits(&bits);
}

// Literal 65 'A', a length-3 back-reference at distance 1, then end of block: "AAAA" when the tables
// let it decode.
const BACK_REFERENCE_BODY: [Body; 4] = [
    Body::Literal(65),
    Body::Literal(257),
    Body::Distance(0),
    Body::Literal(256),
];
const LITERAL_A_BODY: [Body; 2] = [Body::Literal(65), Body::Literal(256)];
const BACK_REFERENCE_LITERALS: [(usize, u32); 3] = [(65, 2), (256, 2), (257, 1)];

fn create_raw_stored_stream_starting_with_zlib_header() -> (Vec<u8>, Vec<u8>) {
    let mut payload = vec![0u8; 156];
    for i in 0..payload.len() {
        payload[i] = i as u8;
    }

    let mut stream = vec![0u8; 1 + 4 + payload.len() + 5];
    stream[0] = 0x78;
    stream[1] = 0x9c;
    stream[2] = 0x00;
    stream[3] = 0x63;
    stream[4] = 0xff;
    stream[5..5 + payload.len()].copy_from_slice(&payload);
    let trailer_start = 5 + payload.len();
    stream[trailer_start] = 0x01;
    stream[trailer_start + 1] = 0x00;
    stream[trailer_start + 2] = 0x00;
    stream[trailer_start + 3] = 0xff;
    stream[trailer_start + 4] = 0xff;
    return (payload, stream);
}

const LOREM: &str = "Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore. ";

const FIXTURE_EMPTY: &str = "eJwDAAAAAAE=";
const FIXTURE_HIGH_RATIO: &str = "eJztxbEBADAEADC0/H+yQyRLIuv9npAkSZIkSZIkSZIkSZIkSZIkSZIkSZIkSZIkSZIkSZIkSZIkSZIkSZIkSZIkSZIkSZIkSZIkSZIkSZIkSZIkSZIkSZIkSZIkSZIkSZIkSZIkSZIkSZIkSZIkSZIkSZIk3W4BATsAKQ==";
const FIXTURE_LITERAL: &str = "eJxLy8lMzyjJKFQoTk7NS9VNyy/KTSwpBgBjVQiv";
const FIXTURE_RAW_LITERAL: &str = "S8vJTM8oyShUKE5OzUvVTcsvyk0sKQYA";
const FIXTURE_REPETITIVE: &str = "eJztxjEBACAIALBMYgIxCdC/g0HcrlXPybtil4iIiIiIiIiIiMgfeU6Y4Pw=";
const FIXTURE_LOREM: &str = "eJztzdENQyEMQ9FVPEDVSd4SlESVJUIQSfYvQ/STb+v6PL7VwBVlEB++EUw003yh+wztqVkbTbgYnfMLHTxjqJwAygpzQaqtE3N2CqVmohKjfc79G89FLnKRi/wX+QG1gr9k";
const FIXTURE_STORED_L0: &str =
    "eAEBKwDU/3RoZSBxdWljayBicm93biBmb3gganVtcHMgb3ZlciB0aGUgbGF6eSBkb2dhPA/6";

// A raw stored block holding "ABC", and the same bytes wrapped in zlib (header 78 01, Adler-32 of "ABC").
const STORED_ABC: [u8; 8] = [0x01, 0x03, 0x00, 0xfc, 0xff, 0x41, 0x42, 0x43];

fn zlib_abc() -> Vec<u8> {
    let mut out = vec![0x78, 0x01];
    out.extend_from_slice(&STORED_ABC);
    out.extend_from_slice(&[0x01, 0x8d, 0x00, 0xc7]);
    return out;
}

mod copy_deflate_decode_data {
    use super::*;

    #[test]
    fn keeps_the_prefix_independent_of_the_result() {
        let mut member = decode_deflate_member(&STORED_ABC, 2, CompressionFraming::Raw);
        let copy = copy_deflate_decode_data(&member);
        member.data.fill(0);
        assert_eq!(&*copy, b"AB");
    }
}

mod decode_deflate_member {
    use super::*;

    #[test]
    fn stops_inside_a_back_reference_after_growing_the_output_buffer() {
        let compressed = decode_base64(FIXTURE_HIGH_RATIO);
        let result = decode_deflate_member(&compressed, 1025, CompressionFraming::Rfc1950);
        assert_eq!(result.reason, DeflateDecodeFailureReason::OutputLimit);
        assert_eq!(result.consumed_length, 24);
        let expected: Vec<u8> = (0..1025).map(|i| (i % 7) as u8).collect();
        assert_eq!(&*result.data, expected.as_slice());
    }

    #[test]
    fn retains_only_the_bounded_prefix_and_counts_bytes_through_the_failure() {
        use CompressionFraming::{Raw, Rfc1950};
        use DeflateDecodeFailureReason::*;
        let mut corrupt = zlib_abc();
        corrupt[13] ^= 1;
        let check = |input: &[u8], limit, framing, reason, consumed: usize, prefix: &[u8]| {
            let result = decode_deflate_member(input, limit, framing);
            assert_eq!(result.reason, reason);
            assert_eq!(result.consumed_length, consumed);
            assert_eq!(&*result.data, prefix);
            assert_eq!(explain_deflate_decompress(input, limit, framing), reason);
            assert_eq!(
                decompress_deflate(input, limit, framing).is_some(),
                reason == None
            );
        };
        check(&[1, 4, 0, 251, 255, 65, 66], 0, Raw, Incomplete, 7, b"AB");
        check(&[1, 4, 0, 251, 255, 65, 66], 1, Raw, Incomplete, 7, b"A");
        check(&[0, 2, 0, 253, 255, 65, 66, 7, 99], 0, Raw, Data, 8, b"AB");
        check(&STORED_ABC, 2, Raw, OutputLimit, 7, b"AB");
        check(&[0x78], 0, Rfc1950, Incomplete, 1, b"");
        check(&[0x77, 9, 99], 0, Rfc1950, Header, 2, b"");
        check(&[0x78, 0x20, 99], 0, Rfc1950, Dictionary, 2, b"");
        check(&corrupt[..12], 0, Rfc1950, Incomplete, 12, b"ABC");
        check(&corrupt, 0, Rfc1950, Checksum, 14, b"ABC");
        check(&zlib_abc(), 3, Rfc1950, None, 14, b"ABC");
    }
}

mod decompress_deflate {
    use super::*;

    #[test]
    fn accepts_complete_tables_and_the_lone_one_bit_literal_or_distance_code_rfc_1951_allows() {
        let raw = CompressionFraming::Raw;
        let two_distances = create_dynamic_stream(
            &BACK_REFERENCE_LITERALS,
            258,
            &[(0, 1), (1, 1)],
            2,
            &BACK_REFERENCE_BODY,
        );
        assert_eq!(
            decompress_deflate(&two_distances, 0, raw).as_deref(),
            Some(&b"AAAA"[..])
        );
        let lone_distance = create_dynamic_stream(
            &BACK_REFERENCE_LITERALS,
            258,
            &[(0, 1)],
            1,
            &BACK_REFERENCE_BODY,
        );
        assert_eq!(
            decompress_deflate(&lone_distance, 0, raw).as_deref(),
            Some(&b"AAAA"[..])
        );
        // No distance codes at all is valid for a block of literals only.
        let literals_only =
            create_dynamic_stream(&[(65, 1), (256, 1)], 257, &[], 1, &LITERAL_A_BODY);
        assert_eq!(
            decompress_deflate(&literals_only, 0, raw).as_deref(),
            Some(&b"A"[..])
        );
    }

    #[test]
    fn rejects_over_subscribed_and_incomplete_dynamic_huffman_tables() {
        // Each stream decodes to bytes under a decoder that builds whatever canonical table it is handed.
        let streams = [
            create_dynamic_stream(
                &[(256, 1), (65, 2), (66, 2), (67, 2)],
                257,
                &[],
                1,
                &LITERAL_A_BODY,
            ),
            create_dynamic_stream(&[(256, 1), (65, 2)], 257, &[], 1, &LITERAL_A_BODY),
            create_dynamic_stream(
                &BACK_REFERENCE_LITERALS,
                258,
                &[(0, 1), (1, 1), (2, 1)],
                3,
                &BACK_REFERENCE_BODY,
            ),
            create_dynamic_stream(
                &BACK_REFERENCE_LITERALS,
                258,
                &[(0, 2)],
                1,
                &BACK_REFERENCE_BODY,
            ),
        ];
        for stream in streams {
            assert_eq!(
                decompress_deflate(&stream, 0, CompressionFraming::Raw),
                None
            );
        }
    }

    #[test]
    fn rejects_an_incomplete_code_length_code() {
        // Code-length symbols 0 and 1 hold codes 0 and 10; code 11 is left unused.
        let mut bits: Vec<u8> = Vec::new();
        push_dynamic_header(&mut bits, 257, 1, &[(0, 1), (1, 2)]);
        for _ in 0..256 {
            push_canonical_code(&mut bits, 0, 1);
        }
        push_canonical_code(&mut bits, 2, 2); // EOB 256 has length one
        push_canonical_code(&mut bits, 0, 1); // the distance entry is unused
        push_canonical_code(&mut bits, 0, 1); // EOB
        assert_eq!(
            decompress_deflate(&pack_deflate_bits(&bits), 0, CompressionFraming::Raw),
            None
        );
    }

    #[test]
    fn rejects_more_than_30_distance_codes() {
        for distance_count in [31, 32] {
            let stream = create_dynamic_stream(
                &[(65, 1), (256, 1)],
                257,
                &[],
                distance_count,
                &LITERAL_A_BODY,
            );
            assert_eq!(
                decompress_deflate(&stream, 0, CompressionFraming::Raw),
                None
            );
        }
        let thirty = create_dynamic_stream(&[(65, 1), (256, 1)], 257, &[], 30, &LITERAL_A_BODY);
        assert_eq!(
            decompress_deflate(&thirty, 0, CompressionFraming::Raw).as_deref(),
            Some(&b"A"[..])
        );
    }

    #[test]
    fn accepts_every_dynamic_repeat_form_when_it_ends_inside_the_declared_table() {
        for symbol in [16u32, 17, 18] {
            assert_eq!(
                decompress_deflate(
                    &create_valid_dynamic_repeat_stream(symbol),
                    0,
                    CompressionFraming::Raw
                ),
                Some(vec![].into_boxed_slice())
            );
        }
    }

    #[test]
    fn does_not_mistake_a_valid_raw_stream_beginning_78_9c_for_zlib_framing() {
        let (payload, stream) = create_raw_stored_stream_starting_with_zlib_header();
        assert_eq!(
            decompress_deflate(&stream, payload.len(), CompressionFraming::Raw),
            Some(payload.clone().into_boxed_slice())
        );
        assert!(decompress_deflate(&stream, payload.len(), CompressionFraming::Rfc1950).is_none());
    }

    #[test]
    fn keeps_inflating_a_stream_whose_expansion_ratio_is_large_but_bounded() {
        let mut source = vec![0u8; 64 * 1024];
        for i in 0..source.len() {
            source[i] = (i % 7) as u8;
        }
        assert_eq!(
            decompress_deflate(
                &decode_base64(FIXTURE_HIGH_RATIO),
                0,
                CompressionFraming::Rfc1950
            ),
            Some(source.into_boxed_slice())
        );
    }

    #[test]
    fn rejects_a_dynamic_code_length_repeat_that_exceeds_the_declared_table() {
        assert_eq!(
            decompress_deflate(
                &decode_hex("05c0050900000000a0ffaf15"),
                0,
                CompressionFraming::Raw
            ),
            Some(vec![].into_boxed_slice())
        );
        assert!(
            decompress_deflate(
                &decode_hex("05c0050900000000a0ffaf0d"),
                0,
                CompressionFraming::Raw
            )
            .is_none()
        );
    }

    #[test]
    fn rejects_a_missing_or_corrupt_zlib_adler_32_trailer() {
        let valid = decode_base64(FIXTURE_LITERAL);
        let mut corrupt = valid.clone();
        let last = corrupt.len() - 1;
        corrupt[last] ^= 1;
        for missing in 1..=4 {
            assert!(
                decompress_deflate(
                    &valid[..valid.len() - missing],
                    0,
                    CompressionFraming::Rfc1950
                )
                .is_none()
            );
        }
        assert!(decompress_deflate(&corrupt, 0, CompressionFraming::Rfc1950).is_none());
        corrupt.extend_from_slice(&[0xde, 0xad]);
        assert!(decompress_deflate(&corrupt, 0, CompressionFraming::Rfc1950).is_none());
    }

    #[test]
    fn rejects_bytes_between_the_final_deflate_block_and_zlib_checksum() {
        let valid = decode_base64(FIXTURE_LITERAL);
        let trailer = valid.len() - 4;
        let mut separated = valid[..trailer].to_vec();
        separated.extend_from_slice(&[0xde, 0xad]);
        separated.extend_from_slice(&valid[trailer..]);
        assert!(decompress_deflate(&separated, 0, CompressionFraming::Rfc1950).is_none());
    }

    #[test]
    fn accepts_bytes_after_the_validated_zlib_trailer() {
        let valid = decode_base64(FIXTURE_LITERAL);
        let expected: &[u8] = b"flighthq scene-formats";
        let second_stream = decode_base64(FIXTURE_REPETITIVE);

        for suffix in [&[0xde, 0xad][..], second_stream.as_slice()] {
            let mut extended = valid.clone();
            extended.extend_from_slice(suffix);
            assert_eq!(
                decompress_deflate(&extended, 0, CompressionFraming::Rfc1950).as_deref(),
                Some(expected),
            );
        }
    }

    #[test]
    fn rejects_a_previous_length_repeat_before_any_length_has_been_declared() {
        let mut bits: Vec<u8> = Vec::new();
        push_dynamic_header(&mut bits, 257, 1, &[(0, 1), (1, 2), (16, 2)]);
        push_canonical_code(&mut bits, 3, 2);
        assert!(
            decompress_deflate(&pack_deflate_bits(&bits), 0, CompressionFraming::Raw).is_none()
        );
    }

    #[test]
    fn rejects_a_reserved_dynamic_distance_symbol() {
        assert!(
            decompress_deflate(
                &create_reserved_dynamic_distance_stream(),
                0,
                CompressionFraming::Raw
            )
            .is_none()
        );
    }

    #[test]
    fn rejects_dynamic_repeat_symbol_16_when_it_exceeds_the_declared_table() {
        assert!(
            decompress_deflate(
                &create_dynamic_repeat_overflow_stream(16),
                0,
                CompressionFraming::Raw
            )
            .is_none()
        );
    }

    #[test]
    fn rejects_dynamic_repeat_symbol_17_when_it_exceeds_the_declared_table() {
        assert!(
            decompress_deflate(
                &create_dynamic_repeat_overflow_stream(17),
                0,
                CompressionFraming::Raw
            )
            .is_none()
        );
    }

    #[test]
    fn rejects_dynamic_repeat_symbol_18_when_it_exceeds_the_declared_table() {
        assert!(
            decompress_deflate(
                &create_dynamic_repeat_overflow_stream(18),
                0,
                CompressionFraming::Raw
            )
            .is_none()
        );
    }

    #[test]
    fn rejects_forbidden_dynamic_literal_counts_without_rejecting_the_maximum_valid_count() {
        assert_eq!(
            decompress_deflate(
                &decode_hex("edc0210900000000a0ffaf5d22"),
                0,
                CompressionFraming::Raw
            ),
            Some(vec![].into_boxed_slice())
        );
        assert!(
            decompress_deflate(
                &decode_hex("f5c0210900000000a0ffaf7d22"),
                0,
                CompressionFraming::Raw
            )
            .is_none()
        );
        assert!(
            decompress_deflate(
                &decode_hex("fdc0210900000000a0ffaf9d22"),
                0,
                CompressionFraming::Raw
            )
            .is_none()
        );
    }

    #[test]
    fn rejects_illegal_zlib_methods_window_sizes_check_bits_and_preset_dictionaries() {
        let mut illegal_method = decode_base64(FIXTURE_LITERAL);
        illegal_method[0] = 0x77;
        illegal_method[1] = 0x09;
        assert!(decompress_deflate(&illegal_method, 0, CompressionFraming::Rfc1950).is_none());

        let mut illegal_window = decode_base64(FIXTURE_LITERAL);
        illegal_window[0] = 0xf8;
        illegal_window[1] = 0x00;
        assert!(decompress_deflate(&illegal_window, 0, CompressionFraming::Rfc1950).is_none());

        let mut illegal_check = decode_base64(FIXTURE_LITERAL);
        illegal_check[1] ^= 1;
        assert!(decompress_deflate(&illegal_check, 0, CompressionFraming::Rfc1950).is_none());

        let mut preset_dictionary = decode_base64(FIXTURE_LITERAL);
        preset_dictionary[1] = 0xbb;
        assert!(decompress_deflate(&preset_dictionary, 0, CompressionFraming::Rfc1950).is_none());
    }

    #[test]
    fn rejects_reserved_fixed_length_symbols_and_back_references_before_the_output() {
        assert!(
            decompress_deflate(
                &create_fixed_back_reference_stream(286, None),
                0,
                CompressionFraming::Raw
            )
            .is_none()
        );
        assert!(
            decompress_deflate(
                &create_fixed_back_reference_stream(257, Some(0)),
                0,
                CompressionFraming::Raw
            )
            .is_none()
        );
    }

    #[test]
    fn rejects_truncated_stored_block_headers_and_payloads() {
        assert!(decompress_deflate(&[0x01, 0, 0], 0, CompressionFraming::Raw).is_none());
        assert!(
            decompress_deflate(
                &[0x01, 0x02, 0, 0xfd, 0xff, 0x41],
                0,
                CompressionFraming::Raw
            )
            .is_none()
        );
    }

    #[test]
    fn rejects_undersized_zlib_wrappers() {
        assert!(
            decompress_deflate(&[0x78, 0x9c, 0, 0, 0], 0, CompressionFraming::Rfc1950).is_none()
        );
    }

    #[test]
    fn returns_null_on_a_corrupt_invalid_block_type_stream() {
        assert!(
            decompress_deflate(
                &[0x78, 0x9c, 0xff, 0xff, 0, 0, 0, 0],
                0,
                CompressionFraming::Rfc1950
            )
            .is_none()
        );
    }

    #[test]
    fn returns_null_on_a_truncated_stream_rather_than_throwing() {
        let full = decode_base64(FIXTURE_REPETITIVE);
        assert!(decompress_deflate(&full[..6], 0, CompressionFraming::Rfc1950).is_none());
    }

    #[test]
    fn round_trips_a_headerless_raw_deflate_stream_when_explicitly_requested() {
        assert_eq!(
            decompress_deflate(
                &decode_base64(FIXTURE_RAW_LITERAL),
                0,
                CompressionFraming::Raw
            ),
            Some(b"flighthq scene-formats".to_vec().into_boxed_slice())
        );
    }

    #[test]
    fn round_trips_a_short_literal_run_zlib_wrapped() {
        assert_eq!(
            decompress_deflate(
                &decode_base64(FIXTURE_LITERAL),
                0,
                CompressionFraming::Rfc1950
            ),
            Some(b"flighthq scene-formats".to_vec().into_boxed_slice())
        );
    }

    #[test]
    fn round_trips_a_stored_level_0_block() {
        assert_eq!(
            decompress_deflate(
                &decode_base64(FIXTURE_STORED_L0),
                0,
                CompressionFraming::Rfc1950
            ),
            Some(
                b"the quick brown fox jumps over the lazy dog"
                    .to_vec()
                    .into_boxed_slice()
            )
        );
    }

    #[test]
    fn round_trips_empty_input() {
        assert_eq!(
            decompress_deflate(
                &decode_base64(FIXTURE_EMPTY),
                0,
                CompressionFraming::Rfc1950
            ),
            Some(vec![].into_boxed_slice())
        );
    }

    #[test]
    fn round_trips_highly_repetitive_data_through_back_references_and_grows_the_output_buffer() {
        assert_eq!(
            decompress_deflate(
                &decode_base64(FIXTURE_REPETITIVE),
                0,
                CompressionFraming::Rfc1950
            ),
            Some(
                "abcABC123"
                    .repeat(600)
                    .as_bytes()
                    .to_vec()
                    .into_boxed_slice()
            )
        );
    }

    #[test]
    fn round_trips_prose_through_a_genuine_dynamic_huffman_block() {
        assert_eq!(
            decompress_deflate(
                &decode_base64(FIXTURE_LOREM),
                0,
                CompressionFraming::Rfc1950
            ),
            Some(LOREM.repeat(12).as_bytes().to_vec().into_boxed_slice())
        );
    }

    #[test]
    fn stops_expansion_at_the_container_declared_output_bound() {
        let compressed = decode_base64(FIXTURE_HIGH_RATIO);
        let result = decompress_deflate(&compressed, 64 * 1024, CompressionFraming::Rfc1950);
        assert!(result.is_some());
        assert_eq!(result.unwrap().len(), 64 * 1024);
        assert!(
            decompress_deflate(&compressed, 64 * 1024 - 1, CompressionFraming::Rfc1950).is_none()
        );
    }
}

mod decompress_deflate_member {
    use super::*;

    #[test]
    fn reports_the_zlib_member_length_through_its_trailer_and_leaves_what_follows() {
        let mut two = zlib_abc();
        two.extend(zlib_abc());
        two.extend_from_slice(&[0xaa, 0xbb]);
        let first = decompress_deflate_member(&two, 0, CompressionFraming::Rfc1950).unwrap();
        assert_eq!(&*first.data, b"ABC");
        assert_eq!(first.consumed_length, 14);
        let second = decompress_deflate_member(
            &two[first.consumed_length..],
            0,
            CompressionFraming::Rfc1950,
        )
        .unwrap();
        assert_eq!(&*second.data, b"ABC");
        assert_eq!(second.consumed_length, 14);
        assert_eq!(&two[28..], &[0xaa, 0xbb]);
    }

    #[test]
    fn reports_a_raw_member_through_the_byte_holding_its_last_bit() {
        // Fixed block: 3 header bits, literal 'A' (8 bits), EOB (7 bits) = 18 bits in 3 bytes.
        let mut bits: Vec<u8> = Vec::new();
        push_lsb_value(&mut bits, 1, 1);
        push_lsb_value(&mut bits, 1, 2);
        push_fixed_literal_code(&mut bits, 65);
        push_fixed_literal_code(&mut bits, 256);
        let mut stream = pack_deflate_bits(&bits);
        assert_eq!(stream.len(), 3);
        stream.extend_from_slice(&[0xff, 0xff]);
        let member = decompress_deflate_member(&stream, 0, CompressionFraming::Raw).unwrap();
        assert_eq!(&*member.data, b"A");
        assert_eq!(member.consumed_length, 3);
        let stored = decompress_deflate_member(&STORED_ABC, 0, CompressionFraming::Raw).unwrap();
        assert_eq!(stored.consumed_length, STORED_ABC.len());
    }

    #[test]
    fn refuses_exactly_what_decompress_deflate_refuses() {
        let mut corrupt = zlib_abc();
        corrupt[13] ^= 1;
        for input in [&corrupt[..], &zlib_abc()[..10], &[0x78, 0x20][..]] {
            assert!(decompress_deflate(input, 0, CompressionFraming::Rfc1950).is_none());
            assert!(decompress_deflate_member(input, 0, CompressionFraming::Rfc1950).is_none());
        }
    }
}

mod explain_deflate_decompress {
    use super::*;

    #[test]
    fn names_each_failure_category_and_none_for_a_member_that_decodes() {
        use DeflateDecodeFailureReason as Reason;
        let zlib = CompressionFraming::Rfc1950;
        let raw = CompressionFraming::Raw;
        assert_eq!(
            explain_deflate_decompress(&zlib_abc(), 0, zlib),
            Reason::None
        );
        assert_eq!(
            explain_deflate_decompress(&STORED_ABC, 0, raw),
            Reason::None
        );

        // Input that ends early, wherever it ends.
        assert_eq!(
            explain_deflate_decompress(&[0x78], 0, zlib),
            Reason::Incomplete
        );
        assert_eq!(
            explain_deflate_decompress(&zlib_abc()[..9], 0, zlib),
            Reason::Incomplete
        );
        assert_eq!(
            explain_deflate_decompress(&zlib_abc()[..12], 0, zlib),
            Reason::Incomplete
        );
        assert_eq!(
            explain_deflate_decompress(&STORED_ABC[..6], 0, raw),
            Reason::Incomplete
        );

        // Headers that are not DEFLATE (method 7; window 2^16), then a preset dictionary.
        assert_eq!(
            explain_deflate_decompress(&[0x77, 0x09, 0, 0, 0, 0], 0, zlib),
            Reason::Header
        );
        assert_eq!(
            explain_deflate_decompress(&[0x88, 0x1c, 0, 0, 0, 0], 0, zlib),
            Reason::Header
        );
        assert_eq!(
            explain_deflate_decompress(&[0x78, 0x02, 0, 0, 0, 0], 0, zlib),
            Reason::Header
        );
        assert_eq!(
            explain_deflate_decompress(&[0x78, 0x20, 0, 0, 0, 0], 0, zlib),
            Reason::Dictionary
        );

        let mut corrupt = zlib_abc();
        corrupt[13] ^= 1;
        assert_eq!(
            explain_deflate_decompress(&corrupt, 0, zlib),
            Reason::Checksum
        );
        assert_eq!(
            explain_deflate_decompress(&STORED_ABC, 2, raw),
            Reason::OutputLimit
        );
        assert_eq!(
            explain_deflate_decompress(&STORED_ABC, 3, raw),
            Reason::None
        );

        // Reserved block type 3, then an over-subscribed literal table.
        assert_eq!(
            explain_deflate_decompress(&[0x07, 0, 0], 0, raw),
            Reason::Data
        );
        let over_subscribed = create_dynamic_stream(
            &[(256, 1), (65, 2), (66, 2), (67, 2)],
            257,
            &[],
            1,
            &LITERAL_A_BODY,
        );
        assert_eq!(
            explain_deflate_decompress(&over_subscribed, 0, raw),
            Reason::Data
        );
    }

    #[test]
    fn calls_a_literal_table_without_an_end_of_block_code_data_not_truncation() {
        // Without the end-of-block check this block decodes 'A' and then runs out of input.
        let no_end = create_dynamic_stream(&[(65, 1), (66, 1)], 257, &[], 1, &[Body::Literal(65)]);
        assert_eq!(
            explain_deflate_decompress(&no_end, 0, CompressionFraming::Raw),
            DeflateDecodeFailureReason::Data
        );
    }
}

mod sdk_host_decompress_deflate {
    use super::*;

    #[test]
    fn inflates_through_the_slot_exactly_as_the_bare_function_does() {
        let slot = &SDK_HOST_DECOMPRESS_DEFLATE;
        assert_eq!(
            (slot.decompress)(
                &decode_base64(FIXTURE_LITERAL),
                0,
                CompressionFraming::Rfc1950
            ),
            Some(b"flighthq scene-formats".to_vec().into_boxed_slice())
        );
    }

    #[test]
    fn is_a_ready_made_deflate_slot_carrying_the_portable_inflater() {
        let slot = &SDK_HOST_DECOMPRESS_DEFLATE;
        let cloned = Clone::clone(&**slot);
        assert!(std::sync::Arc::ptr_eq(&slot.decompress, &cloned.decompress));
        let input = decode_base64(FIXTURE_LITERAL);
        assert_eq!(
            (cloned.decompress)(&input, 0, CompressionFraming::Rfc1950),
            decompress_deflate(&input, 0, CompressionFraming::Rfc1950),
        );
    }
}
