/* Collider shapes cloned from C keep their geometry. A box and a sphere, authored field by field,
 * become built-in collider shapes; each clone outlives its source, reads back the built-in arm, and
 * a ray cast against it hits exactly where the authored geometry says it should. */

#include <math.h>
#include <stdbool.h>
#include <stdio.h>

#include "flight_ffi.h"

static int failures = 0;

static void check(bool ok, const char *what) {
  if (!ok) {
    printf("flight-ffi collider shape clone: FAILED %s\n", what);
    failures += 1;
  }
}

static bool near(double actual, double expected) { return fabs(actual - expected) < 1e-9; }

/* Clones the collider shape, frees the source, and returns the clone's built-in arm. */
static void *clone_built_in_and_free_source(void *source, const char *what) {
  void *copy = flight_clone_collision_collider_shape3d(source);
  flight_free_collision_collider_shape3_d(source);
  check(copy != NULL && flight_get_collision_collider_shape_3d_variant(copy) == 0, what);
  void *built_in = flight_get_collision_collider_shape_3d_built_in(copy);
  flight_free_collision_collider_shape3_d(copy);
  return built_in;
}

static void check_box(void) {
  void *box = flight_create_collision_box_3d();
  flight_set_collision_box3_d_x(box, 10.0);
  flight_set_collision_box3_d_half_x(box, 1.0);
  flight_set_collision_box3_d_half_y(box, 2.0);
  flight_set_collision_box3_d_half_z(box, 3.0);
  void *shape = flight_create_collision_shape3d_from_box(box);
  flight_free_collision_box3_d(box);
  void *source = flight_create_collision_collider_shape_3d_from_built_in(shape);
  flight_free_collision_shape3_d(shape);
  check(source != NULL, "a box becomes a built-in collider shape");

  void *cloned = clone_built_in_and_free_source(source, "a cloned box keeps the built-in arm");
  check(cloned != NULL, "the cloned box reads back its built-in shape");

  void *hit = flight_create_collision_raycast_hit3d();
  /* From the origin along +x for 20 units: the near face sits at x = 10 - 1. */
  check(flight_raycast_collision_shape3d(hit, cloned, 0, 0, 0, 20, 0, 0, NAN),
        "a ray along +x hits the cloned box");
  check(near(flight_get_collision_raycast_hit3_d_fraction(hit), 0.45) &&
            near(flight_get_collision_raycast_hit3_d_x(hit), 9.0) &&
            near(flight_get_collision_raycast_hit3_d_normal_x(hit), -1.0),
        "the hit lands on the cloned box's near face at x = 9");
  /* A ray at y = 2.5 passes above the half height of 2; one at z = 2.9 stays inside the half
   * depth of 3. */
  check(!flight_raycast_collision_shape3d(hit, cloned, 0, 2.5, 0, 20, 0, 0, NAN),
        "a ray above the cloned half height misses");
  check(flight_raycast_collision_shape3d(hit, cloned, 0, 0, 2.9, 20, 0, 0, NAN),
        "a ray inside the cloned half depth hits");
  flight_free_collision_raycast_hit3_d(hit);
  flight_free_collision_shape3_d(cloned);
}

static void check_sphere(void) {
  void *sphere = flight_create_collision_sphere_3d();
  flight_set_collision_sphere3_d_y(sphere, 5.0);
  flight_set_collision_sphere3_d_radius(sphere, 2.0);
  void *shape = flight_create_collision_shape3d_from_sphere(sphere);
  flight_free_collision_sphere3_d(sphere);
  void *source = flight_create_collision_collider_shape_3d_from_built_in(shape);
  flight_free_collision_shape3_d(shape);

  void *cloned = clone_built_in_and_free_source(source, "a cloned sphere keeps the built-in arm");
  check(cloned != NULL, "the cloned sphere reads back its built-in shape");

  void *hit = flight_create_collision_raycast_hit3d();
  /* From the origin along +y for 10 units: the sphere's surface is at y = 5 - 2. */
  check(flight_raycast_collision_shape3d(hit, cloned, 0, 0, 0, 0, 10, 0, NAN),
        "a ray along +y hits the cloned sphere");
  check(near(flight_get_collision_raycast_hit3_d_fraction(hit), 0.3) &&
            near(flight_get_collision_raycast_hit3_d_y(hit), 3.0) &&
            near(flight_get_collision_raycast_hit3_d_normal_y(hit), -1.0),
        "the hit lands on the cloned sphere's surface at y = 3");
  check(!flight_raycast_collision_shape3d(hit, cloned, 2.1, 0, 0, 0, 10, 0, NAN),
        "a ray just outside the cloned radius misses");
  flight_free_collision_raycast_hit3_d(hit);
  flight_free_collision_shape3_d(cloned);
}

int main(void) {
  check(flight_clone_collision_collider_shape3d(NULL) == NULL, "a NULL shape clones to NULL");
  check_box();
  check_sphere();
  if (failures != 0) {
    return 1;
  }
  printf("flight-ffi collider shape clone: ok\n");
  return 0;
}
