/* Strict-C end-to-end proof for the WGPU-only native image host. A public NetHost loads two glTF
 * documents from loopback. The image host resolves one external texture and receives a real HTTP
 * failure for the other; resolver-scoped guards isolate their logs and retained clocks, then release
 * both contexts exactly once. The successful resolver, service owner and image owner are destroyed
 * before the retained completed texture is first uploaded to a headless WGPU target. */

#define _POSIX_C_SOURCE 200809L

#include <pthread.h>
#include <stdatomic.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

#include "flight_ffi.h"

#define CHECK(condition)                                                                          \
  do {                                                                                            \
    if (!(condition)) {                                                                           \
      fprintf(stderr, "check failed at line %d: %s\n", __LINE__, #condition);                    \
      return 1;                                                                                   \
    }                                                                                             \
  } while (0)

typedef struct Completion {
  pthread_mutex_t lock;
  pthread_cond_t settled;
  int calls;
  void *value;
  char *error;
} Completion;

typedef struct SignalState {
  atomic_uint calls;
  atomic_uint invalid_payloads;
  atomic_uint releases;
} SignalState;

typedef struct GuardClockState {
  atomic_uint calls;
  atomic_uint releases;
  double timestamp;
} GuardClockState;

static void init_completion(Completion *completion) {
  pthread_mutex_init(&completion->lock, NULL);
  pthread_cond_init(&completion->settled, NULL);
  completion->calls = 0;
  completion->value = NULL;
  completion->error = NULL;
}

static void destroy_completion(Completion *completion) {
  pthread_cond_destroy(&completion->settled);
  pthread_mutex_destroy(&completion->lock);
}

static void complete_pointer(void *context, void *value, char *error) {
  Completion *completion = context;
  pthread_mutex_lock(&completion->lock);
  completion->calls++;
  completion->value = value;
  completion->error = error;
  pthread_cond_signal(&completion->settled);
  pthread_mutex_unlock(&completion->lock);
}

static bool wait_for_completion(Completion *completion) {
  struct timespec deadline;
  clock_gettime(CLOCK_REALTIME, &deadline);
  deadline.tv_sec += 30;
  pthread_mutex_lock(&completion->lock);
  int status = 0;
  while (completion->calls == 0 && status == 0) {
    status = pthread_cond_timedwait(&completion->settled, &completion->lock, &deadline);
  }
  bool settled = completion->calls == 1;
  pthread_mutex_unlock(&completion->lock);
  return settled;
}

static char *join_url(const char *base, const char *path) {
  size_t length = strlen(base) + strlen(path) + 1;
  char *url = malloc(length);
  if (url != NULL) {
    snprintf(url, length, "%s%s", base, path);
  }
  return url;
}

static void resource_resolved(void *context, void *event) {
  SignalState *state = context;
  if (event == NULL) {
    atomic_fetch_add_explicit(&state->invalid_payloads, 1, memory_order_relaxed);
  }
  atomic_fetch_add_explicit(&state->calls, 1, memory_order_release);
}

static void release_signal_state(void *context) {
  SignalState *state = context;
  atomic_fetch_add_explicit(&state->releases, 1, memory_order_release);
}

static double sample_guard_clock(void *context) {
  GuardClockState *state = context;
  atomic_fetch_add_explicit(&state->calls, 1, memory_order_release);
  return state->timestamp;
}

static void release_guard_clock(void *context) {
  GuardClockState *state = context;
  atomic_fetch_add_explicit(&state->releases, 1, memory_order_release);
}

static bool pump_until_signal(FlightSdlServiceHost *host, SignalState *state) {
  struct timespec deadline;
  clock_gettime(CLOCK_MONOTONIC, &deadline);
  deadline.tv_sec += 30;
  const struct timespec pause = {.tv_sec = 0, .tv_nsec = 1000000};
  while (atomic_load_explicit(&state->calls, memory_order_acquire) == 0) {
    if (!flight_pump_sdl_service_host(host)) {
      return false;
    }
    struct timespec now;
    clock_gettime(CLOCK_MONOTONIC, &now);
    if (now.tv_sec > deadline.tv_sec ||
        (now.tv_sec == deadline.tv_sec && now.tv_nsec >= deadline.tv_nsec)) {
      return false;
    }
    nanosleep(&pause, NULL);
  }
  return true;
}

static bool pump_until_clock(FlightSdlServiceHost *host,
                             GuardClockState *state) {
  struct timespec deadline;
  clock_gettime(CLOCK_MONOTONIC, &deadline);
  deadline.tv_sec += 30;
  const struct timespec pause = {.tv_sec = 0, .tv_nsec = 1000000};
  while (atomic_load_explicit(&state->calls, memory_order_acquire) == 0) {
    if (!flight_pump_sdl_service_host(host)) {
      return false;
    }
    struct timespec now;
    clock_gettime(CLOCK_MONOTONIC, &now);
    if (now.tv_sec > deadline.tv_sec ||
        (now.tv_sec == deadline.tv_sec && now.tv_nsec >= deadline.tv_nsec)) {
      return false;
    }
    nanosleep(&pause, NULL);
  }
  return true;
}

int main(int argc, char **argv) {
  CHECK(argc == 3);
  char *scene_url = join_url(argv[1], "/scene.gltf");
  char *failure_scene_url = join_url(argv[1], "/missing/scene.gltf");
  char *image_url = join_url(argv[1], "/pattern.png");
  CHECK(scene_url != NULL && failure_scene_url != NULL && image_url != NULL);

  FlightSdlServiceHost *services = flight_create_sdl_service_host(argv[2], "wgpu-image-scene3d");
  CHECK(services != NULL);
  void *spawn = flight_get_sdl_service_host_spawn(services);
  void *timer = (void *)flight_get_sdl_service_host_timer(services);
  CHECK(spawn != NULL && timer != NULL);
  void *loader = flight_create_resource_loader_context(spawn, timer);
  CHECK(loader != NULL);

  FlightWgpuImageHost *image_host = flight_create_wgpu_image_host();
  CHECK(image_host != NULL && !flight_is_wgpu_image_host_destroyed(image_host));
  void *image_capability = flight_get_wgpu_image_host_capability(image_host);
  void *image_resolver = flight_get_wgpu_image_host_resolver_state(image_host);
  CHECK(image_capability != NULL && image_resolver != NULL);
  CHECK(flight_get_wgpu_image_host_capability(image_host) == image_capability);
  CHECK(flight_get_wgpu_image_host_resolver_state(image_host) == image_resolver);

  /* Bitmap materialization crosses the same capability loan and produces an immutable source. */
  void *bitmap = flight_create_bitmap(1, 1, 0x2595dfff);
  CHECK(bitmap != NULL);
  void *materialized = flight_create_image_resource_from_bitmap(image_capability, bitmap);
  CHECK(materialized != NULL);
  flight_free_image_resource_ref(materialized);

  FlightNetHost *net_host = flight_create_net_host(NULL);
  CHECK(net_host != NULL);
  void *net_capability = flight_get_net_host_capability(net_host);
  void *net_state = flight_create_net_state();
  CHECK(net_capability != NULL && net_state != NULL);
  Completion document_completion;
  init_completion(&document_completion);
  flight_load_scene3d_document_from_gltf_url(net_capability, scene_url, NULL, net_state,
                                              complete_pointer, &document_completion);
  CHECK(wait_for_completion(&document_completion));
  CHECK(document_completion.error == NULL && document_completion.value != NULL);
  void *document = document_completion.value;
  destroy_completion(&document_completion);
  Completion failure_document_completion;
  init_completion(&failure_document_completion);
  flight_load_scene3d_document_from_gltf_url(
      net_capability, failure_scene_url, NULL, net_state, complete_pointer,
      &failure_document_completion);
  CHECK(wait_for_completion(&failure_document_completion));
  CHECK(failure_document_completion.error == NULL &&
        failure_document_completion.value != NULL);
  void *failure_document = failure_document_completion.value;
  destroy_completion(&failure_document_completion);
  flight_destroy_net_host(net_host);
  flight_free_net_state(net_state);

  void *scene = flight_create_scene3d_resource_streaming_scene(document, 0);
  void *failure_scene =
      flight_create_scene3d_resource_streaming_scene(failure_document, 0);
  CHECK(scene != NULL && failure_scene != NULL);
  flight_free_scene3_ddocument_ref(document);
  flight_free_scene3_ddocument_ref(failure_document);
  void *resolver_context =
      flight_create_scene3d_resource_resolver_context(image_resolver, loader);
  CHECK(resolver_context != NULL);
  void *resolver =
      flight_create_built_in_scene3d_resource_resolver(image_capability, NULL, resolver_context);
  void *failure_resolver =
      flight_create_built_in_scene3d_resource_resolver(image_capability, NULL, resolver_context);
  CHECK(resolver != NULL && failure_resolver != NULL);
  flight_free_scene3_dresource_resolver_context(resolver_context);
  flight_free_resource_loader_context(loader);

  void *success_log = flight_create_log_state();
  void *failure_log = flight_create_log_state();
  void *success_memory = flight_create_memory_log_sink(2);
  void *failure_memory = flight_create_memory_log_sink(2);
  void *success_sink = flight_get_memory_log_sink_sink(success_memory);
  void *failure_sink = flight_get_memory_log_sink_sink(failure_memory);
  CHECK(success_log != NULL && failure_log != NULL && success_memory != NULL &&
        failure_memory != NULL && success_sink != NULL && failure_sink != NULL);
  flight_set_log_sink(success_log, success_sink);
  flight_set_log_sink(failure_log, failure_sink);
  flight_free_log_sink(success_sink);
  flight_free_log_sink(failure_sink);
  GuardClockState success_clock = {.timestamp = 11.0};
  GuardClockState failure_clock = {.timestamp = 22.0};
  CHECK(!flight_are_scene3d_resource_failure_guards_enabled(resolver));
  CHECK(!flight_are_scene3d_resource_failure_guards_enabled(failure_resolver));
  void *success_guard = flight_enable_scene3d_resource_failure_guards(
      resolver, success_log, sample_guard_clock, &success_clock,
      release_guard_clock);
  CHECK(success_guard != NULL);
  CHECK(flight_are_scene3d_resource_failure_guards_enabled(resolver));
  CHECK(!flight_are_scene3d_resource_failure_guards_enabled(failure_resolver));
  void *failure_guard = flight_enable_scene3d_resource_failure_guards(
      failure_resolver, failure_log, sample_guard_clock, &failure_clock,
      release_guard_clock);
  CHECK(failure_guard != NULL);
  CHECK(flight_are_scene3d_resource_failure_guards_enabled(resolver));
  CHECK(flight_are_scene3d_resource_failure_guards_enabled(failure_resolver));
  CHECK(atomic_load_explicit(&success_clock.releases, memory_order_acquire) == 0);
  CHECK(atomic_load_explicit(&failure_clock.releases, memory_order_acquire) == 0);

  void *signals = flight_enable_scene3d_resource_signals(resolver);
  CHECK(signals != NULL);
  SignalState signal_state = {0};
  void *connection = flight_connect_scene3_dresource_signals_on_resource_resolved(
      signals, resource_resolved, &signal_state, release_signal_state, 0, false, NULL);
  CHECK(connection != NULL);
  void *working = flight_update_scene3d_resource_streaming(scene, resolver, NULL);
  CHECK(working != NULL);
  flight_free_scene3_dresources(working);
  CHECK(pump_until_signal(services, &signal_state));
  CHECK(atomic_load_explicit(&signal_state.calls, memory_order_acquire) == 1);
  CHECK(atomic_load_explicit(&signal_state.invalid_payloads, memory_order_relaxed) == 0);
  CHECK(atomic_load_explicit(&success_clock.calls, memory_order_acquire) == 0);
  CHECK(atomic_load_explicit(&failure_clock.calls, memory_order_acquire) == 0);

  void *failed_working =
      flight_update_scene3d_resource_streaming(failure_scene, failure_resolver, NULL);
  CHECK(failed_working != NULL);
  flight_free_scene3_dresources(failed_working);
  CHECK(pump_until_clock(services, &failure_clock));
  CHECK(atomic_load_explicit(&success_clock.calls, memory_order_acquire) == 0);
  CHECK(atomic_load_explicit(&failure_clock.calls, memory_order_acquire) == 1);
  void *success_entries = flight_vec_log_entry_create();
  void *failure_entries = flight_vec_log_entry_create();
  flight_get_memory_log_sink_entries(success_entries, success_memory);
  flight_get_memory_log_sink_entries(failure_entries, failure_memory);
  CHECK(flight_vec_log_entry_len(success_entries) == 0);
  CHECK(flight_vec_log_entry_len(failure_entries) == 1);
  void *failure_entry = flight_vec_log_entry_get(failure_entries, 0);
  char *failure_channel = flight_get_log_entry_channel(failure_entry);
  CHECK(failure_channel != NULL &&
        strcmp(failure_channel, "scene-resources") == 0);
  CHECK(flight_get_log_entry_level(failure_entry) == 2);
  CHECK(flight_get_log_entry_timestamp_ms(failure_entry) == 22.0);
  flight_free_string(failure_channel);

  CHECK(flight_call_disposer(success_guard));
  CHECK(!flight_are_scene3d_resource_failure_guards_enabled(resolver));
  CHECK(flight_are_scene3d_resource_failure_guards_enabled(failure_resolver));
  CHECK(atomic_load_explicit(&success_clock.releases, memory_order_acquire) == 1);
  CHECK(atomic_load_explicit(&failure_clock.releases, memory_order_acquire) == 0);
  flight_disable_scene3d_resource_failure_guards(failure_resolver);
  CHECK(!flight_are_scene3d_resource_failure_guards_enabled(failure_resolver));
  CHECK(atomic_load_explicit(&failure_clock.releases, memory_order_acquire) == 1);
  CHECK(flight_call_disposer(failure_guard));
  CHECK(atomic_load_explicit(&failure_clock.releases, memory_order_acquire) == 1);
  flight_free_disposer(success_guard);
  flight_free_disposer(failure_guard);
  flight_vec_log_entry_free(success_entries);
  flight_vec_log_entry_free(failure_entries);
  flight_set_log_sink(success_log, NULL);
  flight_set_log_sink(failure_log, NULL);
  flight_free_memory_log_sink(success_memory);
  flight_free_memory_log_sink(failure_memory);
  flight_free_log_state_ref(success_log);
  flight_free_log_state_ref(failure_log);
  flight_dispose_scene3d_resource_resolver(failure_resolver);
  flight_free_scene3_dresource_resolver_ref(failure_resolver);
  flight_free_scene3_d_ref(failure_scene);

  void *textures = flight_vec_ref_texture_create();
  CHECK(textures != NULL);
  flight_get_scene3d_resource_textures(textures, scene);
  CHECK(flight_vec_ref_texture_len(textures) == 1);
  void *texture = flight_vec_ref_texture_get(textures, 0);
  CHECK(texture != NULL);
  CHECK(flight_get_texture_width__texture(texture) == 4);
  CHECK(flight_get_texture_height__texture(texture) == 4);

  /* The sprite retains the completed source. Everything that could fetch or resolve is torn down
   * before the first WGPU prepare/upload below. */
  FlightNode *root = flight_create_display_object();
  FlightNode *sprite = flight_create_sprite();
  CHECK(root != NULL && sprite != NULL);
  CHECK(flight_set_sprite_texture(sprite, texture));
  FlightNode *added = flight_add_node_child(root, sprite);
  CHECK(added != NULL);
  flight_free_node(added);
  flight_free_node(sprite);
  flight_vec_ref_texture_free(textures);
  flight_free_signal_connection(connection);
  CHECK(atomic_load_explicit(&signal_state.releases, memory_order_acquire) == 1);
  flight_free_scene3_dresource_signals_ref(signals);
  flight_dispose_scene3d_resource_resolver(resolver);
  flight_free_scene3_dresource_resolver_ref(resolver);
  flight_free_scene3_d_ref(scene);
  CHECK(flight_destroy_sdl_service_host(services));

  flight_destroy_wgpu_image_host(image_host);
  CHECK(flight_is_wgpu_image_host_destroyed(image_host));
  CHECK(flight_get_wgpu_image_host_capability(image_host) == NULL);
  CHECK(flight_get_wgpu_image_host_resolver_state(image_host) == NULL);
  CHECK(flight_create_image_resource_from_bitmap(image_capability, bitmap) == NULL);
  Completion refused;
  init_completion(&refused);
  flight_load_image_resource_from_url(image_capability, image_url, -1, NULL, complete_pointer,
                                      &refused);
  CHECK(wait_for_completion(&refused));
  CHECK(refused.value == NULL && refused.error != NULL);
  flight_free_string(refused.error);
  destroy_completion(&refused);
  flight_free_bitmap_ref(bitmap);

  FlightHeadlessHost *headless = flight_create_headless_host(NULL);
  if (headless == NULL) {
    fprintf(stderr, "pinned software Vulkan driver produced no headless adapter\n");
    return 1;
  }
  void *device = flight_get_headless_host_wgpu_device(headless);
  void *target = flight_create_headless_host_render_target(headless, 4, 4);
  CHECK(device != NULL && target != NULL);
  void *state = flight_create_wgpu_render_state(device, NULL);
  void *proxies = flight_create_wgpu_scene_2d_render_proxies();
  CHECK(state != NULL && proxies != NULL);
  flight_register_wgpu_standard_material(state);
  flight_register_standard_wgpu_texture_resolvers(state);
  flight_register_wgpu_scene2d_render_preset(state);
  CHECK(flight_prepare_wgpu_scene_2d_render(state, proxies, root));
  FlightWgpuRenderPassHandle *pass = flight_begin_wgpu_render_pass(state, target, NULL);
  CHECK(pass != NULL);
  CHECK(flight_render_wgpu_scene2d(pass, proxies, root, NULL));
  CHECK(flight_end_wgpu_render_pass(pass));
  flight_free_wgpu_render_pass_handle(pass);
  flight_submit_wgpu_frame(state);
  void *frame = flight_create_bitmap_from_headless_screen_render_target(target, 10000);
  CHECK(frame != NULL);
  CHECK(flight_get_bitmap_pixel(frame, 1, 1) == 0x2595dfffu);
  flight_free_bitmap_ref(frame);

  flight_destroy_wgpu_render_state(state, proxies);
  flight_free_wgpu_scene_2d_render_proxies(proxies);
  flight_free_wgpu_render_state(state);
  flight_free_node(root);
  flight_destroy_headless_host(headless);
  free(scene_url);
  free(failure_scene_url);
  free(image_url);
  printf("flight-ffi WGPU image Scene3D: ok\n");
  return 0;
}
