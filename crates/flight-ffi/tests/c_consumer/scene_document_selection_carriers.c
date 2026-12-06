/* Strict-C proof for borrowed Flight document dependencies and scene selections. A document
 * authored as text declares two resources over a Scene2D and a Scene3D. Its dependencies are
 * refused until a registry built from C registers both resource kinds, and are then the
 * document's own resource table, borrowed in declaration order. Scenes are selected by default
 * and by index, and each refusal reports its reason: a dimension mismatch, an index out of range,
 * an unsupported version and a default scene out of range. NULL inputs fail closed. */

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "flight_ffi.h"

static const char *const DOCUMENT_TEXT =
    "flight: 1\n"
    "defaultScene: 1\n"
    "resources:\n"
    "  - kind: Texture\n"
    "    key: shared\n"
    "    source: shared.png\n"
    "  - kind: Font\n"
    "    key: title\n"
    "    source: title.ttf\n"
    "scenes:\n"
    "  - kind: Scene2D\n"
    "    scene:\n"
    "      kind: DisplayObject\n"
    "  - kind: Scene3D\n"
    "    scene:\n"
    "      kind: Node3D\n";

static int check(int ok, const char *what) {
  if (!ok) {
    printf("flight-ffi scene document selection carriers: FAILED %s\n", what);
  }
  return ok;
}

static bool take_text_equal(char *text, const char *expected) {
  bool equal = text != NULL && strcmp(text, expected) == 0;
  flight_free_string(text);
  return equal;
}

/* A new registry that also maps kind to a field-less resource schema; registry is unchanged. */
static void *with_resource_kind(void *registry, const char *kind) {
  void *schema = flight_create_flight_document_resource_schema(kind, NULL, 0);
  void *extended = flight_with_flight_document_resource_schema(registry, schema);
  flight_free_flight_document_resource_schema(schema);
  return extended;
}

/* Selects with dimension and index, and returns the refusal reason, or UINT32_MAX when the
 * selection is accepted or absent. An accepted selection's index is written to index. */
static uint32_t select_reason(void *document, uint32_t dimension, int64_t requested,
                              int64_t *index, const void **scene) {
  void *selection = flight_select_flight_document_scene(document, dimension, requested);
  *index = flight_flight_document_scene_selection_get_scene_index(selection);
  *scene = flight_flight_document_scene_selection_get_scene(selection);
  void *refusal = flight_flight_document_scene_selection_take_refusal(selection);
  uint32_t reason =
      refusal == NULL ? UINT32_MAX : flight_get_flight_document_refusal_explanation_reason(refusal);
  flight_free_flight_document_refusal_explanation(refusal);
  flight_flight_document_scene_selection_free(selection);
  return reason;
}

