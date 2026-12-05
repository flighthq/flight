#include "flight_ffi.h"

#include <stdbool.h>
#include <stddef.h>
#include <stdio.h>
#include <threads.h>

#define CHECK(condition)                                                                         \
  do {                                                                                           \
    if (!(condition)) {                                                                          \
      fprintf(stderr, "flight-ffi canvas host surfaces: failed line %d\n", __LINE__);             \
      return 1;                                                                                  \
    }                                                                                            \
  } while (0)

/* Test-only producers from the stand-in host feature; they deliberately stay out of the public
 * header so the production ABI still accepts only host-issued HostCanvasCapability values. */
extern void *flight_stand_in_create_canvas_host_capability(void);
extern bool flight_stand_in_destroy_canvas_host_capability(const void *capability);
extern size_t flight_stand_in_canvas_host_destroy_count(const void *capability);

struct foreign_call {
  void *routes;
  void *host;
  void *surface;
};

static int refuse_foreign_thread(void *opaque) {
  struct foreign_call *call = opaque;
  if (flight_create_canvas_host_surface(call->routes, call->host, 2.0, 3.0) != NULL) {
    return 0;
  }
  if (flight_get_canvas_host_surface(call->routes, call->surface) != NULL) {
    return 0;
  }
  flight_destroy_canvas_host_surface(call->routes, call->surface);
  flight_free_canvas_host_surfaces(call->routes);
  return 1;
}

int main(void) {
  void *routes = flight_create_canvas_host_surfaces();
  void *host = flight_stand_in_create_canvas_host_capability();
  CHECK(routes != NULL && host != NULL);
  CHECK(flight_create_canvas_host_surface(NULL, host, 16.0, 12.0) == NULL);
  CHECK(flight_create_canvas_host_surface(routes, NULL, 16.0, 12.0) == NULL);
  CHECK(flight_create_canvas_host_surface(routes, host, 0.0, 12.0) == NULL);

  void *surface = flight_create_canvas_host_surface(routes, host, 64.0, 48.0);
  CHECK(surface != NULL);
  void *host_copy = flight_get_canvas_host_surface(routes, surface);
  CHECK(host_copy != NULL);

  /* A non-empty table refuses release, retaining both the route and its issuing capability. */
  flight_free_canvas_host_surfaces(routes);
  void *retained_host = flight_get_canvas_host_surface(routes, surface);
  CHECK(retained_host != NULL);
  flight_free_host_canvas_capability(retained_host);

  struct foreign_call call = {.routes = routes, .host = host, .surface = surface};
  thrd_t thread;
  int denied = 0;
  CHECK(thrd_create(&thread, refuse_foreign_thread, &call) == thrd_success);
  CHECK(thrd_join(thread, &denied) == thrd_success && denied == 1);
  CHECK(flight_stand_in_canvas_host_destroy_count(host) == 0);
  retained_host = flight_get_canvas_host_surface(routes, surface);
  CHECK(retained_host != NULL);
  flight_free_host_canvas_capability(retained_host);

  flight_destroy_canvas_host_surface(routes, surface);
  CHECK(flight_stand_in_canvas_host_destroy_count(host) == 1);
  CHECK(flight_get_canvas_host_surface(routes, surface) == NULL);
  flight_destroy_canvas_host_surface(routes, surface);
  CHECK(flight_stand_in_canvas_host_destroy_count(host) == 1);
  flight_free_canvas_surface_ref(surface);

  /* get returns the same host-issued behavior as an owned clone, not a fabricated capability. */
  void *second = flight_create_canvas_host_surface(routes, host_copy, 8.0, 9.0);
  CHECK(second != NULL);
  flight_destroy_canvas_host_surface(routes, second);
  CHECK(flight_stand_in_canvas_host_destroy_count(host) == 2);
  flight_free_canvas_surface_ref(second);

  CHECK(flight_stand_in_destroy_canvas_host_capability(host));
  CHECK(flight_create_canvas_host_surface(routes, host_copy, 8.0, 9.0) == NULL);
  flight_free_host_canvas_capability(host_copy);

  flight_free_canvas_host_surfaces(routes);
  CHECK(flight_get_canvas_host_surface(routes, (void *)1) == NULL);
  CHECK(!flight_stand_in_destroy_canvas_host_capability(host));
  puts("flight-ffi canvas host surfaces: ok");
  return 0;
}
