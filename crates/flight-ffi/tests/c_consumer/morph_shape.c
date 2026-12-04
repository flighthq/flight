/* A PathMorph crosses C only as one shared handle. A MorphShape retains its own reference, so it
 * remains sampleable after the caller releases the original handle. Run under the sanitizers. */

#include <stdbool.h>
#include <math.h>
#include <stddef.h>
#include <stdio.h>

#include "flight_ffi.h"

static int failures = 0;

static void check(bool ok, const char *what) {
  if (!ok) {
    printf("flight-ffi morph shape: FAILED %s\n", what);
    failures += 1;
  }
}

static bool close_enough(double actual, double expected) {
  return fabs(actual - expected) < 1e-12;
}

int main(void) {
  void *empty_morph = flight_create_empty_path_morph_ref();
  check(empty_morph != NULL, "empty shared morph seed is available");
  flight_free_path_morph_ref(empty_morph);

  void *start = flight_create_path(-1);
  void *end = flight_create_path(-1);
  flight_append_path_move_to(start, 0.0, 0.0);
  flight_append_path_line_to(start, 2.0, 2.0);
  flight_append_path_move_to(end, 0.0, 0.0);
  flight_append_path_line_to(end, 4.0, 6.0);

  void *morph = flight_create_path_morph(start, end);
  void *replacement = flight_create_path_morph(end, end);
  check(morph != NULL, "compatible paths create one shared morph handle");
  check(replacement != NULL, "the end path creates a replacement morph");
  flight_free_path_ref(start);
  flight_free_path_ref(end);

  FlightNode *shape = flight_create_morph_shape(morph);
  check(shape != NULL, "shared morph creates a MorphShape");
  void *appended_path = flight_append_morph_shape_path(shape, morph);
  check(appended_path != NULL, "shared morph appends a sampled path");
  check(flight_get_shape_command_count(shape) == 1, "appended path adds one shape command");
  FlightMorphShapePathBindings *bindings = flight_get_morph_shape_path_bindings(shape);
  check(flight_get_morph_shape_path_bindings_len(bindings) == 1, "snapshot owns the path binding");
  check(flight_set_morph_shape_path_bindings(shape, bindings), "same shape restores path bindings");
  flight_free_path_ref(appended_path);
  flight_free_path_morph_ref(morph);

  flight_set_morph_shape_progress(shape, 0.5);
  check(flight_get_morph_shape_progress(shape) == 0.5,
        "retained morph remains usable after caller release");
  void *sampled_path = flight_get_morph_shape_path(shape);
  double data[8] = {0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0};
  size_t data_len = 0;
  check(flight_get_path_data(sampled_path, data, 8, &data_len), "sampled path data copies out");
  const double expected[8] = {0.0, 0.0, 1.0, 4.0 / 3.0, 2.0, 8.0 / 3.0, 3.0, 4.0};
  bool half_sample_ok = data_len == 8;
  for (size_t i = 0; i < 8; i += 1) {
    half_sample_ok = half_sample_ok && close_enough(data[i], expected[i]);
  }
  if (!half_sample_ok) {
    printf("flight-ffi morph shape: sampled len=%zu "
           "data={%.17g,%.17g,%.17g,%.17g,%.17g,%.17g,%.17g,%.17g}\n",
           data_len, data[0], data[1], data[2], data[3], data[4], data[5], data[6], data[7]);
  }
  check(half_sample_ok, "half progress interpolates canonical cubic path coordinates");

  check(flight_set_morph_shape_morph(shape, replacement), "replaces the primary morph");
  flight_free_path_morph_ref(replacement);
  void *current_morph = flight_get_morph_shape_morph(shape);
  check(current_morph != NULL, "primary morph getter returns a retained handle");
  flight_free_path_morph_ref(current_morph);
  check(!flight_set_morph_shape_path_bindings(shape, bindings),
        "path snapshot cannot restore an obsolete primary morph");
  flight_free_morph_shape_path_bindings(bindings);
  check(flight_get_path_data(sampled_path, data, 8, &data_len) && data_len == 8 &&
            close_enough(data[6], 4.0) && close_enough(data[7], 6.0),
        "the existing path handle samples the replacement at current progress");

  flight_free_path_ref(sampled_path);
  flight_free_node(shape);
  flight_free_path_morph_ref(NULL);

  if (failures == 0) {
    printf("flight-ffi morph shape: ok\n");
  }
  return failures == 0 ? 0 : 1;
}
