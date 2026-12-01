/* Strict C use of the render view lowering: a C caller holds a view as its three parts, and
 * flight_resize_wgpu_texture_render_view borrows them together for one call only. The target is
 * resized to the device extent and the viewport takes that extent and ratio; an unchanged extent
 * leaves the target alone; NULL parts and a state an open render pass holds are refused; an extent over the device limit panics inside
 * the backend resize, which is contained and returns false without touching the viewport. Nothing
 * outlives the call, so a part freed afterwards leaves no dangling view.
 *
 * This is the C equivalent of createRenderView + resizeRenderView: the view is composed from its
 * parts for each call, so createRenderView has no separate C symbol. */

#include <stdbool.h>
#include <stdio.h>

#include "flight_ffi.h"

void *flight_stand_in_create_wgpu_render_state(void);
void flight_stand_in_destroy_wgpu_render_state(void *state);
void *flight_stand_in_create_wgpu_texture_render_target(const void *state, double width,
                                                        double height);
void *flight_stand_in_create_wgpu_texture_target(const void *state, double width, double height);
void flight_stand_in_destroy_wgpu_render_target(void *target);

static int check(int ok, const char *what) {
  if (!ok) {
    printf("flight-ffi render view resize: FAILED %s\n", what);
  }
  return ok;
}

int main(void) {
  int ok = 1;
  void *state = flight_stand_in_create_wgpu_render_state();
  void *target = flight_stand_in_create_wgpu_texture_render_target(state, 16.0, 16.0);
  void *viewport = flight_create_viewport();
  ok &= check(state != NULL && target != NULL && viewport != NULL, "view parts");

  /* Logical 20x10 at ratio 2 is a 40x20 device extent for the target and the viewport. */
  ok &= check(flight_resize_wgpu_texture_render_view(state, target, viewport, 20.0, 10.0, 2.0),
              "resize");
  ok &= check(flight_get_wgpu_texture_render_target_width(target) == 40u &&
                  flight_get_wgpu_texture_render_target_height(target) == 20u,
              "target takes the device extent");
  ok &= check(flight_get_viewport_width(viewport) == 40.0 &&
                  flight_get_viewport_height(viewport) == 20.0 &&
                  flight_get_viewport_device_pixel_ratio(viewport) == 2.0,
              "viewport takes the device extent and ratio");

  /* The same extent through another ratio split leaves the target and rewrites only the ratio. */
  ok &= check(flight_resize_wgpu_texture_render_view(state, target, viewport, 40.0, 20.0, 1.0),
              "same-extent resize");
  ok &= check(flight_get_wgpu_texture_render_target_width(target) == 40u &&
                  flight_get_viewport_device_pixel_ratio(viewport) == 1.0,
              "same extent keeps the target");

  /* NULL parts are refused without writing. */
  ok &= check(!flight_resize_wgpu_texture_render_view(NULL, target, viewport, 8.0, 8.0, 1.0),
              "NULL state");
  ok &= check(!flight_resize_wgpu_texture_render_view(state, NULL, viewport, 8.0, 8.0, 1.0),
              "NULL target");
  ok &= check(!flight_resize_wgpu_texture_render_view(state, target, NULL, 8.0, 8.0, 1.0),
              "NULL viewport");
  ok &= check(flight_get_viewport_width(viewport) == 40.0, "refused calls leave the viewport");

  /* A state another call holds is refused: an open render pass borrows the state until it ends. */
  void *pass_target = flight_stand_in_create_wgpu_texture_target(state, 8.0, 8.0);
  FlightWgpuRenderPassHandle *pass = flight_begin_wgpu_render_pass(state, pass_target, NULL);
  ok &= check(pass != NULL, "open pass");
  ok &= check(!flight_resize_wgpu_texture_render_view(state, target, viewport, 8.0, 8.0, 1.0),
              "a state an open pass holds is refused");
  ok &= check(flight_get_viewport_width(viewport) == 40.0 &&
                  flight_get_wgpu_texture_render_target_width(target) == 40u,
              "a refused claim leaves the view parts");
  ok &= check(flight_end_wgpu_render_pass(pass), "end pass");
  flight_free_wgpu_render_pass_handle(pass);
  flight_stand_in_destroy_wgpu_render_target(pass_target);

  /* An extent over the device limit panics in the backend; the panic is contained. */
  ok &= check(!flight_resize_wgpu_texture_render_view(state, target, viewport, 1.0e7, 8.0, 1.0),
              "an oversize extent is refused");
  ok &= check(flight_get_viewport_width(viewport) == 40.0 &&
                  flight_get_wgpu_texture_render_target_width(target) == 40u,
              "a contained panic leaves the view parts");

  /* No borrow outlives a call: the parts are freed in any order, then a fresh target resizes. */
  flight_free_wgpu_texture_render_target(target);
  void *next = flight_stand_in_create_wgpu_texture_render_target(state, 4.0, 4.0);
  ok &= check(flight_resize_wgpu_texture_render_view(state, next, viewport, 6.0, 6.0, 1.0) &&
                  flight_get_wgpu_texture_render_target_width(next) == 6u,
              "a fresh target resizes after the old one is freed");
  flight_free_wgpu_texture_render_target(next);
  flight_free_viewport(viewport);
  flight_stand_in_destroy_wgpu_render_state(state);
  if (ok) {
    printf("flight-ffi render view resize: ok\n");
  }
  return ok ? 0 : 1;
}
