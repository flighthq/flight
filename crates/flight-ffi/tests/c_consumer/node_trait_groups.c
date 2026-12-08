/* Strict C node trait groups. C builds a HasBlendMode or HasTransform3D record and its options,
 * applies the trait initializer, and reads back exactly what the initializer wrote: defaults with
 * no options, copies of every present option otherwise. Geometry crosses by copy through
 * caller-owned Vector3 and Quaternion handles, so later edits to the options never reach the
 * record. Runtime-tier initializers project through FlightNode, the concrete carrier that owns
 * those private records; the last section exercises both node families and their world readers. */

#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "flight_ffi.h"

#define CHECK(condition)                                                                        \
  do {                                                                                          \
    if (!(condition)) {                                                                         \
      fprintf(stderr, "check failed at line %d: %s\n", __LINE__, #condition);                    \
      return 1;                                                                                 \
    }                                                                                           \
  } while (0)

static bool text_equals(char *owned, const char *expected) {
  bool equal = owned != NULL && strcmp(owned, expected) == 0;
  flight_free_string(owned);
  return equal;
}

static bool vector3_equals(void *vector, double x, double y, double z) {
  return flight_get_vector3_x(vector) == x && flight_get_vector3_y(vector) == y &&
         flight_get_vector3_z(vector) == z;
}

static bool quaternion_equals(void *quaternion, double x, double y, double z, double w) {
  return flight_get_quaternion_x(quaternion) == x && flight_get_quaternion_y(quaternion) == y &&
         flight_get_quaternion_z(quaternion) == z && flight_get_quaternion_w(quaternion) == w;
}

static int check_blend_mode(void) {
  void *record = flight_create_has_blend_mode();
  void *options = flight_create_has_blend_mode_options();
  CHECK(record != NULL && options != NULL);
  CHECK(!flight_has_has_blend_mode_blend_mode(record));
  CHECK(flight_get_has_blend_mode_blend_mode(record) == NULL);
  CHECK(!flight_has_has_blend_mode_options_blend_mode(options));

  /* A present option is copied into the record. */
  CHECK(flight_set_has_blend_mode_options_blend_mode(options, "multiply"));
  CHECK(text_equals(flight_get_has_blend_mode_options_blend_mode(options), "multiply"));
  flight_init_blend_mode_trait(record, options);
  CHECK(flight_has_has_blend_mode_blend_mode(record));
  CHECK(text_equals(flight_get_has_blend_mode_blend_mode(record), "multiply"));
  CHECK(flight_set_has_blend_mode_options_blend_mode(options, "screen"));
  CHECK(text_equals(flight_get_has_blend_mode_blend_mode(record), "multiply"));

  /* An absent option, or no options at all, restores the absent default. */
  CHECK(flight_clear_has_blend_mode_options_blend_mode(options));
  flight_init_blend_mode_trait(record, options);
  CHECK(!flight_has_has_blend_mode_blend_mode(record));
  CHECK(flight_set_has_blend_mode_blend_mode(record, "add"));
  CHECK(text_equals(flight_get_has_blend_mode_blend_mode(record), "add"));
  flight_init_blend_mode_trait(record, NULL);
  CHECK(!flight_has_has_blend_mode_blend_mode(record));
  CHECK(flight_set_has_blend_mode_blend_mode(record, "add"));
  CHECK(flight_clear_has_blend_mode_blend_mode(record));
  CHECK(!flight_has_has_blend_mode_blend_mode(record));

  /* NULL handles and text are refused without changing anything. */
  CHECK(!flight_set_has_blend_mode_blend_mode(record, NULL));
  CHECK(!flight_set_has_blend_mode_blend_mode(NULL, "add"));
  CHECK(!flight_has_has_blend_mode_blend_mode(NULL));
  CHECK(!flight_clear_has_blend_mode_options_blend_mode(NULL));
  CHECK(flight_get_has_blend_mode_options_blend_mode(NULL) == NULL);
  flight_init_blend_mode_trait(NULL, options);

  flight_free_has_blend_mode_options(options);
  flight_free_has_blend_mode(record);
  return 0;
}

static int check_transform3d(void) {
  void *record = flight_create_has_transform_3d();
  void *options = flight_create_has_transform_3d_options();
  void *position = flight_create_vector3(9.0, 9.0, 9.0);
  void *rotation = flight_create_quaternion(9.0, 9.0, 9.0, 9.0);
  void *scale = flight_create_vector3(9.0, 9.0, 9.0);
  CHECK(record != NULL && options != NULL && position != NULL && rotation != NULL &&
        scale != NULL);

  /* A new record starts at the trait defaults. */
  CHECK(flight_get_has_transform_3d_position(record, position));
  CHECK(vector3_equals(position, 0.0, 0.0, 0.0));
  CHECK(flight_get_has_transform_3d_rotation(record, rotation));
  CHECK(quaternion_equals(rotation, 0.0, 0.0, 0.0, 1.0));
  CHECK(flight_get_has_transform_3d_scale(record, scale));
  CHECK(vector3_equals(scale, 1.0, 1.0, 1.0));

  /* Present options are copied; absent ones take their defaults. */
  void *option_position = flight_create_vector3(1.0, 2.0, 3.0);
  void *option_scale = flight_create_vector3(2.0, 4.0, 8.0);
  CHECK(!flight_has_has_transform_3d_options_position(options));
  CHECK(!flight_get_has_transform_3d_options_position(options, position));
  CHECK(flight_set_has_transform_3d_options_position(options, option_position));
  CHECK(flight_set_has_transform_3d_options_scale(options, option_scale));
  CHECK(flight_has_has_transform_3d_options_position(options));
  CHECK(!flight_has_has_transform_3d_options_rotation(options));
  flight_set_vector3_x(option_position, 100.0);
  CHECK(flight_get_has_transform_3d_options_position(options, position));
  CHECK(vector3_equals(position, 1.0, 2.0, 3.0));

  void *tilted = flight_create_quaternion(0.5, 0.5, 0.5, 0.5);
  CHECK(flight_set_has_transform_3d_rotation(record, tilted));
  flight_init_transform3d_trait(record, options);
  CHECK(flight_get_has_transform_3d_position(record, position));
  CHECK(vector3_equals(position, 1.0, 2.0, 3.0));
  CHECK(flight_get_has_transform_3d_rotation(record, rotation));
  CHECK(quaternion_equals(rotation, 0.0, 0.0, 0.0, 1.0));
  CHECK(flight_get_has_transform_3d_scale(record, scale));
  CHECK(vector3_equals(scale, 2.0, 4.0, 8.0));

  /* The record owns its copies: editing the options afterwards does not reach it. */
  CHECK(flight_set_has_transform_3d_options_rotation(options, tilted));
  CHECK(flight_clear_has_transform_3d_options_scale(options));
  CHECK(!flight_has_has_transform_3d_options_scale(options));
  CHECK(flight_get_has_transform_3d_scale(record, scale));
  CHECK(vector3_equals(scale, 2.0, 4.0, 8.0));
  flight_init_transform3d_trait(record, options);
  CHECK(flight_get_has_transform_3d_rotation(record, rotation));
  CHECK(quaternion_equals(rotation, 0.5, 0.5, 0.5, 0.5));
  CHECK(flight_get_has_transform_3d_scale(record, scale));
  CHECK(vector3_equals(scale, 1.0, 1.0, 1.0));

  /* No options restores every default. Setters copy in. */
  CHECK(flight_set_has_transform_3d_position(record, option_scale));
  flight_init_transform3d_trait(record, NULL);
  CHECK(flight_get_has_transform_3d_position(record, position));
  CHECK(vector3_equals(position, 0.0, 0.0, 0.0));
  CHECK(flight_get_has_transform_3d_rotation(record, rotation));
  CHECK(quaternion_equals(rotation, 0.0, 0.0, 0.0, 1.0));

  /* NULL handles are refused without writing. */
  CHECK(!flight_get_has_transform_3d_position(record, NULL));
  CHECK(!flight_get_has_transform_3d_position(NULL, position));
  CHECK(!flight_set_has_transform_3d_scale(record, NULL));
  CHECK(!flight_set_has_transform_3d_options_position(NULL, option_position));
  CHECK(!flight_has_has_transform_3d_options_position(NULL));
  CHECK(!flight_clear_has_transform_3d_options_position(NULL));
  flight_init_transform3d_trait(NULL, options);

  flight_free_quaternion(tilted);
  flight_free_vector3(option_scale);
  flight_free_vector3(option_position);
  flight_free_vector3(scale);
  flight_free_quaternion(rotation);
  flight_free_vector3(position);
  flight_free_has_transform3_doptions(options);
  flight_free_has_transform3_d(record);
  return 0;
}

static int check_runtime_projections(void) {
  FlightNode *node = flight_create_node3d(NULL);
  void *appearance = flight_create_scene3d_appearance_state();
  CHECK(node != NULL && appearance != NULL);
  CHECK(!flight_init_node_appearance_runtime_trait(NULL));
  CHECK(!flight_init_node_bounds_rectangle_runtime_trait(NULL));
  CHECK(!flight_init_node_transform2_d_runtime_trait(NULL));
  CHECK(!flight_init_node_transform3_d_runtime_trait(NULL));
  CHECK(flight_init_node_appearance_runtime_trait(node));
  CHECK(!flight_init_node_bounds_rectangle_runtime_trait(node));
  CHECK(!flight_init_node_transform2_d_runtime_trait(node));
  CHECK(flight_init_node_transform3_d_runtime_trait(node));
  CHECK(flight_get_node3d_world_alpha(node, appearance) == 1.0f);
  CHECK(flight_set_node3d_alpha(node, 0.25f));
  CHECK(flight_get_node3d_world_alpha(node, appearance) == 0.25f);
  CHECK(!flight_is_node_local_matrix4_detached(node));
  void *world = flight_get_node_world_matrix4(node);
  CHECK(world != NULL);
  for (size_t row = 0; row < 4; row++) {
    for (size_t column = 0; column < 4; column++) {
      CHECK(flight_get_matrix4_element(world, row, column) == (row == column ? 1.0 : 0.0));
    }
  }
  flight_free_matrix4(world);

  FlightNode *node2d = flight_create_display_object();
  CHECK(node2d != NULL);
  CHECK(flight_init_node_appearance_runtime_trait(node2d));
  CHECK(flight_init_node_bounds_rectangle_runtime_trait(node2d));
  CHECK(flight_init_node_transform2_d_runtime_trait(node2d));
  CHECK(!flight_init_node_transform3_d_runtime_trait(node2d));
  CHECK(flight_set_node2d_x(node2d, 7.0));
  CHECK(flight_init_node_transform2_d_runtime_trait(node2d));
  void *world2d = flight_get_node_world_matrix(node2d);
  CHECK(world2d != NULL);
  CHECK(flight_get_matrix_tx(world2d) == 7.0);
  flight_free_matrix(world2d);
  flight_free_node(node2d);

  flight_free_scene3d_appearance_state(appearance);
  flight_free_node(node);
  return 0;
}

int main(void) {
  if (check_blend_mode() != 0 || check_transform3d() != 0 || check_runtime_projections() != 0) {
    return 1;
  }
  printf("flight-ffi node trait groups: ok\n");
  return 0;
}
