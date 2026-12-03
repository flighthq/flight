/* Creates the contract-only InputSignals owner, reaches one of its borrowed signal fields and
 * retains that exact signal cell. The retained handle remains usable after the owner is freed. */

#include <stdbool.h>
#include <stdio.h>

#include "flight_ffi.h"

struct CallbackProbe {
  int calls;
  int releases;
  double last_x;
};

static int failures = 0;

static void check(bool ok, const char *what) {
  if (!ok) {
    printf("flight-ffi input signals: FAILED %s\n", what);
    failures += 1;
  }
}

static void on_pointer(void *ctx, void *payload) {
  struct CallbackProbe *probe = ctx;
  check(payload != NULL, "pointer callback receives its borrowed payload");
  probe->calls += 1;
  probe->last_x = flight_get_input_pointer_data_x(payload);
}

static void release_callback(void *ctx) {
  struct CallbackProbe *probe = ctx;
  probe->releases += 1;
}

int main(void) {
  void *owner = flight_create_input_signals();
  check(owner != NULL, "create initialized InputSignals owner");
  check(flight_get_input_signals_on_pointer_down(NULL) == NULL,
        "NULL owner has no borrowed field");
  check(flight_retain_input_signals_on_pointer_down(NULL) == NULL,
        "NULL owner has no retained field");

  void *borrowed = flight_get_input_signals_on_pointer_down(owner);
  void *retained = flight_retain_input_signals_on_pointer_down(owner);
  check(borrowed != NULL && retained != NULL, "reach the exact pointer-down signal cell");

  struct CallbackProbe probe = {0};
  void *connection = flight_connect_input_pointer_data_signal(
      retained, on_pointer, &probe, release_callback, 0, false, NULL);
  void *event = flight_create_input_pointer_data();
  check(connection != NULL && event != NULL, "connect and create a pointer payload");
  check(flight_set_input_pointer_data_x(event, 12.5) == 12.5,
        "set the first pointer coordinate");
  flight_emit_input_pointer_data_signal(borrowed, event);
  check(probe.calls == 1 && probe.last_x == 12.5,
        "borrowed owner field reaches the retained signal callback");

  flight_free_input_signals(owner);
  check(flight_set_input_pointer_data_x(event, -4.25) == -4.25,
        "set the second pointer coordinate");
  flight_emit_input_pointer_data_signal(retained, event);
  check(probe.calls == 2 && probe.last_x == -4.25,
        "retained signal remains usable after owner release");

  flight_disconnect_signal_connection(connection);
  check(probe.releases == 1, "disconnect releases callback context once");
  flight_free_signal_connection(connection);
  check(probe.releases == 1, "free does not release callback context twice");
  flight_free_input_pointer_data(event);
  flight_free_input_pointer_data_signal(retained);
  flight_free_input_signals(NULL);

  if (failures != 0) {
    return 1;
  }
  puts("flight-ffi input signals: ok");
  return 0;
}
