/* Strict C use of 2D joints through their erased handle. A factory returns the concrete joint
 * handle; an upcast returns a separately owned erased handle sharing the same joint, which add,
 * remove and invalidate take. The world matches joints by identity, so every upcast of one joint
 * names it, and the erased handle keeps the joint alive after the concrete handle is freed. */

#include <stdbool.h>
#include <stdio.h>

#include "flight_ffi.h"

static int check(int ok, const char *what) {
  if (!ok) {
    printf("flight-ffi physics2d joint handle: FAILED %s\n", what);
  }
  return ok;
}

int main(void) {
  int ok = 1;
  void *world = flight_create_physics2d_world();

  void *weld = flight_create_physics2d_weld_joint();
  void *weld_joint = flight_upcast_physics_2d_weld_joint(weld);
  ok &= check(weld != NULL && weld_joint != NULL, "weld handles");
  ok &= check(!flight_remove_physics2d_joint(world, weld_joint) &&
                  !flight_invalidate_physics2d_joint(world, weld_joint),
              "a joint outside the world is not found");

  flight_add_physics2d_joint(world, weld_joint);
  /* A second upcast of the same concrete handle names the same joint. */
  void *weld_again = flight_upcast_physics_2d_weld_joint(weld);
  ok &= check(flight_invalidate_physics2d_joint(world, weld_again),
              "every upcast of one joint names the joint the world holds");
  flight_free_physics2_djoint_ref(weld_again);
  ok &= check(flight_remove_physics2d_joint(world, weld_joint) &&
                  !flight_remove_physics2d_joint(world, weld_joint),
              "remove finds the joint once");

  /* Removal clears ownership, so the same joint is added again; then the concrete handle is freed
   * and the erased handle alone still reaches the joint the world holds. */
  flight_add_physics2d_joint(world, weld_joint);
  flight_free_physics2_dweld_joint_ref(weld);
  ok &= check(flight_invalidate_physics2d_joint(world, weld_joint),
              "the erased handle outlives the concrete handle");
  ok &= check(flight_remove_physics2d_joint(world, weld_joint), "remove after the concrete free");

  /* Each joint kind has its own upcast; the erased handle shape is shared. */
  void *distance = flight_create_physics2d_distance_joint();
  void *distance_joint = flight_upcast_physics_2d_distance_joint(distance);
  flight_add_physics2d_joint(world, distance_joint);
  ok &= check(flight_remove_physics2d_joint(world, distance_joint), "distance joint by kind");
  flight_free_physics2_djoint_ref(distance_joint);
  flight_free_physics2_ddistance_joint_ref(distance);

  ok &= check(flight_upcast_physics_2d_weld_joint(NULL) == NULL, "NULL upcast returns NULL");
  flight_free_physics2_djoint_ref(weld_joint);
  flight_free_physics2_dworld(world);

  if (ok) {
    printf("flight-ffi physics2d joint handle: ok\n");
  }
  return ok ? 0 : 1;
}
