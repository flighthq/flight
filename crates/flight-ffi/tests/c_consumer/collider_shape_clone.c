/* Collider shapes cloned from C keep their geometry. A box and a sphere, authored field by field,
 * become built-in collider shapes; each clone outlives its source, reads back the built-in arm, and
 * a ray cast against it hits exactly where the authored geometry says it should. A triangle mesh
 * and a heightfield become shared handles inside collider shapes: the source shape shares its
 * caller's handle and follows an edit made through it, while the clone holds its own deep copy,
 * keeps the original geometry, and still answers ray casts after every source is freed. */

#include <math.h>
#include <stdbool.h>
#include <stddef.h>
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

/* Two triangles covering x and z from -1 to 1 in the plane y = height. */
static void *create_quad_mesh(double height) {
  void *mesh = flight_create_collision_triangle_mesh3d();
  double points[] = {-1, height, -1, 1, height, -1, 1, height, 1, -1, height, 1};
  size_t indices[] = {0, 1, 2, 0, 2, 3};
  check(flight_set_collision_triangle_mesh3_d_points(mesh, points, 12) &&
            flight_set_collision_triangle_mesh3_d_indices(mesh, indices, 6),
        "a quad mesh is authored from C");
  flight_invalidate_collision_triangle_mesh3d(mesh);
  return mesh;
}

/* Casts straight up from below the quad and returns the hit fraction, or -1 on a miss. */
static double cast_up_at_mesh(void *mesh_ref) {
  void *mesh = flight_clone_collision_triangle_mesh3d_from_ref(mesh_ref);
  void *hit = flight_create_collision_raycast_hit3d();
  bool hits = flight_raycast_collision_triangle_mesh3d(hit, mesh, 0.25, 0, 0.25, 0, 10, 0, NAN);
  double fraction = hits ? flight_get_collision_raycast_hit3_d_fraction(hit) : -1.0;
  flight_free_collision_raycast_hit3_d(hit);
  flight_free_collision_triangle_mesh3_d(mesh);
  return fraction;
}

static double cast_up_at_mesh_arm(void *shape) {
  void *arm = flight_get_collision_collider_shape_3d_triangle_mesh(shape);
  check(arm != NULL, "the collider shape reads back its triangle mesh arm");
  double fraction = cast_up_at_mesh(arm);
  flight_free_collision_triangle_mesh3_d_ref(arm);
  return fraction;
}

static void check_triangle_mesh(void) {
  void *authored = create_quad_mesh(4.0);
  void *handle = flight_create_collision_triangle_mesh3d_ref(authored);
  flight_free_collision_triangle_mesh3_d(authored);
  check(handle != NULL && flight_create_collision_triangle_mesh3d_ref(NULL) == NULL,
        "a triangle mesh copies into a shared handle; NULL makes none");
  check(near(cast_up_at_mesh(handle), 0.4), "the shared mesh is hit at y = 4");

  void *source = flight_create_collision_collider_shape_3d_from_triangle_mesh(handle);
  check(source != NULL && flight_get_collision_collider_shape_3d_variant(source) == 1,
        "a triangle mesh collider shape is variant 1");
  check(flight_get_collision_collider_shape_3d_built_in(source) == NULL &&
            flight_get_collision_collider_shape_3d_heightfield(source) == NULL,
        "a triangle mesh collider shape has no other arm");
  void *copy = flight_clone_collision_collider_shape3d(source);
  check(copy != NULL && flight_get_collision_collider_shape_3d_variant(copy) == 1,
        "a cloned triangle mesh shape keeps its arm");

  /* Move the shared mesh up to y = 7 through the caller's handle. */
  void *moved = create_quad_mesh(7.0);
  check(flight_set_collision_triangle_mesh3d_ref_value(handle, moved),
        "the shared handle takes new geometry");
  check(!flight_set_collision_triangle_mesh3d_ref_value(NULL, moved) &&
            !flight_set_collision_triangle_mesh3d_ref_value(handle, NULL),
        "a NULL handle or value changes nothing");
  flight_free_collision_triangle_mesh3_d(moved);
  check(near(cast_up_at_mesh_arm(source), 0.7), "the source shape shares the moved mesh");
  check(near(cast_up_at_mesh_arm(copy), 0.4), "the clone kept its own copy at y = 4");

  flight_free_collision_collider_shape3_d(source);
  flight_free_collision_triangle_mesh3_d_ref(handle);
  check(near(cast_up_at_mesh_arm(copy), 0.4), "the clone still answers after its sources are freed");
  flight_free_collision_collider_shape3_d(copy);
}

