/* Strict-C proof that both concrete render-options families preserve last-present precedence. */

#include <stddef.h>
#include <stdio.h>

#include "flight_ffi.h"

static int check(int ok, const char *what) {
  if (!ok) {
    printf("flight-ffi render options carriers: FAILED %s\n", what);
  }
  return ok;
}

int main(void) {
  int ok = 1;
  void *gl_noop = flight_create_gl_render_options_fragment();
  void *gl_disable = flight_create_gl_render_options_fragment();
  void *gl_inherit = flight_create_gl_render_options_fragment();
  void *wgpu_noop = flight_create_wgpu_render_options_fragment();
  void *wgpu_disable = flight_create_wgpu_render_options_fragment();
  void *wgpu_inherit = flight_create_wgpu_render_options_fragment();
  ok &= check(gl_noop != NULL && gl_disable != NULL && gl_inherit != NULL &&
                  wgpu_noop != NULL && wgpu_disable != NULL && wgpu_inherit != NULL,
              "create concrete fragments");
  ok &= check(flight_get_gl_render_options_fragment_stroke_tessellator_mode(gl_inherit) == 0 &&
                  flight_get_wgpu_render_options_fragment_stroke_tessellator_mode(wgpu_inherit) == 0,
              "new fragments inherit");
  ok &= check(flight_set_gl_render_options_fragment_stroke_tessellator_mode(gl_noop, 2) &&
                  flight_set_gl_render_options_fragment_stroke_tessellator_mode(gl_disable, 1) &&
                  flight_set_wgpu_render_options_fragment_stroke_tessellator_mode(wgpu_noop, 2) &&
                  flight_set_wgpu_render_options_fragment_stroke_tessellator_mode(wgpu_disable, 1),
              "populate precedence-bearing fields");
  ok &= check(!flight_set_gl_render_options_fragment_stroke_tessellator_mode(gl_noop, 3) &&
                  flight_get_gl_render_options_fragment_stroke_tessellator_mode(gl_noop) == 2 &&
                  !flight_set_wgpu_render_options_fragment_stroke_tessellator_mode(wgpu_noop, 3) &&
                  flight_get_wgpu_render_options_fragment_stroke_tessellator_mode(wgpu_noop) == 2,
              "invalid modes preserve fragments");

  const void *gl_inherit_last[] = {gl_noop, gl_inherit};
  const void *gl_disable_last[] = {gl_noop, gl_disable};
  const void *gl_noop_last[] = {gl_disable, gl_noop};
  void *merged_gl_inherit_last = flight_merge_gl_render_options(gl_inherit_last, 2);
  void *merged_gl_disable_last = flight_merge_gl_render_options(gl_disable_last, 2);
  void *merged_gl_noop_last = flight_merge_gl_render_options(gl_noop_last, 2);
  ok &= check(
      flight_get_gl_render_options_fragment_stroke_tessellator_mode(merged_gl_inherit_last) == 2 &&
          flight_get_gl_render_options_fragment_stroke_tessellator_mode(merged_gl_disable_last) == 1 &&
          flight_get_gl_render_options_fragment_stroke_tessellator_mode(merged_gl_noop_last) == 2,
      "GL last-present fragment wins");

  const void *wgpu_inherit_last[] = {wgpu_noop, wgpu_inherit};
  const void *wgpu_disable_last[] = {wgpu_noop, wgpu_disable};
  const void *wgpu_noop_last[] = {wgpu_disable, wgpu_noop};
  void *merged_wgpu_inherit_last = flight_merge_wgpu_render_options(wgpu_inherit_last, 2);
  void *merged_wgpu_disable_last = flight_merge_wgpu_render_options(wgpu_disable_last, 2);
  void *merged_wgpu_noop_last = flight_merge_wgpu_render_options(wgpu_noop_last, 2);
  ok &= check(flight_get_wgpu_render_options_fragment_stroke_tessellator_mode(
                  merged_wgpu_inherit_last) == 2 &&
                  flight_get_wgpu_render_options_fragment_stroke_tessellator_mode(
                      merged_wgpu_disable_last) == 1 &&
                  flight_get_wgpu_render_options_fragment_stroke_tessellator_mode(
                      merged_wgpu_noop_last) == 2,
              "WGPU last-present fragment wins");

  flight_free_gl_render_state_render_state_options(merged_gl_inherit_last);
  flight_free_gl_render_state_render_state_options(merged_gl_disable_last);
  flight_free_gl_render_state_render_state_options(merged_gl_noop_last);
  flight_free_wgpu_render_state_render_state_options(merged_wgpu_inherit_last);
  flight_free_wgpu_render_state_render_state_options(merged_wgpu_disable_last);
  flight_free_wgpu_render_state_render_state_options(merged_wgpu_noop_last);
  flight_free_gl_render_options_fragment(gl_noop);
  flight_free_gl_render_options_fragment(gl_disable);
  flight_free_gl_render_options_fragment(gl_inherit);
  flight_free_wgpu_render_options_fragment(wgpu_noop);
  flight_free_wgpu_render_options_fragment(wgpu_disable);
  flight_free_wgpu_render_options_fragment(wgpu_inherit);
  if (!ok) {
    return 1;
  }
  printf("flight-ffi render options carriers: ok\n");
  return 0;
}
