/* Both hosts expose ordinary desktop windows without a Flight presenter. */
#include <stdio.h>
#include <stdlib.h>
#include "flight_ffi.h"

#define CHECK(expr) do { if (!(expr)) { fprintf(stderr, "failed: %s\n", #expr); return 1; } } while (0)

static void moved(void *data, void *event) {
  if (event) *(bool *)data = true;
}

static int check_window(const FlightNativeWindow *window, void *source, void *ingress,
                        void *host, int (*pump)(void *)) {
  FlightNativeWindowDescriptor descriptor = {.struct_size = sizeof(descriptor)};
  CHECK(flight_get_native_window_descriptor(window, &descriptor));
  CHECK(descriptor.display && descriptor.window);
  CHECK(flight_supports_native_window_feature(window, 1));
  CHECK(flight_supports_native_window_feature(window, 3));
  CHECK(flight_supports_native_window_feature(window, 4));
  CHECK(flight_supports_native_window_feature(window, 11));
  CHECK(!flight_supports_native_window_feature(window, 14));
  char *reason = flight_explain_native_window_feature(window, 14);
  CHECK(reason && *reason);
  flight_free_string(reason);
  uint32_t width, height;
  double scale;
  CHECK(flight_get_native_window_metrics(window, &width, &height, &scale));
  CHECK(width && height && scale > 0);
  void *manager = flight_create_input_manager();
  CHECK(manager && source && ingress);
  bool received = false;
  void *connection = flight_connect_input_manager_on_pointer_move(
      manager, moved, &received, NULL, 0, false, NULL);
  CHECK(connection);
  flight_attach_pointer_input(ingress, manager, source, NULL);
  char command[192];
  snprintf(command, sizeof(command),
           "xdotool mousemove --window %lu 10 20 mousemove --window %lu 50 60 windowsize %lu 211 144",
           (unsigned long)descriptor.window, (unsigned long)descriptor.window,
           (unsigned long)descriptor.window);
  CHECK(system(command) == 0);
  for (int i = 0; i < 50 && (!received || width != 211 || height != 144); ++i) {
    CHECK(pump(host) == 0);
    CHECK(flight_get_native_window_metrics(window, &width, &height, &scale));
  }
  CHECK(received && width == 211 && height == 144);
  flight_detach_pointer_input(manager, source);
  flight_free_signal_connection(connection);
  flight_free_input_manager_ref(manager);
  return 0;
}

#ifdef FLIGHT_HOST_SDL
static int pump_sdl(void *host) {
  return (int)flight_pump_sdl_host_timeout(host, 20, NULL);
}
#endif

#ifdef FLIGHT_HOST_WINIT
static int pump_winit(void *host) {
  return (int)flight_pump_winit_host_timeout(host, 20, NULL);
}
#endif

int main(void) {
#ifdef FLIGHT_HOST_SDL
  void *s = flight_create_sdl_host_options("SDL external", 160, 120, true);
  CHECK(s && flight_set_sdl_host_options_render_backend(s, 2));
  FlightGlContext *sdl = flight_create_sdl_host(s);
  flight_free_sdl_host_options(s);
  CHECK(sdl && flight_get_sdl_host_input_source(sdl));
  CHECK(flight_pump_sdl_host(sdl, NULL) == 0);
  CHECK(check_window(flight_get_sdl_host_native_window(sdl), flight_get_sdl_host_input_source(sdl),
                     flight_get_sdl_host_input_ingress_capability(sdl), sdl, pump_sdl) == 0);
  CHECK(!flight_get_sdl_host_gl_capability(sdl));
  CHECK(!flight_get_sdl_host_wgpu_device(sdl));
  CHECK(!flight_get_sdl_host_wgpu_capability(sdl));
  CHECK(!flight_create_sdl_host_render_target(sdl));
  CHECK(!flight_present_sdl_host_gl(sdl));
  flight_destroy_sdl_host(sdl);
#endif
#ifdef FLIGHT_HOST_WINIT
  void *w = flight_create_winit_host_options("winit external", 160, 120, true);
  CHECK(w && flight_set_winit_host_options_render_backend(w, 2));
  FlightWinitHost *host = flight_create_winit_host_from_options(w);
  flight_free_winit_host_options(w);
  CHECK(host && flight_get_winit_host_input_source(host));
  CHECK(flight_pump_winit_host(host, NULL) == 0);
  CHECK(check_window(flight_get_winit_host_native_window(host), flight_get_winit_host_input_source(host),
                     flight_get_winit_host_input_ingress_capability(host), host, pump_winit) == 0);
  CHECK(!flight_get_winit_host_wgpu_device(host));
  CHECK(!flight_get_winit_host_wgpu_capability(host));
  CHECK(!flight_create_winit_host_render_target(host));
  if (!getenv("FLIGHT_TEST_NO_GPU")) {
    const void *device = flight_request_winit_host_offscreen_device(host);
    CHECK(device && flight_get_winit_host_wgpu_device(host) == device);
    CHECK(flight_request_winit_host_offscreen_device(host) == device);
    CHECK(!flight_create_winit_host_render_target(host));
    CHECK(!flight_supports_native_window_feature(flight_get_winit_host_native_window(host), 14));
  }
  CHECK(flight_destroy_winit_host(host));
  flight_free_winit_host(host);
#endif
  puts("flight-ffi no renderer: ok");
  return 0;
}
