/* Strict C use of the enum variant constructors: a TypeScript caller passes a concrete shape where
 * a collision shape union is expected, and C builds that union from the concrete value. The
 * constructor copies the borrowed value into an owned union released by the union's own free, so
 * the concrete value may be freed first; colliders built from the union carry its size into the
 * physics world. */

#include <stdbool.h>
#include <stdio.h>

#include "flight_ffi.h"

static int check(int ok, const char *what) {
  if (!ok) {
    printf("flight-ffi enum variant constructor: FAILED %s\n", what);
  }
  return ok;
}

static double absolute(double value) { return value < 0.0 ? -value : value; }

static void *circle_shape(double radius) {
  void *circle = flight_create_collision_circle_2d();
  flight_set_collision_circle2_d_radius(circle, radius);
  void *shape = flight_create_collision_shape_2d_from_circle(circle);
  flight_free_collision_circle2_d(circle);
  return shape;
}

static double circle_collider_width(void *shape) {
  void *collider = flight_create_physics2d_collider(shape);
  void *bounds = flight_create_spatial_aabb_2d();
  flight_write_physics2d_collider_bounds(bounds, collider);
  double width = flight_get_spatial_aabb2_d_max_x(bounds) - flight_get_spatial_aabb2_d_min_x(bounds);
  flight_free_spatial_aabb2_d(bounds);
  flight_free_physics2_dcollider_ref(collider);
  return width;
}

static void *sphere_collider_shape(double radius) {
  void *sphere = flight_create_collision_sphere_3d();
  flight_set_collision_sphere3_d_radius(sphere, radius);
  void *built_in = flight_create_collision_shape_3d_from_sphere(sphere);
  flight_free_collision_sphere3_d(sphere);
  void *collider_shape = flight_create_collision_collider_shape_3d_from_built_in(built_in);
  flight_free_collision_shape3_d(built_in);
  return collider_shape;
}

static double sphere_body_mass(void *world, double radius) {
  void *collider_shape = sphere_collider_shape(radius);
  void *collider = flight_create_physics_3d_collider(collider_shape);
  flight_free_collision_collider_shape3_d(collider_shape);
  void *body = flight_create_rigid_body_3d();
  flight_add_physics_3d_collider(world, body, collider);
  double mass = flight_get_rigid_body3_d_mass(body);
  flight_free_physics3_dcollider_ref(collider);
  flight_free_rigid_body3_d_ref(body);
  return mass;
}

int main(void) {
  int ok = 1;

  /* The union holds a copy: the circle is freed before the union is read. */
  void *unit = circle_shape(1.0);
  void *double_size = circle_shape(2.0);
  ok &= check(unit != NULL && double_size != NULL, "circle unions");
  ok &= check(flight_get_collision_shape_contains_point2d(unit, 0.9, 0.0) &&
                  !flight_get_collision_shape_contains_point2d(unit, 1.1, 0.0) &&
                  flight_get_collision_shape_contains_point2d(double_size, 1.9, 0.0),
              "the union keeps the circle's radius after the circle is freed");
  ok &= check(absolute(circle_collider_width(unit) - 2.0) < 1e-9 &&
                  absolute(circle_collider_width(double_size) - 4.0) < 1e-9,
              "colliders from the unions carry the circle radius");
  flight_free_collision_shape2_d(double_size);
  flight_free_collision_shape2_d(unit);

  /* A built-in 3D shape nests inside the collider shape union, each level copied. */
  void *world = flight_create_physics_3d_world();
  double unit_sphere = sphere_body_mass(world, 1.0);
  double double_sphere = sphere_body_mass(world, 2.0);
  ok &= check(unit_sphere > 0.0 && absolute(double_sphere / unit_sphere - 8.0) < 1e-9,
              "a body takes its mass from the sphere inside the nested union");
  flight_free_physics3_dworld(world);

  /* Scalar and text variants cross by value; NULL payloads make nothing. */
  void *frame = flight_create_timeline_frame_arg_from_frame(3);
  void *label = flight_create_timeline_frame_arg_from_label("intro");
  ok &= check(frame != NULL && label != NULL, "frame and label arguments");
  ok &= check(flight_create_timeline_frame_arg_from_label(NULL) == NULL &&
                  flight_create_collision_shape_2d_from_circle(NULL) == NULL &&
                  flight_create_collision_shape_3d_from_sphere(NULL) == NULL,
              "NULL payloads return NULL");
  flight_free_timeline_frame_arg(label);
  flight_free_timeline_frame_arg(frame);
  flight_free_collision_shape2_d(NULL);

  if (ok) {
    printf("flight-ffi enum variant constructor: ok\n");
  }
  return ok ? 0 : 1;
}
