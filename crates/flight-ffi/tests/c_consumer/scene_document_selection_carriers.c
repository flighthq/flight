/* Strict-C proof for borrowed Flight document dependencies and scene selections. */

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>

#include "flight_ffi.h"

static int check(int ok, const char *what) {
  if (!ok) {
    printf("flight-ffi scene document selection carriers: FAILED %s\n", what);
  }
  return ok;
}

int main(void) {
  int ok = 1;
  void *document = flight_create_synthetic_flight_document();
  void *schemas = flight_create_flight_document_schema_registry();
  ok &= check(document != NULL && schemas != NULL, "create document inputs");

  size_t dependency_count = SIZE_MAX;
  const void *dependencies = flight_get_flight_document_resource_dependencies(
      document, schemas, &dependency_count);
  ok &= check(dependencies != NULL && dependency_count == 0,
              "accepted empty borrowed dependency slice");

  void *selection = flight_select_flight_document_scene(document, 0, INT64_MIN);
  ok &= check(selection != NULL, "select default Scene2D");
  ok &= check(!flight_flight_document_scene_selection_has_refusal(selection),
              "accepted selection has no refusal");
  ok &= check(flight_flight_document_scene_selection_get_scene(selection) != NULL,
              "accepted selection borrows scene");
  ok &= check(flight_flight_document_scene_selection_get_scene_index(selection) == 0,
              "accepted selection reports index");
  ok &= check(flight_flight_document_scene_selection_take_refusal(selection) == NULL,
              "accepted selection has no refusal to transfer");
  flight_flight_document_scene_selection_free(selection);

  selection = flight_select_flight_document_scene(document, 1, INT64_MIN);
  ok &= check(selection != NULL, "dimension mismatch returns outcome");
  ok &= check(flight_flight_document_scene_selection_has_refusal(selection),
              "dimension mismatch records refusal");
  ok &= check(flight_flight_document_scene_selection_get_scene(selection) == NULL,
              "refused selection has no scene");
  ok &= check(flight_flight_document_scene_selection_get_scene_index(selection) == INT64_MIN,
              "refused selection has no index");
  void *refusal =
      flight_flight_document_scene_selection_take_refusal(selection);
  ok &= check(refusal != NULL, "refusal transfers once");
  ok &= check(!flight_flight_document_scene_selection_has_refusal(selection),
              "transferred refusal leaves outcome empty");
  ok &= check(flight_flight_document_scene_selection_take_refusal(selection) == NULL,
              "refusal cannot transfer twice");
  flight_free_flight_document_refusal_explanation(refusal);
  flight_flight_document_scene_selection_free(selection);

  ok &= check(flight_select_flight_document_scene(NULL, 0, INT64_MIN) == NULL,
              "NULL document refuses selection");
  ok &= check(flight_select_flight_document_scene(document, UINT32_MAX, INT64_MIN) == NULL,
              "invalid dimension refuses selection");

  flight_free_flight_document_schema_registry(schemas);
  flight_free_flight_document(document);

  if (!ok) {
    return 1;
  }
  printf("flight-ffi scene document selection carriers: ok\n");
  return 0;
}