static int check_authored_document(void) {
  int ok = 1;
  void *document = flight_parse_flight_document_text(DOCUMENT_TEXT);
  void *empty = flight_create_flight_document_schema_registry();
  ok &= check(document != NULL && empty != NULL, "parse the authored document");
  ok &= check(flight_get_flight_document_resources_len(document) == 2,
              "the document declares two resources");

  /* Every declared kind must be registered before the table is returned. */
  size_t count = SIZE_MAX;
  ok &= check(flight_get_flight_document_resource_dependencies(document, empty, &count) == NULL &&
                  count == 0,
              "unregistered kinds refuse the dependencies");
  void *textures = with_resource_kind(empty, "Texture");
  count = SIZE_MAX;
  ok &= check(textures != NULL &&
                  flight_get_flight_document_resource_dependencies(document, textures, &count) ==
                      NULL &&
                  count == 0,
              "one unregistered kind still refuses the dependencies");
  void *both = with_resource_kind(textures, "Font");
  count = SIZE_MAX;
  const void *dependencies = flight_get_flight_document_resource_dependencies(document, both, &count);
  ok &= check(both != NULL && count == 2, "both kinds registered returns two dependencies");
  ok &= check(dependencies == flight_get_flight_document_resources_at(document, 0),
              "the dependencies are the document's own resource table");
  ok &= check(take_text_equal(flight_get_flight_document_resource_descriptor_key(
                                  flight_get_flight_document_resources_at(document, 0)),
                              "shared") &&
                  take_text_equal(flight_get_flight_document_resource_descriptor_key(
                                      flight_get_flight_document_resources_at(document, 1)),
                                  "title"),
              "the dependencies keep declaration order");
  ok &= check(flight_get_flight_document_resource_dependencies(document, both, NULL) == dependencies,
              "a NULL length still returns the dependencies");
  count = SIZE_MAX;
  ok &= check(flight_get_flight_document_resource_dependencies(document, textures, &count) == NULL &&
                  count == 0,
              "extending a registry leaves the original unchanged");
  count = SIZE_MAX;
  ok &= check(flight_get_flight_document_resource_dependencies(NULL, both, &count) == NULL &&
                  count == 0,
              "NULL document refuses the dependencies");
  count = SIZE_MAX;
  ok &= check(flight_get_flight_document_resource_dependencies(document, NULL, &count) == NULL &&
                  count == 0,
              "NULL registry refuses the dependencies");
  ok &= check(flight_create_flight_document_resource_schema(NULL, NULL, 0) == NULL,
              "NULL kind refuses a resource schema");
  ok &= check(flight_create_flight_document_resource_schema("Texture", NULL, 1) == NULL,
              "NULL fields with a length refuse a resource schema");
  ok &= check(flight_with_flight_document_resource_schema(NULL, NULL) == NULL &&
                  with_resource_kind(NULL, "Texture") == NULL,
              "NULL registry or schema refuses the extension");

  /* The default scene is the Scene3D at index 1; index 0 is the Scene2D. */
  int64_t index = 0;
  const void *scene3d = NULL;
  const void *scene2d = NULL;
  ok &= check(select_reason(document, 1, INT64_MIN, &index, &scene3d) == UINT32_MAX &&
                  index == 1 && scene3d != NULL,
              "the default selects the Scene3D at index 1");
  ok &= check(select_reason(document, 0, 0, &index, &scene2d) == UINT32_MAX && index == 0 &&
                  scene2d != NULL && scene2d != scene3d,
              "index 0 selects the distinct Scene2D");
  const void *scene = NULL;
  uint32_t structure = flight_get_flight_document_refusal_reason_structure_invalid();
  ok &= check(select_reason(document, 0, INT64_MIN, &index, &scene) == structure &&
                  index == INT64_MIN && scene == NULL,
              "a Scene2D request for the Scene3D default is refused");
  ok &= check(select_reason(document, 1, 2, &index, &scene) == structure && scene == NULL,
              "an index past the scenes is refused");
  ok &= check(select_reason(document, 1, -1, &index, &scene) == structure && scene == NULL,
              "a negative index is refused");
  flight_set_flight_document_default_scene(document, 9);
  ok &= check(select_reason(document, 1, 1, &index, &scene) ==
                  flight_get_flight_document_refusal_reason_default_scene_out_of_range(),
              "a default scene out of range refuses every selection");
  flight_set_flight_document_default_scene(document, 1);
  flight_set_flight_document_version(document, 2.0);
  ok &= check(select_reason(document, 1, INT64_MIN, &index, &scene) ==
                  flight_get_flight_document_refusal_reason_version_unsupported(),
              "an unsupported version refuses selection");
  flight_set_flight_document_version(document, 1.0);
  ok &= check(select_reason(document, 1, INT64_MIN, &index, &scene) == UINT32_MAX && index == 1,
              "the restored document selects again");

  ok &= check(flight_parse_flight_document_text("flight: [") == NULL,
              "malformed text produces no document");
  flight_free_flight_document_schema_registry(both);
  flight_free_flight_document_schema_registry(textures);
  flight_free_flight_document_schema_registry(empty);
  flight_free_flight_document(document);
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
  ok &= check_authored_document();

  if (!ok) {
    return 1;
  }
  printf("flight-ffi scene document selection carriers: ok\n");
  return 0;
}
