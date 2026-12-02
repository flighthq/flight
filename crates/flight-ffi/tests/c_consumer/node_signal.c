/* Strict-C proof for a real node's shared signal owner. A retained field handle is connected,
 * released and reacquired while the node remains the owner; both a graph mutation and an explicit
 * C emit reach the callback. Disconnect synchronously releases the context exactly once and every
 * slot query observes the same owner-backed signal identity. */

#include <stdbool.h>
#include <stddef.h>
#include <stdio.h>

#include "flight_ffi.h"

struct SignalProbe {
  int calls;
  int releases;
};

static void on_signal(void *ctx) {
  struct SignalProbe *probe = ctx;
  probe->calls += 1;
}

static void on_release(void *ctx) {
  struct SignalProbe *probe = ctx;
  probe->releases += 1;
}

static int check(int ok, const char *what) {
  if (!ok) {
    printf("flight-ffi node signal: FAILED %s\n", what);
  }
  return ok;
}

int main(void) {
  int ok = 1;
  struct SignalProbe probe = {0};
  FlightNode *parent = flight_create_display_object();
  FlightNode *child = flight_create_display_object();
  void *owner = flight_enable_node_signals(parent);
  void *signal = flight_retain_node_signals_on_children_changed(owner);

  ok &= check(parent != NULL && child != NULL, "create nodes");
  ok &= check(owner != NULL && signal != NULL, "retain node signal");
  ok &= check(!flight_has_unit_signal_slots(signal), "new signal has no slots");
  ok &= check(flight_get_unit_signal_slot_count(signal) == 0,
              "new signal count is zero");

  void *connection = flight_connect_node_signals_on_children_changed(
      owner, on_signal, &probe, on_release, 0, false, NULL);
  ok &= check(connection != NULL, "connect callback");
  ok &= check(flight_is_signal_connection_connected(connection),
              "connection reports connected");
  ok &= check(flight_has_unit_signal_slots(signal), "signal reports a slot");
  ok &= check(flight_get_unit_signal_slot_count(signal) == 1,
              "signal count is one");

  /* The node remains the owner after both temporary C handles are released. */
  flight_free_unit_signal(signal);
  flight_free_node_signals_ref(owner);
  FlightNode *added = flight_add_node_child(parent, child);
  ok &= check(added != NULL, "add child");
  ok &= check(probe.calls == 1, "node mutation emits through retained identity");
  flight_free_node(added);

  owner = flight_get_node_signals(parent);
  signal = flight_retain_node_signals_on_children_changed(owner);
  ok &= check(owner != NULL && signal != NULL, "reacquire node signal");
  ok &= check(flight_get_unit_signal_slot_count(signal) == 1,
              "reacquired handle sees the same slot");
  flight_emit_unit_signal(signal);
  ok &= check(probe.calls == 2, "explicit C emit invokes callback");

  flight_disconnect_signal_connection(connection);
  ok &= check(probe.releases == 1, "disconnect releases context once");
  ok &= check(!flight_is_signal_connection_connected(connection),
              "connection reports disconnected");
  ok &= check(!flight_has_unit_signal_slots(signal), "disconnect removes the slot");
  ok &= check(flight_get_unit_signal_slot_count(signal) == 0,
              "disconnect clears the slot count");
  flight_emit_unit_signal(signal);
  ok &= check(probe.calls == 2, "disconnected callback is not invoked");
  flight_free_signal_connection(connection);
  ok &= check(probe.releases == 1, "free does not release context twice");

  flight_free_unit_signal(signal);
  flight_free_node_signals_ref(owner);
  flight_free_node(child);
  flight_free_node(parent);
  if (!ok) {
    return 1;
  }
  printf("flight-ffi node signal: ok\n");
  return 0;
}
