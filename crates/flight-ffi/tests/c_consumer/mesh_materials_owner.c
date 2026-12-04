/* Strict-C ownership proof for the MeshMaterials carrier and all three concrete mesh factories. */

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>

#include "flight_ffi.h"

static int check(int ok, const char *what) {
  if (!ok) {
    printf("flight-ffi mesh materials owner: FAILED %s\n", what);
  }
  return ok;
}

int main(void) {
  int ok = 1;
  void *geometry_value = flight_create_box_mesh_geometry(2.0, 3.0, 4.0);
  ok &= check(geometry_value != NULL, "create geometry value");
  void *geometry = flight_create_mesh_geometry_ref(geometry_value);
  void *materials = flight_create_mesh_materials();
  ok &= check(geometry != NULL, "transfer geometry to shared owner");
  ok &= check(materials != NULL, "create material-list owner");

  ok &= check(flight_create_mesh_geometry_ref(NULL) == NULL,
              "geometry transfer accepts NULL");
  ok &= check(flight_create_mesh(NULL, materials) == NULL,
              "mesh refuses NULL geometry");
  ok &= check(flight_create_billboard(NULL, materials) == NULL,
              "billboard refuses NULL geometry");
  ok &= check(flight_create_instanced_mesh(NULL, materials, 1) == NULL,
              "instanced mesh refuses NULL geometry");
  ok &= check(flight_create_mesh(geometry, NULL) == NULL,
              "mesh refuses NULL materials");

  FlightNode *mesh = flight_create_mesh(geometry, materials);
  FlightNode *billboard = flight_create_billboard(geometry, materials);
  FlightNode *instances = flight_create_instanced_mesh(geometry, materials, 3);
  ok &= check(mesh != NULL, "create mesh");
  ok &= check(billboard != NULL, "create billboard");
  ok &= check(instances != NULL, "create instanced mesh");

  /* Each factory clones both defining handles, so the caller can release its owners first. */
  flight_free_mesh_geometry_ref(geometry);
  flight_free_mesh_materials(materials);

  ok &= check(flight_get_mesh_deformer(mesh) == flight_get_mesh_deformer_none(),
              "mesh remains usable after owner frees");
  ok &= check(flight_is_billboard(billboard),
              "billboard retains its mesh payload");
  ok &= check(flight_get_instanced_mesh_capacity(instances) == 3,
              "instanced mesh retains its requested capacity");

  flight_free_node(mesh);
  flight_free_node(billboard);
  flight_free_node(instances);
  flight_free_node(NULL);
  if (!ok) {
    return 1;
  }
  printf("flight-ffi mesh materials owner: ok\n");
  return 0;
}
