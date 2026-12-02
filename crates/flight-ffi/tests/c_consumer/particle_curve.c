/* Particle curve keyframes through tagged caller-owned Vec handles. The two handle families reject
 * one another before reading or writing, and strict C reads the generated values through record
 * accessors. Run under the sanitizers so an ownership or bounds error fails the proof. */

#include <stdbool.h>
#include <stddef.h>
#include <stdio.h>

#include "flight_ffi.h"

static int failures = 0;

static void check(bool ok, const char *what) {
  if (!ok) {
    printf("flight-ffi particle curve: FAILED %s\n", what);
    failures += 1;
  }
}

int main(void) {
  float scalar_lut[3] = {2.0f, 4.0f, 8.0f};
  void *scalar = flight_vec_curve_keyframe_create();
  check(scalar != NULL, "create scalar keyframes");
  flight_particle_curve_to_keyframes(scalar, scalar_lut, 3);
  check(flight_vec_curve_keyframe_len(scalar) == 3, "scalar conversion writes three keyframes");
  void *middle = flight_vec_curve_keyframe_get(scalar, 1);
  check(middle != NULL, "scalar middle keyframe exists");
  check(flight_get_curve_keyframe_time(middle) == 0.5f, "scalar middle time");
  check(flight_get_curve_keyframe_value(middle) == 4.0f, "scalar middle value");

  float color_lut[6] = {1.0f, 0.5f, 0.25f, 0.0f, 0.25f, 1.0f};
  void *color = flight_vec_color_keyframe_create();
  check(color != NULL, "create color keyframes");
  flight_particle_color_curve_to_keyframes(color, color_lut, 6);
  check(flight_vec_color_keyframe_len(color) == 2, "color conversion writes two keyframes");
  void *last = flight_vec_color_keyframe_get(color, 1);
  check(last != NULL, "color last keyframe exists");
  check(flight_get_color_keyframe_time(last) == 1.0f, "color last time");
  check(flight_get_color_keyframe_r(last) == 0.0f &&
            flight_get_color_keyframe_g(last) == 0.25f &&
            flight_get_color_keyframe_b(last) == 1.0f,
        "color last value");

  flight_particle_curve_to_keyframes(color, scalar_lut, 3);
  check(flight_vec_color_keyframe_len(color) == 2, "scalar consumer refuses color handle");
  check(flight_vec_curve_keyframe_len(color) == 0, "scalar accessors refuse color handle");

  flight_vec_curve_keyframe_free(color);
  check(flight_vec_color_keyframe_len(color) == 2, "wrong-family free leaves color handle alive");
  flight_vec_color_keyframe_free(color);
  flight_vec_curve_keyframe_free(scalar);

  if (failures == 0) {
    printf("flight-ffi particle curve: ok\n");
  }
  return failures == 0 ? 0 : 1;
}
