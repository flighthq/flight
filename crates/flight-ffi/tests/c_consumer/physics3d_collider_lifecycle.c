/* Strict C use of a 3D collider through its shared handle: built from a built-in sphere shape, its
 * mass data and world bounds are read through the handle, it is added to, invalidated in and
 * removed from a world on a body, and the collider shape queries ray-cast, collide and sweep
 * built-in spheres. Only the built-in arm has a C producer; the triangle-mesh and heightfield arms
 * stay unreachable from C. */

#include <stdbool.h>
#include <stdio.h>

#include "flight_ffi.h"

static bool check(bool condition, const char *message) {
  if (!condition) {
    fprintf(stderr, "physics3d collider lifecycle: %s\n", message);
  }
  return condition;
}

static double distance(double value, double expected) {
  return value > expected ? value - expected : expected - value;
}

static bool near(double value, double expected) { return distance(value, expected) < 1e-6; }

/* A caller-owned built-in collider shape: a sphere of radius at x. */
static void *create_sphere_shape(double x, double radius) {
  void *sphere = flight_create_collision_sphere_3d();
  flight_set_collision_sphere3_d_x(sphere, x);
  flight_set_collision_sphere3_d_radius(sphere, radius);
  void *built_in = flight_create_collision_shape3d_from_sphere(sphere);
  flight_free_collision_sphere3_d(sphere);
  void *shape = flight_create_collision_collider_shape_3d_from_built_in(built_in);
  flight_free_collision_shape3_d(built_in);
  return shape;
}

static bool check_collider_in_world(void) {
  bool ok = true;
  void *shape = create_sphere_shape(0.0, 0.5);
  void *collider = flight_create_physics_3d_collider(shape);
  flight_free_collision_collider_shape3_d(shape);
  ok &= check(collider != NULL, "a collider is built from a built-in shape");
  flight_set_physics3_dcollider_material_density(collider, 2.0);
  ok &= check(flight_get_physics3_dcollider_material_density(collider) == 2.0 &&
                  flight_get_physics3_dcollider_material_density(NULL) == 0.0,
              "material fields read and write through the shared handle");

  void *mass = flight_create_physics_3d_mass_data();
  flight_compute_physics_3d_collider_mass_data(collider, mass);
  double expected_mass = 2.0 * 4.0 / 3.0 * 3.14159265358979323846 * 0.125;
  ok &= check(distance(flight_get_physics3_dmass_data_mass(mass), expected_mass) < 1e-9,
              "a sphere's mass is its density times its volume");
  flight_compute_physics_3d_collider_mass_data(NULL, mass);
  flight_free_physics3_dmass_data(mass);

  void *world = flight_create_physics_3d_world();
  void *body = flight_create_rigid_body_3d();
  flight_set_rigid_body3_d_x(body, 3.0);
  flight_add_physics_3d_body(world, body);
  ok &= check(!flight_remove_physics_3d_collider(world, body, collider) &&
                  !flight_invalidate_physics_3d_collider(world, body, collider),
              "a collider outside the world is not found");
  flight_add_physics_3d_collider(world, body, collider);

  void *bounds = flight_create_spatial_aabb_3d();
  flight_update_physics_3d_collider_world_shape(collider, body);
  flight_write_physics_3d_collider_bounds(collider, bounds);
  ok &= check(near(flight_get_spatial_aabb3_d_min_x(bounds), 2.5) &&
                  near(flight_get_spatial_aabb3_d_max_x(bounds), 3.5) &&
                  near(flight_get_spatial_aabb3_d_min_y(bounds), -0.5),
              "the world shape follows the body, and its bounds read through the handle");
  flight_update_physics_3d_collider_world_shape(NULL, body);
  flight_write_physics_3d_collider_bounds(NULL, bounds);
  flight_free_spatial_aabb3_d(bounds);

  ok &= check(flight_invalidate_physics_3d_collider(world, body, collider),
              "the world finds the added collider by identity");
  ok &= check(flight_remove_physics_3d_collider(world, body, collider) &&
                  !flight_remove_physics_3d_collider(world, body, collider),
              "the collider is removed once");
  flight_add_physics_3d_collider(world, body, collider);
  flight_free_physics3_dworld(world);
  ok &= check(flight_get_physics3_dcollider_material_density(collider) == 2.0,
              "the caller's handle outlives the world that held the collider");
  flight_free_rigid_body3_d_ref(body);
  flight_free_physics3_dcollider_ref(collider);
  return ok;
}

static bool check_queries(void) {
  bool ok = true;
  void *registry = flight_create_collision_registry3d();
  flight_register_built_in_collision_supports3d(registry);
  flight_register_built_in_collision_pair_tests3d(registry);
  void *origin = create_sphere_shape(0.0, 0.5);
  void *overlapping = create_sphere_shape(0.75, 0.5);
  void *distant = create_sphere_shape(3.0, 0.5);
  void *world_copy = flight_create_physics_3d_collider_world_shape(origin);
  ok &= check(world_copy != NULL && flight_get_collision_collider_shape_3d_variant(world_copy) == 0,
              "a world shape starts as a copy of the local built-in shape");

  void *hit = flight_create_collision_raycast_hit3d();
  ok &= check(flight_raycast_physics_3d_collider_shape(hit, origin, -5.0, 0.0, 0.0, 10.0, 0.0, 0.0,
                                                       1.0) &&
                  near(flight_get_collision_raycast_hit3_d_fraction(hit), 0.45),
              "a ray from -5 along +x meets the sphere at -0.5");
  ok &= check(!flight_raycast_physics_3d_collider_shape(hit, origin, -5.0, 2.0, 0.0, 10.0, 0.0, 0.0,
                                                        1.0),
              "a ray passing above the sphere misses");
  flight_free_collision_raycast_hit3_d(hit);

  void *manifold = flight_create_collision_contact_manifold3d();
  ok &= check(flight_collide_physics_3d_collider_shapes(manifold, registry, origin, overlapping) &&
                  flight_get_collision_contact_manifold3_d_point_count(manifold) >= 1,
              "overlapping spheres collide with a contact point");
  ok &= check(!flight_collide_physics_3d_collider_shapes(manifold, registry, origin, distant),
              "separated spheres do not collide");
  flight_free_collision_contact_manifold3_d(manifold);

  void *impact = flight_create_collision_time_of_impact3d();
  ok &= check(flight_sweep_physics_3d_collider_shapes(impact, registry, origin, 10.0, 0.0, 0.0,
                                                      distant, 0.0, 0.0, 0.0, 1.0) &&
                  distance(flight_get_collision_time_of_impact3_d_fraction(impact), 0.2) < 1e-3,
              "a sphere swept along +x touches the distant one a fifth of the way");
  flight_free_collision_time_of_impact3_d(impact);

  flight_free_collision_collider_shape3_d(world_copy);
  flight_free_collision_collider_shape3_d(distant);
  flight_free_collision_collider_shape3_d(overlapping);
  flight_free_collision_collider_shape3_d(origin);
  flight_free_collision_registry3_d(registry);
  return ok;
}

int main(void) {
  bool ok = check_collider_in_world();
  ok &= check_queries();
  if (!ok) {
    return 1;
  }
  printf("flight-ffi physics3d collider lifecycle: ok\n");
  return 0;
}
