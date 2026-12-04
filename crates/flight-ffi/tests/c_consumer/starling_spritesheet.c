/* Parse Starling XML into caller-owned results, walk and mutate the aggregate through borrowed
 * views, serialize it, then release only the two owned roots and returned strings. */

#include <stdbool.h>
#include <stdio.h>
#include <string.h>

#include "flight_ffi.h"

static int check(bool ok, const char *what) {
  if (!ok) {
    printf("flight-ffi Starling spritesheet: FAILED %s\n", what);
  }
  return ok;
}

int main(void) {
  static const char xml[] =
      "<TextureAtlas imagePath=\"atlas.png\">"
      "<SubTexture name=\"hero_0\" x=\"1\" y=\"2\" width=\"16\" height=\"8\" "
      "frameX=\"-1\" rotated=\"true\"/>"
      "</TextureAtlas>";
  int ok = 1;

  ok &= check(flight_parse_starling_spritesheet(NULL, NULL, NULL) == NULL &&
                  flight_parse_starling_spritesheet_document(NULL, NULL, NULL) == NULL,
              "refuse NULL XML");
  ok &= check(flight_get_starling_parsed_data(NULL) == NULL &&
                  flight_get_starling_parsed_data_mut(NULL) == NULL &&
                  flight_get_starling_parsed_document(NULL) == NULL &&
                  flight_get_starling_parsed_document_mut(NULL) == NULL,
              "refuse NULL aggregate lends");

  void *data_only = flight_parse_starling_spritesheet(xml, NULL, NULL);
  ok &= check(data_only != NULL && flight_get_spritesheet_data_frames_len(data_only) == 1,
              "parse and own the direct data result");
  char *direct_image = flight_get_spritesheet_data_image_file(data_only);
  ok &= check(direct_image != NULL && strcmp(direct_image, "atlas.png") == 0,
              "read the direct result");
  flight_free_string(direct_image);
  flight_free_spritesheet_data(data_only);

  void *parsed = flight_parse_starling_spritesheet_document(xml, NULL, NULL);
  ok &= check(parsed != NULL, "parse and own the aggregate result");
  void *document_mut = flight_get_starling_parsed_document_mut(parsed);
  ok &= check(document_mut != NULL &&
                  flight_get_starling_document_sub_textures_len(document_mut) == 1 &&
                  flight_get_starling_document_sub_textures_at_mut(NULL, 0) == NULL &&
                  flight_get_starling_document_sub_textures_at_mut(document_mut, 1) == NULL,
              "lend the document and refuse invalid sub-texture indices");

  void *sub_texture = flight_get_starling_document_sub_textures_at_mut(document_mut, 0);
  ok &= check(sub_texture != NULL && flight_get_starling_sub_texture_x(sub_texture) == 1.0f,
              "lend the authored sub-texture");
  ok &= check(flight_set_starling_sub_texture_x(sub_texture, 9.0f) == 9.0f &&
                  flight_set_starling_sub_texture_name(sub_texture, "renamed") &&
                  flight_get_starling_sub_texture_x(sub_texture) == 9.0f,
              "mutate it through the same lend");
  char *renamed = flight_get_starling_sub_texture_name(sub_texture);
  ok &= check(renamed != NULL && strcmp(renamed, "renamed") == 0,
              "read an owned string copy from the lend");
  flight_free_string(renamed);
  sub_texture = NULL;
  document_mut = NULL;

  /* This next call through parsed ends the document's mutable lend. Clear the data image path so
   * serialization must read the separately borrowed document's original image path. */
  void *data_mut = flight_get_starling_parsed_data_mut(parsed);
  ok &= check(data_mut != NULL && flight_set_spritesheet_data_image_file(data_mut, ""),
              "lend and mutate the parsed data after ending the document lend");
  data_mut = NULL;

  const void *data = flight_get_starling_parsed_data(parsed);
  const void *document = flight_get_starling_parsed_document(parsed);
  /* Opaque shared-reference parameters are spelled void * in the generated C header even though
   * the Rust serializer borrows them, so make that const erasure explicit at this ABI call. */
  char *serialized =
      flight_serialize_starling_spritesheet((void *)data, (void *)document);
  ok &= check(serialized != NULL && strstr(serialized, "imagePath=\"atlas.png\"") != NULL &&
                  strstr(serialized, "name=\"hero_0\"") != NULL,
              "serialize through simultaneous read-only field lends");
  flight_free_string(serialized);
  data = NULL;
  document = NULL;

  /* Every field and sub-texture pointer was borrowed and has no free. The aggregate owns them. */
  flight_free_starling_parsed(parsed);
  flight_free_starling_parsed(NULL);

  if (ok) {
    puts("flight-ffi Starling spritesheet: ok");
  }
  return ok ? 0 : 1;
}
