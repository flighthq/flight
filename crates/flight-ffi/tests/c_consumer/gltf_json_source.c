/* glTF importers take their source as UTF-8 JSON text: the document parses, its requirements and
 * scenes read back, and NULL text is refused before anything is parsed. Feature names collect into
 * a caller-owned text list, which refuses NULL and other-family handles. */

#include <stdbool.h>
#include <stdio.h>
#include <string.h>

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
                     "\"nodes\":[{\"name\":\"root\"}],\"scene\":0,"
                     "\"cameras\":[{\"type\":\"perspective\","
                     "\"perspective\":{\"yfov\":1.0,\"znear\":0.1}}]}";

  void *document = flight_parse_gltf(json, NULL, NULL);
  check(document != NULL, "parse a JSON document");
  flight_free_scene3_ddocument_ref(document);
  check(flight_parse_gltf(NULL, NULL, NULL) == NULL, "NULL text is refused");
  check(flight_parse_gltf("\xff", NULL, NULL) == NULL, "invalid UTF-8 is refused");

  void *requirements = flight_parse_gltf_requirements(json);
  check(requirements != NULL, "read the document's requirements");
  flight_free_requirement_set(requirements);
  check(flight_parse_gltf_requirements(NULL) == NULL, "NULL text has no requirements");

  void *features = flight_vec_string_create();
  check(flight_vec_string_push(features, "stale"), "push a text");
  check(!flight_vec_string_push(features, NULL), "a NULL text is not pushed");
  check(flight_collect_gltf_features(features, json), "collect the feature names");
  size_t count = flight_vec_string_len(features);
  check(count > 0, "the document has features");
  bool stale = false;
  bool camera = false;
  for (size_t index = 0; index < count; index += 1) {
    char *name = flight_vec_string_get(features, index);
    check(name != NULL, "every feature name reads back");
    stale = stale || (name != NULL && strcmp(name, "stale") == 0);
    camera = camera || (name != NULL && strcmp(name, "Camera") == 0);
    flight_free_string(name);
  }
  check(!stale, "collecting clears the list first");
  check(camera, "a document with a camera lists the Camera feature");
  check(flight_vec_string_get(features, count) == NULL, "past the end has no text");
  check(!flight_collect_gltf_features(NULL, json), "a NULL list is refused");
  void *entries = flight_vec_log_entry_create();
  check(!flight_collect_gltf_features(entries, json), "another family's handle is refused");
  check(flight_vec_string_len(entries) == 0, "another family's handle has no texts");
  flight_vec_log_entry_free(entries);
  flight_vec_string_free(features);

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
