#include "flight_ffi.h"

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <threads.h>

#define CHECK(condition)                                                                         \
  do {                                                                                           \
    if (!(condition)) {                                                                          \
      fprintf(stderr, "flight-ffi native canvas host: failed line %d: %s\n", __LINE__,           \
              #condition);                                                                       \
      return 1;                                                                                  \
    }                                                                                            \
  } while (0)

struct shared_host {
  FlightNativeCanvasHost *host;
  void *surface;
};

/* The native canvas host serializes its calls, so another thread reads the same surface. */
static int read_from_another_thread(void *opaque) {
  struct shared_host *shared = opaque;
  uint8_t pixels[4 * 2 * 4];
  uint32_t width = 0;
  uint32_t height = 0;
  if (!flight_read_native_canvas_surface_pixels(shared->host, shared->surface, pixels,
                                                sizeof(pixels), &width, &height)) {
    return 1;
  }
  return width == 4 && height == 2 ? 0 : 1;
}

int main(void) {
  FlightNativeCanvasHost *host = flight_create_native_canvas_host();
  FlightNativeCanvasHost *other = flight_create_native_canvas_host();
  CHECK(host != NULL && other != NULL && host != other);
  void *capability = flight_get_native_canvas_host_capability(host);
  void *other_capability = flight_get_native_canvas_host_capability(other);
  CHECK(capability != NULL && other_capability != NULL && capability != other_capability);

  void *routes = flight_create_canvas_host_surfaces();
  CHECK(routes != NULL);
  CHECK(flight_create_canvas_host_surface(routes, capability, 0.0, 2.0) == NULL);
  void *surface = flight_create_canvas_host_surface(routes, capability, 4.0, 2.0);
  CHECK(surface != NULL);

  /* A fresh surface reads back transparent at its device extent. */
  uint8_t pixels[4 * 2 * 4];
  for (size_t index = 0; index < sizeof(pixels); index += 1) {
    pixels[index] = 0xa5;
  }
  uint32_t width = 0;
  uint32_t height = 0;
  CHECK(flight_read_native_canvas_surface_pixels(host, surface, pixels, sizeof(pixels), &width,
                                                 &height));
  CHECK(width == 4 && height == 2);
  for (size_t index = 0; index < sizeof(pixels); index += 1) {
    CHECK(pixels[index] == 0);
  }

  /* A short buffer, NULL outputs, another host's surface and forged hosts are refused unwritten. */
  width = 7;
  CHECK(!flight_read_native_canvas_surface_pixels(host, surface, pixels, sizeof(pixels) - 1,
                                                  &width, &height));
  CHECK(width == 7);
  CHECK(!flight_read_native_canvas_surface_pixels(host, surface, NULL, sizeof(pixels), &width,
                                                  &height));
  CHECK(!flight_read_native_canvas_surface_pixels(host, NULL, pixels, sizeof(pixels), &width,
                                                  &height));
  CHECK(!flight_read_native_canvas_surface_pixels(other, surface, pixels, sizeof(pixels), &width,
                                                  &height));
  CHECK(!flight_read_native_canvas_surface_pixels(NULL, surface, pixels, sizeof(pixels), &width,
                                                  &height));
  FlightNativeCanvasHost *forged = (FlightNativeCanvasHost *)((uintptr_t)host + 2);
  CHECK(!flight_read_native_canvas_surface_pixels(forged, surface, pixels, sizeof(pixels), &width,
                                                  &height));
  CHECK(flight_get_native_canvas_host_capability(forged) == NULL);
  CHECK(flight_get_native_canvas_host_capability(NULL) == NULL);
  CHECK(flight_create_canvas_host_surface(routes, (void *)host, 1.0, 1.0) == NULL);

  struct shared_host shared = {host, surface};
  thrd_t thread;
  int failed = 1;
  CHECK(thrd_create(&thread, read_from_another_thread, &shared) == thrd_success);
  CHECK(thrd_join(thread, &failed) == thrd_success && failed == 0);

  /* A destroyed surface reads nothing; the routes forget it. */
  flight_destroy_canvas_host_surface(routes, surface);
  CHECK(flight_get_canvas_host_surface(routes, surface) == NULL);
  CHECK(!flight_read_native_canvas_surface_pixels(host, surface, pixels, sizeof(pixels), &width,
                                                  &height));
  flight_free_canvas_surface_ref(surface);

  /* Destroying a host retires its lent capability; a second destroy is ignored. */
  surface = flight_create_canvas_host_surface(routes, capability, 1.0, 1.0);
  CHECK(surface != NULL);
  flight_destroy_native_canvas_host(host);
  flight_destroy_native_canvas_host(host);
  flight_destroy_native_canvas_host(NULL);
  CHECK(flight_get_native_canvas_host_capability(host) == NULL);
  CHECK(flight_create_canvas_host_surface(routes, capability, 1.0, 1.0) == NULL);
  CHECK(!flight_read_native_canvas_surface_pixels(host, surface, pixels, sizeof(pixels), &width,
                                                  &height));
  flight_destroy_canvas_host_surface(routes, surface);
  flight_free_canvas_surface_ref(surface);

  /* The other host is unaffected by the first one's destruction. */
  surface = flight_create_canvas_host_surface(routes, other_capability, 1.0, 1.0);
  CHECK(surface != NULL);
  CHECK(flight_read_native_canvas_surface_pixels(other, surface, pixels, sizeof(pixels), &width,
                                                 &height));
  CHECK(width == 1 && height == 1);
  flight_destroy_canvas_host_surface(routes, surface);
  flight_free_canvas_surface_ref(surface);
  flight_free_canvas_host_surfaces(routes);
  flight_destroy_native_canvas_host(other);
  CHECK(flight_get_native_canvas_host_capability(other) == NULL);

  puts("flight-ffi native canvas host: ok");
  return 0;
}
