/* Mesh geometry options cross through generated field constructors: a scalar list field is a
 * borrowed pointer and count the constructor copies, and the options are consumed by the call
 * that builds the geometry, including a call that refuses them (LeakSanitizer would report any
 * options left behind). A unit quad with explicit indices is built from attributes, with normals
 * computed or supplied and uvs carried through, then rebuilt from its interleaved vertices with
 * 16-bit, 32-bit and absent indices and two subsets. Short normals or uvs, an index past the last
 * position, NULL options and a NULL layout are refused. */

#include <math.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>

#include "flight_ffi.h"

static int failures = 0;

static void check(bool ok, const char *what) {
  if (!ok) {
    printf("flight-ffi mesh geometry options: FAILED %s\n", what);
    failures += 1;
  }
}

static bool near(double actual, double expected) { return fabs(actual - expected) < 1e-6; }

static double QUAD_POSITIONS[12] = {0, 0, 0, 1, 0, 0, 1, 1, 0, 0, 1, 0};
static float QUAD_UVS[8] = {0, 0, 1, 0, 1, 1, 0, 1};
static uint32_t QUAD_INDICES[6] = {0, 1, 2, 0, 2, 3};

static bool vector3_is(void *vector, double x, double y, double z) {
  return near(flight_get_vector3_x(vector), x) && near(flight_get_vector3_y(vector), y) &&
         near(flight_get_vector3_z(vector), z);
}

static bool triangle_is(void *geometry, uint32_t triangle, uint32_t i0, uint32_t i1, uint32_t i2) {
  void *corner = flight_create_mesh_triangle_vertex_indices(9, 9, 9);
  bool found = flight_get_mesh_geometry_triangle_vertex_indices(corner, geometry, triangle) &&
               flight_get_mesh_triangle_vertex_indices_i0(corner) == i0 &&
               flight_get_mesh_triangle_vertex_indices_i1(corner) == i1 &&
               flight_get_mesh_triangle_vertex_indices_i2(corner) == i2;
  flight_free_mesh_triangle_vertex_indices(corner);
  return found;
}

/* Quad attribute options; normals_len 0 leaves normals absent, otherwise every normal is n. */
static void *create_quad_options(size_t normals_len, double n, size_t uvs_len,
                                 uint32_t *indices, size_t indices_len) {
  void *options = flight_create_mesh_geometry_from_attributes_options(QUAD_POSITIONS, 12);
  double normals[12];
  for (size_t index = 0; index < 12; index += 1) {
    normals[index] = index % 3 == 2 ? n : 0.0;
  }
  if (options != NULL && normals_len > 0) {
    flight_set_mesh_geometry_from_attributes_options_normals(options, normals, normals_len);
  }
  if (options != NULL && uvs_len > 0) {
    flight_set_mesh_geometry_from_attributes_options_uvs(options, QUAD_UVS, uvs_len);
  }
  if (options != NULL && indices != NULL) {
    flight_set_mesh_geometry_from_attributes_options_indices(options, indices, indices_len);
  }
  return options;
}

