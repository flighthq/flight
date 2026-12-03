/* Strict-C proof for an optional owner signal field. CommandHistory.on_change begins absent, can
 * be enabled and retained later, and keeps one shared cell across its returned handle, field
 * retainer and direct owner connector. The retained cell outlives the history, and release is
 * synchronous and exactly once. */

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
    printf("flight-ffi command history signal: FAILED %s\n", what);
    failures += 1;
  }
}

static void on_change(void *ctx) {
  struct CallbackProbe *probe = ctx;
  probe->calls += 1;
}

static void release_probe(void *ctx) {
  struct CallbackProbe *probe = ctx;
  probe->releases += 1;
}

int main(void) {
  void *history = flight_create_command_history();
  struct CallbackProbe probe = {0};
  check(history != NULL, "create command history owner");
  check(flight_retain_command_history_on_change(history) == NULL,
        "retainer reports the initially absent optional field");
  void *absent_connection = flight_connect_command_history_on_change(
      history, on_change, &probe, release_probe, 0, false, NULL);
  check(absent_connection == NULL && probe.releases == 0,
        "absent owner connector does not take or release the context");

  void *enabled = flight_enable_command_history_signals(history);
  void *retained = flight_retain_command_history_on_change(history);
  check(enabled != NULL && retained != NULL, "enable and retain the optional field");
  void *connection = flight_connect_command_history_on_change(
      history, on_change, &probe, release_probe, 0, false, NULL);
  check(connection != NULL, "connect through the optional owner field");
  check(flight_get_unit_signal_slot_count(enabled) == 1 &&
            flight_get_unit_signal_slot_count(retained) == 1,
        "returned and retained handles share the owner slot cell");

  flight_notify_command_history_changed(history);
  check(probe.calls == 1, "real owner notification emits through the field");
  flight_free_command_history_ref(history);
  check(flight_is_signal_connection_connected(connection) && probe.releases == 0,
        "retained handles keep the optional cell alive after owner release");
  flight_emit_unit_signal(retained);
  check(probe.calls == 2, "retained field remains independently emittable");

  flight_disconnect_signal_connection(connection);
  check(probe.releases == 1, "explicit disconnect releases the context once");
  flight_free_signal_connection(connection);
  check(probe.releases == 1, "free does not release the disconnected context twice");
  flight_free_unit_signal(retained);
  flight_free_unit_signal(enabled);

  if (failures != 0) {
    return 1;
  }
  printf("flight-ffi command history signal: ok\n");
  return 0;
}
