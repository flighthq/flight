/* A node's hit area set from C decides what the SDK's hit tests report. A Rect area is read in the
 * node's local space through its current world transform, a replacement area takes effect and
 * releases the one it replaces, the Bounds area defers to the node's empty local bounds, clearing
 * the area or disabling hit testing stops the hits, and a parent's hit search finds the child
 * through its area. setNodeHitArea takes every area it is given, including one for a NULL node, so
 * no area is freed by the caller (LeakSanitizer would report any area left behind). */

#include <stdbool.h>
#include <stdio.h>

#include "flight_ffi.h"

static int failures = 0;

static void check(bool ok, const char *what) {
  if (!ok) {
    printf("flight-ffi node hit area: FAILED %s\n", what);
    failures += 1;
  }
}

static void *rect_area(double x, double y, double width, double height) {
  void *rect = flight_create_rectangle(x, y, width, height);
  void *area = flight_create_hit_area_from_rect(rect);
  flight_free_rectangle(rect);
  return area;
}

int main(void) {
  void *context = flight_create_hit_test_context();
  FlightNode *root = flight_create_node2d(NULL);
  FlightNode *button = flight_create_node2d(NULL);
  flight_free_node(flight_add_node_child(root, button));
  flight_set_node2d_x(button, 50.0);
  flight_set_node_hit_test_enabled(button, true);

  check(!flight_hit_test_graph_point(context, button, 55.0, 5.0),
        "an empty node without a hit area is not hit");

  flight_set_node_hit_area(button, rect_area(0.0, 0.0, 20.0, 20.0));
  check(flight_hit_test_graph_point(context, button, 55.0, 5.0),
        "a point inside the local Rect area hits");
  check(flight_hit_test_graph_point(context, button, 69.0, 19.0),
        "the far corner of the Rect area hits");
  check(!flight_hit_test_graph_point(context, button, 75.0, 5.0),
        "a point past the Rect area misses");
  check(!flight_hit_test_graph_point(context, button, 45.0, 5.0),
        "a point before the node misses");

  /* The area is local: moving the node, and invalidating its local transform as the SDK requires
   * after a direct field write, moves what it covers. */
  flight_set_node2d_x(button, 100.0);
  flight_invalidate_node_local_transform(button);
  check(flight_hit_test_graph_point(context, button, 105.0, 5.0) &&
            !flight_hit_test_graph_point(context, button, 55.0, 5.0),
        "the Rect area follows the node's transform");
  FlightNode *found = flight_find_graph_hit_target(context, root, 105.0, 5.0);
  check(found != NULL && flight_node_equals(found, button),
        "the parent's hit search finds the child through its area");
  flight_free_node(found);
  check(flight_find_graph_hit_target(context, root, 130.0, 5.0) == NULL,
        "the parent's hit search finds nothing outside the area");

  /* A smaller replacement takes effect; the replaced area is released by the node. */
  flight_set_node_hit_area(button, rect_area(0.0, 0.0, 5.0, 5.0));
  check(flight_hit_test_graph_point(context, button, 103.0, 3.0) &&
            !flight_hit_test_graph_point(context, button, 110.0, 5.0),
        "the replacement area is the one tested");

  flight_set_node_hit_area(button, flight_create_hit_area_from_bounds());
  check(!flight_hit_test_graph_point(context, button, 103.0, 3.0),
        "the Bounds area defers to the node's empty local bounds");

  flight_set_node_hit_area(button, rect_area(0.0, 0.0, 20.0, 20.0));
  flight_set_node_hit_test_enabled(button, false);
  check(!flight_hit_test_graph_point(context, button, 105.0, 5.0),
        "a node with hit testing disabled is not hit through its area");
  flight_set_node_hit_test_enabled(button, true);
  check(flight_hit_test_graph_point(context, button, 105.0, 5.0),
        "re-enabling hit testing restores the area");

  flight_set_node_hit_area(button, NULL);
  check(flight_get_node_hit_area(button) == NULL &&
            !flight_hit_test_graph_point(context, button, 105.0, 5.0),
        "clearing the area stops the hit");

  /* A NULL node still takes the area it is handed. */
  flight_set_node_hit_area(NULL, rect_area(0.0, 0.0, 1.0, 1.0));

  flight_free_node(button);
  flight_free_node(root);
  flight_free_hit_test_context(context);

  if (failures != 0) {
    return 1;
  }
  puts("flight-ffi node hit area: ok");
  return 0;
}
