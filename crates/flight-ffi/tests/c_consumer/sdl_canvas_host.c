#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <threads.h>

#include "flight_ffi.h"

#define CHECK(condition)                                                                           \
  do {                                                                                             \
    if (!(condition)) {                                                                            \
      fprintf(stderr, "check failed at line %d: %s\n", __LINE__, #condition);                    \
      return 1;                                                                                    \
    }                                                                                              \
  } while (0)

struct canvas_observation {
  FlightSdlGlHost *host;
  void *routes;
  void *capability;
  void *surface;
  void *alias;
};

static int refuse_foreign_thread(void *opaque) {
  struct canvas_observation *seen = opaque;
  CHECK(flight_get_sdl_host_canvas_capability(seen->host) == NULL);
  CHECK(flight_create_canvas_host_surface(seen->routes, seen->capability, 2.0, 3.0) == NULL);
  CHECK(flight_get_canvas_host_surface(seen->routes, seen->surface) == NULL);
  CHECK(flight_create_canvas_surface_from_native_handle(seen->capability, seen->surface, NULL) ==
        NULL);
  uint8_t pixels[32 * 24 * 4];
  uint32_t width = 0;
  uint32_t height = 0;
  CHECK(!flight_read_sdl_host_canvas_surface_pixels(seen->host, seen->alias, pixels,
                                                    sizeof(pixels), &width, &height));
  return 0;
}

int main(void) {
  void *options =
      flight_create_sdl_host_options("flight-ffi SDL Canvas host", 64.0, 48.0, false);
  CHECK(options != NULL);
  FlightSdlGlHost *host = flight_create_sdl_host(options);
  flight_free_sdl_host_options(options);
  if (host == NULL) {
    char *reason = flight_explain_sdl_host_failure();
    fprintf(stderr, "SDL Canvas host creation: %s\n", reason == NULL ? "unknown error" : reason);
    flight_free_string(reason);
    return 1;
  }

  void *capability = flight_get_sdl_host_canvas_capability(host);
  void *routes = flight_create_canvas_host_surfaces();
  CHECK(capability != NULL && routes != NULL);
  CHECK(flight_create_canvas_host_surface(routes, capability, 0.0, 24.0) == NULL);

  void *surface = flight_create_canvas_host_surface(routes, capability, 32.0, 24.0);
  CHECK(surface != NULL);
  void *copy = flight_get_canvas_host_surface(routes, surface);
  CHECK(copy != NULL);
  flight_free_host_canvas_capability(copy);

  void *alias = flight_create_canvas_surface_from_native_handle(capability, surface, NULL);
  CHECK(alias != NULL);
  uint8_t pixels[32 * 24 * 4];
  uint32_t width = 0;
  uint32_t height = 0;
  CHECK(flight_read_sdl_host_canvas_surface_pixels(host, alias, pixels, sizeof(pixels), &width,
                                                   &height));
  CHECK(width == 32 && height == 24);
  for (size_t index = 0; index < sizeof(pixels); index += 1) {
    CHECK(pixels[index] == 0);
  }

  struct canvas_observation seen = {host, routes, capability, surface, alias};
  thrd_t thread;
  int denied = 1;
  CHECK(thrd_create(&thread, refuse_foreign_thread, &seen) == thrd_success);
  CHECK(thrd_join(thread, &denied) == thrd_success && denied == 0);

  copy = flight_get_canvas_host_surface(routes, surface);
  CHECK(copy != NULL);
  flight_free_host_canvas_capability(copy);
  flight_destroy_canvas_host_surface(routes, surface);
  CHECK(flight_get_canvas_host_surface(routes, surface) == NULL);
  CHECK(!flight_read_sdl_host_canvas_surface_pixels(host, alias, pixels, sizeof(pixels), &width,
                                                    &height));
  flight_destroy_canvas_surface(capability, alias);
  flight_free_canvas_surface_ref(alias);
  flight_free_canvas_surface_ref(surface);

  surface = flight_create_canvas_host_surface(routes, capability, 16.0, 12.0);
  CHECK(surface != NULL);
  flight_destroy_sdl_host(host);
  CHECK(flight_get_sdl_host_canvas_capability(host) == NULL);
  CHECK(flight_create_canvas_host_surface(routes, capability, 1.0, 1.0) == NULL);
  copy = flight_get_canvas_host_surface(routes, surface);
  CHECK(copy != NULL);
  CHECK(flight_create_canvas_host_surface(routes, copy, 1.0, 1.0) == NULL);
  flight_free_host_canvas_capability(copy);
  flight_destroy_canvas_host_surface(routes, surface);
  CHECK(flight_get_canvas_host_surface(routes, surface) == NULL);
  flight_free_canvas_surface_ref(surface);
  flight_free_canvas_host_surfaces(routes);

  puts("flight-ffi SDL Canvas host: ok");
  return 0;
}
