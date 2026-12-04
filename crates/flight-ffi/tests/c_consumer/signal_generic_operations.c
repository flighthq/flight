/* Strict-C proof for the twelve public generic signal roots. The typed unit family creates and
 * owns a standalone signal; ordinary and safe emission share connect/query/disconnect operations;
 * cancellation and clearing mutate that same identity; and debounce/throttle retain callbacks
 * through the shared disposer and explicit timer-state seams. */

#include <stdbool.h>
#include <stddef.h>
#include <stdio.h>

#include "flight_ffi.h"

struct Probe {
  void *signal;
  int calls;
  int releases;
};

static void count_call(void *ctx) {
  struct Probe *probe = ctx;
  probe->calls += 1;
}

static void cancel_dispatch(void *ctx) {
  struct Probe *probe = ctx;
  probe->calls += 1;
  flight_cancel_unit_signal(probe->signal);
}

static void release_probe(void *ctx) {
  struct Probe *probe = ctx;
  probe->releases += 1;
}

static int check(int ok, const char *what) {
  if (!ok) {
    printf("flight-ffi signal generic operations: FAILED %s\n", what);
  }
  return ok;
}

int main(void) {
  int ok = 1;
  void *signal = flight_create_unit_signal();
  struct Probe cancelled = {.signal = signal};
  struct Probe counted = {.signal = signal};

  ok &= check(signal != NULL, "create standalone signal");
  ok &= check(!flight_has_unit_signal_slots(signal), "created signal is empty");
  flight_cancel_unit_signal(NULL);
  flight_clear_unit_signal(NULL);
  flight_emit_unit_signal_safe(NULL);

  void *count_connection = flight_connect_unit_signal(
      signal, count_call, &counted, release_probe, 0, false, NULL);
  void *cancel_connection = flight_connect_unit_signal(
      signal, cancel_dispatch, &cancelled, release_probe, 10, false, NULL);
  ok &= check(count_connection != NULL && cancel_connection != NULL,
              "connect tracked callbacks");
  ok &= check(flight_is_signal_connection_connected(count_connection) &&
                  flight_is_signal_connection_connected(cancel_connection),
              "query tracked callback state");
  ok &= check(flight_has_unit_signal_slots(signal), "connected signal has slots");

  flight_emit_unit_signal(signal);
  ok &= check(cancelled.calls == 1 && counted.calls == 0,
              "cancel stops the current dispatch");
  flight_disconnect_signal_connection(cancel_connection);
  ok &= check(cancelled.releases == 1, "disconnect releases cancellation callback");
  ok &= check(!flight_is_signal_connection_connected(cancel_connection),
              "disconnect updates query state");
  flight_emit_unit_signal_safe(signal);
  ok &= check(counted.calls == 1, "safe emit reaches the remaining snapshot");

  flight_clear_unit_signal(signal);
  ok &= check(counted.releases == 1, "clear releases the remaining callback");
  ok &= check(!flight_has_unit_signal_slots(signal), "clear removes every slot");
  ok &= check(!flight_is_signal_connection_connected(count_connection),
              "clear updates tracked query state");
  flight_free_signal_connection(cancel_connection);
  flight_free_signal_connection(count_connection);
  ok &= check(cancelled.releases == 1 && counted.releases == 1,
              "free does not release disconnected contexts twice");

  void *timer_state = flight_create_signal_timer_state_ref();
  struct Probe debounced = {.signal = signal};
  struct Probe throttled = {.signal = signal};
  ok &= check(timer_state != NULL, "create explicit timer state");
  ok &= check(flight_connect_unit_signal_debounced(
                  NULL, 5.0, count_call, &debounced, release_probe, NULL,
                  timer_state) == NULL,
              "debounce refuses a NULL signal without taking context");
  ok &= check(flight_connect_unit_signal_debounced(
                  signal, 5.0, NULL, &debounced, release_probe, NULL,
                  timer_state) == NULL,
              "debounce refuses a NULL callback without taking context");
  ok &= check(flight_connect_unit_signal_throttled(
                  signal, 5.0, count_call, &throttled, release_probe, NULL,
                  NULL) == NULL,
              "throttle refuses a NULL timer state without taking context");
  ok &= check(debounced.releases == 0 && throttled.releases == 0,
              "rejected callbacks remain caller-owned");

  void *debounce_disposer = flight_connect_unit_signal_debounced(
      signal, 5.0, count_call, &debounced, release_probe, NULL, timer_state);
  ok &= check(debounce_disposer != NULL, "connect debounced callback");
  flight_emit_unit_signal(signal);
  flight_emit_unit_signal(signal);
  ok &= check(debounced.calls == 0, "debounce waits for its trailing timer");
  flight_advance_signal_timers(timer_state, 4.0);
  ok &= check(debounced.calls == 0, "debounce remains pending before deadline");
  flight_advance_signal_timers(timer_state, 5.0);
  ok &= check(debounced.calls == 1, "debounce delivers the last pending emission");
  ok &= check(flight_call_disposer(debounce_disposer),
              "debounce disposer disconnects");
  ok &= check(debounced.releases == 1, "debounce disposer releases context");
  flight_free_disposer(debounce_disposer);

  void *throttle_disposer = flight_connect_unit_signal_throttled(
      signal, 5.0, count_call, &throttled, release_probe, NULL, timer_state);
  ok &= check(throttle_disposer != NULL, "connect throttled callback");
  flight_emit_unit_signal(signal);
  flight_emit_unit_signal(signal);
  ok &= check(throttled.calls == 1, "throttle delivers one leading emission");
  flight_advance_signal_timers(timer_state, 10.0);
  ok &= check(throttled.calls == 2, "throttle delivers one trailing emission");
  ok &= check(flight_call_disposer(throttle_disposer),
              "throttle disposer disconnects");
  ok &= check(throttled.releases == 1, "throttle disposer releases context");
  flight_free_disposer(throttle_disposer);

  struct Probe cleared = {.signal = signal};
  void *cleared_disposer = flight_connect_unit_signal_debounced(
      signal, 5.0, count_call, &cleared, release_probe, NULL, timer_state);
  ok &= check(cleared_disposer != NULL, "connect callback cleared while pending");
  flight_emit_unit_signal(signal);
  flight_clear_unit_signal(signal);
  ok &= check(cleared.calls == 0 && cleared.releases == 1,
              "clear cancels pending delivery and releases context");
  flight_advance_signal_timers(timer_state, 20.0);
  ok &= check(cleared.calls == 0 && cleared.releases == 1,
              "cleared callback stays cancelled after timer advance");
  ok &= check(flight_call_disposer(cleared_disposer),
              "cleared callback disposer remains idempotent");
  flight_free_disposer(cleared_disposer);

  void *dropped_signal = flight_create_unit_signal();
  struct Probe dropped = {.signal = dropped_signal};
  void *dropped_disposer = flight_connect_unit_signal_throttled(
      dropped_signal, 5.0, count_call, &dropped, release_probe, NULL,
      timer_state);
  ok &= check(dropped_signal != NULL && dropped_disposer != NULL,
              "connect callback dropped while pending");
  flight_emit_unit_signal(dropped_signal);
  flight_emit_unit_signal(dropped_signal);
  ok &= check(dropped.calls == 1, "dropped callback has pending trailing delivery");
  flight_free_unit_signal(dropped_signal);
  ok &= check(dropped.releases == 1,
              "last signal handle cancels pending delivery and releases context");
  flight_advance_signal_timers(timer_state, 30.0);
  ok &= check(dropped.calls == 1 && dropped.releases == 1,
              "dropped callback stays cancelled after timer advance");
  ok &= check(flight_call_disposer(dropped_disposer),
              "dropped callback disposer remains idempotent");
  flight_free_disposer(dropped_disposer);

  flight_clear_unit_signal(signal);
  flight_free_signal_timer_state_ref(timer_state);
  flight_free_unit_signal(signal);
  if (!ok) {
    return 1;
  }
  printf("flight-ffi signal generic operations: ok\n");
  return 0;
}
