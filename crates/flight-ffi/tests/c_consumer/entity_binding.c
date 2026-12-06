/* The entity binding group from C, over its one C instantiation: a FlightNode as the entity and a
 * FlightEntityBinding as the binding. The binding lives on the node, not the handle, so every handle
 * to one node sees it. The node and every caller handle hold their own reference, and the context
 * releases exactly once, when the last of them goes. NULL inputs are refused. A non-node handle is
 * refused at compile time by the typed handles (entity_binding_wrong_kind.c). */

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>

#include "flight_ffi.h"

static int failures = 0;

static void check(bool ok, const char *what) {
  if (!ok) {
    printf("flight-ffi entity binding: FAILED %s\n", what);
    failures += 1;
  }
}

struct probe {
  int releases;
};

static void release_probe(void *context) {
  ((struct probe *)context)->releases += 1;
}

static void lifecycle(FlightNode *node, const char *kind) {
  char what[128];
  struct probe probe = {0};
  snprintf(what, sizeof what, "a fresh %s has no binding", kind);
  check(!flight_has_entity_binding(node) && flight_get_entity_binding(node) == NULL, what);

  FlightEntityBinding *binding = flight_create_entity_binding(&probe, release_probe);
  check(binding != NULL && flight_get_entity_binding_context(binding) == &probe,
        "a binding lends its context");
  snprintf(what, sizeof what, "a binding attaches to a %s", kind);
  check(flight_attach_entity_binding(node, binding), what);
  flight_free_entity_binding(binding);
  check(probe.releases == 0, "the attached node keeps the binding after the caller frees its handle");
  check(flight_has_entity_binding(node), "the node reports its binding");

  FlightEntityBinding *read = flight_get_entity_binding(node);
  check(read != NULL && flight_get_entity_binding_context(read) == &probe,
        "the node returns its binding with the same context");
  flight_detach_entity_binding(node);
  check(!flight_has_entity_binding(node) && flight_get_entity_binding(node) == NULL,
        "a detached node has no binding");
  check(probe.releases == 0, "a read handle keeps a detached binding alive");
  flight_free_entity_binding(read);
  snprintf(what, sizeof what, "the %s binding releases once its last reference goes", kind);
  check(probe.releases == 1, what);
}

int main(void) {
  FlightNode *display_object = flight_create_display_object();
  lifecycle(display_object, "display object");
  flight_free_node(display_object);
  FlightNode *sprite = flight_create_sprite();
  lifecycle(sprite, "sprite");
  FlightNode *shape = flight_create_shape();
  lifecycle(shape, "shape");

  /* Every handle to one node shares its binding: attach through the parent, read and detach
   * through the handle the child's parent query returns. */
  FlightNode *child = flight_add_node_child(sprite, shape);
  FlightNode *alias = flight_get_node_parent(shape);
  check(child != NULL && alias != NULL && alias != sprite && flight_node_equals(alias, sprite),
        "a second handle names the same node");
  struct probe shared = {0};
  FlightEntityBinding *binding = flight_create_entity_binding(&shared, release_probe);
  check(flight_attach_entity_binding(sprite, binding), "a binding attaches through one handle");
  FlightEntityBinding *through_alias = flight_get_entity_binding(alias);
  check(through_alias != NULL && flight_get_entity_binding_context(through_alias) == &shared,
        "another handle to the node reads the same binding");
  flight_free_entity_binding(through_alias);
  check(!flight_has_entity_binding(shape), "a child does not see its parent's binding");

  /* Replacing a binding releases the replaced one once nothing else holds it. */
  struct probe replacement = {0};
  FlightEntityBinding *next = flight_create_entity_binding(&replacement, release_probe);
  check(flight_attach_entity_binding(alias, next), "a binding replaces the node's binding");
  check(shared.releases == 0, "the caller's handle keeps the replaced binding alive");
  flight_free_entity_binding(binding);
  check(shared.releases == 1, "the replaced binding releases with the caller's last handle");
  flight_free_entity_binding(next);
  check(replacement.releases == 0, "the node keeps the replacement");

  /* Freeing handles does not drop the node's binding while another handle keeps the node. */
  flight_free_node(alias);
  check(flight_has_entity_binding(sprite), "the binding outlives a freed handle");
  flight_detach_entity_binding(sprite);
  check(replacement.releases == 1, "detaching releases the last reference");
  flight_detach_entity_binding(sprite);
  check(replacement.releases == 1, "a second detach releases nothing");

  /* A node dropped with a binding attached releases it. */
  struct probe dropped = {0};
  binding = flight_create_entity_binding(&dropped, release_probe);
  FlightNode *orphan = flight_create_display_object();
  check(flight_attach_entity_binding(orphan, binding), "a binding attaches to an orphan node");
  flight_free_entity_binding(binding);
  flight_free_node(orphan);
  check(dropped.releases == 1, "dropping the node releases its binding");

  /* A binding without a release function, and NULL inputs. */
  binding = flight_create_entity_binding(NULL, NULL);
  check(binding != NULL && flight_get_entity_binding_context(binding) == NULL,
        "a binding may carry no context and no release function");
  check(!flight_attach_entity_binding(NULL, binding), "a NULL node refuses an attachment");
  check(!flight_attach_entity_binding(shape, NULL), "a NULL binding refuses an attachment");
  check(!flight_has_entity_binding(shape), "a refused attachment changes nothing");
  flight_free_entity_binding(binding);
  flight_free_entity_binding(NULL);
  flight_detach_entity_binding(NULL);
  check(flight_get_entity_binding(NULL) == NULL, "a NULL node has no binding");
  check(!flight_has_entity_binding(NULL), "a NULL node reports no binding");
  check(flight_get_entity_binding_context(NULL) == NULL, "a NULL binding lends no context");

  flight_free_node(child);
  flight_free_node(shape);
  flight_free_node(sprite);
  if (failures != 0) {
    return 1;
  }
  printf("flight-ffi entity binding: ok\n");
  return 0;
}
