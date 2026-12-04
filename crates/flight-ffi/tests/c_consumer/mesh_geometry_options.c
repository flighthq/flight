/* Mesh geometry options cross through generated field constructors: a scalar list field is a
 * borrowed pointer and count the constructor copies, and the options are consumed by the call
 * that builds the geometry. */

#include <stdbool.h>
#include <stdio.h>

#include "flight_ffi.h"

static int failures = 0;

static void check(bool ok, const char *what) {
  if (!ok) {
    printf("flight-ffi mesh geometry options: FAILED %s\n", what);
    failures += 1;
  }
}

int main(void) {
  double positions[9] = {0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0};
  void *options = flight_create_mesh_geometry_from_attributes_options(positions, 9);
  check(options != NULL, "build options from a position list");
  /* The constructor copied the list, so the caller's array may change afterwards. */
  positions[0] = 42.0;
  void *geometry = flight_create_mesh_geometry_from_attributes(options);
  check(geometry != NULL, "build a geometry from the options");
  check(flight_get_mesh_geometry_vertex_count(geometry) == 3, "three positions are three vertices");
  flight_free_mesh_geometry(geometry);

  check(flight_create_mesh_geometry_from_attributes_options(NULL, 3) == NULL,
        "a NULL list with a nonzero count is refused");
  void *empty = flight_create_mesh_geometry_from_attributes_options(NULL, 0);
  check(empty != NULL, "an empty list is allowed");
  flight_free_mesh_geometry_from_attributes_options(empty);

  if (failures != 0) {
    return 1;
  }
  printf("flight-ffi mesh geometry options: ok\n");
  return 0;
}
