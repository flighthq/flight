/* Enabling log signals installs an ordinary sink on a canonical LogState. Each enable installs its
 * own group, a retained field stays connected after its owner is freed, and removing the group's
 * sink stops delivery. */

#include <stdbool.h>
#include <stddef.h>
#include <stdio.h>
#include <string.h>

#include "flight_ffi.h"

struct CallbackProbe {
  int calls;
  int releases;
};

static int failures = 0;

static void check(bool ok, const char *what) {
  if (!ok) {
    printf("flight-ffi log signals: FAILED %s\n", what);
    failures += 1;
  }
}

static void on_entry(void *ctx, void *payload) {
  struct CallbackProbe *probe = ctx;
  check(payload != NULL, "callback receives a borrowed LogEntry");
  check(flight_get_log_entry_timestamp_ms(payload) == 17.0,
        "borrowed entry preserves the injected timestamp");
  check(flight_has_log_entry_channel(payload),
        "borrowed entry preserves its optional channel");
  char *channel = flight_get_log_entry_channel(payload);
  check(channel != NULL && strcmp(channel, "asset") == 0,
        "borrowed entry channel is readable during the callback");
  flight_free_string(channel);
  probe->calls += 1;
}

static void release_callback(void *ctx) {
  struct CallbackProbe *probe = ctx;
  probe->releases += 1;
}

int main(void) {
  void *state = flight_create_log_state();
  void *first_owner = flight_enable_log_signals(state);
  void *second_owner = flight_enable_log_signals(state);
  check(state != NULL && first_owner != NULL && second_owner != NULL,
        "create the canonical state and enable two signal groups");
  check(flight_get_log_signals_on_log_entry(NULL) == NULL &&
            flight_retain_log_signals_on_log_entry(NULL) == NULL,
        "NULL owners expose no signal field");
  check(flight_get_log_signals_on_log_entry(first_owner) != NULL &&
            flight_get_log_signals_on_log_error(first_owner) != NULL,
        "both SDK-owned fields are initialized");

  void *signal = flight_retain_log_signals_on_log_entry(second_owner);
  struct CallbackProbe probe = {0};
  void *connection = flight_connect_log_entry_signal(
      signal, on_entry, &probe, release_callback, 0, false, NULL);
  check(signal != NULL && connection != NULL,
        "retain and connect the shared entry signal");
  check(flight_get_log_entry_signal_slot_count(signal) == 1,
        "the retained field reports its live slot");

  void *first_sink = flight_get_log_signals_sink(first_owner);
  check(first_sink != NULL && flight_remove_log_sink(state, first_sink),
        "the first group's sink is installed and removable");
  flight_free_log_sink(first_sink);
  void *second_sink = flight_get_log_signals_sink(second_owner);
  flight_free_log_signals(first_owner);
  flight_free_log_signals(second_owner);
  flight_begin_log_group(state, 17.0, "load", "asset");
  check(probe.calls == 1,
        "the state emits through the second group after its owner is freed");

  check(flight_remove_log_sink(state, second_sink), "remove the second group's sink");
  flight_begin_log_group(state, 18.0, "load", "asset");
  check(probe.calls == 1, "a removed group no longer receives entries");
  flight_free_log_sink(second_sink);

  flight_disconnect_signal_connection(connection);
  check(probe.releases == 1 &&
            flight_get_log_entry_signal_slot_count(signal) == 0,
        "disconnect releases the callback context and removes its slot once");
  flight_free_signal_connection(connection);
  check(probe.releases == 1, "free does not release the callback context twice");
  flight_free_log_entry_signal(signal);
  flight_free_log_state_ref(state);
  flight_free_log_signals(NULL);

  if (failures != 0) {
    return 1;
  }
  puts("flight-ffi log signals: ok");
  return 0;
}
