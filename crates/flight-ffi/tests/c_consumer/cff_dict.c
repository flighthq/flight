/* A CFF DICT parsed into an owned typed result. C enumerates sorted operator keys, reads each
 * operand vector by copying f32 values, observes refusal without output writes, and frees the map.
 * Run under the sanitizers so any result-lifetime or bounds error fails the proof. */

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>

#include "flight_ffi.h"

static int failures = 0;

static void check(bool ok, const char *what) {
  if (!ok) {
    printf("flight-ffi CFF dict: FAILED %s\n", what);
    failures += 1;
  }
}

int main(void) {
  uint8_t bytes[5] = {140, 17, 141, 142, 18};
  void *dict = flight_read_cff_dict(bytes, 5, 0, 5);
  check(dict != NULL, "valid DICT parses");
  check(flight_read_cff_dict_result_len(dict) == 2, "two operators parsed");

  size_t first_key = 0;
  size_t second_key = 0;
  check(flight_read_cff_dict_result_get_key(dict, 0, &first_key), "first key exists");
  check(flight_read_cff_dict_result_get_key(dict, 1, &second_key), "second key exists");
  check(first_key == 17 && second_key == 18, "keys enumerate in sorted order");
  check(flight_read_cff_dict_result_get_len(dict, 17) == 1, "operator 17 has one operand");
  check(flight_read_cff_dict_result_get_len(dict, 18) == 2, "operator 18 has two operands");

  float value = -1.0f;
  check(flight_read_cff_dict_result_get(dict, 17, 0, &value) && value == 1.0f,
        "operator 17 operand");
  check(flight_read_cff_dict_result_get(dict, 18, 0, &value) && value == 2.0f,
        "operator 18 first operand");
  check(flight_read_cff_dict_result_get(dict, 18, 1, &value) && value == 3.0f,
        "operator 18 second operand");

  value = 99.0f;
  check(!flight_read_cff_dict_result_get(dict, 18, 2, &value) && value == 99.0f,
        "out-of-range read leaves output untouched");
  check(!flight_read_cff_dict_result_get(dict, 999, 0, &value) && value == 99.0f,
        "missing key leaves output untouched");
  check(!flight_read_cff_dict_result_get(dict, 17, 0, NULL), "NULL output is refused");
  flight_read_cff_dict_result_free(dict);

  uint8_t malformed[2] = {139, 12};
  check(flight_read_cff_dict(malformed, 2, 0, 2) == NULL, "malformed DICT returns NULL");
  flight_read_cff_dict_result_free(NULL);

  if (failures == 0) {
    printf("flight-ffi CFF dict: ok\n");
  }
  return failures == 0 ? 0 : 1;
}
