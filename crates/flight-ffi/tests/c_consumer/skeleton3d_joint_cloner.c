/* Strict C use of the Skeleton3D joint cloner callback. C builds a skeleton on the joint list it
 * owns and clones it through a callback that returns a new node per joint; a skeleton without
 * joints clones without calling the callback, and a NULL callback or skeleton is refused. The
 * joint-by-joint behaviour, refusal of a NULL or non-3D clone and reparenting, is proved by the
 * flight-ffi runtime test, since C has no way yet to add joints to the list it owns. */

#include <stddef.h>
#include <stdio.h>

#include "flight_ffi.h"

static int check(int ok, const char *what) {
  if (!ok) {
    printf("flight-ffi skeleton3d joint cloner: FAILED %s\n", what);
  }
  return ok;
}

static FlightNode *clone_joint(void *context, const FlightNode *source, size_t index) {
  (void)source;
  (void)index;
  unsigned *calls = context;
  *calls += 1;
  return flight_create_particle_emitter_3d();
}

int main(void) {
  int ok = 1;
  void *joints = flight_create_empty_skeleton3d_joint_list();
  void *guards = flight_create_skeleton3d_guard_state();
  void *skeleton = flight_create_skeleton3d(joints, NULL, guards);
  ok &= check(joints != NULL && guards != NULL && skeleton != NULL, "an empty skeleton");

  unsigned calls = 0;
  void *cloned = flight_clone_skeleton3d_joint_hierarchy(skeleton, clone_joint, &calls);
  ok &= check(cloned != NULL && calls == 0, "a skeleton without joints clones without the callback");
  ok &= check(flight_clone_skeleton3d_joint_hierarchy(skeleton, NULL, &calls) == NULL,
              "a NULL callback is refused");
  ok &= check(flight_clone_skeleton3d_joint_hierarchy(NULL, clone_joint, &calls) == NULL && calls == 0,
              "a NULL skeleton is refused without calling back");

  flight_free_skeleton3_d(cloned);
  flight_free_skeleton3_d(skeleton);
  flight_free_skeleton3_dguard_state_ref(guards);
  flight_free_node3_dref_vec_ref(joints);
  if (ok) {
    printf("flight-ffi skeleton3d joint cloner: ok\n");
  }
  return ok ? 0 : 1;
}
