/* Strict C exercises the complete typed texture-atlas document lifecycle. The default document
 * values are legitimate empty array/hash documents, enum construction copies them, and both
 * parsers keep the atlas usable after the source values and documents are released. */

#include <stdio.h>

#include "flight_ffi.h"

static int check(int ok, const char *what) {
  if (!ok) {
    printf("flight-ffi texture-atlas typed documents: FAILED %s\n", what);
  }
  return ok;
}

int main(void) {
  int ok = 1;
  void *atlas = flight_create_texture_atlas();
  ok &= check(atlas != NULL, "atlas");

  void *aseprite_array_value = flight_create_texture_atlas_aseprite_array_document_value();
  void *aseprite_array =
      flight_create_texture_atlas_aseprite_document_from_array(aseprite_array_value);
  flight_free_texture_atlas_aseprite_array_document_value(aseprite_array_value);
  ok &= check(aseprite_array != NULL, "Aseprite array document");
  flight_parse_texture_atlas_aseprite_document(atlas, aseprite_array);
  flight_free_texture_atlas_aseprite_document(aseprite_array);
  ok &= check(flight_get_texture_atlas_region_count(atlas) == 0 &&
                  flight_get_texture_atlas_scale(atlas) == 1.0f,
              "Aseprite array parse");

  void *aseprite_hash_value = flight_create_texture_atlas_aseprite_hash_document_value();
  void *aseprite_hash = flight_create_texture_atlas_aseprite_document_from_hash(aseprite_hash_value);
  flight_free_texture_atlas_aseprite_hash_document_value(aseprite_hash_value);
  ok &= check(aseprite_hash != NULL, "Aseprite hash document");
  flight_parse_texture_atlas_aseprite_document(atlas, aseprite_hash);
  flight_free_texture_atlas_aseprite_document(aseprite_hash);
  ok &= check(flight_get_texture_atlas_region_count(atlas) == 0,
              "Aseprite hash parse");

  void *packer_array_value = flight_create_texture_packer_atlas_array_document_value();
  void *packer_array = flight_create_texture_packer_atlas_document_from_array(packer_array_value);
  flight_free_texture_packer_atlas_array_document_value(packer_array_value);
  ok &= check(packer_array != NULL, "TexturePacker array document");
  flight_parse_texture_packer_atlas_document(atlas, packer_array, NULL);
  flight_free_texture_packer_atlas_document(packer_array);
  ok &= check(flight_get_texture_atlas_region_count(atlas) == 0 &&
                  flight_get_texture_atlas_scale(atlas) == 1.0f,
              "TexturePacker array parse");

  void *packer_hash_value = flight_create_texture_packer_atlas_hash_document_value();
  void *packer_hash = flight_create_texture_packer_atlas_document_from_hash(packer_hash_value);
  flight_free_texture_packer_atlas_hash_document_value(packer_hash_value);
  ok &= check(packer_hash != NULL, "TexturePacker hash document");
  flight_parse_texture_packer_atlas_document(atlas, packer_hash, NULL);
  flight_free_texture_packer_atlas_document(packer_hash);
  ok &= check(flight_get_texture_atlas_region_count(atlas) == 0,
              "TexturePacker hash parse");

  flight_free_texture_atlas_ref(atlas);
  if (ok) {
    printf("flight-ffi texture-atlas typed documents: ok\n");
  }
  return ok ? 0 : 1;
}
