/* Native URL font loads from strict C: a net host's font URL fetch capability beside the text
 * host's byte-only loader. argv[1] is the base URL of a loopback server that serves a generated
 * font at /font.ttf, a body that is not a font at /bytes, and 404 elsewhere; argv[2] is the glyph
 * count the Rust API shapes "AAA" to in that font. A single URL and an owned FontUrl list whose
 * first two sources fail (a 404 fetch, then a body that fails to load) both attach a face that is
 * registered under the resource family and shapes. A list that never loads rejects without
 * registering, a NULL fetch keeps the loader's own URL rejection, a NULL loader is refused, and a
 * destroyed net host's capability rejects. Every handle is released exactly once. */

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

/* One pending load: the completion may run on the net host's worker thread. */
typedef struct Completion {
  pthread_mutex_t lock;
  pthread_cond_t settled;
  int calls;
  void *value;
  bool rejected;
} Completion;

static void init_completion(Completion *completion) {
  pthread_mutex_init(&completion->lock, NULL);
  pthread_cond_init(&completion->settled, NULL);
  completion->calls = 0;
  completion->value = NULL;
  completion->rejected = false;
}

static void destroy_completion(Completion *completion) {
  pthread_cond_destroy(&completion->settled);
  pthread_mutex_destroy(&completion->lock);
}

static void font_resource_loaded(void *ctx, void *value, char *error) {
  Completion *completion = ctx;
  pthread_mutex_lock(&completion->lock);
  completion->calls += 1;
  completion->value = value;
  completion->rejected = error != NULL;
  flight_free_string(error);
  pthread_cond_signal(&completion->settled);
  pthread_mutex_unlock(&completion->lock);
}

/* Waits up to 30 seconds; returns whether the load settled exactly once. */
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

static char *join_url(const char *base, const char *path) {
  size_t length = strlen(base) + strlen(path) + 1;
  char *url = malloc(length);
  if (url != NULL) {
    snprintf(url, length, "%s%s", base, path);
  }
  return url;
}

/* A caller-owned FontUrl list holding base + each path, in order. */
static void *create_sources(const char *base, const char *const *paths, size_t count) {
  void *list = flight_create_font_url_list();
  for (size_t index = 0; list != NULL && index < count; index += 1) {
    char *url = join_url(base, paths[index]);
    void *source = flight_create_font_url();
    bool pushed = url != NULL && source != NULL && flight_set_font_url_url(source, url) &&
                  flight_push_font_url_list(list, source);
    flight_free_font_url(source);
    free(url);
    if (!pushed) {
      flight_free_font_url_list(list);
      return NULL;
    }
  }
  return list;
}

static Completion load_sources(void *loader, void *fetch, void *resource, void *list) {
  Completion loaded;
  init_completion(&loaded);
  flight_load_font_resource_from_urls_with_fetch(loader, fetch, resource,
                                                 flight_get_font_url_list_data(list),
                                                 flight_get_font_url_list_length(list),
                                                 font_resource_loaded, &loaded);
  if (!wait_for(&loaded)) {
    loaded.calls = -1;
  }
  return loaded;
}

static size_t shape_glyphs(void *shaper, const char *family) {
  void *format = flight_create_text_format();
  if (format == NULL || !flight_set_text_format_font(format, family) ||
      !flight_set_text_format_size(format, 20.0f)) {
    flight_free_text_format_ref(format);
    return 0;
  }
  void *run = flight_shape_text_run(shaper, "AAA", format, NULL);
  size_t glyphs = run == NULL ? 0 : flight_get_shaped_run_glyph_count(run);
  flight_free_shaped_run_ref(run);
  flight_free_text_format_ref(format);
  return glyphs;
}

/* The resource family's registered face, found by name into a second resource. */
static bool has_registered_face(void *loader, const char *family) {
  void *named = flight_create_font_resource();
  if (named == NULL || !flight_set_font_resource_family(named, family)) {
    flight_free_font_resource(named);
    return false;
  }
  Completion found;
  init_completion(&found);
  flight_load_font_resource_from_name(loader, named, font_resource_loaded, &found);
  bool settled = wait_for(&found) && found.value == named && !found.rejected;
  destroy_completion(&found);
  bool loaded = settled && flight_is_font_loaded(loader, family, NULL);
  flight_free_font_resource(named);
  return loaded;
}

