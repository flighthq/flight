/* TransformInherit2D as C sees it today: only through the TRANSFORM_MODE_2D preset table, whose
 * five named entries lend process-lived, distinct, stable values. C has no field accessors for a
 * TransformInherit2D, no Bone2D.transform_mode accessor and no accessor for an imported
 * skeleton, so it cannot yet apply a mode to a bone; this pins the representation that exists. */

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "flight_ffi.h"

static int failures = 0;

static void check(bool ok, const char *what) {
  if (!ok) {
    printf("flight-ffi transform inherit 2d: FAILED %s\n", what);
    failures += 1;
  }
}

int main(void) {
  static const char *const names[] = {"Normal", "OnlyTranslation", "NoRotationOrReflection",
                                      "NoScale", "NoScaleOrReflection"};
  check(flight_get_transform_mode_2d_len() == 5, "the preset table has five modes");
  void *values[5] = {0};
  for (size_t i = 0; i < 5; i += 1) {
    char *key = flight_get_transform_mode_2d_key_at(i);
    check(key != NULL && strcmp(key, names[i]) == 0, "the presets keep their Spine names in order");
    flight_free_string(key);
    values[i] = flight_get_transform_mode_2d_value_at(i);
    check(values[i] != NULL, "each preset lends a value");
    check(flight_get_transform_mode_2d_value_at(i) == values[i], "a preset's value is stable");
    for (size_t j = 0; j < i; j += 1) {
      check(values[j] != values[i], "each preset lends its own value");
    }
  }
  check(flight_get_transform_mode_2d_key_at(5) == NULL &&
            flight_get_transform_mode_2d_value_at(5) == NULL,
        "an index past the table reads nothing");
  if (failures != 0) {
    return 1;
  }
  printf("flight-ffi transform inherit 2d: ok\n");
  return 0;
}
