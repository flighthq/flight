/* A Flight SDL window lends its raw platform handles to C.
 *
 * flight_get_native_window_descriptor fills a v1 FlightNativeWindowDescriptor from an SDL GL native
 * window. On X11 it is kind 1 (Xlib), and the lent Display pointer and Window id are live: XGetGeometry
 * on them, called through libX11 in this process, reports the window's 48x32 size. A too-small record and
 * a destroyed window (while its loop is still live) are refused without writing.
 */

#include <dlfcn.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "flight_ffi.h"

#define WIDTH 48u
#define HEIGHT 32u

#define CHECK(condition)                                                                          \
  do {                                                                                            \
    if (!(condition)) {                                                                           \
      fprintf(stderr, "check failed at line %d: %s\n", __LINE__, #condition);                    \
      return 1;                                                                                   \
    }                                                                                             \
  } while (0)

#include "desktop_window.h"

typedef int (*XGetGeometryFn)(void *, unsigned long, unsigned long *, int *, int *, unsigned *,
                              unsigned *, unsigned *, unsigned *);

typedef int (*WarpFn)(void *, unsigned long, unsigned long, int, int, unsigned, unsigned, int, int);
typedef int (*QueryFn)(void *, unsigned long, unsigned long *, unsigned long *, int *, int *, int *,
                       int *, unsigned *);

/* Read the actual pointer position before any event pump can correct it. */
static int check_confinement(FlightNativeEventLoop *loop, FlightNativeWindow *window,
                             FlightNativeWindowDescriptor lent) {
  void *x11 = dlopen("libX11.so.6", RTLD_NOW | RTLD_LOCAL);
  CHECK(x11 != NULL);
  WarpFn warp = NULL;
  QueryFn query = NULL;
  void *symbol = dlsym(x11, "XWarpPointer");
  memcpy(&warp, &symbol, sizeof warp);
  symbol = dlsym(x11, "XQueryPointer");
  memcpy(&query, &symbol, sizeof query);
  CHECK(warp && query);
  unsigned long root, child;
  unsigned mask;
  int rx, ry, x, y;
  void *display = (void *)lent.display;
  for (int enabled = 1; enabled >= 0; --enabled) {
    CHECK(flight_set_native_window_pointer_rectangle(window, enabled, 2, 3, 8, 6));
    warp(display, 0, lent.window, 0, 0, 0, 0, 20, 20);
    CHECK(query(display, lent.window, &root, &child, &rx, &ry, &x, &y, &mask));
    if (enabled) {
      CHECK(x >= 2 && x < 10 && y >= 3 && y < 9);
      CHECK(flight_pump_native_event_loop(loop, NULL) == 0u);
      warp(display, 0, lent.window, 0, 0, 0, 0, 20, 20);
      CHECK(query(display, lent.window, &root, &child, &rx, &ry, &x, &y, &mask));
      CHECK(x >= 2 && x < 10 && y >= 3 && y < 9);
    } else {
      CHECK(x == 20 && y == 20);
    }
  }
  dlclose(x11);
  return 0;
}

/* Asks the X server, through the lent Display, for the lent window's size. */
static bool lent_window_geometry(const FlightNativeWindowDescriptor *descriptor, unsigned *width,
                                 unsigned *height) {
  void *x11 = dlopen("libX11.so.6", RTLD_NOW | RTLD_LOCAL);
  if (x11 == NULL) {
    return false;
  }
  void *symbol = dlsym(x11, "XGetGeometry");
  XGetGeometryFn get_geometry = NULL;
  memcpy(&get_geometry, &symbol, sizeof get_geometry);
  unsigned long root = 0;
  int x = 0;
  int y = 0;
  unsigned border = 0;
  unsigned depth = 0;
  bool ok = get_geometry != NULL &&
            get_geometry((void *)descriptor->display, (unsigned long)descriptor->window, &root, &x,
                         &y, width, height, &border, &depth) != 0;
  dlclose(x11);
  return ok;
}

int main(void) {
  FlightNativeEventLoop *event_loop = flight_create_sdl_native_event_loop();
  CHECK(event_loop != NULL);
  CHECK(flight_get_native_window_creation_failure_stage(event_loop) == NULL);
  char *diagnostic = NULL;
  CHECK(flight_create_sdl_native_wgpu_window(event_loop, NULL, 0, HEIGHT, true, &diagnostic) == NULL);
  CHECK(diagnostic != NULL && strstr(diagnostic, "dimensions") != NULL);
  flight_free_string(diagnostic);
  char *stage = flight_get_native_window_creation_failure_stage(event_loop);
  char *message = flight_get_native_window_creation_failure_platform_message(event_loop);
  CHECK(stage != NULL && strcmp(stage, "options") == 0);
  CHECK(message != NULL && *message == 0);
  flight_free_string(message);
  void *options =
      flight_create_sdl_host_options("flight-ffi sdl native window descriptor", WIDTH, HEIGHT, true);
  CHECK(options != NULL);
  char *error = NULL;
  FlightNativeWindow *window = flight_create_sdl_native_gl_window(event_loop, options, &error);
  flight_free_sdl_host_options(options);
  if (window == NULL) {
    fprintf(stderr, "SDL native GL window failed: %s\n", error == NULL ? "no reason" : error);
  }
  flight_free_string(error);
  CHECK(window != NULL);
  CHECK(flight_get_native_window_creation_failure_stage(event_loop) == NULL);
  CHECK(flight_get_native_window_creation_failure_platform_message(event_loop) == NULL);
  CHECK(strcmp(stage, "options") == 0);
  flight_free_string(stage);
  /* A second loop cannot claim this backend. Its raw error belongs only to that loop. */
  FlightNativeEventLoop *other = flight_create_sdl_native_event_loop();
  CHECK(other != NULL);
  CHECK(flight_create_sdl_native_gl_window(other, NULL, &diagnostic) == NULL);
  stage = flight_get_native_window_creation_failure_stage(other);
  message = flight_get_native_window_creation_failure_platform_message(other);
  CHECK(stage && strcmp(stage, "sdl") == 0);
  CHECK(message && *message && diagnostic && strcmp(message, diagnostic) != 0);
  CHECK(strstr(diagnostic, message) != NULL);
  CHECK(flight_get_native_window_creation_failure_stage(event_loop) == NULL);
  flight_free_string(stage);
  flight_free_string(message);
  flight_free_string(diagnostic);
  flight_free_native_event_loop(other);
  CHECK(flight_pump_native_event_loop(event_loop, NULL) == 0u);

  FlightNativeWindowDescriptor lent;
  memset(&lent, 0, sizeof lent);
  lent.struct_size = sizeof lent;
  CHECK(flight_get_native_window_descriptor(window, &lent));
  CHECK(lent.kind == FLIGHT_NATIVE_WINDOW_XLIB);
  CHECK(check_desktop_window(window, true) == 0);
  CHECK(lent.display != 0 && lent.window != 0 && lent.auxiliary == 0);
  unsigned width = 0;
  unsigned height = 0;
  CHECK(lent_window_geometry(&lent, &width, &height));
  CHECK(width == WIDTH && height == HEIGHT);
  CHECK(check_confinement(event_loop, window, lent) == 0);

  FlightNativeWindowDescriptor small;
  memset(&small, 0x5a, sizeof small);
  small.struct_size = sizeof small - 1u;
  FlightNativeWindowDescriptor before = small;
  CHECK(!flight_get_native_window_descriptor(window, &small));
  CHECK(memcmp(&small, &before, sizeof small) == 0);

  /* A destroyed window leaves a tombstone in its live loop and lends nothing. */
  CHECK(flight_destroy_native_window(window));
  FlightNativeWindowDescriptor none = before;
  none.struct_size = sizeof none;
  FlightNativeWindowDescriptor none_before = none;
  CHECK(!flight_get_native_window_descriptor(window, &none));
  CHECK(memcmp(&none, &none_before, sizeof none) == 0);
  CHECK(flight_destroy_native_event_loop(event_loop));
  printf("flight-ffi SDL native window descriptor: ok\n");
  return 0;
}
