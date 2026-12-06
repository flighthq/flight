/* Strict-C proof of retained importer callbacks, deferred URL fetch and mutable resources output. */

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "flight_ffi.h"

typedef struct CallbackContext {
  int calls;
  int releases;
} CallbackContext;

typedef struct FetchContext {
  int calls;
  int completion_succeeded;
  int releases;
  int signal_was_present;
  int url_was_expected;
  const char *expected_url;
  const uint8_t *fixture;
  size_t fixture_length;
} FetchContext;

typedef struct ResolverContext {
  int calls;
  int releases;
  int saw_expected_slot;
  FlightNode *content;
} ResolverContext;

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

static uint8_t *read_file(const char *path, size_t *length) {
  FILE *file = fopen(path, "rb");
  if (file == NULL || fseek(file, 0, SEEK_END) != 0) {
    if (file != NULL) {
      fclose(file);
    }
    return NULL;
  }
  long size = ftell(file);
  if (size < 0 || fseek(file, 0, SEEK_SET) != 0) {
    fclose(file);
    return NULL;
  }
  uint8_t *bytes = malloc((size_t)size);
  if (size != 0 && bytes == NULL) {
    fclose(file);
    return NULL;
  }
  size_t read = fread(bytes, 1, (size_t)size, file);
  fclose(file);
  if (read != (size_t)size) {
    free(bytes);
    return NULL;
  }
  *length = read;
  return bytes;
}

static bool is_fixture(const void *bytes, size_t length) {
  static const char magic[] = "FLIGHT-SCENE2D-1\n";
  return length >= sizeof magic - 1 &&
         memcmp(bytes, magic, sizeof magic - 1) == 0;
}

static bool match_document(void *opaque, void *bytes, size_t length,
                           void *import_context) {
  (void)import_context;
  CallbackContext *context = opaque;
  context->calls += 1;
  return is_fixture(bytes, length);
}

static void *import_document(void *opaque, void *bytes, size_t length,
                             void *import_context) {
  (void)import_context;
  CallbackContext *context = opaque;
  context->calls += 1;
  if (!is_fixture(bytes, length)) {
    return NULL;
  }
  void *document = flight_create_scene2d_document();
  void *slot = flight_create_scene2d_slot_reference();
  if (document == NULL || slot == NULL ||
      !flight_set_scene2_dslot_reference_name(slot, "hero") ||
      !flight_set_scene2_dslot_reference_required(slot, true) ||
      !flight_add_scene2d_document_slot(document, slot) ||
      !flight_set_scene2_ddocument_source_kind(document, "fixture")) {
    flight_free_scene2_dslot_reference_ref(slot);
    flight_free_scene2_ddocument_ref(document);
    return NULL;
  }
  flight_free_scene2_dslot_reference_ref(slot);
  return document;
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
  context->signal_was_present = signal != NULL;
  context->url_was_expected = strlen(context->expected_url) == length &&
                              memcmp(url, context->expected_url, length) == 0;
  context->completion_succeeded = flight_complete_scene2d_document_fetch(
      completion, (void *)context->fixture, context->fixture_length);
}

static void release_fetch(void *opaque) {
  FetchContext *context = opaque;
  context->releases += 1;
}

static const FlightNode *resolve_slot(void *opaque, void *reference) {
  ResolverContext *context = opaque;
  context->calls += 1;
  char *name = flight_get_scene2_dslot_reference_name(reference);
  context->saw_expected_slot = name != NULL && strcmp(name, "hero") == 0;
  flight_free_string(name);
  return context->content;
}

static void release_resolver(void *opaque) {
  ResolverContext *context = opaque;
  context->releases += 1;
}

static void complete_load(void *opaque, void *document, char *error) {
  LoadCompletion *completion = opaque;
  completion->calls += 1;
  completion->document = document;
  completion->error = error;
}

int main(int argc, char **argv) {
  int ok = 1;
  size_t fixture_length = 0;
  uint8_t *fixture = argc == 2 ? read_file(argv[1], &fixture_length) : NULL;
  ok &= check(fixture != NULL && fixture_length > 0, "read local fixture");
  if (fixture == NULL) {
    return 1;
  }
  CallbackContext matcher = {0};
  CallbackContext importer = {0};
  FetchContext fetch = {0};
  fetch.expected_url = argv[1];
  fetch.fixture = fixture;
  fetch.fixture_length = fixture_length;
  LoadCompletion load = {0};
  ResolverContext resolver = {0};

  void *registry = flight_create_scene2d_document_importer_registry();
  void *guard = flight_create_scene2d_resource_failure_guard_state();
  flight_register_scene2d_document_importer(
      registry, "test", match_document, &matcher, release_callback,
      import_document, &importer, release_callback);
  void *fetcher = flight_create_scene2d_document_fetcher(
      fetch_document, &fetch, release_fetch);
  ok &= check(registry != NULL && guard != NULL && fetcher != NULL,
              "create callback carriers");

  flight_load_scene2d_document_from_url(argv[1], registry, fetcher, NULL,
                                        guard, complete_load, &load);
  ok &= check(fetch.calls == 1 && fetch.url_was_expected &&
                  fetch.signal_was_present && fetch.completion_succeeded,
              "fetch reads the local fixture through the host callback");
  ok &= check(load.calls == 1 && load.document != NULL && load.error == NULL,
              "load completes with a document");
  ok &= check(matcher.calls == 1 && importer.calls == 1,
              "registered callbacks import fetched bytes");

  void *resources = flight_create_scene2d_resources_output();
  resolver.content = flight_create_display_object();
  void *options = flight_create_scene2d_resources_resolver_options(
      resolve_slot, &resolver, release_resolver);
  ok &= check(resources != NULL && resolver.content != NULL && options != NULL,
              "create mutable resource resolver carriers");
  flight_resolve_scene2d_resources(resources, load.document, options, guard);
  ok &= check(resolver.calls == 1 && resolver.saw_expected_slot,
              "resolver receives the imported slot");
  ok &= check(flight_get_scene2_dresources_resolved_len(resources) == 1 &&
                  flight_get_scene2d_resources_unresolved_length(resources) == 0,
              "resource resolution fills the output");

  flight_free_resolve_scene2_dresources_options(options);
  flight_free_scene2_dresources(resources);
  flight_free_scene2_ddocument_ref(load.document);
  flight_free_node(resolver.content);
  flight_free_scene2_ddocument_fetcher(fetcher);
  flight_free_scene2_ddocument_importer_registry(registry);
  flight_free_scene2_dresource_failure_guard_state_ref(guard);
  free(fixture);
  ok &= check(fetch.releases == 1 && matcher.releases == 1 &&
                  importer.releases == 1 && resolver.releases == 1,
              "retained contexts release exactly once");

  if (!ok) {
    return 1;
  }
  printf("flight-ffi scene2d resource carriers: ok\n");
  return 0;
}
