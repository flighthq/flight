/* createSkeleton2D from C: bones authored field by field, copied into a caller-owned bone list
 * that flight_create_skeleton_2d takes, and an authored rig whose names, parent links and local
 * transforms drive its world matrices. Bones are copied in, so a later edit to the caller's bone
 * does not reach the rig; a clone outlives its source; and a list whose child precedes its parent
 * is reported by validation. The sanitizers check every list, bone, skeleton and matrix release. */

#include <math.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "flight_ffi.h"

static int failures = 0;

static void check(bool ok, const char *what) {
  if (!ok) {
    printf("flight-ffi skeleton2d authored: FAILED %s\n", what);
    failures += 1;
  }
}

static bool near(double actual, double expected) {
  return fabs(actual - expected) < 1e-9;
}

static void *author_bone(const char *name, int32_t parent, double x, double y, double rotation) {
  void *bone = flight_create_bone_2d();
  flight_set_bone2_d_name(bone, name);
  flight_set_bone2_d_parent_index(bone, parent);
  flight_set_bone2_d_x(bone, x);
  flight_set_bone2_d_y(bone, y);
  flight_set_bone2_d_rotation(bone, rotation);
  flight_set_bone2_d_length(bone, 5.0);
  return bone;
}

static bool world_is(void *skeleton, int32_t index, double a, double b, double tx, double ty) {
  void *matrix = flight_create_matrix(0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
  bool ok = flight_get_skeleton_2d_bone_world_matrix(matrix, skeleton, index) &&
            near(flight_get_matrix_a(matrix), a) && near(flight_get_matrix_b(matrix), b) &&
            near(flight_get_matrix_tx(matrix), tx) && near(flight_get_matrix_ty(matrix), ty);
  flight_free_matrix(matrix);
  return ok;
}

int main(void) {
  /* A root at (10, 20) turned 90 degrees, and an arm 5 units along the root's x axis. */
  void *root = author_bone("root", -1, 10.0, 20.0, 90.0);
  void *arm = author_bone("arm", 0, 5.0, 0.0, 0.0);
  void *bones = flight_create_bone_2d_list();
  check(bones != NULL && flight_get_bone_2d_list_length(bones) == 0, "a bone list starts empty");
  check(flight_push_bone_2d_list(bones, root) && flight_push_bone_2d_list(bones, arm),
        "authored bones append to the list");
  check(!flight_push_bone_2d_list(bones, NULL) && !flight_push_bone_2d_list(NULL, root),
        "a NULL bone or list is refused");
  check(flight_get_bone_2d_list_length(bones) == 2, "the list holds the two bones");

  /* The list holds copies: editing the caller's root afterwards does not reach the rig. */
  flight_set_bone2_d_x(root, 999.0);
  void *skeleton = flight_create_skeleton_2d(bones);
  check(skeleton != NULL, "a skeleton takes the bone list");
  check(flight_create_skeleton_2d(NULL) == NULL, "a NULL bone list makes no skeleton");
  check(flight_get_skeleton_2d_bone_index_by_name(skeleton, "root") == 0 &&
            flight_get_skeleton_2d_bone_index_by_name(skeleton, "arm") == 1 &&
            flight_get_skeleton_2d_bone_index_by_name(skeleton, "missing") == -1,
        "bones are found by their authored names");
  char *invalid = flight_validate_skeleton_2d(skeleton);
  check(invalid == NULL, "an authored parent-first rig validates");
  flight_free_string(invalid);

  flight_compute_skeleton_2d_world_transforms(skeleton);
  check(world_is(skeleton, 0, 0.0, 1.0, 10.0, 20.0), "the root's world matrix is its own pose");
  check(world_is(skeleton, 1, 0.0, 1.0, 10.0, 25.0),
        "the arm inherits the root's turn and translation");
  void *out_of_range = flight_create_matrix(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
  check(!flight_get_skeleton_2d_bone_world_matrix(out_of_range, skeleton, 2) &&
            !flight_get_skeleton_2d_bone_world_matrix(out_of_range, skeleton, -1),
        "a bone index outside the rig is refused");
  flight_free_matrix(out_of_range);

  /* A clone equals its source and outlives it. */
  void *copy = flight_clone_skeleton_2d(skeleton);
  check(copy != NULL && flight_equals_skeleton_2d(copy, skeleton), "a clone equals its source");
  flight_dispose_skeleton_2d(skeleton);
  check(flight_get_skeleton_2d_bone_index_by_name(skeleton, "root") == -1,
        "a disposed skeleton has no bones");
  check(!flight_equals_skeleton_2d(copy, skeleton), "the clone keeps its bones");
  flight_free_skeleton_2d(skeleton);
  check(flight_get_skeleton_2d_bone_index_by_name(copy, "arm") == 1,
        "the clone outlives its freed source");
  flight_free_skeleton_2d(copy);

  /* A child listed before its parent is reported by validation. */
  void *backwards = flight_create_bone_2d_list();
  void *orphan = author_bone("orphan", 1, 0.0, 0.0, 0.0);
  check(flight_push_bone_2d_list(backwards, orphan) && flight_push_bone_2d_list(backwards, arm),
        "bones append in any order");
  void *unordered = flight_create_skeleton_2d(backwards);
  char *reason = flight_validate_skeleton_2d(unordered);
  check(reason != NULL, "a child before its parent fails validation");
  flight_free_string(reason);
  flight_free_skeleton_2d(unordered);

  /* An unconsumed list is released by its own free. */
  void *unused = flight_create_bone_2d_list();
  check(flight_push_bone_2d_list(unused, root), "an unused list holds a bone");
  flight_free_bone_2d_list(unused);
  flight_free_bone_2d_list(NULL);

  flight_free_bone_2d(orphan);
  flight_free_bone_2d(arm);
  flight_free_bone_2d(root);
  if (failures != 0) {
    return 1;
  }
  printf("flight-ffi skeleton2d authored: ok\n");
  return 0;
}
