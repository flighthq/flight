// A C caller parses an authored Flight Document, selects its 2D scene, resolves the scene's token
// table for a mode and substitutes every reference, and reads why a broken reference or an
// unauthored mode is refused.

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "flight_ffi.h"

#define SCENE_HEADER                                                                             \
  "flight: 1\ndefaultScene: 0\nscenes:\n"                                                        \
  "  - kind: Scene2D\n"                                                                          \
  "    scene:\n      kind: DisplayObject\n      children:\n"
#define TOKENS                                                                                   \
  "    tokens:\n"                                                                                \
  "      - kind: Number\n        key: opacity.panel\n        dark: 0.25\n        light: 1\n"     \
  "      - kind: Number\n        key: space.inset\n        default: 40\n"

static const char *const AUTHORED =
    SCENE_HEADER "        - kind: Sprite\n          alpha: \"$opacity.panel\"\n"
                 "          x: \"$space.inset\"\n" TOKENS;
static const char *const BROKEN =
    SCENE_HEADER "        - kind: Sprite\n          x: \"$space.missing\"\n" TOKENS;

static bool check(bool condition, const char *message) {
  if (!condition) {
    fprintf(stderr, "token substitution: %s\n", message);
  }
  return condition;
}

// Prints the refusal's readable fields and checks its token key and the path's tail. kind names
// the refused token's own kind when the token exists.
static bool check_refusal(void *refusal, const char *token_key, const char *path_tail,
                          const char *message) {
  if (!check(refusal != NULL, message)) {
    return false;
  }
  uint32_t reason = flight_get_flight_document_refusal_explanation_reason(refusal);
  char *kind = flight_get_flight_document_refusal_explanation_kind(refusal);
  char *key = flight_get_flight_document_refusal_explanation_token_key(refusal);
  char *path = flight_get_flight_document_refusal_explanation_path(refusal);
  printf("refusal: reason=%u token=%s kind=%s path=%s\n", (unsigned)reason, key ? key : "(none)",
         kind ? kind : "(none)", path ? path : "(none)");
  size_t path_len = path ? strlen(path) : 0;
  size_t tail_len = strlen(path_tail);
  bool ok = check(key != NULL && strcmp(key, token_key) == 0 && path != NULL &&
                      path_len >= tail_len &&
                      strcmp(path + path_len - tail_len, path_tail) == 0,
                  message);
  flight_free_string(kind);
  flight_free_string(key);
  flight_free_string(path);
  flight_free_flight_document_refusal_explanation(refusal);
  return ok;
}

// The document's first 2D scene, borrowed from its selection. The header declares the consumers'
// scene parameters non-const although none of them writes, so the borrow drops const here once.
static void *select_scene(void *document, void **selection) {
  *selection = flight_select_flight_document_scene(document, 0, INT64_MIN);
  if (*selection == NULL || flight_flight_document_scene_selection_has_refusal(*selection)) {
    return NULL;
  }
  return (void *)flight_flight_document_scene_selection_get_scene(*selection);
}

int main(void) {
  bool ok = true;
  void *registry = flight_create_flight_document_token_resolver_registry();

  void *document = flight_parse_flight_document_text(AUTHORED);
  void *selection = NULL;
  void *scene = document ? select_scene(document, &selection) : NULL;
  ok &= check(scene != NULL, "the authored document selects its 2D scene");
  if (scene != NULL) {
    ok &= check(flight_explain_flight_document_scene_token_resolution(scene, "dark", registry) ==
                    NULL,
                "the dark mode resolves every authored token");
    void *resolution = flight_resolve_flight_document_scene_tokens(scene, "dark", registry);
    char *mode = resolution ? flight_get_flight_document_token_resolution_mode(resolution) : NULL;
    ok &= check(mode != NULL && strcmp(mode, "dark") == 0, "the resolution records its mode");
    flight_free_string(mode);
    ok &= check(flight_explain_flight_document_scene_token_substitution(scene, resolution) == NULL,
                "every reference substitutes");
    void *substituted = flight_substitute_flight_document_scene_tokens(scene, resolution);
    ok &= check(substituted != NULL && substituted != scene,
                "substitution returns a new owned scene");
    flight_free_flight_document_scene(substituted);
    flight_free_flight_document_token_resolution(resolution);

    ok &= check(flight_resolve_flight_document_scene_tokens(scene, "sepia", registry) == NULL,
                "an unauthored mode resolves nothing");
    ok &= check_refusal(
        flight_explain_flight_document_scene_token_resolution(scene, "sepia", registry),
        "opacity.panel", "tokens[0]", "an unauthored mode explains which token has no value for it");
  }
  flight_flight_document_scene_selection_free(selection);
  flight_free_flight_document(document);

  document = flight_parse_flight_document_text(BROKEN);
  scene = document ? select_scene(document, &selection) : NULL;
  ok &= check(scene != NULL, "the broken document still selects its scene");
  if (scene != NULL) {
    void *resolution = flight_resolve_flight_document_scene_tokens(scene, "dark", registry);
    ok &= check(resolution != NULL, "the broken document's token table itself resolves");
    ok &= check(flight_substitute_flight_document_scene_tokens(scene, resolution) == NULL,
                "a reference to a missing token substitutes nothing");
    ok &= check_refusal(flight_explain_flight_document_scene_token_substitution(scene, resolution),
                        "space.missing", "scene.children[0].fields.x",
                        "a missing token explains its key and the field that referenced it");
    flight_free_flight_document_token_resolution(resolution);
  }
  flight_flight_document_scene_selection_free(selection);
  flight_free_flight_document(document);
  flight_free_flight_document_token_resolver_registry(registry);
  if (!ok) {
    return 1;
  }
  printf("flight-ffi token substitution: ok\n");
  return 0;
}
