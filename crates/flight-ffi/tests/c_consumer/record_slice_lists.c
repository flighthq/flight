/* Passes several opaque SDK records to a consumer that reads them as one contiguous array: two
 * Vector3 points built independently from C are copied into a caller-owned Vector3 list, the points
 * are released, and the list's data and length bound an AABB that must span both. A list copies an
 * element of itself, NULL lists and elements are refused, an empty list lends no data, and the
 * consumer's one-element form with a producer handle still works. Every handle is released once. */

#include <math.h>
#include <stdbool.h>
#include <stdio.h>

#include "flight_ffi.h"

static int failures = 0;

static void check(bool ok, const char *what) {
  if (!ok) {
    printf("flight-ffi record slice lists: FAILED %s\n", what);
    failures += 1;
  }
}

static bool near(double actual, double expected) { return fabs(actual - expected) < 1e-9; }

static bool vector_is(void *vector, double x, double y, double z) {
  return near(flight_get_vector3_x(vector), x) && near(flight_get_vector3_y(vector), y) &&
         near(flight_get_vector3_z(vector), z);
}

int main(void) {
  void *points = flight_create_vector3_list();
  check(points != NULL, "an empty Vector3 list is created");
  check(flight_get_vector3_list_length(points) == 0, "a new list is empty");
  check(flight_get_vector3_list_data(points) == NULL, "an empty list lends no data");

  void *first = flight_create_vector3(-1.0, 2.0, 3.0);
  void *second = flight_create_vector3(4.0, -5.0, 6.0);
  check(flight_push_vector3_list(points, first), "the first point is appended");
  check(flight_push_vector3_list(points, second), "the second point is appended");
  flight_free_vector3(first);
  flight_free_vector3(second);
  check(!flight_push_vector3_list(NULL, points), "a NULL list is refused");
  check(!flight_push_vector3_list(points, NULL), "a NULL element is refused");
  check(flight_get_vector3_list_length(points) == 2, "refused pushes leave two points");

  /* The points were released after the push, so the list must own its copies. */
  void *aabb = flight_create_aabb(0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
  flight_set_aabb_from_points(aabb, flight_get_vector3_list_data(points),
                              flight_get_vector3_list_length(points));
  void *size = flight_create_vector3(0.0, 0.0, 0.0);
  void *center = flight_create_vector3(0.0, 0.0, 0.0);
  flight_get_aabb_size(size, aabb);
  flight_get_aabb_center(center, aabb);
  check(vector_is(size, 5.0, 7.0, 3.0), "the AABB spans both listed points");
  check(vector_is(center, 1.5, -1.5, 4.5), "the AABB is centered between both listed points");

  /* A copy list takes the first point from the list's own data, then pushes its own element. */
  void *copies = flight_create_vector3_list();
  check(flight_push_vector3_list(copies, flight_get_vector3_list_data(points)),
        "an element lent by another list is copied");
  check(flight_push_vector3_list(copies, flight_get_vector3_list_data(copies)),
        "an element of the same list is copied");
  check(flight_get_vector3_list_length(copies) == 2, "the copy list holds two points");
  flight_set_aabb_from_points(aabb, flight_get_vector3_list_data(copies),
                              flight_get_vector3_list_length(copies));
  flight_get_aabb_size(size, aabb);
  flight_get_aabb_center(center, aabb);
  check(vector_is(size, 0.0, 0.0, 0.0) && vector_is(center, -1.0, 2.0, 3.0),
        "both copies are the first point");

  /* The one-element form with a producer handle is unchanged. */
  void *single = flight_create_vector3(7.0, 8.0, 9.0);
  flight_set_aabb_from_points(aabb, single, 1);
  flight_get_aabb_center(center, aabb);
  check(vector_is(center, 7.0, 8.0, 9.0), "a single producer handle still bounds the AABB");
  flight_free_vector3(single);

  check(flight_get_vector3_list_length(NULL) == 0, "a NULL list has no length");
  check(flight_get_vector3_list_data(NULL) == NULL, "a NULL list lends no data");

  flight_free_vector3(center);
  flight_free_vector3(size);
  flight_free_aabb(aabb);
  flight_free_vector3_list(copies);
  flight_free_vector3_list(points);
  flight_free_vector3_list(NULL);

  if (failures != 0) {
    return 1;
  }
  puts("flight-ffi record slice lists: ok");
  return 0;
}
