/* Builds a flex LayoutTree from C: styles are wrapped in ContainerStyle and ItemStyle values, nodes
 * copy their kind and styles, and the tree copies each node. It resolves the flight-layout
 * growth case (grow 1 and 2 over 200 units, Start alignment set through its validated enum
 * accessor), then explains a too-small output buffer and an unregistered container kind, reading
 * each failure kind. Every caller-owned value is released exactly once. */

#include <math.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "flight_ffi.h"

/* Discriminants in declaration order: FlexLayoutAlign and LayoutResolutionFailureKind. */
enum { FLEX_ALIGN_START = 2 };
enum { FAILURE_OUTPUT_TOO_SMALL = 4, FAILURE_UNREGISTERED_KIND = 5 };

static int failures = 0;

static void check(bool ok, const char *what) {
  if (!ok) {
    printf("flight-ffi layout tree: FAILED %s\n", what);
    failures += 1;
  }
}

static bool near(float actual, float expected) { return fabsf(actual - expected) < 0.005f; }

static void *create_flex_item_node(const char *kind, double grow) {
  void *flex_item = flight_create_flex_layout_item_style();
  flight_set_flex_layout_item_style_grow(flex_item, grow);
  void *item = flight_create_item_style_from_flex(flex_item);
  flight_free_flex_layout_item_style(flex_item);
  void *node = flight_create_layout_node(kind, 0, NULL, item);
  flight_free_item_style(item);
  return node;
}

int main(void) {
  check(flight_create_layout_node(NULL, -1, NULL, NULL) == NULL, "a NULL kind is refused");
  check(flight_add_layout_tree_node(NULL, NULL) == -1, "adding to a NULL tree is refused");

  char *kind = flight_flex_layout_kind();
  void *flex_container = flight_create_flex_layout_container_style();
  uint32_t align = 99;
  check(!flight_has_flex_layout_container_style_align(flex_container) &&
            !flight_get_flex_layout_container_style_align(flex_container, &align) && align == 99,
        "align starts absent and an absent read leaves the out value untouched");
  check(!flight_set_flex_layout_container_style_align(flex_container, 99) &&
            !flight_has_flex_layout_container_style_align(flex_container),
        "a discriminant that names no FlexLayoutAlign is refused and changes nothing");
  check(flight_set_flex_layout_container_style_align(flex_container, FLEX_ALIGN_START) &&
            flight_get_flex_layout_container_style_align(flex_container, &align) && align == FLEX_ALIGN_START,
        "align is set to Start and reads back");
  void *container = flight_create_container_style_from_flex(flex_container);
  flight_free_flex_layout_container_style(flex_container);
  void *root = flight_create_layout_node(kind, -1, container, NULL);
  flight_free_container_style(container);
  void *first = create_flex_item_node(kind, 1.0);
  void *second = create_flex_item_node(kind, 2.0);
  check(root != NULL && first != NULL && second != NULL, "create a flex root and two items");

  void *tree = flight_create_layout_tree();
  check(flight_add_layout_tree_node(tree, root) == 0 && flight_add_layout_tree_node(tree, first) == 1 &&
            flight_add_layout_tree_node(tree, second) == 2,
        "nodes are added in parent-before-child order");
  check(flight_get_layout_tree_nodes_len(tree) == 3, "the tree holds three nodes");

  /* The tree holds copies: editing or releasing the caller's node leaves the tree intact. */
  flight_set_layout_node_parent_index(first, 7);
  flight_free_layout_node(second);
  second = NULL;
  void *stored = flight_get_layout_tree_nodes_at(tree, 1);
  char *stored_kind = flight_get_layout_node_kind(stored);
  check(flight_get_layout_node_parent_index(stored) == 0 && stored_kind != NULL &&
            strcmp(stored_kind, kind) == 0,
        "the tree keeps the node values copied at add time");
  flight_free_string(stored_kind);

  void *state = flight_create_layout_state();
  flight_register_flex_layout_resolver(state);
  double intrinsic[6] = {0.0, 0.0, 20.0, 10.0, 20.0, 15.0};
  float out[12] = {0};
  check(flight_resolve_layout_tree(out, 12, state, tree, intrinsic, 6, 200.0, 100.0),
        "the flex tree resolves");
  /* Basis 20 + 20 leaves 160 to grow 1:2, so the items are 73.33 and 126.67 wide; Start alignment
   * keeps each item at its intrinsic cross size, 10 and 15. */
  check(near(out[4], 0.0f) && near(out[5], 0.0f) && near(out[6], 73.3333f) && near(out[7], 10.0f),
        "the grow-1 item takes a third of the free space at its own height");
  check(near(out[8], 73.3333f) && near(out[10], 126.6667f) && near(out[11], 15.0f),
        "the grow-2 item takes two thirds after the first at its own height");
  check(flight_explain_layout_resolution(state, tree, -1) == NULL, "a successful resolve has nothing to explain");

  /* A too-small output buffer fails and is explained with both lengths. */
  check(!flight_resolve_layout_tree(out, 4, state, tree, intrinsic, 6, 200.0, 100.0),
        "a four-float buffer is refused");
  void *too_small = flight_explain_layout_resolution(state, tree, -1);
  check(too_small != NULL && flight_get_layout_resolution_explanation_required_length(too_small) == 12 &&
            flight_get_layout_resolution_explanation_actual_length(too_small) == 4,
        "the explanation names the required and actual output lengths");
  check(flight_get_layout_resolution_explanation_kind(too_small) == FAILURE_OUTPUT_TOO_SMALL,
        "the explanation's failure kind is OutputTooSmall");
  check(!flight_set_layout_resolution_explanation_kind(too_small, 42) &&
            flight_get_layout_resolution_explanation_kind(too_small) == FAILURE_OUTPUT_TOO_SMALL,
        "an out-of-range failure kind is refused and changes nothing");
  flight_free_layout_resolution_explanation(too_small);

  /* A container kind with no registered resolver is explained without resolving. */
  void *unknown_root = flight_create_layout_node("acme.Root", -1, NULL, NULL);
  void *unknown_leaf = flight_create_layout_node("acme.Leaf", 0, NULL, NULL);
  void *unknown_tree = flight_create_layout_tree();
  flight_add_layout_tree_node(unknown_tree, unknown_root);
  flight_add_layout_tree_node(unknown_tree, unknown_leaf);
  void *fresh_state = flight_create_layout_state();
  void *unregistered = flight_explain_layout_resolution(fresh_state, unknown_tree, 0);
  char *resolver_kind = unregistered ? flight_get_layout_resolution_explanation_resolver_kind(unregistered) : NULL;
  check(unregistered != NULL && flight_get_layout_resolution_explanation_node_index(unregistered) == 0 &&
            flight_get_layout_resolution_explanation_kind(unregistered) == FAILURE_UNREGISTERED_KIND &&
            resolver_kind != NULL && strcmp(resolver_kind, "acme.Root") == 0,
        "an unregistered container kind is explained as UnregisteredKind with its kind");
  flight_free_string(resolver_kind);
  flight_free_layout_resolution_explanation(unregistered);

  flight_free_layout_state(fresh_state);
  flight_free_layout_tree(unknown_tree);
  flight_free_layout_node(unknown_leaf);
  flight_free_layout_node(unknown_root);
  flight_free_layout_state(state);
  flight_free_layout_tree(tree);
  flight_free_layout_node(first);
  flight_free_layout_node(root);
  flight_free_layout_tree(NULL);
  flight_free_string(kind);

  if (failures != 0) {
    return 1;
  }
  puts("flight-ffi layout tree: ok");
  return 0;
}
