#include <assert.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdio.h>
#include <string.h>

#include "flight_ffi.h"

int main(void) {
  /* moveTo followed by the custom command from the Rust and TS fixtures. */
  double data[] = {13, 3, 2, 2, 2, 3, 2, 0, 1, 2, 3, 4, 5, 6,
                   6, 'm', 'o', 'v', 'e', 'T', 'o', 2, 10, 20,
                   1, 'x', 7, 1, -2.5, 1, 128640, 2, 1, 3, 1, 2, 3, 4, 5, 6, 0};
  enum { slots = sizeof data / sizeof data[0] };
  double out[slots] = {42};
  void *texture = flight_create_texture(NULL);
  const void *textures[] = {texture};
  void *list = flight_vec_shape_command_token_create();
  assert(flight_read_shape_command_buffer(list, data, slots, textures, 1));
  assert(flight_vec_shape_command_token_len(list) == 13);
  double x = 0;
  assert(flight_get_shape_command_token_number(flight_vec_shape_command_token_get(list, 2), &x));
  assert(x == 10);
  assert(!flight_read_shape_command_buffer(list, data, slots - 1, textures, 1));
  assert(!flight_read_shape_command_buffer(list, data, slots, NULL, 0));
  assert(flight_write_shape_command_buffer(NULL, 0, list, textures, 1) == slots);
  assert(flight_write_shape_command_buffer(out, slots - 1, list, textures, 1) == slots);
  assert(flight_write_shape_command_buffer(out, slots, list, NULL, 0) == 0);
  assert(out[0] == 42);

  FlightNode *shape = flight_create_shape();
  assert(flight_set_shape_commands(shape, list));
  flight_vec_shape_command_token_free(list);
  void *copy = flight_get_shape_commands(shape);
  assert(flight_write_shape_command_buffer(out, slots, copy, textures, 1) == slots);
  assert(memcmp(data, out, sizeof data) == 0);
  flight_vec_shape_command_token_free(copy);
  flight_free_node(shape);
  flight_free_texture_ref(texture);
  puts("flight-ffi shape command buffer: ok");
  return 0;
}