static int check_url_fetch(const char *base, size_t expected_glyphs) {
  FlightTextHost *text_host = flight_create_text_host(NULL);
  CHECK(text_host != NULL);
  void *loader = (void *)flight_get_text_host_font_capabilities(text_host);
  void *shaper = (void *)flight_get_text_host_shaper_capabilities(text_host);
  CHECK(loader != NULL && shaper != NULL);
  FlightNetHost *net_host = flight_create_net_host(NULL);
  CHECK(net_host != NULL);
  void *fetch = flight_create_net_host_font_url_fetch_capability(net_host);
  CHECK(fetch != NULL);
  CHECK(flight_create_net_host_font_url_fetch_capability(NULL) == NULL);

  /* One URL, fetched and loaded as bytes. */
  void *resource = flight_create_font_resource();
  CHECK(resource != NULL && flight_set_font_resource_family(resource, "FromUrl"));
  char *url = join_url(base, "/font.ttf");
  CHECK(url != NULL);
  Completion loaded;
  init_completion(&loaded);
  flight_load_font_resource_from_url_with_fetch(loader, fetch, resource, url, font_resource_loaded,
                                                &loaded);
  CHECK(wait_for(&loaded) && loaded.value == resource && !loaded.rejected);
  destroy_completion(&loaded);
  CHECK(has_registered_face(loader, "FromUrl"));
  CHECK(shape_glyphs(shaper, "FromUrl") == expected_glyphs);

  /* Without a fetch the byte-only loader keeps its own URL rejection. */
  CHECK(flight_set_font_resource_family(resource, "NativeUrl"));
  init_completion(&loaded);
  flight_load_font_resource_from_url_with_fetch(loader, NULL, resource, url, font_resource_loaded,
                                                &loaded);
  CHECK(wait_for(&loaded) && loaded.value == resource && loaded.rejected);
  destroy_completion(&loaded);
  CHECK(!flight_is_font_loaded(loader, "NativeUrl", NULL));

  /* A NULL loader is refused before anything starts. */
  init_completion(&loaded);
  flight_load_font_resource_from_url_with_fetch(NULL, fetch, resource, url, font_resource_loaded,
                                                &loaded);
  CHECK(wait_for(&loaded) && loaded.value == NULL && loaded.rejected);
  destroy_completion(&loaded);
  free(url);

  /* An ordered list: a 404, then a body that is not a font, then the font. */
  const char *const fallback_paths[] = {"/missing.woff2", "/bytes", "/font.ttf", "/unused.ttf"};
  void *fallback = create_sources(base, fallback_paths, 4);
  CHECK(fallback != NULL && flight_get_font_url_list_length(fallback) == 4);
  CHECK(flight_set_font_resource_family(resource, "FromUrls"));
  Completion listed = load_sources(loader, fetch, resource, fallback);
  CHECK(listed.calls == 1 && listed.value == resource && !listed.rejected);
  destroy_completion(&listed);
  CHECK(has_registered_face(loader, "FromUrls"));
  CHECK(shape_glyphs(shaper, "FromUrls") == expected_glyphs);

  /* A list whose every source fails rejects and registers nothing. */
  const char *const failing_paths[] = {"/missing.woff2", "/bytes"};
  void *failing = create_sources(base, failing_paths, 2);
  CHECK(failing != NULL);
  CHECK(flight_set_font_resource_family(resource, "NeverLoaded"));
  listed = load_sources(loader, fetch, resource, failing);
  CHECK(listed.calls == 1 && listed.value == resource && listed.rejected);
  destroy_completion(&listed);
  CHECK(!flight_is_font_loaded(loader, "NeverLoaded", NULL));

  /* After the net host is destroyed its capability rejects every source. */
  flight_destroy_net_host(net_host);
  CHECK(flight_create_net_host_font_url_fetch_capability(net_host) == NULL);
  CHECK(flight_set_font_resource_family(resource, "AfterDestroy"));
  listed = load_sources(loader, fetch, resource, fallback);
  CHECK(listed.calls == 1 && listed.value == resource && listed.rejected);
  destroy_completion(&listed);
  CHECK(!flight_is_font_loaded(loader, "AfterDestroy", NULL));

  flight_free_font_url_list(failing);
  flight_free_font_url_list(fallback);
  flight_free_font_resource(resource);
  flight_free_net_host_font_url_fetch_capability(fetch);
  flight_free_net_host_font_url_fetch_capability(NULL);
  flight_dispose_text_host(text_host);
  return 0;
}

int main(int argc, char **argv) {
  if (argc != 3) {
    fprintf(stderr, "usage: font_url_fetch <base-url> <glyphs>\n");
    return 2;
  }
  size_t expected_glyphs = (size_t)strtoul(argv[2], NULL, 10);
  if (check_url_fetch(argv[1], expected_glyphs) != 0) {
    return 1;
  }
  puts("flight-ffi font URL fetch: ok");
  return 0;
}
