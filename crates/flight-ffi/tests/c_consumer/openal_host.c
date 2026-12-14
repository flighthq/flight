/* Strict C coverage for the OpenAL host section of the header: loading OpenAL Soft and explaining a
 * library or device it cannot use, the engine's own environment reverb descriptor and its upcast,
 * and the opaque host's lifecycle, with every call on a NULL, forged, destroyed or stale handle
 * failing closed. With argv[1] "real" it also drives installed OpenAL Soft (a null output backend is
 * enough): it lists the outputs, opens a device through the lent device capability, routes a stream
 * through a mixer bus carrying the environment reverb, plays and pumps it, and destroys the host. */

#include <math.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "flight_ffi.h"

#define CHECK(condition)                                                                          \
  do {                                                                                            \
    if (!(condition)) {                                                                           \
      fprintf(stderr, "check failed at line %d: %s\n", __LINE__, #condition);                    \
      return 1;                                                                                   \
    }                                                                                             \
  } while (0)

static bool near(float actual, float expected) { return fabsf(actual - expected) < 1.0e-6f; }

static int check_failure_paths(void) {
  CHECK(flight_explain_openal_api("/nonexistent/flight/libopenal.so.1") == 1);
  CHECK(flight_load_openal_api("/nonexistent/flight/libopenal.so.1") == NULL);
  CHECK(flight_explain_openal_audio_device(NULL, NULL) == UINT32_MAX);
  CHECK(flight_get_openal_output_device_count(NULL) == 0);
  CHECK(flight_get_openal_output_device_name(NULL, 0) == NULL);
  CHECK(flight_create_openal_audio_host(NULL, NULL) == NULL);
  flight_free_openal_api(NULL);

  /* NULL and forged host handles resolve to nothing, and their calls are no-ops. */
  void *forged = (void *)(uintptr_t)0x1000;
  CHECK(flight_get_openal_audio_host_device_capability(NULL) == NULL);
  CHECK(flight_get_openal_audio_host_mixer_capability(forged) == NULL);
  CHECK(flight_get_openal_audio_host_stream_capability(forged) == NULL);
  flight_pump_openal_audio_host(NULL);
  flight_pump_openal_audio_host(forged);
  flight_destroy_openal_audio_host(NULL);
  flight_destroy_openal_audio_host(forged);
  return 0;
}

static int check_environment_reverb(void) {
  void *room = flight_create_openal_environment_reverb_effect();
  CHECK(room != NULL);
  CHECK(near(flight_get_openal_environment_reverb_effect_decay_time(room), 1.49f));
  CHECK(near(flight_get_openal_environment_reverb_effect_gain(room), 0.32f));
  CHECK(near(flight_set_openal_environment_reverb_effect_decay_time(room, 3.0f), 3.0f));
  CHECK(near(flight_get_openal_environment_reverb_effect_decay_time(room), 3.0f));
  CHECK(near(flight_set_openal_environment_reverb_effect_reflections_delay(room, 0.05f), 0.05f));
  flight_initialize_openal_environment_reverb_effect(room);
  CHECK(near(flight_get_openal_environment_reverb_effect_decay_time(room), 1.49f));
  CHECK(near(flight_get_openal_environment_reverb_effect_reflections_delay(room), 0.007f));
  CHECK(flight_get_openal_environment_reverb_effect_density(NULL) == 0.0f);
  CHECK(flight_set_openal_environment_reverb_effect_density(NULL, 0.5f) == 0.0f);

  void *effect = flight_upcast_openal_environment_reverb_effect(room);
  CHECK(effect != NULL);
  CHECK(flight_upcast_openal_environment_reverb_effect(NULL) == NULL);
  char *kind = flight_get_audio_effect_kind(effect);
  CHECK(kind != NULL && strcmp(kind, "OpenAlEnvironmentReverbEffect") == 0);
  flight_free_string(kind);
  /* The upcast keeps the descriptor alive after its own handle is released. */
  flight_free_openal_environment_reverb_effect_ref(room);
  flight_free_openal_environment_reverb_effect_ref(NULL);
  flight_free_audio_effect_ref(effect);
  return 0;
}

static int check_real_engine(void) {
  void *api = flight_load_openal_api(NULL);
  CHECK(api != NULL);
  CHECK(flight_explain_openal_api(NULL) == 0);
  CHECK(flight_explain_openal_audio_device(api, NULL) == 0);
  size_t outputs = flight_get_openal_output_device_count(api);
  CHECK(outputs > 0);
  char *first = flight_get_openal_output_device_name(api, 0);
  CHECK(first != NULL);
  flight_free_string(first);
  CHECK(flight_get_openal_output_device_name(api, outputs) == NULL);

  void *host = flight_create_openal_audio_host(api, NULL);
  /* The host copied the entry points, so the caller's copy may go now. */
  flight_free_openal_api(api);
  CHECK(host != NULL);
  void *device = flight_get_openal_audio_host_device_capability(host);
  void *mixer_host = flight_get_openal_audio_host_mixer_capability(host);
  void *stream_host = flight_get_openal_audio_host_stream_capability(host);
  CHECK(device != NULL && mixer_host != NULL && stream_host != NULL);
  CHECK(flight_get_openal_audio_host_device_capability(host) == device);

  void *device_handle = flight_create_audio_device_handle(device, 48000.0f);
  CHECK(device_handle != NULL);
  void *mixer = flight_create_audio_mixer(mixer_host, device_handle, NULL);
  CHECK(mixer != NULL);
  void *bus = flight_create_audio_bus();
  CHECK(bus != NULL);
  flight_add_audio_bus_to_mixer(mixer_host, mixer, bus);

  /* The engine applies its own room on a bus and reports a filter it cannot apply. */
  void *room = flight_create_openal_environment_reverb_effect();
  void *room_effect = flight_upcast_openal_environment_reverb_effect(room);
  void *filter = flight_create_audio_filter_effect();
  void *filter_effect = flight_upcast_audio_filter_effect(filter);
  CHECK(flight_explain_audio_mixer_effect(mixer_host, room_effect) == 0);
  CHECK(flight_explain_audio_mixer_effect(mixer_host, filter_effect) == 2);
  void *bus_effects[1] = {room_effect};
  CHECK(flight_set_audio_bus_effects(mixer_host, bus, (const void *const *)bus_effects, 1));

  void *stream = flight_create_audio_stream(1, 48000.0f);
  CHECK(stream != NULL);
  flight_route_audio_stream_to_mixer_bus(mixer_host, mixer, stream, bus);
  CHECK(flight_play_audio_stream(device, stream_host, device_handle, stream));
  float samples[480];
  for (int index = 0; index < 480; index++) {
    samples[index] = 0.1f * sinf((float)index * 0.05f);
  }
  CHECK(flight_queue_audio_stream_samples(stream, samples, 480));
  flight_pump_openal_audio_host(host);
  size_t position = flight_get_audio_stream_position(stream);
  size_t pending = flight_get_audio_stream_pending_length(stream);
  CHECK(position + pending <= 480);

  flight_destroy_audio_stream(stream);
  flight_free_audio_stream_ref(stream);
  flight_destroy_audio_mixer(mixer_host, mixer);
  flight_free_audio_mixer_ref(mixer);
  flight_free_audio_bus_ref(bus);
  flight_free_audio_effect_ref(filter_effect);
  flight_free_audio_filter_effect_ref(filter);
  flight_free_audio_effect_ref(room_effect);
  flight_free_openal_environment_reverb_effect_ref(room);

  /* Destroying the host stops its lent handles resolving: a consumer given one returns its failure
   * value, and destroying again is a no-op. */
  flight_destroy_openal_audio_host(host);
  CHECK(flight_get_openal_audio_host_device_capability(host) == NULL);
  CHECK(flight_create_audio_device_handle(device, 48000.0f) == NULL);
  flight_pump_openal_audio_host(host);
  flight_destroy_openal_audio_host(host);
  flight_free_audio_device_handle(device_handle);
  return 0;
}

int main(int argc, char **argv) {
  if (check_failure_paths() != 0 || check_environment_reverb() != 0) {
    return 1;
  }
  if (argc > 1 && strcmp(argv[1], "real") == 0 && check_real_engine() != 0) {
    return 1;
  }
  printf("flight-ffi openal host: ok\n");
  return 0;
}