static void check_from_attributes(void) {
  void *position = flight_create_vector3(0, 0, 0);
  void *normal = flight_create_vector3(0, 0, 0);
  void *uv = flight_create_vector2(0, 0);

  void *quad = flight_create_mesh_geometry_from_attributes(
      create_quad_options(0, 0.0, 8, QUAD_INDICES, 6));
  check(quad != NULL, "an indexed quad is built from attributes");
  check(flight_get_mesh_geometry_vertex_count(quad) == 4 &&
            flight_get_mesh_geometry_index_count(quad) == 6 &&
            flight_get_mesh_geometry_triangle_count(quad) == 2,
        "the quad has four vertices, six indices and two triangles");
  check(triangle_is(quad, 1, 0, 2, 3), "the second triangle keeps its authored indices");
  check(flight_get_mesh_geometry_vertex_position(position, quad, 2) &&
            vector3_is(position, 1, 1, 0),
        "the third vertex keeps its position");
  check(flight_get_mesh_geometry_vertex_normal(normal, quad, 0) && vector3_is(normal, 0, 0, 1),
        "absent normals are computed facing +z");
  check(flight_get_mesh_geometry_vertex_uv0(uv, quad, 2) && near(flight_get_vector2_x(uv), 1) &&
            near(flight_get_vector2_y(uv), 1),
        "uvs are carried into the vertices");
  check(!flight_get_mesh_geometry_vertex_position(position, quad, 4),
        "a vertex past the end is not read");

  void *flipped = flight_create_mesh_geometry_from_attributes(
      create_quad_options(12, -1.0, 0, QUAD_INDICES, 6));
  check(flipped != NULL && flight_get_mesh_geometry_vertex_normal(normal, flipped, 3) &&
            vector3_is(normal, 0, 0, -1),
        "supplied normals are kept rather than computed");

  /* Every refused call still consumes its options. */
  check(flight_create_mesh_geometry_from_attributes(
            create_quad_options(9, 1.0, 0, QUAD_INDICES, 6)) == NULL,
        "normals for only three of four positions are refused");
  check(flight_create_mesh_geometry_from_attributes(
            create_quad_options(0, 0.0, 6, QUAD_INDICES, 6)) == NULL,
        "uvs for only three of four positions are refused");
  uint32_t past_end[3] = {0, 1, 4};
  check(flight_create_mesh_geometry_from_attributes(create_quad_options(0, 0.0, 0, past_end, 3)) ==
            NULL,
        "an index past the last position is refused");
  check(flight_create_mesh_geometry_from_attributes(NULL) == NULL, "NULL options are refused");
  check(!flight_set_mesh_geometry_from_attributes_options_indices(NULL, QUAD_INDICES, 6),
        "indices on NULL options are refused");

  float vertices[64];
  size_t vertices_len = 0;
  check(flight_get_mesh_geometry_vertices(quad, vertices, 64, &vertices_len) && vertices_len == 48,
        "the quad interleaves twelve floats per vertex");
  void *layout = flight_canonical_mesh_geometry_layout();

  /* 16-bit indices and two subsets of one triangle each. */
  void *options = flight_create_mesh_geometry_options(vertices, vertices_len, layout);
  uint16_t short_indices[6] = {0, 1, 2, 0, 2, 3};
  uint32_t counts[2] = {3, 3};
  uint32_t offsets[2] = {0, 3};
  check(options != NULL && flight_set_mesh_geometry_options_indices_u16(options, short_indices, 6) &&
            flight_set_mesh_geometry_options_subsets(options, counts, offsets, 2),
        "16-bit indices and two subsets are set");
  void *rebuilt = flight_create_mesh_geometry(options);
  check(rebuilt != NULL && flight_get_mesh_geometry_vertex_count(rebuilt) == 4 &&
            flight_get_mesh_geometry_index_count(rebuilt) == 6 &&
            flight_get_mesh_geometry_triangle_count(rebuilt) == 2,
        "the interleaved quad rebuilds with its indices");
  check(flight_get_mesh_geometry_subset_triangle_count(rebuilt, 0) == 1 &&
            flight_get_mesh_geometry_subset_triangle_count(rebuilt, 1) == 1 &&
            flight_get_mesh_geometry_triangle_subset_index(rebuilt, 1) == 1,
        "each subset holds one triangle");
  check(triangle_is(rebuilt, 1, 0, 2, 3) &&
            flight_get_mesh_geometry_vertex_position(position, rebuilt, 3) &&
            vector3_is(position, 0, 1, 0),
        "the rebuilt quad keeps its triangles and positions");

  options = flight_create_mesh_geometry_options(vertices, vertices_len, layout);
  check(flight_set_mesh_geometry_options_indices_u32(options, QUAD_INDICES, 6),
        "32-bit indices are set");
  void *wide = flight_create_mesh_geometry(options);
  check(wide != NULL && flight_get_mesh_geometry_index_count(wide) == 6 && triangle_is(wide, 1, 0, 2, 3),
        "32-bit indices build the same triangles");

  void *loose = flight_create_mesh_geometry(
      flight_create_mesh_geometry_options(vertices, vertices_len, layout));
  check(loose != NULL && flight_get_mesh_geometry_vertex_count(loose) == 4 &&
            flight_get_mesh_geometry_triangle_count(loose) == 1,
        "without indices four vertices form one whole triangle");

  check(flight_create_mesh_geometry(NULL) == NULL, "NULL geometry options are refused");
  check(flight_create_mesh_geometry_options(vertices, vertices_len, NULL) == NULL,
        "a NULL layout is refused");
  options = flight_create_mesh_geometry_options(vertices, vertices_len, layout);
  check(!flight_set_mesh_geometry_options_indices_u16(options, NULL, 3) &&
            !flight_set_mesh_geometry_options_indices_u32(NULL, QUAD_INDICES, 6),
        "NULL index values or options are refused");
  flight_free_mesh_geometry_options(options);

  flight_free_mesh_geometry(loose);
  flight_free_mesh_geometry(wide);
  flight_free_mesh_geometry(rebuilt);
  flight_free_vertex_attribute_layout_ref(layout);
  flight_free_mesh_geometry(flipped);
  flight_free_mesh_geometry(quad);
  flight_free_vector2(uv);
  flight_free_vector3(normal);
  flight_free_vector3(position);
}

int main(void) {
  double positions[9] = {0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0};
  void *options = flight_create_mesh_geometry_from_attributes_options(positions, 9);
  check(options != NULL, "build options from a position list");
  /* The constructor copied the list, so the caller's array may change afterwards. */
  positions[0] = 42.0;
  void *geometry = flight_create_mesh_geometry_from_attributes(options);
  check(geometry != NULL, "build a geometry from the options");
  check(flight_get_mesh_geometry_vertex_count(geometry) == 3, "three positions are three vertices");
  flight_free_mesh_geometry(geometry);

  check(flight_create_mesh_geometry_from_attributes_options(NULL, 3) == NULL,
        "a NULL list with a nonzero count is refused");
  void *empty = flight_create_mesh_geometry_from_attributes_options(NULL, 0);
  check(empty != NULL, "an empty list is allowed");
  flight_free_mesh_geometry_from_attributes_options(empty);
  check_from_attributes();

  if (failures != 0) {
    return 1;
  }
  printf("flight-ffi mesh geometry options: ok\n");
  return 0;
}
