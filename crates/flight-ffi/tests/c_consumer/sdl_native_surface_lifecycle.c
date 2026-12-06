/* Strict-C proof that the SDL host lends its actual native window without transferring it: GL and
 * WGPU acquisitions can be destroyed idempotently, their caller-owned wrappers are freed
 * separately, and the same host-owned surface can be acquired again until host teardown. */

#include <stdbool.h>
#include <stdio.h>

#include "flight_ffi.h"

#define CHECK(condition)                                                                           \
  do {                                                                                             \
    if (!(condition)) {                                                                            \
      fprintf(stderr, "check failed at line %d: %s\n", __LINE__, #condition);                      \
      return 1;                                                                                    \
    }                                                                                              \
  } while (0)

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

static int verify_gl_surface_lifecycle(void) {
  void *options = flight_create_sdl_host_options("flight-ffi GL native surface", 48.0, 32.0, true);
  CHECK(options != NULL);
  FlightSdlGlHost *host = flight_create_sdl_host(options);
  flight_free_sdl_host_options(options);
  CHECK(host != NULL && flight_make_sdl_host_gl_context_current(host));
  void *capability = flight_get_sdl_host_gl_capability(host);
  void *native_surface = flight_create_sdl_host_surface(host);
  CHECK(capability != NULL && native_surface != NULL);

  void *surface = flight_create_gl_surface_from_native_handle(capability, native_surface, NULL);
  CHECK(surface != NULL);
  flight_destroy_gl_surface(capability, surface);
  flight_destroy_gl_surface(capability, surface);
  flight_free_gl_surface_ref(surface);

  surface = flight_create_gl_surface_from_native_handle(capability, native_surface, NULL);
  CHECK(surface != NULL);
  flight_destroy_gl_surface(capability, surface);
  flight_free_gl_surface_ref(surface);

  flight_destroy_sdl_host(host);
  CHECK(flight_create_gl_surface_from_native_handle(capability, native_surface, NULL) == NULL);
  return 0;
}

static int verify_wgpu_surface_lifecycle(void) {
  void *options =
      flight_create_sdl_host_wgpu_options("flight-ffi WGPU native surface", 48.0, 32.0, true);
  CHECK(options != NULL);
  FlightSdlGlHost *host = flight_create_sdl_host(options);
  flight_free_sdl_host_options(options);
  CHECK(host != NULL);
  void *capability = flight_get_sdl_host_wgpu_capability(host);
  void *native_surface = flight_create_sdl_host_surface(host);
  CHECK(capability != NULL && native_surface != NULL);

  struct surface_completion first = {NULL, NULL, 0};
  flight_create_wgpu_surface_from_native_handle(capability, native_surface, NULL, complete_surface,
                                                &first);
  CHECK(first.calls == 1 && first.value != NULL && first.error == NULL);
  flight_destroy_wgpu_surface(capability, first.value);
  flight_destroy_wgpu_surface(capability, first.value);
  flight_free_wgpu_surface_ref(first.value);

  struct surface_completion second = {NULL, NULL, 0};
  flight_create_wgpu_surface_from_native_handle(capability, native_surface, NULL, complete_surface,
                                                &second);
  CHECK(second.calls == 1 && second.value != NULL && second.error == NULL);
  flight_destroy_wgpu_surface(capability, second.value);
  flight_free_wgpu_surface_ref(second.value);

  flight_destroy_sdl_host(host);
  struct surface_completion stale = {NULL, NULL, 0};
  flight_create_wgpu_surface_from_native_handle(capability, native_surface, NULL, complete_surface,
                                                &stale);
  CHECK(stale.calls == 1 && stale.value == NULL && stale.error != NULL);
  flight_free_string(stale.error);
  return 0;
}

int main(void) {
  CHECK(verify_gl_surface_lifecycle() == 0);
  CHECK(verify_wgpu_surface_lifecycle() == 0);
  puts("flight-ffi SDL native surface lifecycle: ok");
  return 0;
}
