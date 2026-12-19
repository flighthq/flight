/* Choose a path directly from a host device. No render state, target or pipeline is needed. */
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "flight_ffi.h"

#define CHECK(condition)                                                         \
  do {                                                                           \
    if (!(condition)) {                                                          \
      fprintf(stderr, "check failed at line %d: %s\n", __LINE__, #condition);  \
      return 1;                                                                  \
    }                                                                            \
  } while (0)

static bool device_status(void *handle, const char *expected) {
  char *message = flight_explain_wgpu_device_handle(handle);
  if (!message) return false;
  bool matches = strcmp(message, expected) == 0;
  flight_free_string(message);
  return matches;
}

int main(void) {
  CHECK(device_status(NULL, "null-device"));
  CHECK(!flight_get_wgpu_device_limits(NULL));
  CHECK(!flight_get_wgpu_device_downlevel_flags(NULL));
  FlightHeadlessHost *host = flight_create_headless_host(NULL);
  CHECK(host);
  void *device = flight_get_headless_host_wgpu_device(host);
  CHECK(device);
  CHECK(device_status(device, "available"));
  CHECK(device_status(host, "invalid-device-loan"));
  CHECK(!flight_get_wgpu_device_limits(host));
  CHECK(!flight_get_wgpu_device_downlevel_flags(host));
  /* A render state is an owned, aligned pointer, not a host device loan. */
  void *state = flight_create_wgpu_render_state(device, NULL);
  CHECK(state);
#if defined(FLIGHT_HOST_SDL) || defined(FLIGHT_HOST_WINIT)
  CHECK(!flight_get_app_locale(state));
#endif
  CHECK(device_status(state, "expected-host-device"));
  CHECK(!flight_get_wgpu_device_limits(state));
  CHECK(!flight_get_wgpu_device_downlevel_flags(state));
  CHECK(!flight_create_wgpu_device_state(state));
  CHECK(!flight_create_wgpu_render_state(state, NULL));
  void *surface = flight_create_headless_host_surface(host, 8, 8);
  void *capability = flight_get_headless_host_wgpu_capability(host);
  CHECK(surface && capability);
  CHECK(!flight_create_wgpu_screen_render_target(capability, state, surface, NULL));
  CHECK(!flight_create_wgpu_screen_render_target(state, device, surface, NULL));
  CHECK(!flight_clear_wgpu_render_texture(state, state, NULL, NULL));
  CHECK(device_status(device, "available"));
  flight_free_wgpu_render_state(state);
  void *limits = flight_get_wgpu_device_limits(device);
  void *flags = flight_get_wgpu_device_downlevel_flags(device);
  CHECK(limits && flags);
  CHECK(!flight_get_wgpu_device_limits_max_bind_groups(device));
  CHECK(!flight_get_wgpu_device_downlevel_flags_shader_model(limits));
  CHECK(!flight_get_wgpu_device_limits_max_bind_groups(flags));
  flight_free_wgpu_device_limits(flags);
  flight_free_wgpu_device_downlevel_flags(limits);
  flight_destroy_headless_host(host);
  CHECK(device_status(device, "invalid-device-loan"));
  CHECK(!flight_get_wgpu_device_limits(device));
  CHECK(!flight_get_wgpu_device_downlevel_flags(device));

  /* The snapshots outlive the loan. This host requests the WebGPU default limits. */
  CHECK(flight_get_wgpu_device_limits_max_texture_dimension_2d(limits) >= 8192);
  CHECK(flight_get_wgpu_device_limits_max_bind_groups(limits) >= 4);
  CHECK(flight_get_wgpu_device_limits_max_buffer_size(limits) >= UINT64_C(268435456));
  CHECK(flight_get_wgpu_device_limits_min_uniform_buffer_offset_alignment(limits) > 0);
  CHECK(flight_get_wgpu_device_limits_max_vertex_attributes(limits) >= 16);
  CHECK(flight_get_wgpu_device_downlevel_flags_shader_model(flags) == 5);
  CHECK(flight_get_wgpu_device_downlevel_flags_compute_shaders(flags));
  CHECK(flight_get_wgpu_device_limits_max_compute_invocations_per_workgroup(limits) >= 256);
  CHECK(flight_get_wgpu_device_downlevel_flags_indirect_execution(flags));
  flight_free_wgpu_device_downlevel_flags(flags);
  flight_free_wgpu_device_limits(limits);
  CHECK(!flight_get_wgpu_device_limits_max_bind_groups(limits));
  CHECK(!flight_get_wgpu_device_downlevel_flags_shader_model(flags));
  puts("flight-ffi WGPU device reads: ok");
  return 0;
}
