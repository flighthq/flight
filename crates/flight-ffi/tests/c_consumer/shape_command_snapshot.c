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
  FlightNode *stroke = flight_create_shape();
  flight_append_shape_line_style(stroke, 3.0, 0xff000080u, NULL);
  flight_append_shape_end_stroke(stroke);
  check(flight_get_shape_command_count(stroke) == 2, "explicit stroke boundary");
  flight_free_node(stroke);
  flight_append_shape_begin_fill(source, 0xff8040bfu);
  flight_append_shape_rectangle(source, 1.0, 2.0, 30.0, 40.0);
  flight_append_shape_end_fill(source);
  check(flight_get_shape_command_count(source) == 3, "source has three drawing commands");

  void *commands = flight_get_shape_commands(source);
  check(commands != NULL, "shape returns an owned command snapshot");
  check(flight_vec_shape_command_token_len(commands) == 11, "snapshot contains opaque tokens");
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

  /* A C caller rewrites a gradient matrix: read the stream, replace its Matrix token with a new one,
     copy every other token through, and write the stream back. */
  FlightNode *gradient = flight_create_shape();
  const uint32_t colors[2] = {0xff0000ffu, 0x0000ffffu};
  const double ratios[2] = {0.0, 255.0};
  void *identity = flight_create_matrix(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
  flight_append_shape_begin_gradient_fill(gradient, 0u, (void *)colors, 2, (void *)ratios, 2,
                                          identity, 0, 0, 0.0);
  flight_free_matrix(identity);
  void *stream = flight_get_shape_commands(gradient);
  void *rewritten = flight_vec_shape_command_token_create();
  void *moved = flight_create_matrix(2.0, 0.0, 0.0, 2.0, 5.0, 0.0);
  void *moved_token = flight_create_shape_command_token_from_matrix(moved);
  flight_free_matrix(moved);
  size_t replaced = 0;
  for (size_t index = 0; index < flight_vec_shape_command_token_len(stream); index++) {
    void *token = (void *)flight_vec_shape_command_token_get(stream, index);
    bool is_matrix = flight_get_shape_command_token_variant(token) == 1;
    check(flight_vec_shape_command_token_push(rewritten, is_matrix ? moved_token : token), "push copies a token");
    replaced += is_matrix ? 1u : 0u;
  }
  check(replaced == 1, "the gradient fill carries one matrix token");
  check(!flight_vec_shape_command_token_push(rewritten, NULL), "push refuses NULL");
  check(flight_set_shape_commands(gradient, rewritten), "the rewritten stream is accepted");
  flight_free_shape_command_token(moved_token);
  flight_vec_shape_command_token_free(rewritten);
  flight_vec_shape_command_token_free(stream);
  stream = flight_get_shape_commands(gradient);
  double moved_tx = 0.0;
  for (size_t index = 0; index < flight_vec_shape_command_token_len(stream); index++) {
    void *matrix = flight_get_shape_command_token_matrix((void *)flight_vec_shape_command_token_get(stream, index));
    if (matrix != NULL) {
      moved_tx = flight_get_matrix_tx(matrix);
      flight_free_matrix(matrix);
    }
  }
  check(moved_tx == 5.0, "the shape reads back the rewritten gradient matrix");
  flight_vec_shape_command_token_free(stream);
  flight_free_node(gradient);

  if (failures == 0) {
    printf("flight-ffi shape command snapshot: ok\n");
  }
  return failures == 0 ? 0 : 1;
}