/* A 2 x 2 heightfield over x and z from 0 to 1, flat at the given height. */
static void *create_flat_heightfield(double height) {
  void *heightfield = flight_create_collision_heightfield3d();
  double heights[] = {height, height, height, height};
  flight_set_collision_heightfield3_d_columns(heightfield, 2);
  flight_set_collision_heightfield3_d_rows(heightfield, 2);
  check(flight_set_collision_heightfield3_d_heights(heightfield, heights, 4),
        "a flat heightfield is authored from C");
  flight_invalidate_collision_heightfield3d(heightfield);
  return heightfield;
}

/* Casts straight down from above the heightfield and returns the hit fraction, or -1 on a miss. */
static double cast_down_at_heightfield_arm(void *shape) {
  void *arm = flight_get_collision_collider_shape_3d_heightfield(shape);
  check(arm != NULL, "the collider shape reads back its heightfield arm");
  void *heightfield = flight_clone_collision_heightfield3d_from_ref(arm);
  flight_free_collision_heightfield3_d_ref(arm);
  void *hit = flight_create_collision_raycast_hit3d();
  bool hits =
      flight_raycast_collision_heightfield3d(hit, heightfield, 0.5, 10, 0.5, 0, -20, 0, NAN);
  double fraction = hits ? flight_get_collision_raycast_hit3_d_fraction(hit) : -1.0;
  if (hits) {
    check(near(flight_get_collision_raycast_hit3_d_normal_y(hit), 1.0),
          "a flat heightfield is hit from above with an upward normal");
  }
  flight_free_collision_raycast_hit3_d(hit);
  flight_free_collision_heightfield3_d(heightfield);
  return fraction;
}

static void check_heightfield(void) {
  void *authored = create_flat_heightfield(2.0);
  void *handle = flight_create_collision_heightfield3d_ref(authored);
  flight_free_collision_heightfield3_d(authored);
  check(handle != NULL && flight_create_collision_heightfield3d_ref(NULL) == NULL,
        "a heightfield copies into a shared handle; NULL makes none");

  void *source = flight_create_collision_collider_shape_3d_from_heightfield(handle);
  check(source != NULL && flight_get_collision_collider_shape_3d_variant(source) == 2,
        "a heightfield collider shape is variant 2");
  check(flight_get_collision_collider_shape_3d_triangle_mesh(source) == NULL,
        "a heightfield collider shape has no triangle mesh arm");
  /* From y = 10 down 20 units: the surface at y = 2 is 8 units down. */
  check(near(cast_down_at_heightfield_arm(source), 0.4), "the shared heightfield is hit at y = 2");
  void *copy = flight_clone_collision_collider_shape3d(source);
  check(copy != NULL && flight_get_collision_collider_shape_3d_variant(copy) == 2,
        "a cloned heightfield shape keeps its arm");

  void *raised = create_flat_heightfield(5.0);
  check(flight_set_collision_heightfield3d_ref_value(handle, raised),
        "the shared handle takes new heights");
  flight_free_collision_heightfield3_d(raised);
  check(near(cast_down_at_heightfield_arm(source), 0.25), "the source shape shares the raised field");
  check(near(cast_down_at_heightfield_arm(copy), 0.4), "the clone kept its own heights at y = 2");

  flight_free_collision_collider_shape3_d(source);
  flight_free_collision_heightfield3_d_ref(handle);
  check(near(cast_down_at_heightfield_arm(copy), 0.4),
        "the clone still answers after its sources are freed");
  flight_free_collision_collider_shape3_d(copy);
}

int main(void) {
  check(flight_clone_collision_collider_shape3d(NULL) == NULL, "a NULL shape clones to NULL");
  check_box();
  check_sphere();
  check_triangle_mesh();
  check_heightfield();
  if (failures != 0) {
    return 1;
  }
  printf("flight-ffi collider shape clone: ok\n");
  return 0;
}
