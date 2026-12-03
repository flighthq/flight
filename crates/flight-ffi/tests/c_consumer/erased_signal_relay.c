/* Strict-C proof for the borrow-scoped erased signal carrier. A live Tilemap tuple signal relays
 * its callback token into another signal of the same payload family, while a different tuple
 * family rejects that token. Every callback context is synchronously released exactly once. */

#include <stdbool.h>
#include <stdio.h>

#include "flight_ffi.h"

struct CallbackProbe {
  int calls;
  int releases;
};

struct RelayProbe {
  void *same_signal;
  void *other_signal;
  int calls;
  int accepted;
  int rejected;
  int releases;
};

static void on_payload(void *ctx, const FlightSignalPayloadRef *payload) {
  struct CallbackProbe *probe = ctx;
  if (payload != NULL) {
    probe->calls += 1;
  }
}

static void release_callback(void *ctx) {
  struct CallbackProbe *probe = ctx;
  probe->releases += 1;
}

static void relay_payload(void *ctx, const FlightSignalPayloadRef *payload) {
  struct RelayProbe *probe = ctx;
  probe->calls += 1;
  probe->accepted +=
      flight_emit_i32_i32_i16_signal(probe->same_signal, payload) ? 1 : 0;
  probe->rejected +=
      flight_emit_i32_i32_i32_i32_signal(probe->other_signal, payload) ? 0 : 1;
}

static void release_relay(void *ctx) {
  struct RelayProbe *probe = ctx;
  probe->releases += 1;
}

static int check(int ok, const char *what) {
  if (!ok) {
    printf("flight-ffi erased signal relay: FAILED %s\n", what);
  }
  return ok;
}

int main(void) {
  int ok = 1;
  struct CallbackProbe same_probe = {0};
  struct CallbackProbe other_probe = {0};
  FlightNode *source = flight_create_tilemap();
  FlightNode *target = flight_create_tilemap();
  void *source_owner = flight_enable_tilemap_signals(source);
  void *target_owner = flight_enable_tilemap_signals(target);
  void *source_signal =
      flight_retain_tilemap_signals_on_tile_changed(source_owner);
  void *same_signal = flight_retain_tilemap_signals_on_tile_changed(target_owner);
  void *other_signal =
      flight_retain_tilemap_signals_on_tiles_changed(target_owner);
  struct RelayProbe relay_probe = {same_signal, other_signal, 0, 0, 0, 0};

  ok &= check(source != NULL && target != NULL, "create tilemaps");
  ok &= check(source_owner != NULL && target_owner != NULL,
              "enable signal owners");
  ok &= check(source_signal != NULL && same_signal != NULL &&
                  other_signal != NULL,
              "retain erased signals");

  void *same_connection = flight_connect_i32_i32_i16_signal(
      same_signal, on_payload, &same_probe, release_callback, 0, false, NULL);
  void *other_connection = flight_connect_i32_i32_i32_i32_signal(
      other_signal, on_payload, &other_probe, release_callback, 0, false, NULL);
  void *relay_connection = flight_connect_i32_i32_i16_signal(
      source_signal, relay_payload, &relay_probe, release_relay, 0, false, NULL);
  ok &= check(same_connection != NULL && other_connection != NULL &&
                  relay_connection != NULL,
              "connect erased callbacks");

  flight_resize_tilemap(source, 1, 1);
  flight_set_tilemap_tile(source, 0, 0, 6);
  ok &= check(relay_probe.calls == 1, "source callback receives a token");
  ok &= check(relay_probe.accepted == 1, "same payload family accepts token");
  ok &= check(relay_probe.rejected == 1,
              "different payload family rejects token");
  ok &= check(same_probe.calls == 1, "accepted relay emits once");
  ok &= check(other_probe.calls == 0, "rejected relay does not emit");

  flight_disconnect_signal_connection(relay_connection);
  flight_disconnect_signal_connection(same_connection);
  flight_disconnect_signal_connection(other_connection);
  ok &= check(relay_probe.releases == 1 && same_probe.releases == 1 &&
                  other_probe.releases == 1,
              "disconnect releases every context once");
  flight_free_signal_connection(relay_connection);
  flight_free_signal_connection(same_connection);
  flight_free_signal_connection(other_connection);
  ok &= check(relay_probe.releases == 1 && same_probe.releases == 1 &&
                  other_probe.releases == 1,
              "free does not release contexts twice");

  flight_free_i32_i32_i16_signal(source_signal);
  flight_free_i32_i32_i16_signal(same_signal);
  flight_free_i32_i32_i32_i32_signal(other_signal);
  flight_free_node(target);
  flight_free_node(source);
  if (!ok) {
    return 1;
  }
  printf("flight-ffi erased signal relay: ok\n");
  return 0;
}
