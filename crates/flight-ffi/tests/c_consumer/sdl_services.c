#include <stdbool.h>
#include <stdatomic.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <threads.h>

#include "flight_ffi.h"

#define CHECK(condition)                                             \
  do {                                                               \
    if (!(condition)) {                                              \
      fprintf(stderr, "check failed at line %d: %s\n", __LINE__,     \
              #condition);                                           \
      return 1;                                                      \
    }                                                                \
  } while (0)

static atomic_bool processed;
static atomic_bool updated;

static void update_voice(const float *params, size_t length, float *scratch, size_t count, float rate) {
  if (length != 4 || count != 2 || rate <= 0 || params[0] != 1.0f) return;
  if (scratch[1] == 800.0f && params[1] == 1200.0f) atomic_store(&updated, true);
  scratch[1] = params[1];
}

static void process_voice(float *samples, size_t frames, float *scratch, size_t count, float rate) {
  if (count != 2 || rate <= 0 || frames == 0) return;
  scratch[0] += 1;
  for (size_t i = 0; i < 2 * frames; ++i) samples[i] *= 0.5f;
  if (scratch[1] == 1200.0f) atomic_store(&processed, true);
}

struct bool_result {
  unsigned calls;
  bool value;
  char *error;
};

struct text_result {
  unsigned calls;
  char *value;
  char *error;
};

static void complete_bool(void *context, bool value, char *error) {
  struct bool_result *result = context;
  result->calls++;
  result->value = value;
  result->error = error;
}

static void complete_text(void *context, char *value, char *error) {
  struct text_result *result = context;
  result->calls++;
  result->value = value;
  result->error = error;
}

static void count_change(void *context) {
  unsigned *changes = context;
  *changes += 1;
}

static void count_gamepad_connect(void *context, void *event) {
  unsigned *connections = context;
  (void)event;
  *connections += 1;
}

/* Pumps until *counter is nonzero, for up to two seconds of SDL's audio thread. */
static bool pump_until_counted(FlightSdlServiceHost *host, const unsigned *counter) {
  const struct timespec tick = {.tv_sec = 0, .tv_nsec = 5000000};
  for (int attempt = 0; attempt < 400 && *counter == 0; attempt++) {
    if (!flight_pump_sdl_service_host(host)) return false;
    thrd_sleep(&tick, NULL);
  }
  return *counter != 0;
}

/* Pumps until the stream's position passes `held`, for up to two seconds of SDL's audio thread. */
static bool pump_until_played_past(FlightSdlServiceHost *host, void *stream, size_t held) {
  const struct timespec tick = {.tv_sec = 0, .tv_nsec = 5000000};
  for (int attempt = 0; attempt < 400; attempt++) {
    if (flight_get_audio_stream_position(stream) > held) return true;
    if (!flight_pump_sdl_service_host(host)) return false;
    thrd_sleep(&tick, NULL);
  }
  return false;
}

static int write_and_pump(FlightSdlServiceHost *host, void *clipboard, const char *text) {
  struct bool_result written = {0};
  flight_write_clipboard_text(clipboard, text, complete_bool, &written);
  CHECK(flight_pump_sdl_service_host(host));
  CHECK(written.calls == 1 && written.value && written.error == NULL);
  return 0;
}

static int reject_wrong_thread(void *context) {
  FlightSdlServiceHost *host = context;
  CHECK(flight_explain_sdl_service_failure() == NULL);
  CHECK(!flight_pump_sdl_service_host(host));
  CHECK(!flight_is_sdl_service_audio_effect_registered(host, "AudioDelayEffect"));
  CHECK(!flight_set_sdl_service_audio_builtin_enabled(host, "AudioDelayEffect", false));
  CHECK(!flight_destroy_sdl_service_host(host));
  CHECK(flight_get_sdl_service_host_clipboard_text(host) == NULL);
  return 0;
}

int main(int argc, char **argv) {
  CHECK(argc == 2);
  char *home = flight_get_sdl_service_user_folder(0);
  CHECK(home && *home);
  flight_free_string(home);
  CHECK(!flight_get_sdl_service_user_folder(UINT32_MAX));
#if defined(__linux__)
  char *desktop = flight_get_sdl_service_user_folder(1);
  char *documents = flight_get_sdl_service_user_folder(2);
  CHECK(desktop && strcmp(desktop, "/tmp/Flight Work Area/") == 0);
  CHECK(documents && strcmp(documents, "/tmp/Flight My Files/") == 0);
  flight_free_string(desktop);
  flight_free_string(documents);
#endif
  const char *expected_locales[] = {"fr-CA", "en-US"};
  for (uint32_t i = 0; i < 2; ++i) {
    char *tag = flight_get_sdl_service_preferred_locale(i);
    CHECK(tag && strcmp(tag, expected_locales[i]) == 0);
    flight_free_string(tag);
  }
  CHECK(!flight_get_sdl_service_preferred_locale(2));
  CHECK(!flight_get_sdl_service_preferred_locale(UINT32_MAX));
  CHECK(flight_explain_sdl_service_failure() == NULL);
  CHECK(flight_create_sdl_service_host("relative", "strict-c") == NULL);
  char *failure = flight_explain_sdl_service_failure();
  CHECK(failure != NULL && strstr(failure, "isolated storage root") != NULL);
  flight_free_string(failure);
  FlightSdlServiceHost *host = flight_create_sdl_service_host(argv[1], "strict-c");
  CHECK(host != NULL);
  void *clipboard = flight_get_sdl_service_host_clipboard_text(host);
  CHECK(clipboard != NULL);
  CHECK(flight_get_sdl_service_host_clipboard_text(host) == clipboard);
  void *gamepad_ingress = flight_get_sdl_service_host_gamepad_input_ingress(host);
  void *gamepad_source = flight_get_sdl_service_host_gamepad_input_source(host);
  CHECK(gamepad_ingress != NULL && gamepad_source != NULL);
  CHECK(flight_get_sdl_service_host_gamepad_input_ingress(host) == gamepad_ingress);
  CHECK(flight_get_sdl_service_host_gamepad_input_source(host) == gamepad_source);
  void *input_manager = flight_create_input_manager();
  unsigned gamepad_connections = 0;
  void *gamepad_connection = flight_connect_input_manager_on_gamepad_connect(
      input_manager, count_gamepad_connect, &gamepad_connections, NULL, 0, false, NULL);
  CHECK(input_manager != NULL && gamepad_connection != NULL);
  flight_attach_gamepad_input(gamepad_ingress, input_manager, gamepad_source, NULL);
  CHECK(flight_pump_sdl_service_host(host));
  void *audio = flight_get_sdl_service_host_audio_device(host);
  CHECK(audio != NULL);
  void *audio_mixer_host = flight_get_sdl_service_host_audio_mixer(host);
  CHECK(audio_mixer_host != NULL);

  /* A stream plays through the lent device and stream tokens and queues whole frames only; the
   * shared software mixer drains it on SDL's audio thread. */
  void *audio_stream_host = flight_get_sdl_service_host_audio_stream(host);
  CHECK(audio_stream_host != NULL);
  CHECK(flight_get_sdl_service_host_audio_stream(host) == audio_stream_host);
  void *audio_handle = flight_create_audio_device_handle(audio, 48000.0f);
  CHECK(audio_handle != NULL);
  CHECK(flight_get_sdl_service_audio_device_status(host, audio_handle) == 0);
  CHECK(flight_get_sdl_service_audio_device_status(host, NULL) == -1);
  CHECK(flight_capture_sdl_service_audio(NULL, audio_handle, 1) == NULL);
  CHECK(flight_capture_sdl_service_audio(host, NULL, 1) == NULL);
  CHECK(flight_capture_sdl_service_audio(host, audio_handle, SIZE_MAX) == NULL);
  CHECK(flight_get_sdl_service_audio_capture_length(NULL) == 0);
  CHECK(flight_get_sdl_service_audio_capture_sample(NULL, 0) == 0);
  flight_free_sdl_service_audio_capture(NULL);
  /* Before the first pump no SDL callback competes with this deterministic mixer read. */
  void *probe = flight_create_audio_stream(2, 48000.0f);
  CHECK(probe != NULL && flight_play_audio_stream(audio, audio_stream_host, audio_handle, probe));
  float stereo[] = {0.25f, -0.25f, 0.5f, -0.5f};
  CHECK(flight_queue_audio_stream_samples(probe, stereo, 4));
  void *capture = flight_capture_sdl_service_audio(host, audio_handle, 2);
  CHECK(capture != NULL && flight_get_sdl_service_audio_capture_length(capture) == 4);
  for (size_t i = 0; i < 4; ++i) CHECK(flight_get_sdl_service_audio_capture_sample(capture, i) == stereo[i]);
  CHECK(flight_get_sdl_service_audio_capture_sample(capture, 4) == 0);
  flight_destroy_audio_stream(probe);
  flight_free_audio_stream_ref(probe);
  void *audio_stream = flight_create_audio_stream(2, 24000.0f);
  CHECK(audio_stream != NULL);
  /* The stream is routed to a mixer bus before it plays, so its source takes the bus on play. */
  void *audio_mixer = flight_create_audio_mixer(audio_mixer_host, audio_handle, NULL);
  CHECK(audio_mixer != NULL);
  void *audio_bus = flight_create_audio_bus();
  CHECK(audio_bus != NULL);
  flight_route_audio_stream_to_mixer_bus(audio_mixer_host, audio_mixer, audio_stream, audio_bus);
  /* The stream's bus feeds a group bus, which feeds the master; the group cannot also feed it. */
  void *audio_group = flight_create_audio_bus();
  CHECK(audio_group != NULL);
  CHECK(flight_route_audio_bus_to_mixer_bus(audio_mixer_host, audio_mixer, audio_bus, audio_group));
  CHECK(!flight_route_audio_bus_to_mixer_bus(audio_mixer_host, audio_mixer, audio_group, audio_bus));
  /* The stream's bus also sends a quarter of its output to an aux bus; the aux cannot send back. */
  void *audio_aux = flight_create_audio_bus();
  CHECK(audio_aux != NULL);
  CHECK(flight_set_audio_bus_send(audio_mixer_host, audio_mixer, audio_bus, audio_aux, 0.25f));
  CHECK(!flight_set_audio_bus_send(audio_mixer_host, audio_mixer, audio_aux, audio_bus, 1.0f));
  CHECK(!flight_set_audio_bus_send(audio_mixer_host, audio_mixer, audio_bus, audio_bus, 1.0f));
  /* The group runs a high-pass then an echo; the software mixer applies both kinds. */
  void *high_pass = flight_create_audio_filter_effect();
  void *echo = flight_create_audio_delay_effect();
  CHECK(high_pass != NULL && echo != NULL);
  CHECK(flight_set_audio_delay_effect_damping(echo, 0.5f) == 0.5f);
  CHECK(flight_set_audio_delay_effect_left_delay_time(echo, 0.25f) == 0.25f);
  CHECK(flight_set_audio_delay_effect_right_delay_time(echo, 0.125f) == 0.125f);
  CHECK(flight_set_audio_filter_effect_filter_type(high_pass, 1));
  void *group_effects[2] = {flight_upcast_audio_filter_effect(high_pass), flight_upcast_audio_delay_effect(echo)};
  CHECK(group_effects[0] != NULL && group_effects[1] != NULL);
  char *effect_kind = flight_get_audio_effect_kind(group_effects[1]);
  CHECK(effect_kind != NULL && strcmp(effect_kind, "AudioDelayEffect") == 0);
  flight_free_string(effect_kind);
  CHECK(flight_explain_audio_mixer_effect(audio_mixer_host, group_effects[0]) == 0);
  CHECK(flight_explain_audio_mixer_effect(audio_mixer_host, group_effects[1]) == 0);
  /* Both dynamics and room processing are installed on the service mixer. */
  void *room = flight_create_audio_reverb_effect();
  void *room_effect = flight_upcast_audio_reverb_effect(room);
  CHECK(flight_is_sdl_service_audio_effect_registered(host, "AudioReverbEffect"));
  CHECK(!flight_set_sdl_service_audio_builtin_enabled(host, "unknown", true));
  CHECK(flight_set_sdl_service_audio_builtin_enabled(host, "AudioReverbEffect", false));
  CHECK(flight_explain_audio_mixer_effect(audio_mixer_host, room_effect) == 2);
  CHECK(flight_set_sdl_service_audio_builtin_enabled(host, "AudioReverbEffect", true));
  CHECK(room_effect != NULL && flight_explain_audio_mixer_effect(audio_mixer_host, room_effect) == 0);
  void *compressor = flight_create_audio_compressor_effect();
  void *dynamics = flight_upcast_audio_compressor_effect(compressor);
  CHECK(dynamics && flight_explain_audio_device_effect(audio, dynamics) == 0);
  const void *builtins[] = {dynamics, room_effect};
  CHECK(flight_set_audio_bus_effects(audio_mixer_host, audio_group, builtins, 2));
  flight_free_audio_effect_ref(dynamics);
  flight_free_audio_compressor_effect_ref(compressor);
  flight_free_audio_effect_ref(room_effect);
  flight_free_audio_reverb_effect_ref(room);
  CHECK(flight_set_audio_bus_effects(audio_mixer_host, audio_group, (const void *const *)group_effects, 2));
  void *applied_effects = flight_get_audio_bus_effects(audio_group);
  CHECK(applied_effects != NULL && flight_get_audio_bus_effects_result_len(applied_effects) == 2);
  flight_get_audio_bus_effects_result_free(applied_effects);
  CHECK(flight_play_audio_stream(audio, audio_stream_host, audio_handle, audio_stream));
  CHECK(flight_set_audio_stream_send(audio_mixer_host, audio_mixer, audio_stream, audio_aux, 0.5f));
  CHECK(flight_set_audio_stream_send(audio_mixer_host, audio_mixer, audio_stream, audio_aux, 0.0f));
  CHECK(flight_is_audio_stream_playing(audio_stream));
  /* Override the voice processor after installing the bus chain. */
  CHECK(flight_explain_audio_device_effect(audio, group_effects[0]) == 0);
  CHECK(!flight_register_sdl_service_audio_effect_processor(host, NULL, 2, process_voice, update_voice));
  CHECK(!flight_register_sdl_service_audio_effect_processor(host, "AudioFilterEffect", SIZE_MAX, process_voice, update_voice));
  CHECK(flight_register_sdl_service_audio_effect_processor(host, "AudioFilterEffect", 2, process_voice, update_voice));
  CHECK(flight_set_audio_filter_effect_frequency(high_pass, 800.0f) == 800.0f);
  CHECK(flight_set_audio_stream_effects(audio_stream, (const void *const *)group_effects, 1));
  CHECK(flight_set_audio_filter_effect_frequency(high_pass, 1200.0f) == 1200.0f);
  CHECK(flight_set_audio_stream_effects(audio_stream, (const void *const *)group_effects, 1));
  CHECK(atomic_load(&updated));
  /* Replacing the factory cannot invalidate the installed stream processor. */
  CHECK(flight_register_sdl_service_audio_effect_processor(host, "AudioFilterEffect", 0, NULL, NULL));
  CHECK(!flight_is_sdl_service_audio_effect_registered(host, "AudioFilterEffect"));
  CHECK(flight_set_sdl_service_audio_builtin_enabled(host, "AudioFilterEffect", true));
  void *voice_effects = flight_get_audio_stream_effects(audio_stream);
  CHECK(voice_effects != NULL && flight_get_audio_stream_effects_result_len(voice_effects) == 1);
  flight_get_audio_stream_effects_result_free(voice_effects);
  /* The built-in engine positions sound: the playing stream is heard as an emitter to the right of a
   * listener, moved only by the explicit per-frame update, then made unpositioned again. */
  CHECK(flight_explain_audio_mixer_spatial(audio_mixer_host) ==
        flight_get_audio_mixer_spatial_explanation_reason_ready());
  void *audio_listener = flight_create_audio_listener();
  void *audio_emitter = flight_create_audio_emitter();
  CHECK(audio_listener != NULL && audio_emitter != NULL);
  CHECK(flight_set_audio_listener_x(audio_listener, 1.0f) == 1.0f);
  CHECK(flight_set_audio_emitter_x(audio_emitter, 3.0f) == 3.0f);
  CHECK(flight_set_audio_emitter_distance_model(audio_emitter, flight_get_audio_distance_model_linear()));
  CHECK(flight_get_audio_emitter_distance_model(audio_emitter) == flight_get_audio_distance_model_linear());
  flight_set_audio_stream_emitter(audio_mixer, audio_stream, audio_emitter);
  CHECK(flight_update_audio_mixer(audio_mixer_host, audio_mixer, audio_listener));
  flight_set_audio_stream_emitter(audio_mixer, audio_stream, NULL);
  CHECK(flight_update_audio_mixer(audio_mixer_host, audio_mixer, audio_listener));
  flight_free_audio_emitter_ref(audio_emitter);
  flight_free_audio_listener_ref(audio_listener);
  CHECK(!flight_play_audio_stream(audio, audio_stream_host, audio_handle, audio_stream));
  float stream_samples[] = {0.25f, -0.25f, 0.5f, -0.5f};
  CHECK(flight_queue_audio_stream_samples(audio_stream, stream_samples, 4));
  CHECK(!flight_queue_audio_stream_samples(audio_stream, stream_samples, 3));
  /* SDL's audio thread may drain frames at any moment, so position is read before pending. */
  size_t stream_position = flight_get_audio_stream_position(audio_stream);
  size_t stream_pending = flight_get_audio_stream_pending_length(audio_stream);
  CHECK(stream_position <= 2 && stream_position + stream_pending <= 2);
  CHECK(flight_pump_sdl_service_host(host));

  CHECK(flight_get_sdl_service_audio_device_status(host, audio_handle) == 1);

  /* The stream asks for samples, on the pump and never on SDL's audio thread, once its pending
   * frames fall to its low-water length. Setting the mark re-registers the live source. */
  unsigned needs_samples = 0;
  void *needs_connection = flight_connect_audio_stream_on_needs_samples(
      audio_stream, count_change, &needs_samples, NULL, 0, false, NULL);
  CHECK(needs_connection != NULL);
  CHECK(flight_set_audio_stream_low_water_length(audio_stream, 64) == 64);
  CHECK(flight_get_audio_stream_low_water_length(audio_stream) == 64);
  CHECK(pump_until_counted(host, &needs_samples));
  CHECK(atomic_load(&processed));

  /* A suspended device renders nothing, so the stream's position holds while frames stay queued;
   * resuming continues from the next queued frame. */
  CHECK(flight_suspend_audio_device(audio, audio_handle));
  CHECK(flight_pump_sdl_service_host(host));
  float held_samples[16] = {0};
  CHECK(flight_queue_audio_stream_samples(audio_stream, held_samples, 16));
  size_t held_position = flight_get_audio_stream_position(audio_stream);
  CHECK(!pump_until_played_past(host, audio_stream, held_position));
  CHECK(flight_get_audio_stream_pending_length(audio_stream) == 8);
  flight_resume_audio_device(audio, audio_handle);
  CHECK(pump_until_played_past(host, audio_stream, held_position));
  flight_free_signal_connection(needs_connection);

  flight_unroute_audio_stream_from_mixer_bus(audio_mixer_host, audio_mixer, audio_stream);
  CHECK(flight_unroute_audio_bus_from_mixer_bus(audio_mixer_host, audio_mixer, audio_bus));
  CHECK(flight_set_audio_bus_send(audio_mixer_host, audio_mixer, audio_bus, audio_aux, 0.0f));
  CHECK(flight_is_audio_stream_playing(audio_stream));
  flight_destroy_audio_mixer(audio_mixer_host, audio_mixer);
  flight_free_audio_bus_ref(audio_bus);
  flight_free_audio_bus_ref(audio_group);
  flight_free_audio_bus_ref(audio_aux);
  flight_free_audio_effect_ref(group_effects[0]);
  flight_free_audio_effect_ref(group_effects[1]);
  flight_free_audio_filter_effect_ref(high_pass);
  flight_free_audio_delay_effect_ref(echo);
  flight_free_audio_mixer_ref(audio_mixer);
  flight_destroy_audio_stream(audio_stream);
  CHECK(!flight_is_audio_stream_playing(audio_stream));
  flight_free_audio_stream_ref(audio_stream);
  flight_destroy_audio_device(audio, audio_handle);
  CHECK(flight_get_sdl_service_audio_device_status(host, audio_handle) == -1);
  CHECK(flight_capture_sdl_service_audio(host, audio_handle, 1) == NULL);
  failure = flight_explain_sdl_service_failure();
  CHECK(failure != NULL && strstr(failure, "SDL audio service") != NULL);
  flight_free_string(failure);
  flight_free_audio_device_handle(audio_handle);

  /* StorageNamespace is a caller-owned descriptor. Its constructor copies the borrowed prefix,
   * and every namespaced operation accepts it until its one matching free. */
  void *preferences = flight_get_sdl_service_host_preferences(host);
  CHECK(preferences != NULL);
  void *read_json = NULL;
  CHECK(flight_get_storage_json(preferences, "strict-c-missing", &read_json, NULL) == 1);
  CHECK(read_json == NULL);
  void *json = flight_create_json_value("{\"answer\":42}");
  CHECK(json != NULL);
  CHECK(flight_set_storage_json(preferences, "strict-c-json", json, NULL, NULL) == 1);
  flight_free_json_value(json);
  CHECK(flight_get_storage_json(preferences, "strict-c-json", &read_json, NULL) == 1);
  CHECK(read_json != NULL);
  char *encoded = flight_get_json_value_text(read_json);
  CHECK(encoded != NULL && strcmp(encoded, "{\"answer\":42}") == 0);
  flight_free_string(encoded);
  flight_free_json_value(read_json);

  void *bad_item = flight_set_storage_item(preferences, "strict-c-invalid-json", "{", NULL);
  CHECK(bad_item != NULL);
  flight_free_storage_set_item_result(bad_item);
  uint32_t read_error = UINT32_MAX;
  CHECK(flight_get_storage_json(preferences, "strict-c-invalid-json", &read_json, &read_error) == 2);
  CHECK(read_json == NULL && read_error != UINT32_MAX);
  void *fallback = flight_create_json_value("null");
  CHECK(fallback != NULL);
  CHECK(flight_get_storage_json_or(preferences, "strict-c-invalid-json", fallback, &read_json, NULL) == 2);
  CHECK(read_json != NULL && read_json != fallback);
  encoded = flight_get_json_value_text(read_json);
  CHECK(encoded != NULL && strcmp(encoded, "null") == 0);
  flight_free_string(encoded);
  flight_free_json_value(read_json);
  /* A missing key reads as an owned copy of the fallback with the success status. */
  read_json = NULL;
  CHECK(flight_get_storage_json_or(preferences, "strict-c-missing", fallback, &read_json, NULL) == 1);
  CHECK(read_json != NULL && read_json != fallback);
  encoded = flight_get_json_value_text(read_json);
  CHECK(encoded != NULL && strcmp(encoded, "null") == 0);
  flight_free_string(encoded);
  flight_free_json_value(read_json);
  /* A live provider still refuses a NULL key, fallback or value with 0 and writes no out pointer. */
  read_json = (void *)&read_error;
  CHECK(flight_get_storage_json(preferences, NULL, &read_json, NULL) == 0);
  CHECK(flight_get_storage_json_or(preferences, "strict-c-json", NULL, &read_json, NULL) == 0);
  CHECK(read_json == (void *)&read_error);
  CHECK(flight_set_storage_json(preferences, NULL, fallback, NULL, NULL) == 0);
  CHECK(flight_set_storage_json(preferences, "strict-c-json", NULL, NULL, NULL) == 0);
  flight_free_json_value(fallback);

  char namespace_prefix[] = "strict-c-profile";
  void *storage_namespace = flight_create_storage_namespace(namespace_prefix);
  CHECK(storage_namespace != NULL);
  namespace_prefix[0] = 'X';
  char *copied_prefix = flight_get_storage_namespace_prefix(storage_namespace);
  CHECK(copied_prefix != NULL && strcmp(copied_prefix, "strict-c-profile") == 0);
  flight_free_string(copied_prefix);
  CHECK(flight_create_storage_namespace(NULL) == NULL);

  /* Every required borrowed namespace refuses NULL before the generic &T lowering dereferences
   * it. A constructor failure value is therefore safe to pass through any namespaced operation. */
  CHECK(flight_set_namespaced_storage_item(preferences, NULL, "answer", "42", NULL) == NULL);
  CHECK(flight_get_namespaced_storage_item(preferences, NULL, "answer") == NULL);
  CHECK(flight_get_namespaced_storage_item_presence(preferences, NULL, "answer") == NULL);
  CHECK(flight_get_namespaced_storage_byte_size(preferences, NULL) == NULL);
  CHECK(flight_get_namespaced_storage_entries(preferences, NULL) == NULL);
  CHECK(flight_get_namespaced_storage_keys(preferences, NULL) == NULL);
  CHECK(flight_remove_namespaced_storage_item(preferences, NULL, "answer", NULL) == NULL);
  CHECK(flight_clear_storage_namespace(preferences, NULL, NULL) == NULL);

  void *set_item = flight_set_namespaced_storage_item(
      preferences, storage_namespace, "answer", "42", NULL);
  CHECK(set_item != NULL);
  flight_free_storage_set_item_result(set_item);
  void *get_item =
      flight_get_namespaced_storage_item(preferences, storage_namespace, "answer");
  CHECK(get_item != NULL);
  flight_free_storage_get_item_result(get_item);
  void *presence = flight_get_namespaced_storage_item_presence(
      preferences, storage_namespace, "answer");
  CHECK(presence != NULL);
  flight_free_storage_presence_result(presence);
  void *byte_size =
      flight_get_namespaced_storage_byte_size(preferences, storage_namespace);
  CHECK(byte_size != NULL);
  flight_free_storage_byte_size_result(byte_size);
  void *entries = flight_get_namespaced_storage_entries(preferences, storage_namespace);
  CHECK(entries != NULL);
  flight_free_storage_entries_result(entries);
  void *keys = flight_get_namespaced_storage_keys(preferences, storage_namespace);
  CHECK(keys != NULL);
  flight_free_storage_keys_result(keys);
  void *removed = flight_remove_namespaced_storage_item(
      preferences, storage_namespace, "answer", NULL);
  CHECK(removed != NULL);
  flight_free_storage_remove_item_result(removed);
  void *cleared = flight_clear_storage_namespace(preferences, storage_namespace, NULL);
  CHECK(cleared != NULL);
  flight_free_storage_clear_namespace_result(cleared);
  flight_free_storage_namespace(storage_namespace);

  thrd_t worker;
  CHECK(thrd_create(&worker, reject_wrong_thread, host) == thrd_success);
  int worker_result = 1;
  CHECK(thrd_join(worker, &worker_result) == thrd_success);
  CHECK(worker_result == 0);

  struct text_result wrong_kind = {0};
  flight_read_clipboard_text(audio, complete_text, &wrong_kind);
  CHECK(wrong_kind.calls == 1 && wrong_kind.value == NULL && wrong_kind.error != NULL);
  flight_free_string(wrong_kind.error);

  struct bool_result written = {0};
  flight_write_clipboard_text(clipboard, "Flight SDL service", complete_bool, &written);
  CHECK(written.calls == 0);
  CHECK(flight_pump_sdl_service_host(host));
  CHECK(written.calls == 1 && written.value && written.error == NULL);

  struct text_result read = {0};
  flight_read_clipboard_text(clipboard, complete_text, &read);
  CHECK(read.calls == 0);
  CHECK(flight_pump_sdl_service_host(host));
  CHECK(read.calls == 1 && read.error == NULL && read.value != NULL);
  CHECK(strcmp(read.value, "Flight SDL service") == 0);
  flight_free_string(read.value);

  /* A clipboard watch attaches through the host's change capability token, the capability the
   * TypeScript call takes. A token of another kind attaches nothing, an attached watch hears each
   * write after the pump, and a detached watch hears nothing more. */
  void *change = flight_get_sdl_service_host_clipboard_change(host);
  CHECK(change != NULL && change != clipboard);
  void *watch = flight_create_clipboard_watch();
  unsigned changes = 0;
  void *connection = flight_connect_unit_signal(flight_get_clipboard_watch_on_change(watch),
                                                count_change, &changes, NULL, 0, false, NULL);
  CHECK(watch != NULL && connection != NULL);
  flight_attach_clipboard_watch(clipboard, watch);
  flight_attach_clipboard_watch(NULL, watch);
  CHECK(write_and_pump(host, clipboard, "Flight unwatched") == 0);
  CHECK(changes == 0);
  flight_attach_clipboard_watch(change, watch);
  CHECK(write_and_pump(host, clipboard, "Flight watched") == 0);
  CHECK(changes >= 1);
  unsigned heard = changes;
  flight_detach_clipboard_watch(watch);
  CHECK(write_and_pump(host, clipboard, "Flight detached") == 0);
  CHECK(changes == heard);
  flight_dispose_clipboard_watch(watch);
  flight_free_signal_connection(connection);
  flight_free_clipboard_watch(watch);

  /* Freeing a still-attached watch disposes it first: its host subscription ends with it, so a
   * connection that outlives the watch hears no later write. */
  void *dropped = flight_create_clipboard_watch();
  unsigned dropped_changes = 0;
  void *dropped_connection = flight_connect_unit_signal(
      flight_get_clipboard_watch_on_change(dropped), count_change, &dropped_changes, NULL, 0, false,
      NULL);
  CHECK(dropped != NULL && dropped_connection != NULL);
  flight_attach_clipboard_watch(change, dropped);
  flight_free_clipboard_watch(dropped);
  CHECK(write_and_pump(host, clipboard, "Flight freed while attached") == 0);
  CHECK(dropped_changes == 0);
  flight_free_signal_connection(dropped_connection);

  struct text_result pending = {0};
  flight_read_clipboard_text(clipboard, complete_text, &pending);
  CHECK(pending.calls == 0);
  CHECK(flight_destroy_sdl_service_host(host));
  CHECK(flight_get_sdl_service_audio_capture_sample(capture, 3) == stereo[3]);
  flight_free_sdl_service_audio_capture(capture);
  CHECK(!flight_is_sdl_service_audio_effect_registered(host, "AudioFilterEffect"));
  CHECK(pending.calls == 1 && pending.value == NULL && pending.error != NULL);
  flight_free_string(pending.error);
  CHECK(!flight_pump_sdl_service_host(host));
  CHECK(!flight_destroy_sdl_service_host(host));
  CHECK(flight_get_sdl_service_host_clipboard_text(host) == NULL);
  CHECK(flight_get_sdl_service_host_gamepad_input_ingress(host) == NULL);
  CHECK(flight_get_sdl_service_host_gamepad_input_source(host) == NULL);
  flight_attach_gamepad_input(gamepad_ingress, input_manager, gamepad_source, NULL);
  flight_free_signal_connection(gamepad_connection);
  flight_free_input_manager_ref(input_manager);

  struct text_result stale = {0};
  flight_read_clipboard_text(clipboard, complete_text, &stale);
  CHECK(stale.calls == 1 && stale.value == NULL && stale.error != NULL);
  flight_free_string(stale.error);
  return 0;
}
