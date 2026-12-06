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

typedef struct CallbackState {
  int calls;
  int releases;
  int32_t last_index;
  double matrix_value_sum;
} CallbackState;

static void visit_instance(void *context, int32_t index, void *matrix) {
  CallbackState *state = (CallbackState *)context;
  state->calls += matrix != NULL;
  state->last_index = index;
  state->matrix_value_sum += flight_get_matrix4_element(matrix, 2, 3);
}

static double sample_clock(void *context) {
  CallbackState *state = (CallbackState *)context;
  state->calls += 1;
  return 12.5;
}

static void release_callback(void *context) {
  CallbackState *state = (CallbackState *)context;
  state->releases += 1;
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
  FlightNode *plain_node3d = flight_create_node3d("plain-node3d");
  ok &= check(mesh != NULL, "create mesh");
  ok &= check(billboard != NULL, "create billboard");
  ok &= check(instances != NULL, "create instanced mesh");
  ok &= check(plain_node3d != NULL, "create plain Node3D");

  /* Each factory clones both defining handles, so the caller can release its owners first. */
  flight_free_mesh_geometry_ref(geometry);
  flight_free_mesh_materials(materials);

  ok &= check(flight_get_mesh_deformer(mesh) == flight_get_mesh_deformer_none(),
              "mesh remains usable after owner frees");
  ok &= check(flight_is_billboard(billboard),
              "billboard retains its mesh payload");
  ok &= check(flight_get_instanced_mesh_capacity(instances) == 3,
              "instanced mesh retains its requested capacity");
  ok &= check(flight_is_mesh(mesh), "mesh is recognized through FlightNode");
  ok &= check(!flight_is_instanced_mesh(mesh),
              "mesh is not an instanced mesh");
  ok &= check(flight_is_mesh(instances) && flight_is_instanced_mesh(instances),
              "instanced mesh satisfies both node predicates");
  ok &= check(!flight_is_mesh(plain_node3d) &&
                  !flight_is_instanced_mesh(plain_node3d),
              "plain Node3D is refused by both mesh predicates");

  CallbackState refused = {0, 0, -1, 0.0};
  flight_iterate_instanced_mesh_instances(plain_node3d, visit_instance,
                                          &refused, release_callback);
  ok &= check(refused.calls == 0 && refused.releases == 0,
              "wrong-kind iteration leaves callback context caller-owned");

  void *first_matrix = flight_create_matrix4();
  void *second_matrix = flight_create_matrix4();
  flight_set_matrix4_element(first_matrix, 2, 3, 11.0);
  flight_set_matrix4_element(second_matrix, 2, 3, 22.0);
  ok &= check(flight_append_instanced_mesh_instance(instances, first_matrix) == 0,
              "append first instance");
  ok &= check(flight_append_instanced_mesh_instance(instances, second_matrix) == 1,
              "append second instance");
  flight_free_matrix4(first_matrix);
  flight_free_matrix4(second_matrix);

  CallbackState visitor = {0, 0, -1, 0.0};
  flight_iterate_instanced_mesh_instances(instances, visit_instance, &visitor,
                                          release_callback);
  ok &= check(visitor.calls == 2 && visitor.last_index == 1 &&
                  visitor.matrix_value_sum == 33.0,
              "visitor reads both live borrowed matrices in index order");
  ok &= check(visitor.releases == 1,
              "visitor releases its retained context after iteration");

  void *appearance = flight_create_scene3d_appearance_state();
  ok &= check(appearance != NULL, "create appearance state");
  FlightNode *added_instance = flight_add_node_child(mesh, instances);
  ok &= check(added_instance != NULL &&
                  flight_node_equals(added_instance, instances),
              "attach the instanced mesh under a real Node3D parent");
  flight_free_node(added_instance);
  ok &= check(flight_set_node3d_alpha(mesh, 0.5f) &&
                  flight_set_node3d_alpha(instances, 0.25f),
              "set parent and child Node3D alpha");
  ok &= check(flight_get_node3d_world_alpha(mesh, appearance) == 0.5f &&
                  flight_get_node3d_world_alpha(instances, appearance) == 0.125f,
              "appearance state multiplies alpha through the Node3D parent chain");
  flight_free_scene3d_appearance_state(appearance);

  void *guard = flight_create_scene3d_guard_state();
  void *log = flight_create_log_state();
  CallbackState clock = {0, 0, -1, 0.0};
  flight_enable_scene3d_guards(guard, log, sample_clock, &clock, release_callback);
  ok &= check(flight_are_scene3d_guards_enabled(guard), "enable Scene3D guards");
  ok &= check(clock.releases == 0, "guard retains clock context while enabled");
  flight_disable_scene3d_guards(guard);
  ok &= check(clock.releases == 1, "disabling guards releases clock context once");
  flight_free_scene3_dguard_state_ref(guard);
  flight_free_log_state_ref(log);

  flight_free_node(mesh);
  flight_free_node(billboard);
  flight_free_node(instances);
  flight_free_node(plain_node3d);
  flight_free_node(NULL);
  if (!ok) {
    return 1;
  }
  printf("flight-ffi mesh materials owner: ok\n");
  return 0;
}
