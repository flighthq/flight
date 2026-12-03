/* Strict-C proof for the GlobalShortcut create-outcome carrier. A successful outcome lends cloned
 * canonical owner handles; both owner-connect and field-retain lock that handle. The retained
 * signal remains live after every owner clone is released and tears its callback down once. */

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
    printf("flight-ffi global shortcut signal: FAILED %s\n", what);
    failures += 1;
  }
}

static void on_trigger(void *ctx) {
  struct CallbackProbe *probe = ctx;
  probe->calls += 1;
}

static void release_probe(void *ctx) {
  struct CallbackProbe *probe = ctx;
  probe->releases += 1;
}

int main(void) {
  void *invalid = flight_create_global_shortcut("Control+NotAKey");
  check(invalid != NULL, "parse failure still returns an owned outcome");
  check(flight_get_create_global_shortcut_outcome_shortcut(NULL) == NULL,
        "NULL outcome has no shortcut");
  check(flight_get_create_global_shortcut_outcome_shortcut(invalid) == NULL,
        "unparseable outcome has no shortcut");
  flight_free_create_global_shortcut_outcome(invalid);

  void *outcome = flight_create_global_shortcut("shift+ctrl+k");
  void *shortcut = flight_get_create_global_shortcut_outcome_shortcut(outcome);
  void *shortcut_clone = flight_get_create_global_shortcut_outcome_shortcut(outcome);
  check(outcome != NULL && shortcut != NULL && shortcut_clone != NULL,
        "successful outcome lends independent owner handles");
  flight_free_create_global_shortcut_outcome(outcome);

  struct CallbackProbe probe = {0};
  check(flight_retain_global_shortcut_on_trigger(NULL) == NULL,
        "NULL shortcut has no retained signal");
  void *retained = flight_retain_global_shortcut_on_trigger(shortcut);
  void *connection = flight_connect_global_shortcut_on_trigger(
      shortcut_clone, on_trigger, &probe, release_probe, 0, false, NULL);
  check(retained != NULL && connection != NULL, "retain and connect through canonical handles");
  check(flight_get_unit_signal_slot_count(retained) == 1,
        "retained field shares the owner connection cell");

  flight_free_global_shortcut_ref(shortcut);
  flight_free_global_shortcut_ref(shortcut_clone);
  check(flight_is_signal_connection_connected(connection) && probe.releases == 0,
        "retained signal outlives every owner handle");
  flight_emit_unit_signal(retained);
  check(probe.calls == 1, "retained signal emits through the owner connection");

  flight_disconnect_signal_connection(connection);
  check(probe.releases == 1, "disconnect releases the callback context once");
  flight_free_signal_connection(connection);
  check(probe.releases == 1, "free does not release a disconnected context twice");
  flight_free_unit_signal(retained);

  if (failures != 0) {
    return 1;
  }
  printf("flight-ffi global shortcut signal: ok\n");
  return 0;
}
