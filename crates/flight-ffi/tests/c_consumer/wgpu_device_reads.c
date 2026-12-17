/* Choose a path directly from a host device. No render state, target or pipeline is needed. */
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>

#include "flight_ffi.h"

#define CHECK(condition)                                                         \
  do {                                                                           \
    if (!(condition)) {                                                          \
      fprintf(stderr, "check failed at line %d: %s\n", __LINE__, #condition);  \
      return 1;                                                                  \
    }                                                                            \
  } while (0)

int main(void) {
  CHECK(!flight_get_wgpu_device_limits(NULL));
  CHECK(!flight_get_wgpu_device_downlevel_flags(NULL));
  FlightHeadlessHost *host = flight_create_headless_host(NULL);
  CHECK(host);
  void *device = flight_get_headless_host_wgpu_device(host);
  CHECK(device);
  CHECK(!flight_get_wgpu_device_limits(host));
  CHECK(!flight_get_wgpu_device_downlevel_flags(host));
  void *limits = flight_get_wgpu_device_limits(device);
  void *flags = flight_get_wgpu_device_downlevel_flags(device);
  CHECK(limits && flags);
  flight_destroy_headless_host(host);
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
  puts("flight-ffi WGPU device reads: ok");
  return 0;
}
