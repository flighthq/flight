/* Strict-C proof that both concrete render-options families have owned merge fragments. */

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
  void *gl = flight_create_gl_render_options_fragment();
  void *wgpu = flight_create_wgpu_render_options_fragment();
  ok &= check(gl != NULL && wgpu != NULL, "create concrete fragments");

  const void *gl_fragments[] = {gl};
  const void *wgpu_fragments[] = {wgpu};
  void *merged_gl = flight_merge_gl_render_options(gl_fragments, 1);
  void *merged_wgpu = flight_merge_wgpu_render_options(wgpu_fragments, 1);
  ok &= check(merged_gl != NULL && merged_wgpu != NULL,
              "merge concrete fragments");

  flight_free_gl_render_state_render_state_options(merged_gl);
  flight_free_wgpu_render_state_render_state_options(merged_wgpu);
  flight_free_gl_render_options_fragment(gl);
  flight_free_wgpu_render_options_fragment(wgpu);
  if (!ok) {
    return 1;
  }
  printf("flight-ffi render options carriers: ok\n");
  return 0;
}
