/* Scale9Shape grid inputs and field snapshots are caller-owned values. Constructors and setters
 * retain copies, getters return independent copies, and wrong node kinds are refused. */

#include <stdbool.h>
#include <stddef.h>
#include <stdio.h>

#include "flight_ffi.h"

static int failures = 0;

static void check(bool ok, const char *what) {
  if (!ok) {
    printf("flight-ffi scale9 shape grid: FAILED %s\n", what);
    failures += 1;
  }
}

int main(void) {
  void *grid = flight_create_shape_scale_9_grid();
  flight_set_shape_scale9_grid_x(grid, 10.0);
  flight_set_shape_scale9_grid_y(grid, 20.0);
  flight_set_shape_scale9_grid_width(grid, 30.0);
  flight_set_shape_scale9_grid_height(grid, 40.0);

  FlightNode *shape = flight_create_scale9_shape(grid);
  check(shape != NULL, "constructor accepts the owned grid carrier");
  flight_free_shape_scale9_grid(grid);

  grid = flight_get_scale9_shape_scale9_grid(shape);
  check(grid != NULL, "getter returns an owned grid copy");
  check(flight_get_shape_scale9_grid_x(grid) == 10.0 &&
            flight_get_shape_scale9_grid_y(grid) == 20.0 &&
            flight_get_shape_scale9_grid_width(grid) == 30.0 &&
            flight_get_shape_scale9_grid_height(grid) == 40.0,
        "constructor retains all grid values");

  flight_set_shape_scale9_grid_width(grid, 90.0);
  flight_set_shape_scale9_grid_height(grid, 100.0);
  check(flight_set_scale9_shape_scale9_grid(shape, grid), "setter copies the updated grid");
  flight_free_shape_scale9_grid(grid);

  grid = flight_get_scale9_shape_scale9_grid(shape);
  flight_free_node(shape);
  check(flight_get_shape_scale9_grid_width(grid) == 90.0 &&
            flight_get_shape_scale9_grid_height(grid) == 100.0,
        "grid snapshot survives its node");

  FlightNode *wrong_kind = flight_create_shape();
  check(flight_get_scale9_shape_scale9_grid(wrong_kind) == NULL,
        "getter refuses another node kind");
  check(!flight_set_scale9_shape_scale9_grid(wrong_kind, grid),
        "setter refuses another node kind");
  flight_free_node(wrong_kind);

  flight_free_shape_scale9_grid(grid);
  flight_free_shape_scale9_grid(NULL);

  if (failures == 0) {
    printf("flight-ffi scale9 shape grid: ok\n");
  }
  return failures == 0 ? 0 : 1;
}
