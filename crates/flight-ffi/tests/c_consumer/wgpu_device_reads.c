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
  void *pool = flight_create_wgpu_render_texture_pool();
  void *device_state = flight_create_wgpu_device_state(device);
  void *target = flight_create_headless_host_render_target(host, 8, 8);
  CHECK(pool && device_state && target);
  void *options = flight_create_wgpu_render_state_options();
  CHECK(options);
  CHECK(!flight_create_wgpu_render_state(device, state));
  CHECK(!flight_create_wgpu_screen_render_target(capability, device, surface, options));
  flight_free_wgpu_screen_render_target_options(options);
  flight_free_wgpu_render_state_options(options);
  CHECK(!flight_create_wgpu_screen_render_target(capability, device, state, NULL));
  CHECK(!flight_begin_wgpu_render_pass(state, pool, NULL));
  CHECK(!flight_begin_wgpu_render_pass(device_state, target, NULL));
  CHECK(!flight_begin_wgpu_render_pass(device, target, NULL));
  CHECK(!flight_create_wgpu_cache_state(state, pool, NULL));
  flight_free_host_canvas_capability(state);
  flight_free_wgpu_render_texture_pool(device_state);
  flight_free_wgpu_device_state(state);
  flight_free_wgpu_render_state(pool);
  flight_free_wgpu_render_state(device);
  CHECK(!flight_set_wgpu_render_texture_pool_destroyed(state, true));
  CHECK(flight_set_wgpu_render_texture_pool_destroyed(pool, true));
  CHECK(flight_get_wgpu_render_texture_pool_destroyed(pool));
  FlightWgpuRenderPassHandle *pass = flight_begin_wgpu_render_pass(state, target, NULL);
  CHECK(pass && flight_end_wgpu_render_pass(pass));
  flight_free_wgpu_render_pass_handle(pass);
  /* Raw WGPU carriers refuse addresses that cannot be one: a registry token (a device, a host
   * capability or a device snapshot) and a live SDK box of another type. A real carrier still
   * reads and writes through its pointer. */
  void *stats = flight_create_wgpu_render_stats();
  void *snapshot = flight_get_wgpu_device_limits(device);
  CHECK(stats && snapshot);
  flight_set_wgpu_render_stats_draw_call_count(stats, 3u);
  CHECK(flight_get_wgpu_render_stats_draw_call_count(stats) == 3u);
  CHECK(flight_get_wgpu_render_stats_draw_call_count(snapshot) == 0u);
  CHECK(flight_get_wgpu_render_stats_draw_call_count(device) == 0u);
  CHECK(flight_get_wgpu_render_stats_draw_call_count(capability) == 0u);
  CHECK(flight_set_wgpu_render_stats_draw_call_count(snapshot, 9u) == 0u);
  flight_free_wgpu_render_stats(snapshot);
  flight_free_wgpu_render_stats(state);
  flight_free_wgpu_render_stats(pool);
  CHECK(flight_get_wgpu_device_limits_max_bind_groups(snapshot) >= 4u);
  CHECK(flight_get_wgpu_render_stats_draw_call_count(stats) == 3u);
  flight_free_wgpu_render_stats(stats);
  flight_free_wgpu_device_limits(snapshot);
  /* The state survived the refused free: it still opens a pass. */
  pass = flight_begin_wgpu_render_pass(state, target, NULL);
  CHECK(pass && flight_end_wgpu_render_pass(pass));
  flight_free_wgpu_render_pass_handle(pass);
  /* A rejected transfer leaves the owned texture available for its real conversion. */
  void *texture = flight_create_wgpu_texture_render_target(state, 4.0, 4.0, -1, -1, -1);
  CHECK(texture);
  CHECK(!flight_wgpu_screen_render_target_into_ref(texture));
  CHECK(!flight_begin_wgpu_render_pass(state, texture, NULL));
  void *texture_ref = flight_wgpu_texture_render_target_into_ref(texture);
  CHECK(texture_ref);
  CHECK(!flight_wgpu_texture_render_target_into_ref(texture_ref));
  flight_free_wgpu_screen_render_target_ref(texture_ref);
  flight_destroy_wgpu_texture_render_target_ref(texture_ref);
  flight_free_wgpu_texture_render_target_ref(texture_ref);
  flight_free_wgpu_device_state(device_state);
  flight_free_wgpu_render_texture_pool(pool);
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
