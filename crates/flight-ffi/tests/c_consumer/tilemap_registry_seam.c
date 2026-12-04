/* Strict C use of the tilemap and tileset format registries through their state seams. Each is a
 * caller-owned kind map seeded with the built-in Tiled formats; detection reads both, lookups take
 * the kind as C text, and an unregistered or unknown kind is absent. */

#include <stdbool.h>
#include <stdio.h>
#include <string.h>

#include "flight_ffi.h"

static int check(int ok, const char *what) {
  if (!ok) {
    printf("flight-ffi tilemap registry seam: FAILED %s\n", what);
  }
  return ok;
}

static bool detects(FlightTilemapRegistry *maps, FlightTilesetRegistry *sets, const char *text, const char *kind) {
  char *found = flight_detect_tilemap_format(maps, sets, text);
  bool ok = found != NULL && strcmp(found, kind) == 0;
  flight_free_string(found);
  return ok;
}

int main(void) {
  int ok = 1;
  FlightTilemapRegistry *maps = flight_create_default_tilemap_registry();
  FlightTilesetRegistry *sets = flight_create_default_tileset_registry();

  ok &= check(flight_get_tilemap_format(maps, "tiled.tmx") != NULL &&
                  flight_get_tilemap_format(maps, "tiled.tmj") != NULL,
              "built-in map formats are registered");
  ok &= check(flight_get_tileset_format(sets, "tiled.tsx") != NULL &&
                  flight_get_tileset_format(sets, "tiled.tsj") != NULL,
              "built-in tileset formats are registered");
  ok &= check(flight_get_tilemap_format(maps, "nope") == NULL &&
                  flight_get_tilemap_format(maps, NULL) == NULL &&
                  flight_get_tilemap_format(maps, "\xff") == NULL,
              "unknown, NULL and invalid UTF-8 kinds are absent");

  ok &= check(detects(maps, sets, "<?xml version=\"1.0\"?><map version=\"1.10\"></map>", "tiled.tmx"),
              "a TMX map is detected");
  ok &= check(detects(maps, sets, "<tileset name=\"t\"></tileset>", "tiled.tsx"),
              "a TSX tileset is detected through the tileset registry");
  ok &= check(flight_detect_tilemap_format(maps, sets, "plain text") == NULL, "no format");

  void *kinds = flight_get_tilemap_format_kinds(maps);
  ok &= check(flight_get_tilemap_format_kinds_result_len(kinds) == 2, "two map kinds");
  flight_get_tilemap_format_kinds_result_free(kinds);

  flight_unregister_tilemap_format(maps, "tiled.tmx");
  ok &= check(flight_get_tilemap_format(maps, "tiled.tmx") == NULL &&
                  flight_get_tilemap_format(maps, "tiled.tmj") != NULL,
              "unregister removes only its kind");
  ok &= check(flight_detect_tilemap_format(
                  maps, sets, "<?xml version=\"1.0\"?><map version=\"1.10\"></map>") == NULL,
              "an unregistered format is no longer detected");

  /* Import options are consumed by the apply call; empty options leave both registries as they were. */
  void *options = flight_create_tilemap_import_options();
  ok &= check(options != NULL, "build empty import options");
  flight_apply_tilemap_import_options(maps, sets, options);
  ok &= check(flight_get_tilemap_format(maps, "tiled.tmj") != NULL &&
                  flight_get_tileset_format(sets, "tiled.tsx") != NULL,
              "empty import options change no registry");

  flight_free_tileset_format_entry_kind_map(sets);
  flight_free_tilemap_format_entry_kind_map(maps);

  if (ok) {
    printf("flight-ffi tilemap registry seam: ok\n");
  }
  return ok ? 0 : 1;
}
