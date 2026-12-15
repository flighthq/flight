/* Strict C single-member DEFLATE decoding. Two zlib members holding "ABC" are followed by two
 * stray bytes: the first decode reports the 14 bytes it occupied, the second starts there, and the
 * stray bytes are left. Each refusal is named by its failure category. */

#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "flight_ffi.h"

#define CHECK(condition)                                                                          \
  do {                                                                                            \
    if (!(condition)) {                                                                           \
      fprintf(stderr, "check failed at line %d: %s\n", __LINE__, #condition);                    \
      return 1;                                                                                   \
    }                                                                                             \
  } while (0)

static const uint8_t ZLIB_ABC[14] = {0x78, 0x01, 0x01, 0x03, 0x00, 0xfc, 0xff,
                                     0x41, 0x42, 0x43, 0x01, 0x8d, 0x00, 0xc7};

static int check_member(const uint8_t *input, size_t len, uint32_t zlib) {
  void *member = flight_decompress_deflate_member((void *)input, len, 0, zlib);
  CHECK(member != NULL);
  CHECK(flight_get_deflate_decode_result_reason(member) == flight_get_deflate_decode_failure_reason_none());
  CHECK(flight_get_deflate_decode_result_consumed_length(member) == sizeof ZLIB_ABC);
  size_t data_len = 0;
  CHECK(flight_get_deflate_decode_result_data(member, NULL, 0, &data_len));
  CHECK(data_len == 3);
  uint8_t data[3] = {0};
  CHECK(flight_get_deflate_decode_result_data(member, data, sizeof data, NULL));
  CHECK(memcmp(data, "ABC", 3) == 0);
  flight_free_deflate_decode_result(member);
  return 0;
}

static int check_prefix(const uint8_t *input, size_t len, size_t limit, uint32_t reason,
                        size_t consumed) {
  uint32_t raw = flight_get_compression_framing_raw();
  void *member = flight_decode_deflate_member((void *)input, len, limit, raw);
  CHECK(member != NULL);
  CHECK(flight_get_deflate_decode_result_reason(member) == reason);
  CHECK(flight_explain_deflate_decompress((void *)input, len, limit, raw) == reason);
  CHECK(flight_get_deflate_decode_result_consumed_length(member) == consumed);
  uint8_t bytes[3] = {0, 0, 99};
  size_t size = 0;
  CHECK(flight_get_deflate_decode_result_data(member, bytes, sizeof bytes, &size));
  CHECK(size == 2 && memcmp(bytes, "AB", 2) == 0 && bytes[2] == 99);
  flight_free_deflate_decode_result(member);
  return 0;
}

int main(void) {
  uint32_t zlib = flight_get_compression_framing_rfc1950();
  uint32_t raw = flight_get_compression_framing_raw();

  const uint8_t broken[] = {0, 2, 0, 253, 255, 65, 66, 7, 99};
  CHECK(check_prefix(ZLIB_ABC + 2, 7, 0, flight_get_deflate_decode_failure_reason_incomplete(), 7) == 0);
  CHECK(check_prefix(broken, sizeof broken, 0, flight_get_deflate_decode_failure_reason_data(), 8) == 0);
  CHECK(check_prefix(ZLIB_ABC + 2, 8, 2, flight_get_deflate_decode_failure_reason_output_limit(), 7) == 0);

  uint8_t stream[30];
  memcpy(stream, ZLIB_ABC, sizeof ZLIB_ABC);
  memcpy(stream + 14, ZLIB_ABC, sizeof ZLIB_ABC);
  stream[28] = 0xaa;
  stream[29] = 0xbb;
  if (check_member(stream, sizeof stream, zlib) != 0) return 1;
  if (check_member(stream + 14, sizeof stream - 14, zlib) != 0) return 1;
  CHECK(!flight_get_deflate_decode_result_data(NULL, NULL, 0, NULL));

  CHECK(flight_explain_deflate_decompress((void *)ZLIB_ABC, sizeof ZLIB_ABC, 0, zlib) ==
        flight_get_deflate_decode_failure_reason_none());
  CHECK(flight_explain_deflate_decompress((void *)ZLIB_ABC, 12, 0, zlib) ==
        flight_get_deflate_decode_failure_reason_incomplete());
  const uint8_t not_deflate[6] = {0x77, 0x09, 0, 0, 0, 0};
  CHECK(flight_explain_deflate_decompress((void *)not_deflate, 6, 0, zlib) ==
        flight_get_deflate_decode_failure_reason_header());
  const uint8_t dictionary[6] = {0x78, 0x20, 0, 0, 0, 0};
  CHECK(flight_explain_deflate_decompress((void *)dictionary, 6, 0, zlib) ==
        flight_get_deflate_decode_failure_reason_dictionary());
  uint8_t corrupt[14];
  memcpy(corrupt, ZLIB_ABC, sizeof corrupt);
  corrupt[13] ^= 1;
  CHECK(flight_explain_deflate_decompress(corrupt, sizeof corrupt, 0, zlib) ==
        flight_get_deflate_decode_failure_reason_checksum());
  CHECK(flight_decompress_deflate_member(corrupt, sizeof corrupt, 0, zlib) == NULL);
  CHECK(flight_explain_deflate_decompress((void *)(ZLIB_ABC + 2), 8, 2, raw) ==
        flight_get_deflate_decode_failure_reason_output_limit());
  const uint8_t reserved_block[3] = {0x07, 0, 0};
  CHECK(flight_explain_deflate_decompress((void *)reserved_block, 3, 0, raw) ==
        flight_get_deflate_decode_failure_reason_data());

  puts("flight-ffi deflate member: ok");
  return 0;
}
