/* Strict-C proof for public values projected through the emitted header: an owned-carrier value is
 * a fresh copy per call, a record static is lent by one stable address, a text list and a Ref list
 * cross as a length and indexed elements, and a shared Ref value registers through its consumer. */

#include <stdbool.h>
#include <stddef.h>
#include <stdio.h>
#include <string.h>

#include "flight_ffi.h"

static int failures = 0;

static void check(bool ok, const char *what) {
  if (!ok) {
    printf("flight-ffi constant value projection: FAILED %s\n", what);
    failures += 1;
  }
}

int main(void) {
  void *first = flight_get_matrix_identity();
  void *second = flight_get_matrix_identity();
  check(first != NULL && first != second, "matrix identity copies are distinct");
  check(flight_get_matrix_tx(first) == 0.0, "matrix identity tx");
  flight_set_matrix_tx(first, 5.0);
  check(flight_get_matrix_tx(second) == 0.0, "a written copy leaves the next copy untouched");
  flight_free_matrix(first);
  flight_free_matrix(second);

  check(flight_get_physics_3d_hinge_joint_solver() != NULL, "hinge solver is lent");
  check(flight_get_physics_3d_hinge_joint_solver() == flight_get_physics_3d_hinge_joint_solver(),
        "hinge solver is lent by one address");

  size_t names = flight_get_md2_feature_names_len();
  check(names == 3, "md2 feature name count");
  char *name = flight_get_md2_feature_names_at(0);
  check(name != NULL && strcmp(name, "Mesh") == 0, "first md2 feature name");
  flight_free_string(name);
  check(flight_get_md2_feature_names_at(names) == NULL, "md2 feature name past the end");

  size_t handlers = flight_get_md2_all_section_handlers_len();
  check(handlers > 0, "md2 section handler count");
  for (size_t index = 0; index < handlers; index += 1) {
    void *handler = flight_get_md2_all_section_handlers_at(index);
    check(handler != NULL, "md2 section handler element");
    flight_free_md2_section_handler_ref(handler);
  }
  check(flight_get_md2_all_section_handlers_at(handlers) == NULL, "md2 handler past the end");

  void *registry = flight_create_modifier_registry();
  void *definition = flight_get_fog_modifier_definition();
  flight_register_modifier(registry, definition);
  /* The registry holds its own share: the caller's handle may go first. */
  flight_free_modifier_definition_ref(definition);
  char *kind = flight_get_fog_modifier_kind();
  void *resolved = flight_resolve_modifier(registry, kind);
  check(resolved != NULL, "registered fog modifier resolves by kind");
  flight_free_modifier_definition_ref(resolved);
  flight_free_string(kind);
  flight_free_modifier_registry(registry);

  if (failures != 0) {
    return 1;
  }
  printf("flight-ffi constant value projection: ok\n");
  return 0;
}
