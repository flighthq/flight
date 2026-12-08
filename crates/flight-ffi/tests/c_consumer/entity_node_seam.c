/* Strict C use of the entity runtime through FlightNode, the one dyn Entity seam. The uid and the
 * runtime live on the node, not on the handle: a second handle to the same node, taken from its
 * child, reads the uid the first handle minted and sees a uid the second one writes. A fresh node
 * has no runtime until a uid is read or written, distinct nodes mint distinct uids, stripping the
 * runtime leaves the node unchanged, and NULL or non-UTF-8 inputs are refused without writing. */

#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "flight_ffi.h"

static int check(int ok, const char *what) {
  if (!ok) {
    printf("flight-ffi entity node seam: FAILED %s\n", what);
  }
  return ok;
}

static int check_generic_entity_construction(void) {
  int ok = 1;
  void *allocated = flight_allocate_sampler_entity();
  ok &= check(allocated != NULL, "allocateEntity returns an owned sampler");
  uint64_t allocated_id = flight_get_sampler_entity_id(allocated);
  ok &= check(allocated_id != 0, "allocateEntity gives the sampler a nonzero identity");
  ok &= check(flight_get_sampler_anisotropy(allocated) == 1.0f,
              "allocateEntity uses the Sampler default");
  ok &= check(flight_set_sampler_anisotropy(allocated, 7.5f) == 7.5f,
              "the allocated sampler is mutable");

  void *cloned = flight_clone_sampler_entity(allocated);
  ok &= check(cloned != NULL && flight_get_sampler_anisotropy(cloned) == 7.5f,
              "cloneEntity copies public sampler fields");
  uint64_t cloned_id = flight_get_sampler_entity_id(cloned);
  ok &= check(cloned_id != 0 && cloned_id != allocated_id,
              "cloneEntity creates a fresh allocation identity");

  void *guarded = flight_create_guarded_sampler_entity(cloned);
  ok &= check(guarded != NULL && flight_get_sampler_anisotropy(guarded) == 7.5f,
              "createGuardedEntity preserves public sampler fields");
  ok &= check(flight_get_sampler_entity_id(guarded) == cloned_id,
              "createGuardedEntity moves the same entity allocation");

  ok &= check(flight_clone_sampler_entity(NULL) == NULL &&
                  flight_create_guarded_sampler_entity(NULL) == NULL &&
                  flight_get_sampler_entity_id(NULL) == 0,
              "generic entity projections refuse NULL");
  flight_free_sampler(guarded);
  flight_free_sampler(allocated);
  return ok;
}

int main(void) {
  int ok = check_generic_entity_construction();
  FlightNode *root = flight_create_display_object();
  FlightNode *child = flight_create_display_object();
  FlightNode *other = flight_create_display_object();
  flight_free_node(flight_add_node_child(root, child));
  FlightNode *parent = flight_get_node_parent(child);
  ok &= check(root != NULL && child != NULL && other != NULL && parent != NULL && parent != root,
              "a second handle to the root");

  ok &= check(!flight_has_entity_runtime(root) && !flight_has_entity_runtime(parent),
              "a fresh node has no entity runtime");
  char *minted = flight_get_entity_uid(root);
  ok &= check(minted != NULL && strlen(minted) > 0, "reading a uid mints one");
  ok &= check(flight_has_entity_runtime(root) && flight_has_entity_runtime(parent),
              "the minted uid creates the node's runtime for every handle");
  char *again = flight_get_entity_uid(parent);
  ok &= check(again != NULL && strcmp(again, minted) == 0, "another handle reads the same uid");
  char *other_uid = flight_get_entity_uid(other);
  ok &= check(other_uid != NULL && strcmp(other_uid, minted) != 0, "distinct nodes mint distinct uids");

  ok &= check(flight_set_entity_uid(parent, "scene-root"), "a uid writes through another handle");
  char *written = flight_get_entity_uid(root);
  ok &= check(written != NULL && strcmp(written, "scene-root") == 0, "the written uid is the node's");

  const char invalid[] = {(char)0xff, (char)0xfe, 0};
  ok &= check(!flight_set_entity_uid(root, invalid), "a uid that is not UTF-8 is refused");
  ok &= check(!flight_set_entity_uid(root, NULL) && !flight_set_entity_uid(NULL, "x"),
              "NULL inputs are refused");
  char *kept = flight_get_entity_uid(root);
  ok &= check(kept != NULL && strcmp(kept, "scene-root") == 0, "refused writes change nothing");
  ok &= check(flight_get_entity_uid(NULL) == NULL && !flight_has_entity_runtime(NULL) &&
                  flight_strip_entity_runtime(NULL) == NULL,
              "a NULL node has no entity");
  ok &= check(!flight_has_entity_runtime(child), "a child keeps its own empty runtime");

  void *stripped = flight_strip_entity_runtime(root);
  ok &= check(stripped != NULL, "the stripped entity value");
  flight_free_entity_without_runtime(stripped);
  char *after = flight_get_entity_uid(parent);
  ok &= check(flight_has_entity_runtime(root) && after != NULL && strcmp(after, "scene-root") == 0,
              "stripping leaves the node's runtime");

  flight_free_string(after);
  flight_free_string(kept);
  flight_free_string(written);
  flight_free_string(other_uid);
  flight_free_string(again);
  flight_free_string(minted);
  flight_free_node(parent);
  flight_free_node(other);
  flight_free_node(child);
  flight_free_node(root);
  if (ok) {
    printf("flight-ffi entity node seam: ok\n");
  }
  return ok ? 0 : 1;
}
