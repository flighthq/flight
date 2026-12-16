/* A Flight winit window lends its raw platform handles to C, and they round-trip into caller WGPU.
 *
 * flight_get_native_window_descriptor fills a v1 FlightNativeWindowDescriptor from the window. On X11
 * it is kind 1 (Xlib): the lent Display pointer and Window id are live, because XGetGeometry on them,
 * called through libX11 in this process, reports the window's 64x48 size. A too-small record, NULL out,
 * NULL window and a destroyed window (while its loop is still live) are refused without writing. The
 * same record then creates a caller-WGPU presentation owner whose canonical render target clears and
 * presents a known colour, sampled back from the X server.
 */

#define _POSIX_C_SOURCE 200809L

#include <dlfcn.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <threads.h>
#include <time.h>

#include "flight_ffi.h"

#define TITLE "flight-ffi native window descriptor"
#define WIDTH 64u
#define HEIGHT 48u

#define CHECK(condition)                                                                          \
  do {                                                                                            \
    if (!(condition)) {                                                                           \
      fprintf(stderr, "check failed at line %d: %s\n", __LINE__, #condition);                    \
      return 1;                                                                                   \
    }                                                                                             \
  } while (0)

typedef int (*XGetGeometryFn)(void *, unsigned long, unsigned long *, int *, int *, unsigned *,
                              unsigned *, unsigned *, unsigned *);

static const struct timespec delay = {0, 20000000};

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

static bool presents_pixel(unsigned char red, unsigned char green, unsigned char blue) {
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
  return status == 0 && size == sizeof rgb && rgb[0] == red && rgb[1] == green && rgb[2] == blue;
}

static int round_trip(FlightNativeEventLoop *event_loop, const FlightNativeWindowDescriptor *lent) {
  FlightCallerWgpuOptions options = {sizeof(FlightCallerWgpuOptions), WIDTH, HEIGHT,
                                     FLIGHT_CALLER_WGPU_POWER_NONE};
  char *error = NULL;
  FlightCallerWgpuContext *context = flight_create_caller_wgpu_context(lent, &options, &error);
  if (context == NULL) {
    fprintf(stderr, "caller WGPU from the lent descriptor failed: %s\n",
            error == NULL ? "no reason" : error);
  }
  flight_free_string(error);
  CHECK(context != NULL);
  void *wgpu = flight_get_caller_wgpu_capability(context);
  void *device = flight_get_caller_wgpu_device(context);
  void *surface = flight_get_caller_wgpu_surface(context);
  CHECK(wgpu != NULL && device != NULL && surface != NULL);
  void *state = flight_create_wgpu_render_state(device, NULL);
  void *proxies = flight_create_wgpu_scene_2d_render_proxies();
  void *clear = flight_create_render_target_clear_color(0.0f, 1.0f, 0.0f, 1.0f);
  void *target = flight_create_caller_wgpu_render_target(context);
  CHECK(state != NULL && proxies != NULL && clear != NULL && target != NULL);
  CHECK(flight_create_caller_wgpu_render_target(context) == target);
  CHECK(!flight_rebind_caller_wgpu_surface(context, lent, WIDTH, HEIGHT));
  CHECK(flight_suspend_caller_wgpu_surface(context));
  CHECK(flight_suspend_caller_wgpu_surface(context));
  CHECK(!flight_rebind_caller_wgpu_surface(context, NULL, WIDTH, HEIGHT));
  CHECK(!flight_rebind_caller_wgpu_surface(context, lent, 0, HEIGHT));
  CHECK(flight_rebind_caller_wgpu_surface(context, lent, WIDTH, HEIGHT));
  CHECK(flight_get_caller_wgpu_device(context) == device);
  CHECK(flight_get_caller_wgpu_surface(context) == surface);
  CHECK(flight_create_caller_wgpu_render_target(context) == target);
  bool presented = false;
  for (int frame = 0; frame < 40 && !presented; ++frame) {
    CHECK(flight_pump_native_event_loop(event_loop, NULL) == 0u);
    FlightWgpuRenderPassHandle *pass = flight_begin_wgpu_render_pass(state, target, clear);
    CHECK(pass != NULL);
    CHECK(!flight_suspend_caller_wgpu_surface(context));
    CHECK(flight_end_wgpu_render_pass(pass));
    flight_free_wgpu_render_pass_handle(pass);
    flight_submit_wgpu_frame(state);
    thrd_sleep(&delay, NULL);
    presented = presents_pixel(0, 255, 0);
  }
  CHECK(presented);
  flight_free_render_target_clear(clear);
  flight_destroy_wgpu_render_state(state, proxies);
  flight_free_wgpu_scene_2d_render_proxies(proxies);
  flight_free_wgpu_render_state(state);
  CHECK(flight_destroy_caller_wgpu_context(context));
  return 0;
}

int main(void) {
  FlightNativeEventLoop *event_loop = flight_create_winit_native_event_loop();
  CHECK(event_loop != NULL);
  char *error = NULL;
  FlightNativeWindow *window =
      flight_create_winit_native_window(event_loop, TITLE, WIDTH, HEIGHT, true, 0u, &error);
  if (window == NULL) {
    fprintf(stderr, "winit native window failed: %s\n", error == NULL ? "no reason" : error);
  }
  flight_free_string(error);
  CHECK(window != NULL);
  for (int frame = 0; frame < 10; ++frame) {
    CHECK(flight_pump_native_event_loop(event_loop, NULL) == 0u);
    thrd_sleep(&delay, NULL);
  }

  FlightNativeWindowDescriptor lent;
  memset(&lent, 0, sizeof lent);
  lent.struct_size = sizeof lent;
  CHECK(flight_get_native_window_descriptor(window, &lent));
  CHECK(lent.struct_size == sizeof lent);
  CHECK(lent.kind == FLIGHT_NATIVE_WINDOW_XLIB);
  CHECK(lent.display != 0 && lent.window != 0 && lent.auxiliary == 0);
  unsigned width = 0;
  unsigned height = 0;
  CHECK(lent_window_geometry(&lent, &width, &height));
  CHECK(width == WIDTH && height == HEIGHT);

  /* Refusals leave the record untouched. */
  FlightNativeWindowDescriptor small;
  memset(&small, 0x5a, sizeof small);
  small.struct_size = sizeof small - 1u;
  FlightNativeWindowDescriptor before = small;
  CHECK(!flight_get_native_window_descriptor(window, &small));
  CHECK(memcmp(&small, &before, sizeof small) == 0);
  CHECK(!flight_get_native_window_descriptor(window, NULL));
  FlightNativeWindowDescriptor none = before;
  none.struct_size = sizeof none;
  FlightNativeWindowDescriptor none_before = none;
  CHECK(!flight_get_native_window_descriptor(NULL, &none));
  CHECK(memcmp(&none, &none_before, sizeof none) == 0);

  CHECK(round_trip(event_loop, &lent) == 0);

  /* A destroyed window leaves a tombstone in its live loop and lends nothing. */
  CHECK(flight_destroy_native_window(window));
  CHECK(!flight_get_native_window_descriptor(window, &none));
  CHECK(memcmp(&none, &none_before, sizeof none) == 0);
  CHECK(flight_destroy_native_event_loop(event_loop));
  printf("flight-ffi native window descriptor: ok\n");
  return 0;
}
