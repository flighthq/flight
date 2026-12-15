#ifndef FLIGHT_TEST_AUDIO_DECODE_SUPPORT_H
#define FLIGHT_TEST_AUDIO_DECODE_SUPPORT_H

#include <pthread.h>
#include <time.h>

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

#endif
