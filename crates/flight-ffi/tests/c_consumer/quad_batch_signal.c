/* Strict-C proof for the QuadBatch owner's unit, scalar and erased tuple signal carriers. Real
 * append, remove and clear mutations produce every payload family. Retained cells outlive the
 * FlightNode owner, and every callback context is released exactly once. */

#include <stdbool.h>
#include <stdio.h>

#include "flight_ffi.h"

struct CallbackProbe {
  int calls;
  int releases;
  size_t last_index;
};

static int failures = 0;

static void check(bool ok, const char *what) {
  if (!ok) {
    printf("flight-ffi quad batch signal: FAILED %s\n", what);
    failures += 1;
  }
}

static void on_unit(void *ctx) {
  struct CallbackProbe *probe = ctx;
  probe->calls += 1;
}

static void on_index(void *ctx, size_t payload) {
  struct CallbackProbe *probe = ctx;
  probe->calls += 1;
  probe->last_index = payload;
}

static void on_erased(void *ctx, const FlightSignalPayloadRef *payload) {
  struct CallbackProbe *probe = ctx;
  check(payload != NULL, "removed callback carries a borrow-scoped tuple token");
  probe->calls += 1;
}

static void release_probe(void *ctx) {
  struct CallbackProbe *probe = ctx;
  probe->releases += 1;
}

int main(void) {
  FlightNode *batch = flight_create_quad_batch();
  void *owner = flight_enable_quad_batch_signals(batch);
  void *cleared = flight_retain_quad_batch_signals_on_cleared(owner);
  void *appended = flight_retain_quad_batch_signals_on_instance_appended(owner);
  void *removed = flight_retain_quad_batch_signals_on_instance_removed(owner);
  flight_free_quad_batch_signals_ref(owner);
  check(batch != NULL && cleared != NULL && appended != NULL && removed != NULL,
        "create owner and retain every quad batch signal");

  struct CallbackProbe cleared_probe = {0};
  struct CallbackProbe appended_probe = {0};
  struct CallbackProbe removed_probe = {0};
  void *cleared_connection = flight_connect_unit_signal(
      cleared, on_unit, &cleared_probe, release_probe, 0, false, NULL);
  void *appended_connection = flight_connect_usize_signal(
      appended, on_index, &appended_probe, release_probe, 0, false, NULL);
  void *removed_connection = flight_connect_usize_i32_signal(
      removed, on_erased, &removed_probe, release_probe, 0, false, NULL);
  check(cleared_connection != NULL && appended_connection != NULL &&
            removed_connection != NULL,
        "connect unit, scalar and erased tuple families");
  check(flight_get_unit_signal_slot_count(cleared) == 1 &&
            flight_get_usize_signal_slot_count(appended) == 1 &&
            flight_get_usize_i32_signal_slot_count(removed) == 1,
        "retained signals expose their owner slots");

  size_t first = flight_append_quad_batch_instance(batch, 11, 1.0, 2.0);
  check(first == 0 && appended_probe.calls == 1 && appended_probe.last_index == 0,
        "append produces its scalar index");
  flight_remove_quad_batch_instance(batch, 0);
  check(removed_probe.calls == 1, "remove produces its erased index and id tuple");
  size_t second = flight_append_quad_batch_instance(batch, 22, 3.0, 4.0);
  check(second == 0 && appended_probe.calls == 2 && appended_probe.last_index == 0,
        "append after removal reuses and emits index zero");
  flight_clear_quad_batch(batch);
  check(cleared_probe.calls == 1, "clear produces its unit payload");

  flight_free_node(batch);
  check(flight_is_signal_connection_connected(cleared_connection) &&
            flight_is_signal_connection_connected(appended_connection) &&
            flight_is_signal_connection_connected(removed_connection),
        "retained cells outlive the quad batch node");
  check(cleared_probe.releases == 0 && appended_probe.releases == 0 &&
            removed_probe.releases == 0,
        "owner release does not release external callbacks");

  flight_disconnect_signal_connection(cleared_connection);
  flight_disconnect_signal_connection(appended_connection);
  flight_disconnect_signal_connection(removed_connection);
  check(cleared_probe.releases == 1 && appended_probe.releases == 1 &&
            removed_probe.releases == 1,
        "explicit disconnect releases every context once");
  flight_free_signal_connection(cleared_connection);
  flight_free_signal_connection(appended_connection);
  flight_free_signal_connection(removed_connection);
  check(cleared_probe.releases == 1 && appended_probe.releases == 1 &&
            removed_probe.releases == 1,
        "free does not release disconnected contexts twice");

  flight_free_unit_signal(cleared);
  flight_free_usize_signal(appended);
  flight_free_usize_i32_signal(removed);

  if (failures != 0) {
    return 1;
  }
  printf("flight-ffi quad batch signal: ok\n");
  return 0;
}
