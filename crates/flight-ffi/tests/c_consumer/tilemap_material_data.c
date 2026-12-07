/* applyTilemapImportOptions and the Tilemap and QuadBatch material_data fields from C.
 *
 * Import: a registry without the TMJ format cannot import a TMJ map. Import options that carry a
 * copy of the built-in TMJ descriptor (and the TSJ tileset descriptor) register it, after which the
 * same text imports into a map with its authored size. Options are taken by the call whether or not
 * it is refused.
 *
 * Materials: an authored ColorScaleBias moves into a shared material-data handle, and the material
 * list a tilemap or quad batch holds is a snapshot of the caller's list whose entries share that
 * handle. A checked typed read returns the authored values from either node, after the caller's
 * handle and list are gone, and an entry read from a node outlives the node. NULL clears the field,
 * and a node of another kind is refused. */

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>

#include "flight_ffi.h"

static int failures = 0;

static void check(bool ok, const char *what) {
  if (!ok) {
    printf("flight-ffi tilemap material data: FAILED %s\n", what);
    failures += 1;
  }
}

static const char TMJ_MAP[] =
    "{\"type\":\"map\",\"orientation\":\"orthogonal\",\"width\":3,\"height\":2,"
    "\"tilewidth\":16,\"tileheight\":16,\"layers\":[],\"tilesets\":[]}";

static bool imports(FlightTilemapRegistry *maps, FlightTilesetRegistry *tilesets) {
  void *map = flight_parse_tilemap(maps, tilesets, TMJ_MAP, NULL, NULL, NULL);
  bool ok = map != NULL && flight_get_tiled_map_width(map) == 3 &&
            flight_get_tiled_map_height(map) == 2;
  flight_free_tiled_map(map);
  return ok;
}

/* The authored values of the ColorScaleBias at index of a node's material list, or false. */
static bool entry_is_authored(FlightNodeMaterialDataList *list, size_t index) {
  void *entry = flight_get_node_material_data_list_at(list, index);
  void *values = flight_get_material_data_color_scale_bias(entry);
  bool ok = values != NULL && flight_get_color_scale_bias_red_scale(values) == 0.5f &&
            flight_get_color_scale_bias_alpha_scale(values) == 0.75f &&
            flight_get_color_scale_bias_blue_bias(values) == 0.25f;
  flight_free_color_scale_bias(values);
  flight_free_material_data_ref(entry);
  return ok;
}

static void import_options(void) {
  FlightTilemapRegistry *defaults = flight_create_default_tilemap_registry();
  FlightTilesetRegistry *default_tilesets = flight_create_default_tileset_registry();
  FlightTilemapRegistry *maps = flight_without_tilemap_format_kind_map_entry(defaults, "tiled.tmj");
  FlightTilesetRegistry *tilesets =
      flight_without_tileset_format_kind_map_entry(default_tilesets, "tiled.tsj");
  check(imports(defaults, default_tilesets), "the default registry imports the TMJ map");
  check(!imports(maps, tilesets), "a registry without TMJ cannot import it");
  check(flight_get_tileset_format(tilesets, "tiled.tsj") == NULL, "the tileset registry lacks TSJ");

  void *options = flight_create_tilemap_import_options();
  void *tmj = flight_tiled_tmj_tilemap_format();
  void *tsj = flight_tiled_tsj_tileset_format();
  check(flight_push_tilemap_import_options_tilemap_format(options, tmj) &&
            flight_push_tilemap_import_options_tileset_format(options, tsj),
        "copies of the descriptors join the options");
  flight_free_tilemap_format_descriptor(tmj);
  flight_free_tileset_format_descriptor(tsj);
  check(flight_get_tilemap_import_options_map_formats_len(options) == 1 &&
            flight_get_tilemap_import_options_tileset_formats_len(options) == 1,
        "the options hold their own descriptor copies");
  check(!flight_push_tilemap_import_options_tilemap_format(options, NULL) &&
            !flight_push_tilemap_import_options_tilemap_format(NULL, defaults),
        "a NULL descriptor or options is refused");
  flight_apply_tilemap_import_options(maps, tilesets, options);
  check(imports(maps, tilesets), "the registered options import the TMJ map");
  check(flight_get_tileset_format(tilesets, "tiled.tsj") != NULL,
        "the registered options add the TSJ tileset format");

  /* Options are taken whether or not the call is refused. */
  flight_apply_tilemap_import_options(NULL, tilesets, flight_create_tilemap_import_options());
  flight_apply_tilemap_import_options(maps, NULL, flight_create_tilemap_import_options());
  flight_apply_tilemap_import_options(maps, tilesets, NULL);
  check(imports(maps, tilesets), "refused applications change nothing");

  flight_free_tileset_format_entry_kind_map(tilesets);
  flight_free_tilemap_format_entry_kind_map(maps);
  flight_free_tileset_format_entry_kind_map(default_tilesets);
  flight_free_tilemap_format_entry_kind_map(defaults);
}

