/* Strict C window attachment on a real SDL window. The SDL host binds an app window to its own
 * native window only: one app window holds the attachment at a time, and any handle other than
 * the host's own is refused. Closing a host-owned attachment detaches the app window and leaves
 * the native window running; closing a Flight-owned attachment closes it, ending the host's loop.
 * Adopting a native window created outside the host is not supported and not exercised here. */

#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <threads.h>

#include "flight_ffi.h"

#define CHECK(condition)                                                                        \
  do {                                                                                          \
    if (!(condition)) {                                                                         \
      fprintf(stderr, "check failed at line %d: %s\n", __LINE__, #condition);                    \
      return 1;                                                                                 \
    }                                                                                           \
  } while (0)

/* WindowAttachmentOwnership, in declaration order. */
enum { OWNED_BY_HOST, OWNED_BY_FLIGHT };

#include "native_wait.h"

static int wait_host(void *host, uint32_t timeout_ms) {
  return (int)flight_pump_sdl_host_timeout(host, timeout_ms, NULL);
}

static void pause_briefly(void) {
  struct timespec delay = {0, 10 * 1000 * 1000};
  thrd_sleep(&delay, NULL);
}

/* Pumps a few times and returns the last pump status: 0 running, 1 exited, -1 refused. */
static int32_t pump_a_while(FlightSdlGlHost *host) {
  int32_t status = 0;
  for (int pumps = 0; status == 0 && pumps < 10; pumps++) {
    status = flight_pump_sdl_host(host, NULL);
    pause_briefly();
  }
  return status;
}

int main(void) {
  void *options = flight_create_sdl_host_options("flight-ffi SDL window attach", 160.0, 120.0, true);
  CHECK(options != NULL);
  FlightSdlGlHost *host = flight_create_sdl_host(options);
  flight_free_sdl_host_options(options);
  if (host == NULL) {
    char *reason = flight_explain_sdl_host_failure();
    fprintf(stderr, "SDL host creation: %s\n", reason == NULL ? "unknown error" : reason);
    flight_free_string(reason);
    return 1;
  }
  void *attach = flight_get_sdl_host_window_attach_capability(host);
  void *lifecycle = flight_get_sdl_host_window_lifecycle_capability(host);
  void *native = flight_get_sdl_host_native_window(host);
  void *not_a_window = flight_get_sdl_host_input_source(host);
  CHECK(attach != NULL && lifecycle != NULL && native != NULL && not_a_window != NULL);
  CHECK(flight_get_sdl_host_native_window(host) == native);

  FlightNativeWindowDescriptor descriptor = {.struct_size = sizeof(descriptor)};
  CHECK(!flight_get_native_window_descriptor(not_a_window, &descriptor));
  CHECK(descriptor.kind == 0);
  CHECK(flight_get_native_window_descriptor(native, &descriptor));
  CHECK(descriptor.kind == 1 && descriptor.display && descriptor.window);
  FlightNativeWake *wake = flight_create_native_window_wake(native);
  CHECK(check_wait(host, wake, wait_host, descriptor.window) == 0);

  /* Only the host's own window handle attaches. */
  void *win = flight_create_app_window();
  void *rival = flight_create_app_window();
  CHECK(!flight_attach_window(attach, lifecycle, win, NULL, OWNED_BY_HOST));
  CHECK(!flight_attach_window(attach, lifecycle, win, not_a_window, OWNED_BY_HOST));
  CHECK(flight_attach_window(attach, lifecycle, win, native, OWNED_BY_HOST));
  CHECK(flight_attach_window(attach, lifecycle, win, native, OWNED_BY_HOST));
  CHECK(!flight_attach_window(attach, lifecycle, win, native, OWNED_BY_FLIGHT));
  CHECK(!flight_attach_window(attach, lifecycle, rival, native, OWNED_BY_HOST));

  /* Closing a host-owned attachment detaches the app window; the native window keeps running and
   * can be attached again. */
  CHECK(flight_close_window(lifecycle, win));
  CHECK(pump_a_while(host) == 0);
  CHECK(flight_attach_window(attach, lifecycle, rival, native, OWNED_BY_FLIGHT));

  /* Closing a Flight-owned attachment closes the native window, and the host's loop ends. */
  CHECK(flight_close_window(lifecycle, rival));
  CHECK(pump_a_while(host) == 1);
  void *late = flight_create_app_window();
  CHECK(!flight_attach_window(attach, lifecycle, late, native, OWNED_BY_HOST));

  /* After destruction the lent handle and capability are refused. */
  flight_destroy_sdl_host(host);
  CHECK(!flight_wake_native_event_loop(wake));
  flight_free_native_wake(wake);
  CHECK(!flight_attach_window(attach, lifecycle, late, native, OWNED_BY_HOST));
  flight_free_app_window_ref(late);
  flight_free_app_window_ref(rival);
  flight_free_app_window_ref(win);
  printf("flight-ffi SDL window attach: ok\n");
  return 0;
}
