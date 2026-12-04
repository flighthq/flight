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
} CallbackState;

static void visit_instance(void *context, int32_t index, void *matrix) {
  CallbackState *state = (CallbackState *)context;
  state->calls += matrix != NULL;
  state->last_index = index;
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

  flight_set_instanced_mesh_instance_count(instances, 1);
  CallbackState visitor = {0, 0, -1};
  flight_iterate_instanced_mesh_instances(instances, visit_instance, &visitor,
                                          release_callback);
  ok &= check(visitor.calls == 1 && visitor.last_index == 0,
              "visitor sees the live instance and borrowed matrix");
  ok &= check(visitor.releases == 1,
              "visitor releases its retained context after iteration");

  void *appearance = flight_create_scene3d_appearance_state();
  ok &= check(appearance != NULL, "create appearance state");
  ok &= check(flight_set_node3d_alpha(instances, 0.25f), "set Node3D alpha");
  ok &= check(flight_get_node3d_world_alpha(instances, appearance) == 0.25f,
              "appearance state evaluates world alpha");
  flight_free_scene3d_appearance_state(appearance);

  void *guard = flight_create_scene3d_guard_state();
  void *log = flight_create_log_state();
  CallbackState clock = {0, 0, -1};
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
  flight_free_node(NULL);
  if (!ok) {
    return 1;
  }
  printf("flight-ffi mesh materials owner: ok\n");
  return 0;
}
