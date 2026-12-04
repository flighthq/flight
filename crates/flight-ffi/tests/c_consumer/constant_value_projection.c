/* Strict-C proof for public values projected through the emitted header: an owned-carrier value is
 * a fresh copy per call, a record static is lent by one stable address, a text list and a Ref list
 * cross as a length and indexed elements, a value namespace crosses as keys and values, an enum
 * type value crosses as one accessor per variant, a shared Ref value and a closure handle register
 * through their consumers, a function constant registers as a handler value, and a function list
 * is invoked in place on a registry C owns. */

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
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

  size_t modes = flight_get_blend_mode_len();
  check(modes > 0, "blend mode namespace count");
  char *mode_name = flight_get_blend_mode_key_at(0);
  char *mode_value = flight_get_blend_mode_value_at(0);
  check(mode_name != NULL && strcmp(mode_name, "Add") == 0, "first blend mode name");
  check(mode_value != NULL && mode_value[0] != '\0', "first blend mode value");
  flight_free_string(mode_name);
  flight_free_string(mode_value);
  check(flight_get_blend_mode_key_at(modes) == NULL, "blend mode name past the end");

  check(flight_get_fog_modifier_mode_exponential() != flight_get_fog_modifier_mode_linear(),
        "fog modifier mode variants are distinct");

  void *svg = flight_create_svg_registry();
  size_t svg_handlers = flight_get_svg_all_element_handlers_len();
  check(svg_handlers > 0, "svg element handler count");
  void *svg_handler = flight_get_svg_all_element_handlers_at(0);
  flight_register_svg_element_handler(svg, "projected-element", svg_handler);
  /* The registry holds its own share of the closure. */
  flight_free_svg_element_handler(svg_handler);
  void *registered = flight_get_svg_element_handler(svg, "projected-element");
  check(registered != NULL, "registered svg element handler resolves by kind");
  flight_free_svg_element_handler(registered);
  check(flight_get_svg_all_element_handlers_at(svg_handlers) == NULL, "svg handler past the end");
  flight_free_svg_registry(svg);

  void *rive = flight_create_rive_import_registry();
  size_t registrars = flight_get_rive_all_registrars_len();
  for (size_t index = 0; index < registrars; index += 1) {
    check(flight_call_rive_all_registrars_at(index, rive), "rive registrar runs");
  }
  check(!flight_call_rive_all_registrars_at(registrars, rive), "rive registrar past the end");
  check(!flight_call_rive_all_registrars_at(0, NULL), "rive registrar refuses NULL");
  flight_free_rive_import_registry(rive);

  uint32_t tag = 0;
  check(flight_get_swf_tag_names_key_at(0, &tag), "first swf tag key");
  double normal[3] = {0.0, 0.0, 0.0};
  check(flight_get_md2_anorms_at(0, normal), "first md2 normal");
  check(normal[0] * normal[0] + normal[1] * normal[1] + normal[2] * normal[2] > 0.9,
        "md2 normal is unit length");

  void *spine = flight_create_spine_binary_registry();
  void *reader = flight_get_spine_binary_bones_section_reader();
  check(reader != NULL, "spine bones reader crosses as a handler value");
  flight_register_spine_binary_section_handler(spine, "projected-bones", reader);
  flight_free_spine_binary_section_handler(reader);
  check(flight_get_spine_binary_registry_section_handlers_len(spine) > 0, "spine reader registered");
  flight_free_spine_binary_registry(spine);

  size_t resolvers = flight_get_standard_wgpu_texture_resolvers_len();
  check(resolvers > 0, "standard wgpu texture resolver kinds");
  for (size_t index = 0; index < resolvers; index += 1) {
    char *kind = flight_get_standard_wgpu_texture_resolvers_key_at(index);
    check(kind != NULL && kind[0] != '\0', "texture resolver kind");
    flight_free_string(kind);
    check(flight_get_standard_wgpu_texture_resolvers_value_at(index) != NULL, "lent texture resolver");
  }
  check(flight_get_standard_wgpu_texture_resolvers_value_at(resolvers) == NULL,
        "texture resolver past the end");

  if (failures != 0) {
    return 1;
  }
  printf("flight-ffi constant value projection: ok\n");
  return 0;
}
