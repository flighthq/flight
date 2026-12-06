/* Strict-C proof for polyhedron input, mesh query outputs, position groups and morph blending. */

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>

#include "flight_ffi.h"

static int check(int ok, const char *what) {
  if (!ok) {
    printf("flight-ffi meshgeometry carriers: FAILED %s\n", what);
  }
  return ok;
}

int main(void) {
  int ok = 1;
  const double positions[] = {1.0, 0.0, 0.0, 0.0, 1.0,
                              0.0, 0.0, 0.0, 1.0};
  const uint32_t faces[] = {0, 1, 2};
  void *geometry = flight_create_polyhedron_mesh_geometry(
      positions, 3, faces, 1, 1.0, 0);
  ok &= check(geometry != NULL &&
                  flight_get_mesh_geometry_vertex_count(geometry) == 3 &&
                  flight_get_mesh_geometry_triangle_count(geometry) == 1,
              "flat scalar triples build one real polyhedron triangle");

  void *groups = flight_vec_u32_create();
  flight_compute_mesh_geometry_position_groups(groups, geometry);
  ok &= check(groups != NULL && flight_vec_u32_len(groups) == 3,
              "position grouping writes one representative per vertex");
  for (size_t index = 0; index < 3; index += 1) {
    const uint32_t *group = flight_vec_u32_get(groups, index);
    ok &= check(group != NULL && *group == (uint32_t)index,
                "unique polyhedron positions retain their own representatives");
  }

  void *triangle = flight_create_mesh_triangle_vertex_indices(9, 9, 9);
  ok &= check(flight_get_mesh_geometry_triangle_vertex_indices(triangle, geometry,
                                                               0) &&
                  flight_get_mesh_triangle_vertex_indices_i0(triangle) == 0 &&
                  flight_get_mesh_triangle_vertex_indices_i1(triangle) == 1 &&
                  flight_get_mesh_triangle_vertex_indices_i2(triangle) == 2,
              "triangle query writes the real polyhedron indices");
  ok &= check(!flight_get_mesh_geometry_triangle_vertex_indices(
                  triangle, geometry, 1),
              "out-of-range triangle query is refused");

  const double deltas[] = {4.0, 0.0, 0.0, 0.0, 0.0,
                           0.0, 0.0, 0.0, 0.0};
  void *target =
      flight_create_mesh_morph_target(deltas, 9, NULL, 0, NULL, 0);
  void *morph = flight_create_mesh_morph();
  ok &= check(target != NULL && morph != NULL &&
                  flight_append_mesh_morph_target(morph, target, 0.5),
              "owned morph handles accept one cloned target and weight");
  ok &= check(!flight_append_mesh_morph_target(NULL, target, 0.5) &&
                  !flight_append_mesh_morph_target(morph, NULL, 0.5),
              "morph append refuses NULL handles");
  flight_free_mesh_morph_target(target);

  void *bind_pose = flight_capture_mesh_morph_bind_pose(geometry);
  uint32_t version = flight_get_mesh_geometry_version(geometry);
  flight_blend_mesh_geometry_morph(geometry, morph, bind_pose);
  void *position = flight_create_vector3(0.0, 0.0, 0.0);
  ok &= check(bind_pose != NULL && position != NULL &&
                  flight_get_mesh_geometry_vertex_position(position, geometry,
                                                           0) &&
                  flight_get_vector3_x(position) == 3.0 &&
                  flight_get_mesh_geometry_version(geometry) == version + 1,
              "morph blend writes the weighted delta into live geometry");
  version = flight_get_mesh_geometry_version(geometry);
  flight_blend_mesh_geometry_morph(geometry, NULL, bind_pose);
  flight_blend_mesh_geometry_morph(geometry, morph, NULL);
  ok &= check(flight_get_mesh_geometry_version(geometry) == version,
              "NULL morph inputs are refused without mutating geometry");

  flight_free_vector3(position);
  flight_free_mesh_morph_bind_pose(bind_pose);
  flight_free_mesh_morph(morph);
  flight_free_mesh_triangle_vertex_indices(triangle);
  flight_vec_u32_free(groups);
  flight_free_mesh_geometry(geometry);
  flight_free_mesh_morph(NULL);
  flight_free_mesh_morph_target(NULL);

  if (!ok) {
    return 1;
  }
  puts("flight-ffi meshgeometry carriers: ok");
  return 0;
}
