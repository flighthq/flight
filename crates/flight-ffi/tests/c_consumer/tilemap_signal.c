/* Strict-C proof for Tilemap's borrowed signal owner and its unit plus two erased tuple carriers.
 * Real clear, single-tile and tile-region mutations produce every payload. Retained cells outlive
 * the FlightNode that lent the owner, and every callback context is released exactly once. */

#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>

#include "flight_ffi.h"

struct CallbackProbe {
  int calls;
  int releases;
};

static int failures = 0;

static void check(bool ok, const char *what) {
  if (!ok) {
    printf("flight-ffi tilemap signal: FAILED %s\n", what);
    failures += 1;
  }
}

static void on_unit(void *ctx) {
  struct CallbackProbe *probe = ctx;
  probe->calls += 1;
}

static void on_erased(void *ctx, const FlightSignalPayloadRef *payload) {
  struct CallbackProbe *probe = ctx;
  check(payload != NULL, "tuple callback carries a borrow-scoped token");
  probe->calls += 1;
}

static void release_probe(void *ctx) {
  struct CallbackProbe *probe = ctx;
  probe->releases += 1;
}

int main(void) {
  FlightNode *tilemap = flight_create_tilemap();
  flight_resize_tilemap(tilemap, 2, 2);
  void *owner = flight_enable_tilemap_signals(tilemap);
  void *cleared = flight_retain_tilemap_signals_on_cleared(owner);
  void *changed = flight_retain_tilemap_signals_on_tile_changed(owner);
  void *region = flight_retain_tilemap_signals_on_tiles_changed(owner);
  check(tilemap != NULL && owner != NULL, "create tilemap and borrow its signal owner");
  check(cleared != NULL && changed != NULL && region != NULL,
        "retain every signal from the borrowed owner");

  struct CallbackProbe cleared_probe = {0};
  struct CallbackProbe changed_probe = {0};
  struct CallbackProbe region_probe = {0};
  void *cleared_connection = flight_connect_unit_signal(
      cleared, on_unit, &cleared_probe, release_probe, 0, false, NULL);
  void *changed_connection = flight_connect_i32_i32_i16_signal(
      changed, on_erased, &changed_probe, release_probe, 0, false, NULL);
  void *region_connection = flight_connect_i32_i32_i32_i32_signal(
      region, on_erased, &region_probe, release_probe, 0, false, NULL);
  check(cleared_connection != NULL && changed_connection != NULL &&
            region_connection != NULL,
        "connect unit and both tuple payload families");
  check(flight_get_unit_signal_slot_count(cleared) == 1 &&
            flight_get_i32_i32_i16_signal_slot_count(changed) == 1 &&
            flight_get_i32_i32_i32_i32_signal_slot_count(region) == 1,
        "retained signals expose their owner slots");

  flight_set_tilemap_tile(tilemap, 1, 0, 17);
  check(changed_probe.calls == 1, "single-tile mutation emits its tuple");
  int16_t ids[] = {1, 2, 3, 4};
  flight_set_tilemap_tiles(tilemap, ids, 4, 0, 0, 2, 2);
  check(region_probe.calls == 1, "tile-region mutation emits its bounds tuple");
  flight_clear_tilemap(tilemap);
  check(cleared_probe.calls == 1, "clear emits its unit payload");

  flight_free_node(tilemap);
  check(flight_is_signal_connection_connected(cleared_connection) &&
            flight_is_signal_connection_connected(changed_connection) &&
            flight_is_signal_connection_connected(region_connection),
        "retained cells outlive the node that lent their owner");
  check(cleared_probe.releases == 0 && changed_probe.releases == 0 &&
            region_probe.releases == 0,
        "owner release does not release external callbacks");

  flight_disconnect_signal_connection(cleared_connection);
  flight_disconnect_signal_connection(changed_connection);
  flight_disconnect_signal_connection(region_connection);
  check(cleared_probe.releases == 1 && changed_probe.releases == 1 &&
            region_probe.releases == 1,
        "explicit disconnect releases every context once");
  flight_free_signal_connection(cleared_connection);
  flight_free_signal_connection(changed_connection);
  flight_free_signal_connection(region_connection);
  check(cleared_probe.releases == 1 && changed_probe.releases == 1 &&
            region_probe.releases == 1,
        "free does not release disconnected contexts twice");

  flight_free_unit_signal(cleared);
  flight_free_i32_i32_i16_signal(changed);
  flight_free_i32_i32_i32_i32_signal(region);

  if (failures != 0) {
    return 1;
  }
  printf("flight-ffi tilemap signal: ok\n");
  return 0;
}
