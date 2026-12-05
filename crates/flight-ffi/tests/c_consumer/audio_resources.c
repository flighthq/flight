/* A C caller picks a playable candidate URL with the codec capability an audio codecs host lends,
 * finds a named reference in a list of reference handles, and resolves an external reference
 * through a C fetch that settles its completion later from the calling thread, or fails it. */

#define _POSIX_C_SOURCE 200809L

#include <pthread.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <time.h>

#include "flight_ffi.h"

static bool check(bool condition, const char *message) {
  if (!condition) {
    fprintf(stderr, "audio resources: %s\n", message);
  }
  return condition;
}

/* One resolve completion, which may settle on another thread. */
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

/* Waits up to 30 seconds; returns whether the completion settled exactly once. */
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

/* The C fetch: records the URI it was asked for and keeps the completion for the test to settle. */
typedef struct Fetcher {
  pthread_mutex_t lock;
  int calls;
  int releases;
  char uri[128];
  void *pending;
} Fetcher;

static void fetch_audio(void *ctx, void *reference, void *signal, void *completion) {
  Fetcher *fetcher = ctx;
  (void)signal;
  char *uri = flight_get_external_audio_resource_reference_uri(reference);
  pthread_mutex_lock(&fetcher->lock);
  fetcher->calls += 1;
  snprintf(fetcher->uri, sizeof fetcher->uri, "%s", uri != NULL ? uri : "");
  fetcher->pending = completion;
  pthread_mutex_unlock(&fetcher->lock);
  flight_free_string(uri);
}

static void release_fetcher(void *ctx) {
  Fetcher *fetcher = ctx;
  pthread_mutex_lock(&fetcher->lock);
  fetcher->releases += 1;
  pthread_mutex_unlock(&fetcher->lock);
}

/* Waits up to 30 seconds for the fetch to hand over its completion, and takes it. */
static void *take_pending(Fetcher *fetcher) {
  for (int attempt = 0; attempt < 3000; attempt++) {
    pthread_mutex_lock(&fetcher->lock);
    void *pending = fetcher->pending;
    fetcher->pending = NULL;
    pthread_mutex_unlock(&fetcher->lock);
    if (pending != NULL) {
      return pending;
    }
    struct timespec pause = {0, 10 * 1000 * 1000};
    nanosleep(&pause, NULL);
  }
  return NULL;
}

/* The resolver drops its share of the fetch after it completes; wait for that last release. */
static int wait_for_releases(Fetcher *fetcher) {
  for (int attempt = 0; attempt < 3000; attempt++) {
    pthread_mutex_lock(&fetcher->lock);
    int releases = fetcher->releases;
    pthread_mutex_unlock(&fetcher->lock);
    if (releases != 0) {
      return releases;
    }
    struct timespec pause = {0, 10 * 1000 * 1000};
    nanosleep(&pause, NULL);
  }
  return 0;
}

static bool check_select(void *codec) {
  bool ok = true;
  void *unknown = flight_create_audio_resource_url("clip.xyz", "audio/x-unknown");
  void *wav = flight_create_audio_resource_url("clip.wav", "audio/wav");
  void *untyped = flight_create_audio_resource_url("clip.bin", NULL);
  ok &= check(unknown != NULL && wav != NULL && untyped != NULL &&
                  flight_create_audio_resource_url(NULL, "audio/wav") == NULL,
              "candidate URLs are built from C strings; a NULL url builds none");
  char *type = flight_get_audio_resource_url_type_(wav);
  ok &= check(type != NULL && strcmp(type, "audio/wav") == 0 &&
                  !flight_has_audio_resource_url_type_(untyped),
              "a candidate keeps its MIME type, and an untyped one has none");
  flight_free_string(type);

  const void *sources[] = {unknown, wav};
  char *selected = flight_select_audio_resource_url(codec, sources, 2, NULL);
  ok &= check(selected != NULL && strcmp(selected, "clip.wav") == 0,
              "the first candidate the host can play is selected");
  flight_free_string(selected);
  const void *unplayable[] = {unknown};
  ok &= check(flight_select_audio_resource_url(codec, unplayable, 1, NULL) == NULL,
              "no playable candidate selects nothing");
  flight_free_audio_resource_url(untyped);
  flight_free_audio_resource_url(wav);
  flight_free_audio_resource_url(unknown);
  return ok;
}

static void *create_external_reference(const char *uri, void **external) {
  *external = flight_create_external_audio_resource_reference(uri);
  void *value = flight_create_external_audio_resource_reference_value(*external);
  void *reference = flight_create_audio_resource_reference_from_external(value);
  flight_free_external_audio_resource_reference_value(value);
  return reference;
}

static bool check_find(void) {
  bool ok = true;
  void *named = flight_create_named_external_audio_resource_reference();
  void *external = NULL;
  void *other = create_external_reference("https://example.invalid/other.ogg", &external);
  ok &= check(flight_create_external_audio_resource_reference_value(NULL) == NULL,
              "a NULL external handle makes no payload");
  const void *references[] = {other, named};
  void *found = flight_find_audio_resource_reference_by_name(references, 2, "fixture");
  ok &= check(found != NULL, "the named reference is found past an unnamed one");
  ok &= check(flight_find_audio_resource_reference_by_name(references, 1, "fixture") == NULL,
              "a list without the name finds nothing");
  flight_free_audio_resource_reference(found);
  flight_free_audio_resource_reference(other);
  flight_free_external_audio_resource_reference_ref(external);
  flight_free_audio_resource_reference(named);
  return ok;
}

