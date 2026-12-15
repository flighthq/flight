/* A winit native window renders and presents through its canonical render target.
 *
 * flight_create_native_window_render_target lends the window's own WgpuRenderTarget, the target
 * flight_begin_wgpu_render_pass reads. A known clear colour reaches the window on screen within a
 * bounded number of pumped frames, sampled from the X server. The getter refuses NULL and returns
 * the same target on every call.
 */

#define _POSIX_C_SOURCE 200809L

#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <threads.h>
#include <time.h>

#include "flight_ffi.h"

#define TITLE "flight-ffi winit native render"

#define CHECK(condition)                                                                          \
  do {                                                                                            \
    if (!(condition)) {                                                                           \
      fprintf(stderr, "check failed at line %d: %s\n", __LINE__, #condition);                    \
      return 1;                                                                                   \
    }                                                                                             \
  } while (0)

static const struct timespec delay = {0, 20000000};

/* Samples one presented pixel of the titled window from the X server. */
static bool presents_blue_pixel(void) {
  FILE *pixels = popen("window=$(xdotool search --onlyvisible --name '^" TITLE "$' | head -1) && "
                       "[ -n \"$window\" ] && "
                       "xwd -silent -id \"$window\" | convert xwd:- -crop 1x1+8+8 -depth 8 rgb:-",
                       "r");
  if (pixels == NULL) {
    return false;
  }
  unsigned char rgb[3];
  size_t size = fread(rgb, 1, sizeof rgb, pixels);
  int status = pclose(pixels);
  return status == 0 && size == sizeof rgb && rgb[0] == 0u && rgb[1] == 0u && rgb[2] == 255u;
}

int main(void) {
  CHECK(flight_create_native_window_render_target(NULL) == NULL);
  FlightNativeEventLoop *event_loop = flight_create_winit_native_event_loop();
  CHECK(event_loop != NULL);
  char *error = NULL;
  FlightNativeWindow *window =
      flight_create_winit_native_window(event_loop, TITLE, 64u, 48u, true, 0u, &error);
  if (window == NULL) {
    fprintf(stderr, "winit native window failed: %s\n", error == NULL ? "no reason" : error);
  }
  flight_free_string(error);
  CHECK(window != NULL);

  void *target = flight_create_native_window_render_target(window);
  CHECK(target != NULL);
  CHECK(flight_create_native_window_render_target(window) == target);
  void *state = flight_create_wgpu_render_state(flight_get_native_window_wgpu_device(window), NULL);
  void *proxies = flight_create_wgpu_scene_2d_render_proxies();
  void *blue = flight_create_render_target_clear_color(0.0f, 0.0f, 1.0f, 1.0f);
  CHECK(state != NULL && proxies != NULL && blue != NULL);

  bool presented = false;
  for (int frame = 0; frame < 40 && !presented; ++frame) {
    CHECK(flight_pump_native_event_loop(event_loop, NULL) == 0u);
    FlightWgpuRenderPassHandle *pass = flight_begin_wgpu_render_pass(state, target, blue);
    CHECK(pass != NULL);
    CHECK(flight_end_wgpu_render_pass(pass));
    flight_free_wgpu_render_pass_handle(pass);
    flight_submit_wgpu_frame(state);
    thrd_sleep(&delay, NULL);
    presented = presents_blue_pixel();
  }
  CHECK(presented);

  flight_free_render_target_clear(blue);
  flight_destroy_wgpu_render_state(state, proxies);
  flight_free_wgpu_scene_2d_render_proxies(proxies);
  flight_free_wgpu_render_state(state);
  CHECK(flight_destroy_native_window(window));
  CHECK(flight_destroy_native_event_loop(event_loop));
  printf("flight-ffi winit native render: ok\n");
  return 0;
}
