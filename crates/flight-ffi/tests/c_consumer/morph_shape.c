/* A PathMorph crosses C only as one shared handle. A MorphShape retains its own reference, so it
 * remains sampleable after the caller releases the original handle. Run under the sanitizers. */

#include <stdbool.h>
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
  check(morph != NULL, "compatible paths create one shared morph handle");
  flight_free_path_ref(start);
  flight_free_path_ref(end);

  FlightNode *shape = flight_create_morph_shape(morph);
  check(shape != NULL, "shared morph creates a MorphShape");
  void *appended_path = flight_append_morph_shape_path(shape, morph);
  check(appended_path != NULL, "shared morph appends a sampled path");
  check(flight_get_shape_command_count(shape) == 1, "appended path adds one shape command");
  flight_free_path_ref(appended_path);
  flight_free_path_morph_ref(morph);

  flight_set_morph_shape_progress(shape, 0.5);
  check(flight_get_morph_shape_progress(shape) == 0.5,
        "retained morph remains usable after caller release");
  void *sampled_path = flight_get_morph_shape_path(shape);
  double data[4] = {0.0, 0.0, 0.0, 0.0};
  size_t data_len = 0;
  check(flight_get_path_data(sampled_path, data, 4, &data_len), "sampled path data copies out");
  check(data_len == 4 && data[0] == 0.0 && data[1] == 0.0 && data[2] == 3.0 && data[3] == 4.0,
        "half progress interpolates path coordinates");

  flight_free_path_ref(sampled_path);
  flight_free_node(shape);
  flight_free_path_morph_ref(NULL);

  if (failures == 0) {
    printf("flight-ffi morph shape: ok\n");
  }
  return failures == 0 ? 0 : 1;
}
