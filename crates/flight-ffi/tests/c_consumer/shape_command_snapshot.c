/* Shape command tokens stay opaque in C. Nodes produce tagged owned snapshots, setters clone them,
 * and existing slice consumers validate the family before reading it. Run under sanitizers. */

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>

#include "flight_ffi.h"

static int failures = 0;

static void check(bool ok, const char *what) {
  if (!ok) {
    printf("flight-ffi shape command snapshot: FAILED %s\n", what);
    failures += 1;
  }
}

int main(void) {
  FlightNode *source = flight_create_shape();
  flight_append_shape_begin_fill(source, 0xff8040ffu, 0.75);
  flight_append_shape_rectangle(source, 1.0, 2.0, 30.0, 40.0);
  flight_append_shape_end_fill(source);
  check(flight_get_shape_command_count(source) == 3, "source has three drawing commands");

  void *commands = flight_get_shape_commands(source);
  check(commands != NULL, "shape returns an owned command snapshot");
  check(flight_vec_shape_command_token_len(commands) > 0, "snapshot contains opaque tokens");
  check(flight_vec_shape_command_token_get(commands, 0) != NULL,
        "snapshot lends an opaque token");

  FlightNode *copy = flight_create_shape();
  check(flight_set_shape_commands(copy, commands), "shape accepts a cloned snapshot");
  check(flight_get_shape_command_count(copy) == 3, "cloned stream preserves commands");

  void *wrong_family = flight_vec_u8_create();
  check(!flight_set_shape_commands(copy, wrong_family), "setter refuses another list family");
  check(!flight_has_shape_fill(wrong_family), "consumer refuses another list family");
  flight_vec_u8_free(wrong_family);

  flight_free_node(source);
  flight_vec_shape_command_token_free(commands);

  commands = flight_get_shape_commands(copy);
  flight_free_node(copy);
  check(flight_has_shape_fill(commands), "snapshot survives its node and reports a fill");
  check(!flight_has_non_solid_shape_fill(commands), "solid fill remains tessellatable");

  void *regions = flight_get_shape_fill_regions(commands);
  check(regions != NULL, "snapshot produces owned fill regions");
  check(flight_get_shape_fill_regions_result_len(regions) == 1,
        "rectangle produces one fill region");
  flight_get_shape_fill_regions_result_free(regions);

  void *explanation = flight_explain_shape_tessellation(commands, -1);
  check(explanation != NULL, "snapshot produces an owned tessellation explanation");
  flight_free_shape_tessellation_explanation(explanation);

  flight_vec_shape_command_token_free(commands);
  flight_vec_shape_command_token_free(NULL);

  if (failures == 0) {
    printf("flight-ffi shape command snapshot: ok\n");
  }
  return failures == 0 ? 0 : 1;
}
