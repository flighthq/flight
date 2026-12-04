/* Strict C use of the node-trait dispatch: each public function generic over one `T: ShapeNode`
 * crosses once, takes any FlightNode and runs on the node's concrete shape type. A packed path
 * appends with an explicit or a default winding. A node of another kind and NULL are refused
 * without writing, and copying a shape's commands onto itself is refused rather than locking the
 * node for writing while it is read. */

#include <stdbool.h>
#include <stdio.h>

#include "flight_ffi.h"

static int check(int ok, const char *what) {
  if (!ok) {
    printf("flight-ffi shape node dispatch: FAILED %s\n", what);
  }
  return ok;
}

int main(void) {
  int ok = 1;
  FlightNode *shape = flight_create_shape();
  FlightNode *copy = flight_create_shape();
  FlightNode *other = flight_create_display_object();
  ok &= check(shape != NULL && copy != NULL && other != NULL, "nodes");
  ok &= check(flight_get_shape_command_count(shape) == 0, "a new shape has no commands");

  /* Appends dispatch to the Shape implementer and grow its command stream. */
  flight_append_shape_begin_fill(shape, 0x3366ccffu, 1.0);
  size_t filled = flight_get_shape_command_count(shape);
  ok &= check(filled > 0, "begin fill appends");
  flight_append_shape_move_to(shape, 0.0, 0.0);
  flight_append_shape_line_to(shape, 8.0, 0.0);
  flight_append_shape_rectangle(shape, 1.0, 1.0, 4.0, 4.0);
  flight_append_shape_circle(shape, 4.0, 4.0, 2.0);
  flight_append_shape_end_fill(shape);
  size_t drawn = flight_get_shape_command_count(shape);
  ok &= check(drawn > filled, "path and primitive appends");

  /* A packed path appends one command with an explicit winding or, at -1, the default. */
  unsigned char commands[2] = {1, 2};
  double path_data[4] = {0.0, 0.0, 4.0, 4.0};
  flight_append_shape_path(shape, commands, 2, path_data, 4, 0);
  ok &= check(flight_get_shape_command_count(shape) > drawn, "a packed path appends");
  size_t pathed = flight_get_shape_command_count(shape);
  flight_append_shape_path(shape, commands, 2, path_data, 4, -1);
  ok &= check(flight_get_shape_command_count(shape) > pathed, "a default winding path appends");
  flight_append_shape_path(other, commands, 2, path_data, 4, -1);
  drawn = flight_get_shape_command_count(shape);

  /* Another node kind and NULL are refused without writing. */
  flight_append_shape_line_to(other, 1.0, 1.0);
  flight_append_shape_rectangle(NULL, 0.0, 0.0, 1.0, 1.0);
  flight_clear_shape_commands(other);
  ok &= check(flight_get_shape_command_count(other) == 0, "a display object takes no commands");
  ok &= check(flight_get_shape_command_count(shape) == drawn, "refused calls leave the shape");

  /* Copy reads any node as its source; the same node as out is refused. */
  flight_copy_shape_commands(copy, shape);
  ok &= check(flight_get_shape_command_count(copy) == drawn, "copy matches the source");
  flight_copy_shape_commands(shape, shape);
  ok &= check(flight_get_shape_command_count(shape) == drawn, "an aliased copy is refused");
  flight_copy_shape_commands(copy, NULL);
  flight_copy_shape_commands(NULL, shape);
  ok &= check(flight_get_shape_command_count(copy) == drawn, "NULL copies are refused");
  flight_copy_shape_commands(copy, other);
  ok &= check(flight_get_shape_command_count(copy) == 0, "copying a shapeless node clears out");

  flight_clear_shape_commands(shape);
  ok &= check(flight_get_shape_command_count(shape) == 0, "clear empties the shape");

  flight_free_node(other);
  flight_free_node(copy);
  flight_free_node(shape);
  if (ok) {
    printf("flight-ffi shape node dispatch: ok\n");
  }
  return ok ? 0 : 1;
}
