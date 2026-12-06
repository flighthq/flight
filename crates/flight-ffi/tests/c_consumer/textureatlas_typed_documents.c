/* Strict C exercises real serialized atlas documents, malformed-input preservation, and the
 * complete typed-document lifecycle. Default typed values are legitimate empty array/hash
 * documents, enum construction copies them, and NULL typed documents leave the atlas unchanged. */

#include <stdio.h>
#include <string.h>

#include "flight_ffi.h"

static int check(int ok, const char *what) {
  if (!ok) {
    printf("flight-ffi texture-atlas typed documents: FAILED %s\n", what);
  }
  return ok;
}

static int check_page(void *atlas, size_t regions, const char *image, float width, float height,
                      float scale, const char *what) {
  char *actual_image = flight_get_texture_atlas_image_name(atlas);
  int ok = flight_get_texture_atlas_region_count(atlas) == regions && actual_image != NULL &&
           strcmp(actual_image, image) == 0 && flight_get_texture_atlas_image_width(atlas) == width &&
           flight_get_texture_atlas_image_height(atlas) == height &&
           flight_get_texture_atlas_scale(atlas) == scale;
  flight_free_string(actual_image);
  return check(ok, what);
}

int main(void) {
  int ok = 1;
  void *atlas = flight_create_texture_atlas();
  ok &= check(atlas != NULL, "atlas");

  static const char aseprite_json[] =
      "{\"frames\":[{\"filename\":\"hero\",\"frame\":{\"x\":2,\"y\":3,\"w\":4,\"h\":5},"
      "\"rotated\":false,\"trimmed\":false,\"spriteSourceSize\":{\"x\":0,\"y\":0,\"w\":4,"
      "\"h\":5},\"sourceSize\":{\"w\":4,\"h\":5},\"duration\":80}],\"meta\":{\"app\":"
      "\"Aseprite\",\"image\":\"aseprite.png\",\"size\":{\"w\":64,\"h\":32},\"scale\":\"2x\"}}";
  flight_parse_texture_atlas_aseprite_json(atlas, aseprite_json);
  ok &= check_page(atlas, 1, "aseprite.png", 64.0f, 32.0f, 2.0f,
                   "valid Aseprite JSON document");
  flight_parse_texture_atlas_aseprite_json(atlas, "{not json");
  ok &= check_page(atlas, 1, "aseprite.png", 64.0f, 32.0f, 2.0f,
                   "malformed Aseprite JSON preserves atlas");
  flight_parse_texture_atlas_aseprite_document(atlas, NULL);
  ok &= check_page(atlas, 1, "aseprite.png", 64.0f, 32.0f, 2.0f,
                   "NULL Aseprite typed document preserves atlas");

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

  static const char texture_packer_json[] =
      "{\"frames\":{\"ui/button\":{\"frame\":{\"x\":6,\"y\":7,\"w\":8,\"h\":9},"
      "\"rotated\":true,\"trimmed\":true,\"spriteSourceSize\":{\"x\":1,\"y\":2,\"w\":8,"
      "\"h\":9},\"sourceSize\":{\"w\":10,\"h\":11},\"pivot\":{\"x\":0.25,\"y\":0.75}}},"
      "\"meta\":{\"app\":\"TexturePacker\",\"image\":\"packed.png\",\"size\":{\"w\":128,"
      "\"h\":64},\"scale\":\"0.5\"}}";
  flight_parse_texture_packer_atlas_json(atlas, texture_packer_json, NULL);
  ok &= check_page(atlas, 1, "packed.png", 128.0f, 64.0f, 0.5f,
                   "valid TexturePacker JSON document");
  flight_parse_texture_packer_atlas_json(atlas, "[", NULL);
  ok &= check_page(atlas, 1, "packed.png", 128.0f, 64.0f, 0.5f,
                   "malformed TexturePacker JSON preserves atlas");
  flight_parse_texture_packer_atlas_document(atlas, NULL, NULL);
  ok &= check_page(atlas, 1, "packed.png", 128.0f, 64.0f, 0.5f,
                   "NULL TexturePacker typed document preserves atlas");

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
