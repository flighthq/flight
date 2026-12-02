/* Strict C use of 3D joints through their two handle shapes. A factory returns the concrete joint
 * handle, which the per-kind add takes; an upcast returns a separately owned erased handle sharing
 * the same joint, which remove, invalidate and break take. The world matches joints by identity,
 * so the erased handle names the joint that was added, and it keeps the joint alive after the
 * concrete handle is freed. */

#include <stdbool.h>
#include <stdio.h>

#include "flight_ffi.h"

static int check(int ok, const char *what) {
  if (!ok) {
    printf("flight-ffi physics3d joint handle: FAILED %s\n", what);
  }
  return ok;
}

int main(void) {
  int ok = 1;
  void *world = flight_create_physics_3d_world();

  void *hinge = flight_create_physics_3d_hinge_joint();
  void *hinge_joint = flight_upcast_physics_3d_hinge_joint(hinge);
  ok &= check(hinge != NULL && hinge_joint != NULL, "hinge handles");
  ok &= check(!flight_remove_physics_3d_joint(world, hinge_joint) &&
                  !flight_invalidate_physics_3d_joint(world, hinge_joint),
              "a joint outside the world is not found through its erased handle");

  flight_add_physics_3d_joint_physics_3d_hinge_joint(world, hinge);
  ok &= check(flight_invalidate_physics_3d_joint(world, hinge_joint),
              "the erased handle names the joint the concrete handle added");
  ok &= check(flight_remove_physics_3d_joint(world, hinge_joint) &&
                  !flight_remove_physics_3d_joint(world, hinge_joint),
              "remove finds the joint once");

  /* Removal clears ownership, so the same joint is added again; then the concrete handle is freed
   * and the erased handle alone still reaches the joint the world holds. */
  flight_add_physics_3d_joint_physics_3d_hinge_joint(world, hinge);
  flight_free_physics3_dhinge_joint_ref(hinge);
  ok &= check(flight_invalidate_physics_3d_joint(world, hinge_joint),
              "the erased handle outlives the concrete handle");
  /* Breaking marks the joint and queues its event; the joint stays in the world until removed. */
  flight_break_physics_3d_joint(world, hinge_joint);
  flight_break_physics_3d_joint(world, hinge_joint);
  ok &= check(flight_remove_physics_3d_joint(world, hinge_joint),
              "a broken joint stays in the world until removed");

  /* Each joint kind has its own add; the erased handle shape is shared. */
  void *slider = flight_create_physics_3d_slider_joint();
  void *slider_joint = flight_upcast_physics_3d_slider_joint(slider);
  flight_add_physics_3d_joint_physics_3d_slider_joint(world, slider);
  ok &= check(flight_remove_physics_3d_joint(world, slider_joint), "slider joint by kind");
  flight_free_physics3_djoint_ref(slider_joint);
  flight_free_physics3_dslider_joint_ref(slider);

  ok &= check(flight_upcast_physics_3d_hinge_joint(NULL) == NULL, "NULL upcast returns NULL");
  flight_free_physics3_djoint_ref(hinge_joint);
  flight_free_physics3_dworld(world);

  if (ok) {
    printf("flight-ffi physics3d joint handle: ok\n");
  }
  return ok ? 0 : 1;
}
