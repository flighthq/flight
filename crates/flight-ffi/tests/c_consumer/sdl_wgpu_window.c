#define _POSIX_C_SOURCE 200809L
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <threads.h>
#include <time.h>

#include "flight_ffi.h"

#define TITLE "flight-ffi SDL WGPU window"
#define CHECK(condition)                                                                           \
  do {                                                                                             \
    if (!(condition)) {                                                                            \
      fprintf(stderr, "check failed at line %d: %s\n", __LINE__, #condition);                      \
      return 1;                                                                                    \
    }                                                                                              \
  } while (0)

struct observation {
  FlightSdlGlHost *host;
  void *canvas_routes;
  void *canvas_capability;
  void *canvas_surface;
  bool moved;
  bool checked_run;
};

struct surface_completion {
  void *value;
  char *error;
  unsigned calls;
};

static void complete_surface(void *opaque, void *value, char *error) {
  struct surface_completion *completion = opaque;
  completion->value = value;
  completion->error = error;
  completion->calls++;
}

static void pointer_moved(void *opaque, void *data) {
  struct observation *seen = opaque;
  if (flight_get_input_pointer_data_x(data) == 24.0 &&
      flight_get_input_pointer_data_y(data) == 20.0) {
    seen->moved = true;
  }
}

static bool stop_after_frame(void *opaque, double elapsed_ms) {
  struct observation *seen = opaque;
  flight_destroy_sdl_host(seen->host);
  seen->checked_run = elapsed_ms >= 0.0 &&
                      flight_get_sdl_host_wgpu_device(seen->host) != NULL &&
                      flight_pump_sdl_host(seen->host, NULL) == -1;
  return false;
}

static int refuse_foreign_thread(void *opaque) {
  struct observation *seen = opaque;
  CHECK(flight_get_sdl_host_input_source(seen->host) == NULL);
  CHECK(flight_get_sdl_host_canvas_capability(seen->host) == NULL);
  CHECK(flight_get_sdl_host_wgpu_device(seen->host) == NULL);
  CHECK(flight_create_canvas_host_surface(seen->canvas_routes, seen->canvas_capability, 2.0, 3.0) ==
        NULL);
  CHECK(flight_get_canvas_host_surface(seen->canvas_routes, seen->canvas_surface) == NULL);
  CHECK(flight_pump_sdl_host(seen->host, NULL) == -1);
  flight_destroy_sdl_host(seen->host);
  return 0;
}

static bool presents_red_pixel(void) {
  FILE *pixels = popen(
      "window=$(xdotool search --onlyvisible --name '^" TITLE "$' | head -1) && "
      "[ -n \"$window\" ] && "
      "xwd -silent -id \"$window\" | convert xwd:- -crop 1x1+8+8 -depth 8 rgb:-", "r");
  if (pixels == NULL) {
    return false;
  }
  unsigned char rgb[3];
  size_t count = fread(rgb, 1, sizeof rgb, pixels);
  return pclose(pixels) == 0 && count == sizeof rgb && rgb[0] > 240 && rgb[1] < 16 && rgb[2] < 16;
}

int main(void) {
  void *options = flight_create_sdl_host_wgpu_options(TITLE, 64.0, 48.0, true);
  CHECK(options != NULL);
  FlightSdlGlHost *host = flight_create_sdl_host(options);
  flight_free_sdl_host_options(options);
  if (host == NULL) {
    char *reason = flight_explain_sdl_host_failure();
    fprintf(stderr, "SDL WGPU window creation: %s\n", reason == NULL ? "unknown error" : reason);
    flight_free_string(reason);
    return 1;
  }
  void *device = flight_get_sdl_host_wgpu_device(host);
  void *capability = flight_get_sdl_host_wgpu_capability(host);
  void *surface = flight_create_sdl_host_surface(host);
  void *ingress = flight_get_sdl_host_input_ingress_capability(host);
  void *source = flight_get_sdl_host_input_source(host);
  void *lifecycle = flight_get_sdl_host_lifecycle_capability(host);
  void *app_cap = flight_get_sdl_host_app_loop_capability(host);
  void *canvas_capability = flight_get_sdl_host_canvas_capability(host);
  void *canvas_routes = flight_create_canvas_host_surfaces();
  CHECK(device && capability && surface && ingress && source && lifecycle && app_cap &&
        canvas_capability && canvas_routes);
  struct surface_completion wrapped_surface = {NULL, NULL, 0};
  flight_create_wgpu_surface_from_native_handle(capability, surface, NULL, complete_surface,
                                                &wrapped_surface);
  CHECK(wrapped_surface.calls == 1 && wrapped_surface.error == NULL &&
        wrapped_surface.value != NULL);
  flight_destroy_wgpu_surface(capability, wrapped_surface.value);
  flight_free_wgpu_surface_ref(wrapped_surface.value);
  void *canvas_surface =
      flight_create_canvas_host_surface(canvas_routes, canvas_capability, 32.0, 24.0);
  CHECK(canvas_surface != NULL);
  void *canvas_copy = flight_get_canvas_host_surface(canvas_routes, canvas_surface);
  CHECK(canvas_copy != NULL);
  flight_free_host_canvas_capability(canvas_copy);
  CHECK(flight_get_sdl_host_gl_capability(host) == NULL);
  CHECK(flight_get_sdl_host_window_capabilities(host) != NULL);
  CHECK(flight_get_sdl_host_window_geometry_capability(host) != NULL);
  CHECK(flight_get_sdl_host_window_visibility_capability(host) != NULL);
  CHECK(!flight_make_sdl_host_gl_context_current(host));

  struct observation seen = {host, canvas_routes, canvas_capability, canvas_surface, false, false};
  thrd_t thread;
  int denied = 1;
  CHECK(thrd_create(&thread, refuse_foreign_thread, &seen) == thrd_success);
  CHECK(thrd_join(thread, &denied) == thrd_success && denied == 0);
  CHECK(flight_get_sdl_host_wgpu_device(host) == device);
  canvas_copy = flight_get_canvas_host_surface(canvas_routes, canvas_surface);
  CHECK(canvas_copy != NULL);
  flight_free_host_canvas_capability(canvas_copy);
  flight_destroy_canvas_host_surface(canvas_routes, canvas_surface);
  CHECK(flight_get_canvas_host_surface(canvas_routes, canvas_surface) == NULL);
  flight_free_canvas_surface_ref(canvas_surface);

  void *manager = flight_create_input_manager();
  void *app = flight_create_app_loop();
  CHECK(manager != NULL && app != NULL);
  void *connection =
      flight_connect_input_manager_on_pointer_move(manager, pointer_moved, &seen, NULL, 0, false, NULL);
  CHECK(connection != NULL);
  flight_attach_pointer_input(ingress, manager, source, NULL);
  flight_start_app_loop(app_cap, lifecycle, app, NULL);
  CHECK(flight_get_app_loop_is_running(app));
  CHECK(flight_pump_sdl_host(host, NULL) == 0);

  void *state = flight_create_wgpu_render_state(device, NULL);
  void *target = flight_create_sdl_host_render_target(host);
  void *proxies = flight_create_wgpu_scene_2d_render_proxies();
  CHECK(state && target && proxies);
  CHECK(flight_create_sdl_host_render_target(host) == target);
  void *clear = flight_create_render_target_clear_color(1.0f, 0.0f, 0.0f, 1.0f);
  CHECK(clear != NULL);
  const struct timespec delay = {0, 20000000};
  bool presented = false;
  for (unsigned attempt = 0; attempt < 20; ++attempt) {
    CHECK(flight_pump_sdl_host(host, NULL) == 0);
    FlightWgpuRenderPassHandle *pass = flight_begin_wgpu_render_pass(state, target, clear);
    CHECK(pass != NULL);
    CHECK(flight_end_wgpu_render_pass(pass));
    flight_free_wgpu_render_pass_handle(pass);
    thrd_sleep(&delay, NULL);
    if (presents_red_pixel()) {
      presented = true;
      break;
    }
  }
  CHECK(presented);
  CHECK(system("xdotool search --onlyvisible --name '^" TITLE "$' mousemove --window %1 24 20") == 0);
  for (unsigned attempt = 0; attempt < 20 && !seen.moved; ++attempt) {
    CHECK(flight_pump_sdl_host(host, NULL) == 0);
    thrd_sleep(&delay, NULL);
  }
  CHECK(seen.moved);
  flight_stop_app_loop(app);
  flight_detach_pointer_input(manager, source);
  flight_free_signal_connection(connection);

  FlightWgpuRenderPassHandle *open = flight_begin_wgpu_render_pass(state, target, clear);
  CHECK(open != NULL);
  flight_destroy_sdl_host(host);
  CHECK(flight_get_sdl_host_wgpu_device(host) == device);
  CHECK(flight_end_wgpu_render_pass(open));
  flight_free_wgpu_render_pass_handle(open);
  flight_free_render_target_clear(clear);
  CHECK(flight_run_sdl_host(host, stop_after_frame, &seen));
  CHECK(seen.checked_run);
  CHECK(flight_pump_sdl_host(host, NULL) == 1);
  flight_destroy_sdl_host(host);
  CHECK(flight_get_sdl_host_wgpu_device(host) == NULL);
  CHECK(flight_get_sdl_host_canvas_capability(host) == NULL);
  CHECK(flight_create_canvas_host_surface(canvas_routes, canvas_capability, 1.0, 1.0) == NULL);
  CHECK(flight_create_sdl_host_surface(host) == NULL);
  struct surface_completion stale_surface = {NULL, NULL, 0};
  flight_create_wgpu_surface_from_native_handle(capability, surface, NULL, complete_surface,
                                                &stale_surface);
  CHECK(stale_surface.calls == 1 && stale_surface.value == NULL && stale_surface.error != NULL);
  flight_free_string(stale_surface.error);
  CHECK(flight_create_wgpu_render_state(device, NULL) == NULL);
  CHECK(flight_begin_wgpu_render_pass(state, target, NULL) == NULL);
  flight_destroy_wgpu_render_state(state, proxies);
  flight_free_wgpu_scene_2d_render_proxies(proxies);
  flight_free_wgpu_render_state(state);
  flight_free_input_manager_ref(manager);
  flight_free_app_loop_ref(app);
  flight_free_canvas_host_surfaces(canvas_routes);
  puts("flight-ffi SDL WGPU window: ok");
  return 0;
}
