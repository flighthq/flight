/* Strict C asset manifest registration on the SDL service host, which lends the spawn and timer
 * capabilities an asset library needs. A manifest is an array of descriptor handles the caller
 * keeps and frees. Registering it stores a copy of each descriptor, a later descriptor in the
 * same manifest replaces an earlier one with its id, and registering again moves a replaced
 * descriptor between groups. An empty manifest registers nothing. */

#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "flight_ffi.h"

#define CHECK(condition)                                                                        \
  do {                                                                                          \
    if (!(condition)) {                                                                         \
      fprintf(stderr, "check failed at line %d: %s\n", __LINE__, #condition);                    \
      return 1;                                                                                 \
    }                                                                                           \
  } while (0)

/* AssetLoadStatus discriminants, in declaration order. */
enum { FREED, LOADING, MISSING_DESCRIPTOR, MISSING_LOADER, NEVER_ACQUIRED, RESIDENT };

static uint32_t status_of(void *library, const char *id) {
  void *explanation = flight_explain_asset_load(library, id);
  uint32_t status = flight_get_asset_load_explanation_status(explanation);
  flight_free_asset_load_explanation(explanation);
  return status;
}

static bool list_contains(void *list, const char *id) {
  bool found = false;
  for (size_t i = 0; i < flight_vec_string_len(list); i++) {
    char *text = flight_vec_string_get(list, i);
    found = found || (text != NULL && strcmp(text, id) == 0);
    flight_free_string(text);
  }
  return found;
}

/* Whether the named group holds exactly `count` ids, including `id` when it is not NULL. */
static bool group_is(void *library, const char *group, size_t count, const char *id) {
  void *ids = flight_vec_string_create();
  flight_get_asset_group_ids(ids, library, group);
  bool matches = flight_vec_string_len(ids) == count && (id == NULL || list_contains(ids, id));
  flight_vec_string_free(ids);
  return matches;
}

static void *grouped(const char *id, const char *url, const char *group) {
  const char *groups[] = {group};
  return flight_create_grouped_asset_descriptor(id, url, "bytes", groups, 1);
}

int main(int argc, char **argv) {
  CHECK(argc == 2);
  FlightSdlServiceHost *host = flight_create_sdl_service_host(argv[1], "strict-c-manifest");
  CHECK(host != NULL);
  void *spawn = flight_get_sdl_service_host_spawn(host);
  void *timer = (void *)flight_get_sdl_service_host_timer(host);
  CHECK(spawn != NULL && timer != NULL);
  void *context = flight_create_resource_loader_context(spawn, timer);
  CHECK(context != NULL);
  void *library = flight_create_asset_library(context);
  CHECK(library != NULL);
  flight_free_resource_loader_context(context);

  flight_register_asset_manifest(library, NULL, 0);
  CHECK(status_of(library, "hero") == MISSING_DESCRIPTOR);

  /* The second hero shares the first one's id, so it replaces it within the one manifest. */
  void *first_hero = grouped("hero", "hero-a.bin", "level-1");
  void *map = grouped("map", "map.bin", "level-2");
  void *second_hero = grouped("hero", "hero-b.bin", "level-2");
  const void *manifest[] = {first_hero, map, second_hero};
  flight_register_asset_manifest(library, manifest, 3);
  CHECK(status_of(library, "hero") == MISSING_LOADER);
  CHECK(status_of(library, "map") == MISSING_LOADER);
  CHECK(group_is(library, "level-1", 0, NULL));
  CHECK(group_is(library, "level-2", 2, "hero") && group_is(library, "level-2", 2, "map"));

  /* The library stores copies: renaming or freeing the caller's handles changes nothing. */
  CHECK(flight_set_asset_descriptor_id(map, "renamed"));
  flight_free_asset_descriptor_ref(first_hero);
  flight_free_asset_descriptor_ref(map);
  flight_free_asset_descriptor_ref(second_hero);
  CHECK(status_of(library, "map") == MISSING_LOADER);
  CHECK(status_of(library, "renamed") == MISSING_DESCRIPTOR);
  CHECK(group_is(library, "level-2", 2, "map"));

  /* Registering again replaces the unacquired hero and moves it to its new group. */
  void *moved_hero = grouped("hero", "hero-c.bin", "level-1");
  const void *update[] = {moved_hero};
  flight_register_asset_manifest(library, update, 1);
  flight_free_asset_descriptor_ref(moved_hero);
  CHECK(group_is(library, "level-1", 1, "hero"));
  CHECK(group_is(library, "level-2", 1, "map"));
  CHECK(status_of(library, "hero") == MISSING_LOADER);

  void *ids = flight_vec_string_create();
  flight_get_asset_ids(ids, library);
  CHECK(flight_vec_string_len(ids) == 0);
  flight_vec_string_free(ids);

  flight_dispose_asset_library(library);
  flight_free_asset_library_ref(library);
  CHECK(flight_destroy_sdl_service_host(host));
  printf("flight-ffi SDL asset manifest: ok\n");
  return 0;
}
