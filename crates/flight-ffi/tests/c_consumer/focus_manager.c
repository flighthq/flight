/* Focus through the C ABI on real nodes: a focus manager over a three-stop graph sets focus, moves
 * it forward, backward and by direction, refuses a node that cannot take focus, clears it, and
 * reads it back after every step. A shared manager connects keyboard navigation to an explicit
 * navigation input and disposes it again. Every node, manager, options and disposer handle is
 * released exactly once. */

#include <stdbool.h>
#include <stddef.h>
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
  flight_clear_focus(manager);
  flight_free_focus_manager(manager);
}

struct FocusSequence {
  int stops[8];
  size_t count;
};

struct FocusProbe {
  struct FocusSequence *sequence;
  int stop;
  int releases;
};

static void on_focus_in(void *ctx, void *payload) {
  struct FocusProbe *probe = ctx;
  check(payload != NULL, "focus event carries payload");
  check(probe->sequence->count < 8, "focus event sequence has room");
  if (probe->sequence->count < 8) {
    probe->sequence->stops[probe->sequence->count++] = probe->stop;
  }
}

static void release_focus_probe(void *ctx) {
  struct FocusProbe *probe = ctx;
  probe->releases += 1;
}

static void expect_focus_event(const struct FocusSequence *sequence, size_t index, int stop,
                               const char *what) {
  check(sequence->count == index + 1, what);
  if (sequence->count > index) {
    check(sequence->stops[index] == stop, what);
  }
}

static void shared_manager(FlightNode *root, FlightNode *a, FlightNode *b, FlightNode *c) {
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

  struct FocusSequence sequence = {{0}, 0};
  struct FocusProbe a_probe = {&sequence, 1, 0};
  struct FocusProbe b_probe = {&sequence, 2, 0};
  struct FocusProbe c_probe = {&sequence, 3, 0};
  void *a_signals = flight_enable_interaction_signals(a);
  void *b_signals = flight_enable_interaction_signals(b);
  void *c_signals = flight_enable_interaction_signals(c);
  check(a_signals != NULL && b_signals != NULL && c_signals != NULL,
        "enable focus observation signals");
  void *a_connection = flight_connect_interaction_signals_on_focus_in(
      a_signals, on_focus_in, &a_probe, release_focus_probe, 0, false, NULL);
  void *b_connection = flight_connect_interaction_signals_on_focus_in(
      b_signals, on_focus_in, &b_probe, release_focus_probe, 0, false, NULL);
  void *c_connection = flight_connect_interaction_signals_on_focus_in(
      c_signals, on_focus_in, &c_probe, release_focus_probe, 0, false, NULL);
  check(a_connection != NULL && b_connection != NULL && c_connection != NULL,
        "connect focus observers");

  void *key_signal = flight_get_focus_navigation_input_on_key_down(input);
  void *event = flight_create_keyboard_event_data();
  check(key_signal != NULL && event != NULL, "create keyboard event and find input signal");
  check(flight_set_keyboard_event_data_key(event, "Tab"), "set Tab key");
  flight_set_keyboard_event_data_shift_key(event, false);
  flight_emit_keyboard_event_data_signal(key_signal, event);
  expect_focus_event(&sequence, 0, 1, "Tab focuses the first stop");
  flight_emit_keyboard_event_data_signal(key_signal, event);
  expect_focus_event(&sequence, 1, 2, "second Tab focuses the next stop");

  check(flight_set_keyboard_event_data_shift_key(event, true), "enable Shift modifier");
  flight_emit_keyboard_event_data_signal(key_signal, event);
  expect_focus_event(&sequence, 2, 1, "Shift-Tab focuses the previous stop");

  flight_set_keyboard_event_data_shift_key(event, false);
  check(flight_set_keyboard_event_data_key(event, "ArrowDown"), "set ArrowDown key");
  flight_emit_keyboard_event_data_signal(key_signal, event);
  expect_focus_event(&sequence, 3, 3, "ArrowDown focuses the stop below");

  check(flight_call_disposer(disposer), "dispose focus navigation");
  check(flight_set_keyboard_event_data_key(event, "Tab"), "restore Tab key");
  flight_emit_keyboard_event_data_signal(key_signal, event);
  check(sequence.count == 4, "disposed navigation ignores further key emits");
  flight_free_disposer(disposer);

  flight_disconnect_signal_connection(c_connection);
  flight_disconnect_signal_connection(b_connection);
  flight_disconnect_signal_connection(a_connection);
  check(a_probe.releases == 1 && b_probe.releases == 1 && c_probe.releases == 1,
        "focus observer contexts release once");
  flight_free_signal_connection(c_connection);
  flight_free_signal_connection(b_connection);
  flight_free_signal_connection(a_connection);
  check(a_probe.releases == 1 && b_probe.releases == 1 && c_probe.releases == 1,
        "free does not release focus observers twice");

  flight_free_keyboard_event_data(event);
  flight_free_interaction_signals_ref(c_signals);
  flight_free_interaction_signals_ref(b_signals);
  flight_free_interaction_signals_ref(a_signals);

  flight_free_focus_navigation_input(input);
  flight_free_focus_manager_ref(manager);
}

int main(void) {
  FlightNode *root = flight_create_display_object();
  FlightNode *a = stop(root, 0, 0);
  FlightNode *b = stop(root, 100, 0);
  FlightNode *c = stop(root, 0, 100);

  owned_manager(root, a, b, c);
  shared_manager(root, a, b, c);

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
