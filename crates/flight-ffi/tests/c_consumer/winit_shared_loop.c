/* Two winit WGPU windows share one caller-owned native event loop.
 *
 * Both windows are created on the loop's one winit event loop; a single-call host is refused
 * while that loop is live. A window-manager close request naming the first window ends only that
 * window. It is destroyed while the second keeps pumping and presents a known colour on screen
 * through its render target, before and after the loop's other window is gone. The loop cannot be
 * destroyed under a live window, outlives both windows, and is destroyed last.
 *
 * The harness supplies FLIGHT_FFI_X11_CLOSE, a script that sends WM_DELETE_WINDOW to the X11
 * window with the given title, exactly what a title-bar close button delivers.
 */

#define _POSIX_C_SOURCE 200809L

#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <threads.h>
#include <time.h>

#include "flight_ffi.h"

#define FIRST "flight-ffi winit shared first"
#define SECOND "flight-ffi winit shared second"

#define CHECK(condition)                                                                          \
  do {                                                                                            \
    if (!(condition)) {                                                                           \
      fprintf(stderr, "check failed at line %d: %s\n", __LINE__, #condition);                    \
      return 1;                                                                                   \
    }                                                                                             \
  } while (0)

#include "desktop_window.h"

static const struct timespec delay = {0, 10000000};

static FlightNativeWindow *open_window(FlightNativeEventLoop *event_loop, const char *title) {
  char *error = NULL;
  FlightNativeWindow *window =
      flight_create_winit_native_window_with_transparency(
          event_loop, title, 64u, 48u, true, strcmp(title, FIRST) == 0, 0u, &error);
  if (window == NULL) {
    fprintf(stderr, "winit native window %s failed: %s\n", title,
            error == NULL ? "no reason" : error);
  }
  flight_free_string(error);
  return window;
}

/* Samples one presented pixel of the titled window from the X server. */
static bool presents_pixel(const char *title, unsigned char red, unsigned char green,
                           unsigned char blue) {
  char command[512];
  int written = snprintf(command, sizeof command,
                         "window=$(xdotool search --onlyvisible --name '^%s$' | head -1) && "
                         "[ -n \"$window\" ] && "
                         "xwd -silent -id \"$window\" | convert xwd:- -crop 1x1+8+8 -depth 8 rgb:-",
                         title);
  if (written <= 0 || (size_t)written >= sizeof command) {
    return false;
  }
  FILE *pixels = popen(command, "r");
  if (pixels == NULL) {
    return false;
  }
  unsigned char rgb[3];
  size_t size = fread(rgb, 1, sizeof rgb, pixels);
  int status = pclose(pixels);
  return status == 0 && size == sizeof rgb && rgb[0] == red && rgb[1] == green && rgb[2] == blue;
}

/* Clears the window through its canonical render target until the colour is on screen. */
static int render_until_presented(FlightNativeEventLoop *event_loop, FlightNativeWindow *window,
                                  const char *title, float red, float green, float blue) {
  void *target = flight_create_native_window_render_target(window);
  void *state = flight_create_wgpu_render_state(flight_get_native_window_wgpu_device(window), NULL);
  void *proxies = flight_create_wgpu_scene_2d_render_proxies();
  void *clear = flight_create_render_target_clear_color(red, green, blue, 1.0f);
  CHECK(target != NULL && state != NULL && proxies != NULL && clear != NULL);
  bool presented = false;
  for (int frame = 0; frame < 40 && !presented; ++frame) {
    CHECK(flight_pump_native_event_loop(event_loop, NULL) == 0u);
    FlightWgpuRenderPassHandle *pass = flight_begin_wgpu_render_pass(state, target, clear);
    CHECK(pass != NULL);
    CHECK(flight_end_wgpu_render_pass(pass));
    flight_free_wgpu_render_pass_handle(pass);
    flight_submit_wgpu_frame(state);
    thrd_sleep(&delay, NULL);
    presented = presents_pixel(title, (unsigned char)(red * 255.0f),
                               (unsigned char)(green * 255.0f), (unsigned char)(blue * 255.0f));
  }
  flight_free_render_target_clear(clear);
  flight_destroy_wgpu_render_state(state, proxies);
  flight_free_wgpu_scene_2d_render_proxies(proxies);
  flight_free_wgpu_render_state(state);
  CHECK(presented);
  return 0;
}

static bool send_close_request(const char *title) {
  const char *script = getenv("FLIGHT_FFI_X11_CLOSE");
  char command[512];
  if (script == NULL) {
    return false;
  }
  int written = snprintf(command, sizeof command, "python3 -I '%s' '%s'", script, title);
  return written > 0 && (size_t)written < sizeof command && system(command) == 0;
}

int main(void) {
  FlightNativeEventLoop *event_loop = flight_create_winit_native_event_loop();
  CHECK(event_loop != NULL);
  CHECK(flight_get_native_window_creation_failure_stage(event_loop) == NULL);
  char *diagnostic = NULL;
  CHECK(flight_create_winit_native_window(event_loop, FIRST, 0u, 48u, true, 0u, &diagnostic) == NULL);
  CHECK(diagnostic != NULL && strstr(diagnostic, "dimensions") != NULL);
  flight_free_string(diagnostic);
  char *stage = flight_get_native_window_creation_failure_stage(event_loop);
  char *message = flight_get_native_window_creation_failure_platform_message(event_loop);
  CHECK(stage != NULL && strcmp(stage, "options") == 0);
  CHECK(message != NULL && *message == 0);
  flight_free_string(message);
  FlightNativeWindow *first = open_window(event_loop, FIRST);
  CHECK(flight_get_native_window_creation_failure_stage(event_loop) == NULL);
  CHECK(flight_get_native_window_creation_failure_platform_message(event_loop) == NULL);
  CHECK(strcmp(stage, "options") == 0);
  flight_free_string(stage);
  FlightNativeWindow *second = open_window(event_loop, SECOND);
  CHECK(first != NULL && second != NULL && first != second);
  CHECK(flight_is_native_window_transparent(first));
  CHECK(!flight_is_native_window_transparent(second));
  CHECK(check_desktop_window(first, false) == 0);
  CHECK(flight_stack_native_window(first, second, 1));
  CHECK(flight_stack_native_window(first, second, 2));
  CHECK(flight_stack_native_window(first, NULL, 0));
  /* A second loop cannot claim this backend. Its raw error belongs only to that loop. */
  FlightNativeEventLoop *other = flight_create_winit_native_event_loop();
  CHECK(other != NULL);
  CHECK(flight_create_winit_native_window(other, FIRST, 64u, 48u, true, 0u, &diagnostic) == NULL);
  stage = flight_get_native_window_creation_failure_stage(other);
  message = flight_get_native_window_creation_failure_platform_message(other);
  CHECK(stage && strcmp(stage, "event-loop") == 0);
  CHECK(message && *message && diagnostic && strcmp(message, diagnostic) != 0);
  CHECK(strstr(diagnostic, message) != NULL);
  CHECK(flight_get_native_window_creation_failure_stage(event_loop) == NULL);
  flight_free_string(stage);
  flight_free_string(message);
  flight_free_string(diagnostic);
  flight_free_native_event_loop(other);
  /* The private-loop single-call host cannot claim winit while the shared loop holds it. */
  CHECK(flight_create_winit_host("flight-ffi winit refused", 64u, 48u, true, 0u) == NULL);

  for (int frame = 0; frame < 20; ++frame) {
    CHECK(flight_pump_native_event_loop(event_loop, NULL) == 0u);
    thrd_sleep(&delay, NULL);
  }
  CHECK(flight_is_native_window_open(first) && flight_is_native_window_open(second));

  /* The close request names the first window, so only the first window closes and the loop keeps
   * running for the second. */
  CHECK(send_close_request(FIRST));
  for (int attempt = 0; attempt < 500 && flight_is_native_window_open(first); ++attempt) {
    CHECK(flight_pump_native_event_loop(event_loop, NULL) == 0u);
    thrd_sleep(&delay, NULL);
  }
  CHECK(!flight_is_native_window_open(first));
  CHECK(flight_is_native_window_open(second));
  CHECK(flight_destroy_native_window(first));

  /* The surviving window keeps rendering on the shared loop after its sibling is destroyed. */
  CHECK(render_until_presented(event_loop, second, SECOND, 0.0f, 0.0f, 1.0f) == 0);
  CHECK(render_until_presented(event_loop, second, SECOND, 1.0f, 0.0f, 0.0f) == 0);
  CHECK(flight_is_native_window_open(second));
  /* The loop cannot be destroyed under a live window. */
  CHECK(!flight_destroy_native_event_loop(event_loop));

  CHECK(send_close_request(SECOND));
  int exit_code = -1;
  uint32_t status = 0u;
  for (int attempt = 0; attempt < 500 && status == 0u; ++attempt) {
    status = flight_pump_native_event_loop(event_loop, &exit_code);
    thrd_sleep(&delay, NULL);
  }
  CHECK(status == 1u && !flight_is_native_window_open(second));
  CHECK(flight_destroy_native_window(second));

  /* The loop outlives its windows: it still pumps, then is destroyed last. */
  CHECK(flight_pump_native_event_loop(event_loop, NULL) == 0u);
  FlightNativeWindow *replacement = open_window(event_loop, FIRST);
  CHECK(replacement != NULL);
  CHECK(flight_request_native_window_exit(replacement));
  CHECK(flight_pump_native_event_loop(event_loop, NULL) == 1u);
  CHECK(!flight_is_native_window_open(replacement));
  CHECK(flight_destroy_native_window(replacement));
  CHECK(flight_destroy_native_event_loop(event_loop));
  printf("flight-ffi winit shared loop: ok\n");
  return 0;
}
