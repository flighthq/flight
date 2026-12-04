/* Strict-C proof for the generic kind map functions instantiated at the tilemap and tileset format
 * registries: a C program derives new registries from the default ones without touching them,
 * refills a kind list it owns with a registry's keys, and releases every registry it was given. */

#include <stdbool.h>
#include <stddef.h>
#include <stdio.h>

#include "flight_ffi.h"

static int failures = 0;

static void check(bool ok, const char *what) {
  if (!ok) {
    printf("flight-ffi format kind map instantiation: FAILED %s\n", what);
    failures += 1;
  }
}

int main(void) {
  FlightTilemapRegistry *tilemaps = flight_create_default_tilemap_registry();
  check(flight_get_tilemap_format(tilemaps, "tiled.tmj") != NULL, "default tilemaps hold tmj");
  void *kinds = flight_get_tilemap_format_kinds(tilemaps);
  size_t tilemap_count = flight_get_tilemap_format_kinds_result_len(kinds);
  check(tilemap_count >= 2, "default tilemaps hold tmj and tmx");

  void *without = flight_without_tilemap_format_kind_map_entry(tilemaps, "tiled.tmj");
  check(without != NULL && without != tilemaps, "without returns a new registry");
  check(flight_get_tilemap_format(without, "tiled.tmj") == NULL, "without drops the kind");
  check(flight_get_tilemap_format(without, "tiled.tmx") != NULL, "without keeps other kinds");
  check(flight_get_tilemap_format(tilemaps, "tiled.tmj") != NULL, "without leaves its source");
  /* Keys fill a caller-owned text list; a NULL list is refused. */
  void *keys = flight_vec_string_create();
  flight_get_tilemap_format_kind_map_keys(keys, without);
  check(flight_vec_string_len(keys) == tilemap_count - 1, "keys refill the caller's kind list");
  flight_get_tilemap_format_kind_map_keys(NULL, without);

  void *joined = flight_concat_tilemap_format_kind_map(without, tilemaps);
  check(flight_get_tilemap_format(joined, "tiled.tmj") != NULL, "concat restores the overlay kind");
  flight_get_tilemap_format_kind_map_keys(keys, joined);
  check(flight_vec_string_len(keys) == tilemap_count, "concat holds each kind once");
  flight_vec_string_free(keys);
  flight_get_tilemap_format_kinds_result_free(kinds);
  check(flight_without_tilemap_format_kind_map_entry(tilemaps, NULL) == NULL,
        "a NULL kind returns no registry");
  flight_free_tilemap_format_entry_kind_map(joined);
  flight_free_tilemap_format_entry_kind_map(without);

  FlightTilesetRegistry *tilesets = flight_create_default_tileset_registry();
  void *tileset_kinds = flight_get_tileset_format_kinds(tilesets);
  size_t tileset_count = flight_get_tileset_format_kinds_result_len(tileset_kinds);
  void *tileset_without = flight_without_tileset_format_kind_map_entry(tilesets, "tiled.tsx");
  check(flight_get_tileset_format(tileset_without, "tiled.tsx") == NULL, "tileset without drops");
  void *tileset_joined = flight_concat_tileset_format_kind_map(tileset_without, tilesets);
  void *tileset_keys = flight_vec_string_create();
  flight_get_tileset_format_kind_map_keys(tileset_keys, tileset_joined);
  check(flight_vec_string_len(tileset_keys) == tileset_count,
        "tileset concat holds each kind once");
  flight_vec_string_free(tileset_keys);
  flight_get_tileset_format_kinds_result_free(tileset_kinds);
  flight_free_tileset_format_entry_kind_map(tileset_joined);
  flight_free_tileset_format_entry_kind_map(tileset_without);
  flight_free_tileset_format_entry_kind_map(tilesets);
  flight_free_tilemap_format_entry_kind_map(tilemaps);

  if (failures != 0) {
    return 1;
  }
  printf("flight-ffi format kind map instantiation: ok\n");
  return 0;
}
