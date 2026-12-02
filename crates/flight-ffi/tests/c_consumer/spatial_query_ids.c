/* Strict C use of spatial queries through the caller-owned Vec<i32> handle. The caller creates the
 * id list, each query replaces its contents with the matching object ids, and the caller reads them
 * back by index and frees the list. A list of another family or NULL is refused without effect. */

#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>

#include "flight_ffi.h"

static int check(int ok, const char *what) {
  if (!ok) {
    printf("flight-ffi spatial query ids: FAILED %s\n", what);
  }
  return ok;
}

static void *aabb(double min_x, double min_y, double max_x, double max_y) {
  void *out = flight_create_spatial_aabb_2d();
  flight_set_spatial_aabb2_d_min_x(out, min_x);
  flight_set_spatial_aabb2_d_min_y(out, min_y);
  flight_set_spatial_aabb2_d_max_x(out, max_x);
  flight_set_spatial_aabb2_d_max_y(out, max_y);
  return out;
}

static bool contains(void *ids, int32_t id) {
  for (size_t i = 0; i < flight_vec_i32_len(ids); ++i) {
    if (*(const int32_t *)flight_vec_i32_get(ids, i) == id) {
      return true;
    }
  }
  return false;
}

int main(void) {
  int ok = 1;
  void *index = flight_create_spatial_index_2d(NULL);
  void *near = aabb(0.0, 0.0, 10.0, 10.0);
  void *overlap = aabb(5.0, 5.0, 15.0, 15.0);
  void *far = aabb(500.0, 500.0, 510.0, 510.0);
  ok &= check(flight_insert_spatial_object_2d(index, 1, near) &&
                  flight_insert_spatial_object_2d(index, 2, overlap) &&
                  flight_insert_spatial_object_2d(index, 3, far),
              "insert");

  /* A stale id pushed before the query is replaced, not appended to. */
  void *ids = flight_vec_i32_create();
  int32_t stale = 99;
  ok &= check(flight_vec_i32_push(ids, &stale) && flight_vec_i32_len(ids) == 1, "push stale id");
  void *region = aabb(-1.0, -1.0, 20.0, 20.0);
  flight_query_spatial_region_2d(ids, index, region);
  ok &= check(flight_vec_i32_len(ids) == 2 && contains(ids, 1) && contains(ids, 2) &&
                  !contains(ids, 3) && !contains(ids, 99),
              "region query replaces the list with the overlapping ids");

  flight_query_spatial_point_2d(ids, index, 12.0, 12.0);
  ok &= check(flight_vec_i32_len(ids) == 1 && contains(ids, 2), "point query");
  flight_query_spatial_point_2d(ids, index, 200.0, 200.0);
  ok &= check(flight_vec_i32_len(ids) == 0 && flight_vec_i32_get(ids, 0) == NULL,
              "an empty result empties the list");

  flight_remove_spatial_object_2d(index, 2);
  flight_query_spatial_region_2d(ids, index, region);
  ok &= check(flight_vec_i32_len(ids) == 1 && contains(ids, 1), "removed ids are not reported");

  /* Another list family and NULL are refused without touching the index. */
  void *other = flight_vec_usize_create();
  flight_query_spatial_region_2d(other, index, region);
  flight_query_spatial_region_2d(NULL, index, region);
  ok &= check(flight_vec_usize_len(other) == 0 && flight_vec_i32_len(other) == 0,
              "other-family list is refused");
  flight_vec_usize_free(other);

  flight_vec_i32_free(ids);
  flight_vec_i32_free(NULL);
  flight_free_spatial_aabb2_d(region);
  flight_free_spatial_aabb2_d(far);
  flight_free_spatial_aabb2_d(overlap);
  flight_free_spatial_aabb2_d(near);
  flight_free_spatial_index2_d(index);

  if (ok) {
    printf("flight-ffi spatial query ids: ok\n");
  }
  return ok ? 0 : 1;
}
