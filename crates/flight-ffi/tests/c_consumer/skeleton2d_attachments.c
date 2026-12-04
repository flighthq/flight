/* Strict C use of the skeleton2d attachment records. Each attachment is built at its canonical
 * kind and filled through its field accessors, then computed against a skeleton whose single bone
 * C places by writing its world matrix: a region's corners; a mesh, bounding box and clipping
 * polygon's world points; a path's points and commands into a shared Path handle; a deform stream
 * offsetting a mesh; and the slot range a clipping attachment covers. A bone index outside the
 * skeleton leaves the output untouched. */

#include <math.h>
#include <stdbool.h>
#include <stdio.h>
#include <string.h>

#include "flight_ffi.h"

static int check(int ok, const char *what) {
  if (!ok) {
    printf("flight-ffi skeleton2d attachments: FAILED %s\n", what);
  }
  return ok;
}

static bool points_are(const float *actual, const float *expected, size_t count) {
  for (size_t index = 0; index < count; index += 1) {
    if (fabsf(actual[index] - expected[index]) > 1e-5f) {
      return false;
    }
  }
  return true;
}

int main(void) {
  int ok = 1;
  void *skeleton = flight_create_empty_skeleton_2d();
  void *guards = flight_create_skeleton_2d_guard_state();
  /* One bone translated to (10, 20), as a, b, c, d, tx, ty. */
  double bone[] = {1.0, 0.0, 0.0, 1.0, 10.0, 20.0};
  ok &= check(skeleton != NULL && guards != NULL &&
                  flight_set_skeleton2_d_world_matrices(skeleton, bone, 6),
              "a skeleton with one placed bone");

  void *region = flight_create_region_attachment_2d();
  ok &= check(region != NULL && flight_get_region_attachment_2d_scale_x(region) == 0.0,
              "a region at its default fields");
  flight_set_region_attachment_2d_width(region, 4.0);
  flight_set_region_attachment_2d_height(region, 2.0);
  flight_set_region_attachment_2d_scale_x(region, 1.0);
  flight_set_region_attachment_2d_scale_y(region, 1.0);
  ok &= check(flight_set_region_attachment_2d_name(region, "plate"), "the region's name");
  char *name = flight_get_region_attachment_2d_name(region);
  ok &= check(name != NULL && strcmp(name, "plate") == 0, "the region's name reads back");
  flight_free_string(name);
  float corners[8] = {0};
  flight_compute_skeleton_2d_region_attachment_vertices(corners, 8, region, skeleton, 0);
  const float expected_corners[] = {8.0f, 19.0f, 8.0f, 21.0f, 12.0f, 21.0f, 12.0f, 19.0f};
  ok &= check(points_are(corners, expected_corners, 8), "the region's world corners");
  float untouched[8] = {-1, -1, -1, -1, -1, -1, -1, -1};
  flight_compute_skeleton_2d_region_attachment_vertices(untouched, 8, region, skeleton, 3);
  ok &= check(untouched[0] == -1.0f && untouched[7] == -1.0f,
              "a bone outside the skeleton writes nothing");

  float local[] = {1.0f, 2.0f, 3.0f, 4.0f};
  const float expected_world[] = {11.0f, 22.0f, 13.0f, 24.0f};

  void *mesh = flight_create_mesh_attachment_2d();
  ok &= check(mesh != NULL && !flight_has_mesh_attachment_2d_vertices(mesh), "an empty mesh");
  ok &= check(flight_set_mesh_attachment_2d_vertices(mesh, local, 4) &&
                  flight_has_mesh_attachment_2d_vertices(mesh),
              "the mesh's vertices");
  size_t vertex_len = 0;
  ok &= check(flight_get_mesh_attachment_2d_vertices(mesh, NULL, 0, &vertex_len) && vertex_len == 4,
              "the mesh's vertex length");
  float mesh_world[4] = {0};
  flight_deform_skeleton_2d_mesh_attachment(mesh_world, 4, mesh, skeleton, 0, NULL, 0, guards);
  ok &= check(points_are(mesh_world, expected_world, 4), "the mesh's world points");
  float offsets[] = {1.0f, 1.0f, -1.0f, -1.0f};
  const float expected_deformed[] = {12.0f, 23.0f, 12.0f, 23.0f};
  flight_deform_skeleton_2d_mesh_attachment(mesh_world, 4, mesh, skeleton, 0, offsets, 4, guards);
  ok &= check(points_are(mesh_world, expected_deformed, 4), "a deform offsets the mesh");

  void *path = flight_create_path_attachment_2d();
  unsigned char commands[] = {1, 2};
  flight_set_path_attachment_2d_vertices(path, local, 4);
  flight_set_path_attachment_2d_commands(path, commands, 2);
  flight_set_path_attachment_2d_point_count(path, 2);
  void *path_out = flight_create_path(-1);
  flight_deform_skeleton_2d_path_attachment(path_out, path, skeleton, 0, NULL, 0, guards);
  double path_world[4] = {0};
  size_t path_len = 0;
  unsigned char path_commands[2] = {0};
  size_t commands_len = 0;
  ok &= check(path != NULL && flight_get_path_data(path_out, path_world, 4, &path_len) &&
                  path_len == 4 && path_world[0] == 11.0 && path_world[1] == 22.0 &&
                  path_world[2] == 13.0 && path_world[3] == 24.0,
              "the path's world points");
  ok &= check(flight_get_path_commands(path_out, path_commands, 2, &commands_len) &&
                  commands_len == 2 && path_commands[0] == 1 && path_commands[1] == 2,
              "the path keeps its command stream");
  flight_free_path_ref(path_out);

  void *box = flight_create_bounding_box_attachment_2d();
  flight_set_bounding_box_attachment_2d_vertices(box, local, 4);
  flight_set_bounding_box_attachment_2d_point_count(box, 2);
  float box_world[4] = {0};
  flight_compute_skeleton_2d_bounding_box_attachment_vertices(box_world, 4, box, skeleton, 0, NULL,
                                                              0, guards);
  ok &= check(box != NULL && flight_get_bounding_box_attachment_2d_point_count(box) == 2 &&
                  points_are(box_world, expected_world, 4),
              "the bounding box's world points");

  void *clip = flight_create_clipping_attachment_2d();
  flight_set_clipping_attachment_2d_vertices(clip, local, 4);
  float clip_world[4] = {0};
  flight_compute_skeleton_2d_clipping_attachment_vertices(clip_world, 4, clip, skeleton, 0, NULL, 0,
                                                          guards);
  ok &= check(clip != NULL && points_are(clip_world, expected_world, 4),
              "the clipping polygon's world points");
  flight_set_clipping_attachment_2d_end_slot_index(clip, 3);
  void *range = flight_get_skeleton_2d_clipping_attachment_slot_range(clip, 0, 5);
  ok &= check(range != NULL && flight_get_skeleton_2d_clipping_attachment_slot_range_start(range) == 1 &&
                  flight_get_skeleton_2d_clipping_attachment_slot_range_end(range) == 4,
              "the clipping slot range runs through its end slot");
  flight_free_skeleton2_dclipping_attachment_slot_range(range);
  flight_set_clipping_attachment_2d_end_slot_index(clip, 9);
  range = flight_get_skeleton_2d_clipping_attachment_slot_range(clip, 0, 5);
  ok &= check(flight_get_skeleton_2d_clipping_attachment_slot_range_end(range) == 5,
              "the clipping slot range stops at the slot count");
  flight_free_skeleton2_dclipping_attachment_slot_range(range);

  flight_free_clipping_attachment_2d(clip);
  flight_free_bounding_box_attachment_2d(box);
  flight_free_path_attachment_2d(path);
  flight_free_mesh_attachment_2d(mesh);
  flight_free_region_attachment_2d(region);
  flight_free_skeleton2_dguard_state(guards);
  flight_free_skeleton_2d(skeleton);
  if (ok) {
    printf("flight-ffi skeleton2d attachments: ok\n");
  }
  return ok ? 0 : 1;
}
