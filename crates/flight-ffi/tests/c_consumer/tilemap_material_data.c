/* The Tilemap.data.material_data accessor pair and applyTilemapImportOptions from C, limited to
 * what C can produce today. The material list crosses as a snapshot: setting copies the caller's
 * list, so later edits to it do not reach the node, and every read returns a new caller-owned list.
 * C has no producer of a material-data entry, so the list holds only empty slots here. Import
 * options are taken by the call whether or not it is refused; C can build only empty options, which
 * leave both format registries as they were. */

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

static size_t material_slots(FlightNode *node) {
  FlightNodeMaterialDataList *list = flight_get_tilemap_material_data(node);
  size_t slots = list == NULL ? SIZE_MAX : flight_get_node_material_data_list_len(list);
  flight_free_node_material_data_list(list);
  return slots;
}

static size_t format_count(FlightTilemapRegistry *registry) {
  void *kinds = flight_get_tilemap_format_kinds(registry);
  size_t count = flight_vec_string_len(kinds);
  flight_vec_string_free(kinds);
  return count;
}

int main(void) {
  FlightNode *tilemap = flight_create_tilemap();
  check(tilemap != NULL, "a tilemap node is created");
  check(flight_get_tilemap_material_data(tilemap) == NULL, "a new tilemap has no material list");

  /* Setting copies the caller's list: two empty slots now, a third added afterwards stays out. */
  FlightNodeMaterialDataList *list = flight_create_node_material_data_list();
  check(flight_push_node_material_data_list(list, NULL) &&
            flight_push_node_material_data_list(list, NULL),
        "empty slots append to the caller's list");
  check(flight_set_tilemap_material_data(tilemap, list), "the tilemap takes the list");
  check(flight_push_node_material_data_list(list, NULL), "the caller's list grows afterwards");
  check(material_slots(tilemap) == 2, "the tilemap keeps the list as it was set");
  FlightNodeMaterialDataList *read = flight_get_tilemap_material_data(tilemap);
  check(read != NULL && read != list && flight_get_node_material_data_list_at(read, 0) == NULL,
        "a read is a new list whose slots are empty");
  flight_free_node_material_data_list(read);
  flight_free_node_material_data_list(list);
  check(material_slots(tilemap) == 2, "the tilemap's list outlives the caller's");

  /* NULL clears the field; a non-tilemap or NULL node is refused. */
  check(flight_set_tilemap_material_data(tilemap, NULL), "a NULL list clears the field");
  check(flight_get_tilemap_material_data(tilemap) == NULL, "a cleared field reads as absent");
  FlightNode *sprite = flight_create_sprite();
  FlightNodeMaterialDataList *empty = flight_create_node_material_data_list();
  check(!flight_set_tilemap_material_data(sprite, empty), "a non-tilemap node is refused");
  check(flight_get_tilemap_material_data(sprite) == NULL, "a non-tilemap node reads as absent");
  check(!flight_set_tilemap_material_data(NULL, empty), "a NULL node is refused");
  flight_free_node_material_data_list(empty);

  /* Import options are taken by the call, refused or not; empty options change no registry. */
  FlightTilemapRegistry *maps = flight_create_default_tilemap_registry();
  FlightTilesetRegistry *tilesets = flight_create_default_tileset_registry();
  size_t formats = format_count(maps);
  check(formats > 0, "the default registry has formats");
  flight_apply_tilemap_import_options(maps, tilesets, flight_create_tilemap_import_options());
  check(format_count(maps) == formats, "empty import options leave the formats as they were");
  flight_apply_tilemap_import_options(NULL, tilesets, flight_create_tilemap_import_options());
  flight_apply_tilemap_import_options(maps, NULL, flight_create_tilemap_import_options());
  flight_apply_tilemap_import_options(maps, tilesets, NULL);
  check(format_count(maps) == formats, "refused applications change nothing");

  flight_free_tileset_format_entry_kind_map(tilesets);
  flight_free_tilemap_format_entry_kind_map(maps);
  flight_free_node(sprite);
  flight_free_node(tilemap);
  if (failures != 0) {
    return 1;
  }
  printf("flight-ffi tilemap material data: ok\n");
  return 0;
}
