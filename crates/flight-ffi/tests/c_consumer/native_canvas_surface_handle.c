#include "flight_ffi.h"

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>

#define CHECK(condition)                                                                         \
  do {                                                                                           \
    if (!(condition)) {                                                                          \
      fprintf(stderr, "flight-ffi native canvas surface handle: failed line %d\n", __LINE__);    \
      return 1;                                                                                  \
    }                                                                                            \
  } while (0)

/* Test-only real raster host producers. They stay outside the public header: production C still
 * receives its host and source surface from the embedding. */
extern void *flight_stand_in_create_native_canvas_host(void);
extern const void *flight_stand_in_get_native_canvas_host_capability(const void *host);
extern void *flight_stand_in_create_native_canvas_surface(const void *host, double width,
                                                          double height);
extern bool flight_stand_in_read_native_canvas_surface_pixels(const void *host,
                                                              const void *surface, uint8_t *out,
                                                              size_t capacity, uint32_t *width,
                                                              uint32_t *height);
extern bool flight_stand_in_destroy_native_canvas_surface(const void *host, const void *surface);
extern void flight_stand_in_destroy_native_canvas_host(void *host);

int main(void) {
  void *host = flight_stand_in_create_native_canvas_host();
  void *other_host = flight_stand_in_create_native_canvas_host();
  CHECK(host != NULL && other_host != NULL);
  const void *capability = flight_stand_in_get_native_canvas_host_capability(host);
  const void *other_capability = flight_stand_in_get_native_canvas_host_capability(other_host);
  CHECK(capability != NULL && other_capability != NULL);

  void *source = flight_stand_in_create_native_canvas_surface(host, 3.9, 2.2);
  CHECK(source != NULL);
  CHECK(flight_create_canvas_surface_from_native_handle(NULL, source, NULL) == NULL);
  CHECK(flight_create_canvas_surface_from_native_handle((void *)capability, NULL, NULL) == NULL);

  void *surface =
      flight_create_canvas_surface_from_native_handle((void *)capability, source, NULL);
  CHECK(surface != NULL);
  CHECK(flight_create_canvas_surface_from_native_handle((void *)other_capability, source, NULL) ==
        NULL);

  uint8_t pixels[24];
  uint32_t width = 0;
  uint32_t height = 0;
  CHECK(flight_stand_in_read_native_canvas_surface_pixels(host, surface, pixels, sizeof(pixels),
                                                          &width, &height));
  CHECK(width == 3 && height == 2);
  for (size_t index = 0; index < sizeof(pixels); index += 1) {
    CHECK(pixels[index] == 0);
  }

  /* Both surface handles name the same host-owned drawable. Destroying it through the owner makes
   * the alias observably dead; merely freeing either Rust handle never transfers that ownership. */
  CHECK(flight_stand_in_destroy_native_canvas_surface(host, source));
  CHECK(!flight_stand_in_read_native_canvas_surface_pixels(host, surface, pixels, sizeof(pixels),
                                                           &width, &height));
  flight_destroy_canvas_surface((void *)capability, surface);
  flight_free_canvas_surface_ref(surface);
  flight_free_canvas_surface_ref(source);
  flight_stand_in_destroy_native_canvas_host(other_host);
  flight_stand_in_destroy_native_canvas_host(host);

  puts("flight-ffi native canvas surface handle: ok");
  return 0;
}
