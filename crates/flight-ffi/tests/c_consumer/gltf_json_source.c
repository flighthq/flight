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
                     "\"nodes\":[{\"name\":\"root\",\"camera\":0}],\"scene\":0,"
                     "\"cameras\":[{\"type\":\"perspective\","
                     "\"perspective\":{\"yfov\":1.0,\"znear\":0.1}}]}";

  void *document = flight_parse_gltf(json, NULL, NULL);
  check(document != NULL && flight_get_scene3_ddocument_camera_count(document) == 1,
        "the zero-config parser produces the fixture camera");
  flight_free_scene3_ddocument_ref(document);
  check(flight_parse_gltf(NULL, NULL, NULL) == NULL, "NULL text is refused");
  check(flight_parse_gltf("\xff", NULL, NULL) == NULL, "invalid UTF-8 is refused");

  void *requirements = flight_parse_gltf_requirements(json);
  check(requirements != NULL &&
            flight_get_requirement_set_requirements_len(requirements) == 1,
        "read one document-format requirement");
  void *requirement =
      flight_get_requirement_set_requirements_at(requirements, 0);
  char *requirement_key = flight_get_requirement_key(requirement);
  check(requirement != NULL && requirement_key != NULL &&
            strcmp(requirement_key, "gltf.Camera") == 0 &&
            flight_get_requirement_facet(requirement) ==
                flight_get_requirement_facet_document_format(),
        "requirements preserve the real Camera feature and facet");
  flight_free_string(requirement_key);
  flight_free_requirement_set(requirements);
  check(flight_parse_gltf_requirements(NULL) == NULL, "NULL text has no requirements");

  void *features = flight_vec_string_create();
  check(flight_vec_string_push(features, "stale"), "push a text");
  check(!flight_vec_string_push(features, NULL), "a NULL text is not pushed");
  check(flight_collect_gltf_features(features, json), "collect the feature names");
  size_t count = flight_vec_string_len(features);
  check(count == 1, "the document has exactly its Camera feature");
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

  void *scene = flight_create_scene3d_from_gltf(json, NULL, NULL);
  check(scene != NULL && flight_get_scene3_d_root_child_count(scene) == 1,
        "the zero-config importer builds the default scene root");
  flight_free_scene3_d(scene);

  void *scenes = flight_create_scene3ds_from_gltf(json, NULL, NULL);
  void *first_scene = flight_create_scene3ds_from_gltf_result_get(scenes, 0);
  void *second_scene = flight_create_scene3ds_from_gltf_result_get(scenes, 1);
  check(scenes != NULL && flight_create_scene3ds_from_gltf_result_len(scenes) == 2 &&
            first_scene != NULL && second_scene != NULL &&
            flight_get_scene3_d_root_child_count(first_scene) == 1 &&
            flight_get_scene3_d_root_child_count(second_scene) == 0,
        "build both authored scenes with their distinct root counts");
  flight_create_scene3ds_from_gltf_result_free(scenes);

  void *selective =
      flight_parse_gltf_with_core_feature_handlers(json, NULL, 0, NULL, NULL);
  check(selective != NULL &&
            flight_get_scene3_ddocument_camera_count(selective) == 0,
        "an empty core-handler slice omits the optional camera family");
  flight_free_scene3_ddocument_ref(selective);

  void *handlers = flight_vec_ref_gltf_core_feature_handler_create();
  flight_register_gltf_camera_handlers(handlers);
  const void *core_handlers[] = {
      flight_vec_ref_gltf_core_feature_handler_get(handlers, 0)};
  check(flight_vec_ref_gltf_core_feature_handler_len(handlers) == 1 &&
            core_handlers[0] != NULL,
        "the canonical camera registrar supplies one handler");
  selective = flight_parse_gltf_with_core_feature_handlers(
      json, core_handlers, 1, NULL, NULL);
  check(selective != NULL &&
            flight_get_scene3_ddocument_camera_count(selective) == 1,
        "the selected camera handler produces the fixture camera");
  flight_free_scene3_ddocument_ref(selective);

  scene = flight_create_scene3d_from_gltf_with_core_feature_handlers(
      json, core_handlers, 1, NULL, NULL);
  check(scene != NULL && flight_get_scene3_d_root_child_count(scene) == 1,
        "the selective importer builds the authored default scene");
  flight_free_scene3_d(scene);
  flight_vec_ref_gltf_core_feature_handler_free(handlers);

  if (failures != 0) {
    return 1;
  }
  printf("flight-ffi glTF JSON source: ok\n");
  return 0;
}
