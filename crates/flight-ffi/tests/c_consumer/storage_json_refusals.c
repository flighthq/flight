/* The JSON preference calls refuse a missing preferences capability before they touch any other
 * argument: each returns 0, writes neither out pointer, and leaves the caller's borrowed JSON value
 * owned by the caller. A build without a preferences host reaches exactly this refusal. */

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "flight_ffi.h"

static int failures = 0;

static void check(bool ok, const char *what) {
  if (!ok) {
    printf("flight-ffi storage json refusals: FAILED %s\n", what);
    failures += 1;
  }
}

int main(void) {
  void *value = flight_create_json_value("{\"answer\":42}");
  check(value != NULL, "a borrowed JSON value is created");
  void *sentinel = (void *)&failures;
  void *out = sentinel;
  uint32_t reason = UINT32_MAX;

  check(flight_get_storage_json(NULL, "key", &out, &reason) == 0, "a read without preferences refuses");
  check(out == sentinel && reason == UINT32_MAX, "a refused read writes no out pointer");
  check(flight_get_storage_json(NULL, "key", NULL, NULL) == 0, "a read with no out pointers refuses");

  check(flight_get_storage_json_or(NULL, "key", value, &out, &reason) == 0,
        "a fallback read without preferences refuses");
  check(out == sentinel && reason == UINT32_MAX, "a refused fallback read writes no out pointer");
  check(flight_get_storage_json_or(NULL, NULL, NULL, NULL, NULL) == 0,
        "a fallback read with every argument NULL refuses");

  check(flight_set_storage_json(NULL, "key", value, NULL, &reason) == 0,
        "a write without preferences refuses");
  check(reason == UINT32_MAX, "a refused write writes no reason");
  check(flight_set_storage_json(NULL, NULL, NULL, NULL, NULL) == 0,
        "a write with every argument NULL refuses");

  /* The borrowed fallback and written value stay the caller's: they still read back intact. */
  char *text = flight_get_json_value_text(value);
  check(text != NULL && strcmp(text, "{\"answer\":42}") == 0, "the borrowed value is untouched");
  flight_free_string(text);
  flight_free_json_value(value);

  if (failures != 0) {
    return 1;
  }
  printf("flight-ffi storage json refusals: ok\n");
  return 0;
}
