/* glTF importers take their source as UTF-8 JSON text: the document parses, its requirements and
 * scenes read back, and NULL text is refused before anything is parsed. */

#include <stdbool.h>
#include <stdio.h>

#include "flight_ffi.h"

static int failures = 0;

static void check(bool ok, const char *what) {
  if (!ok) {
    printf("flight-ffi glTF JSON source: FAILED %s\n", what);
    failures += 1;
  }
}

int main(void) {
  const char *json = "{\"asset\":{\"version\":\"2.0\"},"
                     "\"scenes\":[{\"nodes\":[0]},{\"nodes\":[]}],"
                     "\"nodes\":[{\"name\":\"root\"}],\"scene\":0}";

  void *document = flight_parse_gltf(json, NULL, NULL);
  check(document != NULL, "parse a JSON document");
  flight_free_scene3_ddocument_ref(document);
  check(flight_parse_gltf(NULL, NULL, NULL) == NULL, "NULL text is refused");
  check(flight_parse_gltf("\xff", NULL, NULL) == NULL, "invalid UTF-8 is refused");

  void *requirements = flight_parse_gltf_requirements(json);
  check(requirements != NULL, "read the document's requirements");
  flight_free_requirement_set(requirements);
  check(flight_parse_gltf_requirements(NULL) == NULL, "NULL text has no requirements");

  void *scenes = flight_create_scene3ds_from_gltf(json, NULL, NULL);
  check(scenes != NULL && flight_create_scene3ds_from_gltf_result_len(scenes) == 2,
        "build one scene per glTF scene");
  flight_create_scene3ds_from_gltf_result_free(scenes);

  if (failures != 0) {
    return 1;
  }
  printf("flight-ffi glTF JSON source: ok\n");
  return 0;
}
