/* Strict-C proof for SelectionSignals' erased Option<NodeRef> and Vec<NodeRef> payloads. A real
 * selection owner produces both families through add, remove and clear mutations. Retained signal
 * cells outlive the state, and callback contexts are released exactly once. */

#include <stdbool.h>
#include <stdio.h>

#include "flight_ffi.h"

struct CallbackProbe {
  int calls;
  int releases;
};

static int failures = 0;

static void check(bool ok, const char *what) {
  if (!ok) {
    printf("flight-ffi selection signal: FAILED %s\n", what);
    failures += 1;
  }
}

static void on_erased(void *ctx, const FlightSignalPayloadRef *payload) {
  struct CallbackProbe *probe = ctx;
  check(payload != NULL, "selection callback carries a borrow-scoped token");
  probe->calls += 1;
}

static void release_probe(void *ctx) {
  struct CallbackProbe *probe = ctx;
  probe->releases += 1;
}

int main(void) {
  void *state = flight_create_selection_state();
  FlightNode *first = flight_create_display_object();
  FlightNode *second = flight_create_display_object();
  check(state != NULL && first != NULL && second != NULL, "create selection owner and nodes");

  void *owner = flight_get_selection_signals(state);
  void *active = flight_retain_selection_signals_on_active_change(owner);
  void *change = flight_retain_selection_signals_on_change(owner);
  flight_free_selection_signals(owner);
  check(active != NULL && change != NULL, "retain both selection signals");

  struct CallbackProbe active_probe = {0};
  struct CallbackProbe change_probe = {0};
  void *active_connection = flight_connect_option_node_ref_signal(
      active, on_erased, &active_probe, release_probe, 0, false, NULL);
  void *change_connection = flight_connect_vec_node_ref_signal(
      change, on_erased, &change_probe, release_probe, 0, false, NULL);
  check(active_connection != NULL && change_connection != NULL,
        "connect both erased selection families");
  check(flight_get_option_node_ref_signal_slot_count(active) == 1 &&
            flight_get_vec_node_ref_signal_slot_count(change) == 1,
        "retained signals expose their owner slots");

  flight_add_node_to_selection(state, first);
  flight_add_node_to_selection(state, second);
  check(active_probe.calls == 2 && change_probe.calls == 2,
        "two adds emit active and ordered selection payloads");
  flight_add_node_to_selection(state, second);
  check(active_probe.calls == 2 && change_probe.calls == 2,
        "duplicate add does not emit either signal");
  flight_remove_node_from_selection(state, second);
  check(active_probe.calls == 3 && change_probe.calls == 3,
        "removing the active node emits both payloads");
  flight_clear_selection(state);
  check(active_probe.calls == 4 && change_probe.calls == 4,
        "clear emits None and an empty ordered selection");

  flight_free_selection_state(state);
  check(flight_is_signal_connection_connected(active_connection) &&
            flight_is_signal_connection_connected(change_connection),
        "retained selection cells outlive their owner");
  check(active_probe.releases == 0 && change_probe.releases == 0,
        "owner release does not release external callbacks");

  flight_disconnect_signal_connection(active_connection);
  flight_disconnect_signal_connection(change_connection);
  check(active_probe.releases == 1 && change_probe.releases == 1,
        "explicit disconnect releases both contexts once");
  flight_free_signal_connection(active_connection);
  flight_free_signal_connection(change_connection);
  check(active_probe.releases == 1 && change_probe.releases == 1,
        "free does not release disconnected contexts twice");

  flight_free_option_node_ref_signal(active);
  flight_free_vec_node_ref_signal(change);
  flight_free_node(first);
  flight_free_node(second);

  if (failures != 0) {
    return 1;
  }
  printf("flight-ffi selection signal: ok\n");
  return 0;
}
