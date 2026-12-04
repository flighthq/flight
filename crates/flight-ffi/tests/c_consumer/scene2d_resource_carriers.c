/* Strict-C proof of retained importer callbacks, deferred URL fetch and mutable resources output. */

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "flight_ffi.h"

typedef struct CallbackContext {
  int calls;
  int releases;
} CallbackContext;

typedef struct FetchContext {
  void *completion;
  int calls;
  int releases;
  int signal_was_present;
  int url_was_expected;
} FetchContext;

typedef struct LoadCompletion {
  int calls;
  void *document;
  char *error;
} LoadCompletion;

static int check(int ok, const char *what) {
  if (!ok) {
    printf("flight-ffi scene2d resource carriers: FAILED %s\n", what);
  }
  return ok;
}

static bool match_document(void *opaque, void *bytes, size_t length,
                           void *import_context) {
  (void)import_context;
  CallbackContext *context = opaque;
  context->calls += 1;
  return length == 5 && memcmp(bytes, "scene", 5) == 0;
}

static void *import_document(void *opaque, void *bytes, size_t length,
                             void *import_context) {
  (void)import_context;
  CallbackContext *context = opaque;
  context->calls += 1;
  if (length != 5 || memcmp(bytes, "scene", 5) != 0) {
    return NULL;
  }
  return flight_create_scene2d_document();
}

static void release_callback(void *opaque) {
  CallbackContext *context = opaque;
  context->releases += 1;
}

static void fetch_document(void *opaque, void *url, size_t length, void *signal,
                           void *progress, void *completion) {
  (void)progress;
  FetchContext *context = opaque;
  context->calls += 1;
  context->completion = completion;
  context->signal_was_present = signal != NULL;
  context->url_was_expected =
      length == 12 && memcmp(url, "scene.flight", 12) == 0;
}

static void release_fetch(void *opaque) {
  FetchContext *context = opaque;
  context->releases += 1;
}

static void complete_load(void *opaque, void *document, char *error) {
  LoadCompletion *completion = opaque;
  completion->calls += 1;
  completion->document = document;
  completion->error = error;
}

int main(void) {
  int ok = 1;
  CallbackContext matcher = {0};
  CallbackContext importer = {0};
  FetchContext fetch = {0};
  LoadCompletion load = {0};

  void *registry = flight_create_scene2d_document_importer_registry();
  void *guard = flight_create_scene2d_resource_failure_guard_state();
  flight_register_scene2d_document_importer(
      registry, "test", match_document, &matcher, release_callback,
      import_document, &importer, release_callback);
  void *fetcher = flight_create_scene2d_document_fetcher(
      fetch_document, &fetch, release_fetch);
  ok &= check(registry != NULL && guard != NULL && fetcher != NULL,
              "create callback carriers");

  flight_load_scene2d_document_from_url("scene.flight", registry, fetcher, NULL,
                                        guard, complete_load, &load);
  ok &= check(fetch.calls == 1 && fetch.url_was_expected &&
                  fetch.signal_was_present,
              "fetch receives borrowed URL and signal");
  ok &= check(load.calls == 0 && fetch.completion != NULL,
              "load stays pending before completion");

  const uint8_t source[] = {'s', 'c', 'e', 'n', 'e'};
  ok &= check(flight_complete_scene2d_document_fetch(
                  fetch.completion, (void *)source, sizeof source),
              "settle deferred fetch");
  fetch.completion = NULL;
  ok &= check(load.calls == 1 && load.document != NULL && load.error == NULL,
              "load completes with a document");
  ok &= check(matcher.calls == 1 && importer.calls == 1,
              "registered callbacks import fetched bytes");

  void *resources = flight_create_scene2d_resources_output();
  ok &= check(resources != NULL, "create mutable resources output");
  flight_resolve_scene2d_resources(resources, load.document, NULL, guard);

  flight_free_scene2_dresources(resources);
  flight_free_scene2_ddocument_ref(load.document);
  flight_free_scene2_ddocument_fetcher(fetcher);
  flight_free_scene2_ddocument_importer_registry(registry);
  flight_free_scene2_dresource_failure_guard_state_ref(guard);
  ok &= check(fetch.releases == 1 && matcher.releases == 1 &&
                  importer.releases == 1,
              "retained contexts release exactly once");

  if (!ok) {
    return 1;
  }
  printf("flight-ffi scene2d resource carriers: ok\n");
  return 0;
}
