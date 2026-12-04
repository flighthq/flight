#include "flight_ffi.h"

/* The tilemap and tileset format registries are distinct opaque C types: neither is accepted where
 * the other is expected. */

void tilemap_lookup_refuses_a_tileset_registry(FlightTilesetRegistry *tilesets) {
  (void)flight_get_tilemap_format(tilesets, "tiled.tmx");
}

void tileset_lookup_refuses_a_tilemap_registry(FlightTilemapRegistry *tilemaps) {
  (void)flight_get_tileset_format(tilemaps, "tiled.tsx");
}

void tilemap_free_refuses_a_tileset_registry(FlightTilesetRegistry *tilesets) {
  flight_free_tilemap_format_entry_kind_map(tilesets);
}