static bool check_resolve(void *decode) {
  bool ok = true;
  Fetcher fetcher = {0};
  pthread_mutex_init(&fetcher.lock, NULL);
  ok &= check(flight_create_audio_resource_fetch(NULL, &fetcher, release_fetcher) == NULL &&
                  fetcher.releases == 0,
              "a NULL fetch wraps nothing and releases nothing");
  void *fetch = flight_create_audio_resource_fetch(fetch_audio, &fetcher, release_fetcher);
  void *signal = flight_create_abort_signal();
  void *external = NULL;
  void *reference = create_external_reference("https://example.invalid/tone.wav", &external);

  float samples[] = {0.0f, 0.5f, -0.5f, 0.25f};
  void *channel = flight_create_float32_array_ref(samples, 4);
  const void *channels[] = {channel};
  void *resource = flight_create_audio_resource_from_samples(channels, 1, 8000.0f);

  Completion resolved;
  init_completion(&resolved);
  flight_resolve_audio_resource_reference(reference, decode, fetch, signal, NULL, complete,
                                          &resolved);
  void *pending = take_pending(&fetcher);
  ok &= check(pending != NULL && strcmp(fetcher.uri, "https://example.invalid/tone.wav") == 0,
              "the C fetch is asked for the reference's URI");
  ok &= check(!flight_complete_audio_resource_fetch(pending, NULL) &&
                  !flight_complete_audio_resource_fetch(NULL, resource),
              "a completion needs both itself and a resource");
  ok &= check(flight_complete_audio_resource_fetch(pending, resource),
              "the test settles the completion after the fetch returned");
  ok &= check(wait_for(&resolved) && resolved.value != NULL && resolved.error == NULL,
              "the resolve completes with the fetched resource");
  if (resolved.value != NULL) {
    ok &= check(flight_get_audio_resource_channel_count(resolved.value) == 1 &&
                    flight_get_audio_resource_sample_rate(resolved.value) == 8000.0f,
                "the resolved resource is the one C completed with");
    flight_free_audio_resource_ref(resolved.value);
  }
  void *explanation = flight_explain_audio_resource_reference_resolution(reference);
  ok &= check(flight_get_audio_resource_reference_resolution_explanation_state(explanation) ==
                  flight_get_resource_resolution_state_resolved(),
              "the reference records its resolution");
  flight_free_audio_resource_reference_resolution_explanation(explanation);
  destroy_completion(&resolved);

  Completion failed;
  init_completion(&failed);
  flight_resolve_audio_resource_reference(reference, decode, fetch, signal, NULL, complete, &failed);
  pending = take_pending(&fetcher);
  ok &= check(pending != NULL && flight_fail_audio_resource_fetch(pending) &&
                  !flight_fail_audio_resource_fetch(NULL),
              "the test fails the second fetch");
  ok &= check(wait_for(&failed) && failed.value == NULL, "a failed fetch resolves to nothing");
  flight_free_string(failed.error);
  destroy_completion(&failed);
  ok &= check(flight_reset_failed_audio_resource_reference(reference),
              "the failed reference resets for a retry");

  Completion abandoned;
  init_completion(&abandoned);
  flight_resolve_audio_resource_reference(reference, decode, fetch, signal, NULL, complete,
                                          &abandoned);
  pending = take_pending(&fetcher);
  flight_abandon_audio_resource_fetch(pending);
  flight_abandon_audio_resource_fetch(NULL);
  ok &= check(wait_for(&abandoned) && abandoned.value == NULL && fetcher.calls == 3,
              "an abandoned fetch resolves to nothing");
  flight_free_string(abandoned.error);
  destroy_completion(&abandoned);

  flight_free_audio_resource_fetch(fetch);
  ok &= check(wait_for_releases(&fetcher) == 1, "the fetch context is released once");
  flight_free_audio_resource_ref(resource);
  flight_free_float32_array_ref(channel);
  flight_free_audio_resource_reference(reference);
  flight_free_external_audio_resource_reference_ref(external);
  flight_free_abort_signal(signal);
  pthread_mutex_destroy(&fetcher.lock);
  return ok;
}

int main(void) {
  FlightAudioCodecsHost *host = flight_create_audio_codecs_host(NULL);
  if (!check(host != NULL, "an audio codecs host starts")) {
    return 1;
  }
  bool ok = check_select((void *)flight_get_audio_codecs_host_codec_capability(host));
  ok &= check_find();
  ok &= check_resolve((void *)flight_get_audio_codecs_host_decode_capabilities(host));
  flight_dispose_audio_codecs_host(host);
  if (!ok) {
    return 1;
  }
  printf("flight-ffi audio resources: ok\n");
  return 0;
}
