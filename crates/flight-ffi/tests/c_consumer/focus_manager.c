/* Focus through the C ABI on real nodes: a focus manager over a three-stop graph sets focus, moves
 * it forward, backward and by direction, refuses a node that cannot take focus, clears it, and
 * reads it back after every step. A shared manager connects keyboard navigation to an explicit
 * navigation input and disposes it again. Every node, manager, options and disposer handle is
 * released exactly once. */

#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>

#include "flight_ffi.h"

/* FocusDirection discriminants, in declaration order. */
enum { FOCUS_DOWN = 0, FOCUS_LEFT = 1, FOCUS_RIGHT = 2, FOCUS_UP = 3 };

static int failures = 0;

static void check(bool ok, const char *what) {
  if (!ok) {
    printf("flight-ffi focus manager: FAILED %s\n", what);
    failures += 1;
  }
}

/* A focusable child of `root` at (x, y); the caller owns the returned handle. */
static FlightNode *stop(const FlightNode *root, double x, double y) {
  FlightNode *node = flight_create_display_object();
  flight_set_node_focusable(node, true);
  check(flight_set_node2d_x(node, x), "set stop x");
  check(flight_set_node2d_y(node, y), "set stop y");
  FlightNode *added = flight_add_node_child(root, node);
  check(added != NULL, "add stop to root");
  flight_free_node(added);
  return node;
}

/* Releases a node handle a focus call returned, after checking it is the node now focused. */
static void expect_moved(void *manager, FlightNode *returned, const FlightNode *expected,
                         const char *what) {
  check(returned != NULL, what);
  check(flight_is_node_focused(manager, expected), what);
  if (returned != NULL) {
    check(flight_is_node_focused(manager, returned), what);
    flight_free_node(returned);
  }
}

static void owned_manager(FlightNode *root, FlightNode *a, FlightNode *b, FlightNode *c) {
  void *options = flight_create_focus_manager_options();
  check(options != NULL, "create focus manager options");
  void *manager = flight_create_focus_manager(root, options);
  flight_free_focus_manager_options(options);
  check(manager != NULL, "create focus manager");
  check(flight_get_focus_manager_wrap(manager), "focus wraps by default");

  check(flight_get_focused_node(manager) == NULL, "nothing focused at first");
  FlightNodeArray *order = flight_get_focus_order(manager);
  check(order != NULL && flight_node_array_len(order) == 3, "three focus stops in order");
  flight_free_node_array(order);

  check(flight_set_focused_node(manager, a), "set focus on a");
  check(flight_is_node_focused(manager, a), "a is focused");
  check(!flight_is_node_focused(manager, b), "b is not focused");
  FlightNode *read = flight_get_focused_node(manager);
  check(read != NULL && flight_is_node_focused(manager, read), "read back the focused node");
  flight_free_node(read);

  expect_moved(manager, flight_focus_next_node(manager), b, "next moves a to b");
  expect_moved(manager, flight_focus_previous_node(manager), a, "previous moves b to a");
  expect_moved(manager, flight_focus_node_in_direction(manager, FOCUS_RIGHT), b,
               "right moves a to b");
  expect_moved(manager, flight_focus_node_in_direction(manager, FOCUS_LEFT), a,
               "left moves b to a");
  expect_moved(manager, flight_focus_node_in_direction(manager, FOCUS_DOWN), c,
               "down moves a to c");
  expect_moved(manager, flight_focus_node_in_direction(manager, FOCUS_UP), a, "up moves c to a");
  check(flight_focus_node_in_direction(manager, FOCUS_UP) == NULL,
        "no stop above a leaves focus");
  check(flight_is_node_focused(manager, a), "a keeps focus with nothing above it");

  flight_set_node_focusable(c, false);
  check(!flight_set_focused_node(manager, c), "a node that cannot take focus is refused");
  check(flight_is_node_focused(manager, a), "a refused focus change keeps a");
  flight_set_node_focusable(c, true);

  flight_clear_focus(manager);
  check(flight_get_focused_node(manager) == NULL, "clear leaves nothing focused");
  check(!flight_is_node_focused(manager, a), "a is no longer focused after clear");

  expect_moved(manager, flight_focus_next_node(manager), a, "next from nothing focuses the first");
  flight_free_focus_manager(manager);
}

static void shared_manager(FlightNode *root) {
  void *options = flight_create_focus_manager_options();
  void *manager = flight_create_focus_manager_ref(root, options);
  flight_free_focus_manager_options(options);
  check(manager != NULL, "create shared focus manager");

  void *input = flight_create_focus_navigation_input();
  check(input != NULL, "create focus navigation input");
  check(flight_get_focus_navigation_input_on_key_down(input) != NULL, "input has a key signal");
  void *navigation = flight_create_focus_navigation_options();
  check(flight_set_focus_navigation_options_arrow_keys(navigation, true), "enable arrow keys");

  void *disposer = flight_connect_focus_navigation(input, manager, navigation);
  check(disposer != NULL, "connect focus navigation");
  flight_free_focus_navigation_options(navigation);
  check(flight_call_disposer(disposer), "dispose focus navigation");
  flight_free_disposer(disposer);

  flight_free_focus_navigation_input(input);
  flight_free_focus_manager_ref(manager);
}

int main(void) {
  FlightNode *root = flight_create_display_object();
  FlightNode *a = stop(root, 0, 0);
  FlightNode *b = stop(root, 100, 0);
  FlightNode *c = stop(root, 0, 100);

  owned_manager(root, a, b, c);
  shared_manager(root);

  flight_free_node(c);
  flight_free_node(b);
  flight_free_node(a);
  flight_free_node(root);
  if (failures != 0) {
    return 1;
  }
  printf("flight-ffi focus manager: ok\n");
  return 0;
}
