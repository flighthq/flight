/* A union that mixes value arms with shared-handle arms crosses like any other single-value enum:
 * a handle arm takes a new reference to the caller's own handle (a Ref or a FlightNode), so the
 * caller keeps and still frees it, and its reader hands back a new reference released by the
 * handle's own free. A node takes its HitArea by value, and a collider is built from a borrowed
 * shape, and a node's hit area reads back as a copy. LeakSanitizer fails the run if any reference is kept or released twice. */

#include <stdbool.h>
#include <stddef.h>
#include <stdio.h>

#include "flight_ffi.h"

static int failures = 0;

static void check(bool ok, const char *what) {
  if (!ok) {
    printf("flight-ffi mixed value/handle unions: FAILED %s\n", what);
    failures += 1;
  }
}

static void check_hit_areas(void) {
  FlightNode *node = flight_create_sprite();
  FlightNode *target = flight_create_display_object();
  void *path = flight_create_path(0);

  void *by_path = flight_create_hit_area_from_path(path);
  check(by_path != NULL, "a Path HitArea takes the caller's path handle");
  check(flight_get_hit_area_variant(by_path) == 2, "the Path arm is variant 2");
  void *read_path = flight_get_hit_area_path(by_path);
  check(read_path != NULL, "the Path arm reads back a new handle");
  check(flight_get_hit_area_node(by_path) == NULL, "a Path HitArea has no node");
  check(flight_get_hit_area_rect(by_path) == NULL, "a Path HitArea has no rect");
  flight_free_path_ref(read_path);
  flight_free_hit_area(by_path);

  void *by_node = flight_create_hit_area_from_node(target);
  check(flight_get_hit_area_variant(by_node) == 3, "the Node arm is variant 3");
  FlightNode *read_node = flight_get_hit_area_node(by_node);
  check(flight_node_equals(read_node, target), "the Node arm reads back the same node");
  flight_free_node(read_node);

  /* The node takes the HitArea by value, so the caller never frees it. Reading it back hands out a
   * copy that shares the target; NULL clears it, which releases the node's reference to the target. */
  check(flight_get_node_hit_area(node) == NULL, "a node without a hit area reads NULL");
  flight_set_node_hit_area(node, by_node);
  void *read_back = flight_get_node_hit_area(node);
  check(read_back != NULL && flight_get_hit_area_variant(read_back) == 3, "the node's hit area reads back");
  FlightNode *read_target = flight_get_hit_area_node(read_back);
  check(flight_node_equals(read_target, target), "the read hit area shares the target node");
  flight_free_node(read_target);
  flight_free_hit_area(read_back);
  flight_set_node_hit_area(node, NULL);
  check(flight_get_node_hit_area(node) == NULL, "a cleared hit area reads NULL");
  check(flight_get_node_hit_area(NULL) == NULL, "a NULL node has no hit area");

  void *rect = flight_create_rectangle(1.0, 2.0, 3.0, 4.0);
  void *by_rect = flight_create_hit_area_from_rect(rect);
  flight_free_rectangle(rect);
  void *read_rect = flight_get_hit_area_rect(by_rect);
  check(read_rect != NULL && flight_get_rectangle_width(read_rect) == 3.0, "the Rect arm reads a copy");
  check(flight_get_hit_area_path(by_rect) == NULL, "a Rect HitArea has no path");
  flight_free_rectangle(read_rect);
  flight_free_hit_area(by_rect);

  void *bounds = flight_create_hit_area_from_bounds();
  check(flight_get_hit_area_variant(bounds) == 0, "Bounds is variant 0");
  flight_free_hit_area(bounds);

  check(flight_create_hit_area_from_path(NULL) == NULL, "a NULL path builds no HitArea");
  check(flight_create_hit_area_from_node(NULL) == NULL, "a NULL node builds no HitArea");
  check(flight_get_hit_area_variant(NULL) == -1, "a NULL HitArea has no variant");

  /* The caller's own handles stay valid after every union that referenced them is gone. */
  flight_free_path_ref(path);
  flight_free_node(target);
  flight_free_node(node);
}

static void check_colliders(void) {
  void *sphere = flight_create_collision_sphere_3d();
  void *built_in = flight_create_collision_shape3d_from_sphere(sphere);
  flight_free_collision_sphere3_d(sphere);
  void *shape = flight_create_collision_collider_shape_3d_from_built_in(built_in);
  flight_free_collision_shape3_d(built_in);
  check(shape != NULL && flight_get_collision_collider_shape_3d_variant(shape) == 0,
        "a built-in collider shape is variant 0");

  void *collider = flight_create_physics_3d_collider(shape);
  check(collider != NULL, "a collider is built from a borrowed shape");
  void *copy = flight_clone_collision_collider_shape3d(shape);
  check(copy != NULL && flight_get_collision_collider_shape_3d_variant(copy) == 0,
        "a cloned collider shape keeps its arm");
  void *read = flight_get_collision_collider_shape_3d_built_in(copy);
  check(read != NULL, "the built-in arm reads back a copy");
  flight_free_collision_shape3_d(read);
  flight_free_collision_collider_shape3_d(copy);
  flight_free_physics3_dcollider_ref(collider);
  flight_free_collision_collider_shape3_d(shape);
}

int main(void) {
  check_hit_areas();
  check_colliders();
  if (failures != 0) {
    return 1;
  }
  printf("flight-ffi mixed value/handle unions: ok\n");
  return 0;
}
