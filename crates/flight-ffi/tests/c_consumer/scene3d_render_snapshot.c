/* Strict C use of prepareScene3DRender on a live wgpu state. The SDK prepares into a list the state
 * reuses, so C receives an owned, read-only snapshot instead of a borrow: each prepare is its own
 * snapshot, a snapshot stays readable after its state is destroyed, the forward-light pass reads the
 * snapshot, and each field reader returns its own copy. The call claims the state, so a NULL input
 * or a state an open render pass borrows is refused with NULL, and the same state prepares again
 * once the pass ends. */

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>

#include "flight_ffi.h"

void *flight_stand_in_create_wgpu_render_state(void);
void *flight_stand_in_create_wgpu_texture_target(const void *state, double width, double height);
void flight_stand_in_destroy_wgpu_render_state(void *state);
void flight_stand_in_destroy_wgpu_render_target(void *target);

static int check(int ok, const char *what) {
  if (!ok) {
    printf("flight-ffi scene3d render snapshot: FAILED %s\n", what);
  }
  return ok;
}

int main(void) {
  int ok = 1;
  void *state = flight_stand_in_create_wgpu_render_state();
  FlightNode *scene = flight_create_display_object();
  void *camera = flight_create_camera_3d();
  void *lights = flight_create_scene_3d_lights();
  ok &= check(state != NULL && scene != NULL && camera != NULL && lights != NULL, "inputs");
  void *square = flight_prepare_wgpu_scene_3d_render(state, scene, camera, lights, 1.0);
  ok &= check(square != NULL, "prepare returns a snapshot");
  ok &= check(flight_get_scene3_drender_list_mesh_count(square) == 0 &&
                  flight_get_scene3_drender_list_instanced_mesh_count(square) == 0,
              "a scene without meshes has no visible meshes");
  void *square_lights = flight_get_scene3_drender_list_lights(square);
  uint32_t square_version = flight_get_scene3_dlight_block_version(square_lights);
  ok &= check(flight_get_scene3_dlight_block_ambient_count(square_lights) == 0,
              "the light block copy reads the empty lights");

  /* A second prepare on the same state is a second, separately owned snapshot. */
  void *wide = flight_prepare_wgpu_scene_3d_render(state, scene, camera, lights, 2.0);
  ok &= check(wide != NULL && wide != square, "a second prepare is a second snapshot");
  void *square_lights_again = flight_get_scene3_drender_list_lights(square);
  ok &= check(square_lights_again != square_lights &&
                  flight_get_scene3_dlight_block_version(square_lights_again) == square_version,
              "each light read returns its own copy");
  flight_free_scene3_dlight_block(square_lights_again);
  flight_free_scene3_dlight_block(square_lights);

  void *matrix = flight_get_scene3_drender_list_view_projection(square);
  void *matrix_again = flight_get_scene3_drender_list_view_projection(square);
  ok &= check(matrix != NULL && matrix_again != NULL && matrix != matrix_again,
              "each matrix read returns its own copy");
  flight_free_matrix4(matrix_again);
  flight_free_matrix4(matrix);
  ok &= check(flight_get_scene3_drender_list_lights(NULL) == NULL &&
                  flight_get_scene3_drender_list_view_projection(NULL) == NULL,
              "a NULL snapshot has no fields");

  /* The forward-light pass borrows the snapshot for the call; C still owns it afterwards. */
  void *forward = flight_create_wgpu_scene_3d_forward_light_list();
  flight_prepare_wgpu_scene3d_forward_lights(forward, state, wide, lights);
  ok &= check(flight_get_wgpu_scene3_dforward_light_list_mesh_count(forward) == 0,
              "forward lights read the snapshot's meshes");
  flight_free_wgpu_scene3_dforward_light_list(forward);

  /* NULL inputs and a state an open pass borrows are refused without preparing. */
  ok &= check(flight_prepare_wgpu_scene_3d_render(NULL, scene, camera, lights, 1.0) == NULL,
              "a NULL state is refused");
  ok &= check(flight_prepare_wgpu_scene_3d_render(state, NULL, camera, lights, 1.0) == NULL,
              "a NULL scene is refused");
  ok &= check(flight_prepare_wgpu_scene_3d_render(state, scene, NULL, lights, 1.0) == NULL,
              "a NULL camera is refused");
  ok &= check(flight_prepare_wgpu_scene_3d_render(state, scene, camera, NULL, 1.0) == NULL,
              "NULL lights are refused");
  void *target = flight_stand_in_create_wgpu_texture_target(state, 4.0, 4.0);
  FlightWgpuRenderPassHandle *pass = flight_begin_wgpu_render_pass(state, target, NULL);
  ok &= check(pass != NULL, "pass begins");
  ok &= check(flight_prepare_wgpu_scene_3d_render(state, scene, camera, lights, 1.0) == NULL,
              "a state an open pass borrows is refused");
  ok &= check(flight_end_wgpu_render_pass(pass), "pass ends");
  flight_free_wgpu_render_pass_handle(pass);
  void *after = flight_prepare_wgpu_scene_3d_render(state, scene, camera, lights, 1.0);
  ok &= check(after != NULL, "the state prepares again once the pass ends");

  /* Snapshots own their data: they stay readable after the state that prepared them is gone. */
  flight_stand_in_destroy_wgpu_render_target(target);
  flight_stand_in_destroy_wgpu_render_state(state);
  void *orphan_lights = flight_get_scene3_drender_list_lights(square);
  ok &= check(flight_get_scene3_drender_list_mesh_count(wide) == 0 && orphan_lights != NULL &&
                  flight_get_scene3_dlight_block_version(orphan_lights) == square_version,
              "a snapshot outlives its render state");
  flight_free_scene3_dlight_block(orphan_lights);
  flight_free_scene3_drender_list(after);
  flight_free_scene3_drender_list(wide);
  flight_free_scene3_drender_list(square);
  flight_free_scene3_dlights(lights);
  flight_free_camera3_d(camera);
  flight_free_node(scene);
  if (ok) {
    printf("flight-ffi scene3d render snapshot: ok\n");
  }
  return ok ? 0 : 1;
}