static void material_data(void) {
  void *authored = flight_create_color_scale_bias();
  flight_set_color_scale_bias_red_scale(authored, 0.5f);
  flight_set_color_scale_bias_alpha_scale(authored, 0.75f);
  flight_set_color_scale_bias_blue_bias(authored, 0.25f);
  void *material = flight_color_scale_bias_into_material_data_ref(authored);
  check(material != NULL, "an authored ColorScaleBias becomes a material-data handle");
  check(flight_color_scale_bias_into_material_data_ref(NULL) == NULL, "NULL makes no handle");
  check(flight_get_material_data_color_scale_bias(NULL) == NULL, "a NULL handle reads nothing");

  FlightNodeMaterialDataList *list = flight_create_node_material_data_list();
  check(flight_push_node_material_data_list(list, material) &&
            flight_push_node_material_data_list(list, NULL),
        "the list holds the material and an empty slot");
  FlightNode *tilemap = flight_create_tilemap();
  FlightNode *quads = flight_create_quad_batch();
  check(flight_set_tilemap_material_data(tilemap, list), "the tilemap takes the list");
  check(flight_set_quad_batch_material_data(quads, list), "the quad batch takes the list");
  check(!flight_set_quad_batch_material_data(tilemap, list) &&
            !flight_set_tilemap_material_data(quads, list),
        "a node of the other kind is refused");
  check(flight_get_quad_batch_material_data(tilemap) == NULL &&
            flight_get_tilemap_material_data(quads) == NULL,
        "a node of the other kind reads as absent");
  check(flight_push_node_material_data_list(list, NULL), "the caller's list grows afterwards");
  flight_free_node_material_data_list(list);
  flight_free_material_data_ref(material);

  /* The nodes keep their snapshots and the shared entry after the caller's list and handle go. */
  FlightNodeMaterialDataList *tile_entries = flight_get_tilemap_material_data(tilemap);
  FlightNodeMaterialDataList *quad_entries = flight_get_quad_batch_material_data(quads);
  check(flight_get_node_material_data_list_len(tile_entries) == 2 &&
            flight_get_node_material_data_list_len(quad_entries) == 2,
        "each node keeps the list as it was set");
  check(entry_is_authored(tile_entries, 0), "the tilemap entry reads the authored values");
  check(entry_is_authored(quad_entries, 0), "the quad batch entry reads the authored values");
  check(flight_get_node_material_data_list_at(tile_entries, 1) == NULL &&
            flight_get_node_material_data_list_at(tile_entries, 2) == NULL,
        "an empty slot and an index past the end read as NULL");

  /* An entry taken from a node outlives the node. */
  void *kept = flight_get_node_material_data_list_at(tile_entries, 0);
  flight_free_node_material_data_list(tile_entries);
  flight_free_node_material_data_list(quad_entries);
  flight_free_node(tilemap);
  void *values = flight_get_material_data_color_scale_bias(kept);
  check(values != NULL && flight_get_color_scale_bias_red_scale(values) == 0.5f,
        "an entry read from a node outlives the node");
  flight_free_color_scale_bias(values);
  flight_free_material_data_ref(kept);

  check(flight_set_quad_batch_material_data(quads, NULL), "a NULL list clears the field");
  check(flight_get_quad_batch_material_data(quads) == NULL, "a cleared field reads as absent");
  check(!flight_set_quad_batch_material_data(NULL, NULL), "a NULL node is refused");
  flight_free_node(quads);
}

int main(void) {
  import_options();
  material_data();
  if (failures != 0) {
    return 1;
  }
  printf("flight-ffi tilemap material data: ok\n");
  return 0;
}
