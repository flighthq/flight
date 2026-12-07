/* A Spine JSON import from C yields a rig whose bones keep their authored inheritance modes. The
 * import lends its skeleton for reading and for writing; world transforms computed through the
 * writable lend show the "onlyTranslation" bone placed but neither turned nor scaled by its turned,
 * scaled parent, while its default (Normal) sibling inherits everything. A clone of the lent rig
 * outlives the import. */

#include <math.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>

#include "flight_ffi.h"

static int failures = 0;

static void check(bool ok, const char *what) {
  if (!ok) {
    printf("flight-ffi spine import rig: FAILED %s\n", what);
    failures += 1;
  }
}

static bool near(double actual, double expected) {
  return fabs(actual - expected) < 1e-9;
}

static const char SPINE[] =
    "{\"skeleton\":{},\"bones\":["
    "{\"name\":\"root\",\"x\":10,\"y\":20,\"rotation\":90,\"scaleX\":2,\"scaleY\":2},"
    "{\"name\":\"held\",\"parent\":\"root\",\"x\":1,\"transform\":\"onlyTranslation\"},"
    "{\"name\":\"follows\",\"parent\":\"root\",\"x\":1}]}";

static bool world_is(const void *skeleton, int32_t index, double a, double b, double c, double d,
                     double tx, double ty) {
  void *world = flight_create_matrix(0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
  bool ok = flight_get_skeleton_2d_bone_world_matrix(world, (void *)skeleton, index) &&
            near(flight_get_matrix_a(world), a) && near(flight_get_matrix_b(world), b) &&
            near(flight_get_matrix_c(world), c) && near(flight_get_matrix_d(world), d) &&
            near(flight_get_matrix_tx(world), tx) && near(flight_get_matrix_ty(world), ty);
  flight_free_matrix(world);
  return ok;
}

int main(void) {
  void *imported = flight_parse_spine_skeleton(SPINE, NULL);
  check(imported != NULL, "the Spine JSON imports");
  const void *rig = flight_get_skeleton2_dimport_skeleton(imported);
  check(rig != NULL && flight_get_skeleton2_dimport_skeleton(imported) == rig,
        "the import lends a stable skeleton");
  check(flight_get_skeleton_2d_bone_index_by_name((void *)rig, "root") == 0 &&
            flight_get_skeleton_2d_bone_index_by_name((void *)rig, "held") == 1 &&
            flight_get_skeleton_2d_bone_index_by_name((void *)rig, "follows") == 2,
        "the imported bones keep their names and order");

  void *writable = flight_get_skeleton2_dimport_skeleton_mut(imported);
  check(writable == rig, "the writable lend is the same skeleton");
  flight_compute_skeleton_2d_world_transforms(writable);
  check(world_is(rig, 0, 0.0, 2.0, -2.0, 0.0, 10.0, 20.0), "the root is turned and scaled");
  check(world_is(rig, 1, 1.0, 0.0, 0.0, 1.0, 10.0, 22.0),
        "the onlyTranslation bone is placed but neither turned nor scaled");
  check(world_is(rig, 2, 0.0, 2.0, -2.0, 0.0, 10.0, 22.0),
        "the Normal sibling inherits the turn and the scale");

  /* A clone of the lent rig outlives the import. */
  void *kept = flight_clone_skeleton_2d((void *)rig);
  check(kept != NULL && flight_equals_skeleton_2d(kept, (void *)rig), "a clone equals the rig");
  flight_free_skeleton2_dimport(imported);
  check(world_is(kept, 1, 1.0, 0.0, 0.0, 1.0, 10.0, 22.0), "the clone outlives the import");
  flight_compute_skeleton_2d_world_transforms(kept);
  check(world_is(kept, 2, 0.0, 2.0, -2.0, 0.0, 10.0, 22.0), "the clone recomputes the same rig");
  flight_free_skeleton_2d(kept);

  check(flight_get_skeleton2_dimport_skeleton(NULL) == NULL &&
            flight_get_skeleton2_dimport_skeleton_mut(NULL) == NULL,
        "a NULL import lends nothing");
  if (failures != 0) {
    return 1;
  }
  printf("flight-ffi spine import rig: ok\n");
  return 0;
}
