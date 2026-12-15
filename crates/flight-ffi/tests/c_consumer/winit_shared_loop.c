/* Two winit WGPU windows share one caller-owned native event loop.
 *
 * Both windows are created on the loop's one winit event loop; a single-call host is refused
 * while that loop is live. A window-manager close request naming the first window ends only that
 * window. It is destroyed while the second keeps pumping. The loop cannot be
 * destroyed under a live window, outlives both windows, and is destroyed last.
 *
 * The harness supplies FLIGHT_FFI_X11_CLOSE, a script that sends WM_DELETE_WINDOW to the X11
 * window with the given title, exactly what a title-bar close button delivers.
 */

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

static const struct timespec delay = {0, 10000000};

static FlightNativeWindow *open_window(FlightNativeEventLoop *event_loop, const char *title) {
  char *error = NULL;
  FlightNativeWindow *window =
      flight_create_winit_native_window(event_loop, title, 64u, 48u, true, 0u, &error);
  if (window == NULL) {
    fprintf(stderr, "winit native window %s failed: %s\n", title,
            error == NULL ? "no reason" : error);
  }
  flight_free_string(error);
  return window;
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
  FlightNativeWindow *first = open_window(event_loop, FIRST);
  FlightNativeWindow *second = open_window(event_loop, SECOND);
  CHECK(first != NULL && second != NULL && first != second);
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

  /* The surviving window keeps pumping on the shared loop after its sibling is destroyed. */
  for (int frame = 0; frame < 20; ++frame) {
    CHECK(flight_pump_native_event_loop(event_loop, NULL) == 0u);
    thrd_sleep(&delay, NULL);
  }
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
  CHECK(flight_destroy_native_event_loop(event_loop));
  printf("flight-ffi winit shared loop: ok\n");
  return 0;
}
