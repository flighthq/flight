/* Strict C coverage for the audio codecs host section of the header: options and their
 * explanation, the opaque host, the decode group and codec capability it lends, production decode
 * through the SDK's flight_load_audio_resource_from_bytes on the lent group, the samples it
 * returns, the decode explanations, and disposal. argv[1] is a WAV and argv[2] an Ogg Vorbis file;
 * argv[3] and argv[4] hold each one's samples as the Rust API decodes them, channel after channel
 * as little-endian f32. Every call on a disposed, repeated, unknown or foreign handle must fail
 * closed. */

#define _POSIX_C_SOURCE 200809L

#include <pthread.h>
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

/* One pending completion, which may settle on another thread. */
typedef struct Completion {
  pthread_mutex_t lock;
  pthread_cond_t settled;
  int calls;
  void *value;
  char *error;
} Completion;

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

static void complete(void *ctx, void *value, char *error) {
  Completion *completion = ctx;
  pthread_mutex_lock(&completion->lock);
  completion->calls += 1;
  completion->value = value;
  completion->error = error;
  pthread_cond_signal(&completion->settled);
  pthread_mutex_unlock(&completion->lock);
}

/* Waits up to 30 seconds for the completion; returns whether it settled exactly once. */
static bool wait_for(Completion *completion) {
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

static uint8_t *read_file(const char *path, size_t *length) {
  FILE *file = fopen(path, "rb");
  if (file == NULL) {
    return NULL;
  }
  uint8_t *bytes = NULL;
  size_t used = 0;
  size_t capacity = 0;
  for (;;) {
    if (used == capacity) {
      capacity = capacity == 0 ? 4096u : capacity * 2u;
      uint8_t *grown = realloc(bytes, capacity);
      if (grown == NULL) {
        free(bytes);
        fclose(file);
        return NULL;
      }
      bytes = grown;
    }
    size_t read = fread(bytes + used, 1, capacity - used, file);
    used += read;
    if (read == 0) {
      break;
    }
  }
  fclose(file);
  *length = used;
  return bytes;
}

static bool take_string_nonempty(char *text) {
  bool nonempty = text != NULL && text[0] != '\0';
  flight_free_string(text);
  return nonempty;
}

/* Decodes bytes through the lent decode group; returns the owned resource, or NULL with the
 * refusal or rejection error in *error when the call completed without one. */
static void *load(const void *audio_decode, const uint8_t *bytes, size_t length, const char *mime,
                  char **error) {
  void *array = flight_create_uint8_array_ref((void *)bytes, length);
  if (array == NULL) {
    return NULL;
  }
  Completion loaded;
  init_completion(&loaded);
  flight_load_audio_resource_from_bytes((void *)audio_decode, array, mime, NULL, NULL, complete,
                                        &loaded);
  bool settled = wait_for(&loaded);
  flight_free_uint8_array_ref(array);
  void *resource = loaded.value;
  *error = loaded.error;
  destroy_completion(&loaded);
  return settled ? resource : NULL;
}

/* Checks that the resource's samples, channel after channel, equal the expected f32 bytes. */
static int check_samples(void *resource, const uint8_t *expected, size_t expected_length,
                         size_t channels) {
  CHECK(!flight_is_audio_resource_empty(resource));
  CHECK(flight_get_audio_resource_channel_count(resource) == channels);
  size_t offset = 0;
  for (size_t channel = 0; channel < channels; channel++) {
    void *data = flight_get_audio_resource_channel_data(resource, (int32_t)channel);
    CHECK(data != NULL);
    size_t length = flight_get_float32_array_ref_length(data);
    CHECK(length > 0);
    float *samples = malloc(length * sizeof(float));
    CHECK(samples != NULL);
    CHECK(flight_read_float32_array_ref(data, 0, samples, length) == length);
    CHECK(offset + length * sizeof(float) <= expected_length);
    CHECK(memcmp(samples, expected + offset, length * sizeof(float)) == 0);
    offset += length * sizeof(float);
    free(samples);
    flight_free_float32_array_ref(data);
  }
  CHECK(offset == expected_length);
  CHECK(flight_get_audio_resource_channel_data(resource, (int32_t)channels) == NULL);
  return 0;
}

static int check_options(void) {
  void *options = flight_create_audio_codecs_host_options();
  CHECK(options != NULL);
  CHECK(flight_get_audio_codecs_host_options_max_channels(options) == 32u);
  CHECK(flight_get_audio_codecs_host_options_max_decoded_samples(options) == 64u * 1024u * 1024u);
  CHECK(flight_get_audio_codecs_host_options_max_encoded_bytes(options) == 256u * 1024u * 1024u);
  void *valid = flight_explain_audio_codecs_host_options(options);
  CHECK(flight_get_audio_codecs_host_options_explanation_reason(valid) == 0);
  flight_free_audio_codecs_host_options_explanation(valid);
  CHECK(flight_set_audio_codecs_host_options_max_channels(options, 0) == 0);
  CHECK(flight_create_audio_codecs_host(options) == NULL);
  void *rejected = flight_explain_audio_codecs_host_options(options);
  CHECK(flight_get_audio_codecs_host_options_explanation_reason(rejected) == 1);
  CHECK(take_string_nonempty(flight_get_audio_codecs_host_options_explanation_message(rejected)));
  flight_free_audio_codecs_host_options_explanation(rejected);
  CHECK(flight_set_audio_codecs_host_options_max_channels(options, 2) == 2);
  CHECK(flight_set_audio_codecs_host_options_max_decoded_samples(options, 1u << 20) == 1u << 20);
  CHECK(flight_set_audio_codecs_host_options_max_encoded_bytes(options, 1u << 20) == 1u << 20);
  CHECK(flight_get_audio_codecs_host_options_max_channels(NULL) == 0);
  CHECK(flight_set_audio_codecs_host_options_max_channels(NULL, 9) == 0);
  CHECK(flight_explain_audio_codecs_host_options(NULL) == NULL);
  CHECK(flight_get_audio_codecs_host_options_explanation_reason(NULL) == 4294967295u);
  FlightAudioCodecsHost *host = flight_create_audio_codecs_host(options);
  flight_free_audio_codecs_host_options(options);
  flight_free_audio_codecs_host_options(NULL);
  CHECK(host != NULL);
  CHECK(!flight_is_audio_codecs_host_disposed(host));
  flight_dispose_audio_codecs_host(host);
  CHECK(flight_is_audio_codecs_host_disposed(host));
  return 0;
}

static int check_decode(char **paths) {
  size_t wav_length = 0;
  size_t ogg_length = 0;
  size_t wav_samples_length = 0;
  size_t ogg_samples_length = 0;
  uint8_t *wav = read_file(paths[0], &wav_length);
  uint8_t *ogg = read_file(paths[1], &ogg_length);
  uint8_t *wav_samples = read_file(paths[2], &wav_samples_length);
  uint8_t *ogg_samples = read_file(paths[3], &ogg_samples_length);
  CHECK(wav != NULL && ogg != NULL && wav_samples != NULL && ogg_samples != NULL);

  FlightAudioCodecsHost *host = flight_create_audio_codecs_host(NULL);
  CHECK(host != NULL);
  const void *audio_decode = flight_get_audio_codecs_host_decode_capabilities(host);
  const void *audio_codec = flight_get_audio_codecs_host_codec_capability(host);
  CHECK(audio_decode != NULL && audio_codec != NULL);
  CHECK(flight_get_audio_codecs_host_decode_capabilities(host) == audio_decode);
  CHECK(flight_get_audio_codecs_host_codec_capability(host) == audio_codec);
  CHECK(flight_can_play_audio_type((void *)audio_codec, "audio/wav"));
  CHECK(flight_can_play_audio_type((void *)audio_codec, "audio/ogg; codecs=vorbis"));
  CHECK(!flight_can_play_audio_type((void *)audio_codec, "audio/flac"));

  /* Stereo WAV and mono Ogg Vorbis decode to exactly the samples the Rust API decodes. */
  char *error = NULL;
  void *wav_resource = load(audio_decode, wav, wav_length, "audio/wav", &error);
  CHECK(error == NULL && wav_resource != NULL);
  CHECK(flight_get_audio_resource_sample_rate(wav_resource) == 44100.0f);
  CHECK(check_samples(wav_resource, wav_samples, wav_samples_length, 2) == 0);
  flight_free_audio_resource_ref(wav_resource);
  void *ogg_resource = load(audio_decode, ogg, ogg_length, "audio/ogg", &error);
  CHECK(error == NULL && ogg_resource != NULL);
  CHECK(flight_get_audio_resource_sample_rate(ogg_resource) == 22050.0f);
  CHECK(check_samples(ogg_resource, ogg_samples, ogg_samples_length, 1) == 0);
  flight_free_audio_resource_ref(ogg_resource);

  /* The explanations name why a decode would fail, and Ready when it succeeds. */
  void *ready = flight_explain_audio_codecs_host_decode(host, wav, wav_length, "audio/wav");
  CHECK(flight_get_audio_codecs_host_decode_explanation_reason(ready) == 0);
  flight_free_audio_codecs_host_decode_explanation(ready);
  void *unsupported = flight_explain_audio_codecs_host_decode(host, wav, wav_length, "audio/flac");
  CHECK(flight_get_audio_codecs_host_decode_explanation_reason(unsupported) == 3);
  CHECK(take_string_nonempty(flight_get_audio_codecs_host_decode_explanation_message(unsupported)));
  flight_free_audio_codecs_host_decode_explanation(unsupported);
  void *empty = flight_explain_audio_codecs_host_decode(host, NULL, 0, "audio/wav");
  CHECK(flight_get_audio_codecs_host_decode_explanation_reason(empty) == 5);
  flight_free_audio_codecs_host_decode_explanation(empty);
  CHECK(flight_explain_audio_codecs_host_decode(host, NULL, 4, "audio/wav") == NULL);
  CHECK(flight_get_audio_codecs_host_decode_explanation_reason(NULL) == 4294967295u);
  CHECK(flight_get_audio_codecs_host_decode_explanation_message(NULL) == NULL);
  flight_free_audio_codecs_host_decode_explanation(NULL);

  /* A disposed host's lent handles, and a forged one, are refused: the load completes once with a
   * refusal and no resource, and the codec query answers false. */
  flight_dispose_audio_codecs_host(host);
  flight_dispose_audio_codecs_host(host);
  CHECK(flight_is_audio_codecs_host_disposed(host));
  CHECK(flight_get_audio_codecs_host_decode_capabilities(host) == NULL);
  CHECK(flight_get_audio_codecs_host_codec_capability(host) == NULL);
  CHECK(flight_explain_audio_codecs_host_decode(host, wav, wav_length, "audio/wav") == NULL);
  CHECK(!flight_can_play_audio_type((void *)audio_codec, "audio/wav"));
  const void *refused_groups[2] = {audio_decode, (const void *)(uintptr_t)0x10045u};
  for (size_t index = 0; index < 2; index++) {
    error = NULL;
    void *refused = load(refused_groups[index], wav, wav_length, "audio/wav", &error);
    CHECK(refused == NULL && error != NULL);
    flight_free_string(error);
  }
  CHECK(flight_get_audio_codecs_host_decode_capabilities(NULL) == NULL);
  CHECK(flight_is_audio_codecs_host_disposed(NULL));
  flight_dispose_audio_codecs_host(NULL);

  free(wav);
  free(ogg);
  free(wav_samples);
  free(ogg_samples);
  return 0;
}

int main(int argc, char **argv) {
  if (argc != 5) {
    fprintf(stderr, "usage: audio_codecs_host <wav> <ogg> <wav f32 samples> <ogg f32 samples>\n");
    return 2;
  }
  if (check_options() != 0 || check_decode(argv + 1) != 0) {
    return 1;
  }
  printf("flight-ffi audio codecs host: ok\n");
  return 0;
}
