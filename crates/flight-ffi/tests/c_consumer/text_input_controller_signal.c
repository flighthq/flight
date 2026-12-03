/* Strict-C proof for a Ref-owned GUI signal group whose String payload was previously skipped.
 * Real text editing emits on_change, its borrow-scoped token relays through on_submit, and Enter
 * emits on_submit directly. Disposing the controller clears both retained signal cells and releases
 * callback contexts exactly once. */

#include <stdbool.h>
#include <stdio.h>
#include <string.h>

#include "flight_ffi.h"

struct CallbackProbe {
  int calls;
  int releases;
};

struct RelayProbe {
  void *target;
  int calls;
  int relayed;
  int releases;
};

static int failures = 0;

static void check(bool ok, const char *what) {
  if (!ok) {
    printf("flight-ffi text input controller signal: FAILED %s\n", what);
    failures += 1;
  }
}

static void on_string(void *ctx, const FlightSignalPayloadRef *payload) {
  struct CallbackProbe *probe = ctx;
  check(payload != NULL, "string callback carries a borrow-scoped token");
  probe->calls += 1;
}

static void release_callback(void *ctx) {
  struct CallbackProbe *probe = ctx;
  probe->releases += 1;
}

static void relay_change(void *ctx, const FlightSignalPayloadRef *payload) {
  struct RelayProbe *probe = ctx;
  probe->calls += 1;
  probe->relayed += flight_emit_string_signal(probe->target, payload) ? 1 : 0;
}

static void release_relay(void *ctx) {
  struct RelayProbe *probe = ctx;
  probe->releases += 1;
}

int main(void) {
  FlightNode *field = flight_create_rich_text(NULL);
  void *options = flight_create_text_input_controller_options(field);
  void *controller = flight_create_text_input_controller(options);
  flight_free_text_input_controller_options(options);
  void *owner = flight_get_text_input_controller_signals(controller);
  void *change = flight_retain_text_input_controller_signals_on_change(owner);
  void *submit = flight_retain_text_input_controller_signals_on_submit(owner);
  flight_free_text_input_controller_signals_ref(owner);

  check(field != NULL && controller != NULL, "create a real text input controller");
  check(change != NULL && submit != NULL, "retain both String signals through the shared owner");

  struct CallbackProbe submit_probe = {0};
  struct RelayProbe change_probe = {submit, 0, 0, 0};
  void *submit_connection = flight_connect_string_signal(
      submit, on_string, &submit_probe, release_callback, 0, false, NULL);
  void *change_connection = flight_connect_string_signal(
      change, relay_change, &change_probe, release_relay, 0, false, NULL);
  check(submit_connection != NULL && change_connection != NULL,
        "connect both retained String signals");
  check(flight_has_string_signal_slots(change) && flight_has_string_signal_slots(submit),
        "retained handles expose the owner's live slots");

  flight_focus_text_input_controller(controller);
  check(flight_dispatch_text_input_controller_text(controller, "abc"),
        "focused controller accepts text");
  check(change_probe.calls == 1 && change_probe.relayed == 1,
        "on_change emits once and its token relays to on_submit");
  check(submit_probe.calls == 1, "relayed String token reaches the submit callback");
  char *text = flight_get_rich_text_text(field);
  check(text != NULL && strcmp(text, "abc") == 0, "text operation mutated the real field");
  flight_free_string(text);

  void *key = flight_create_text_input_keyboard_data();
  check(key != NULL && flight_set_input_keyboard_data_key(key, "Enter"),
        "create an Enter key payload");
  flight_dispatch_text_input_controller_key_down(controller, key);
  check(change_probe.calls == 2, "multiline Enter also emits its text change");
  check(change_probe.relayed == 2, "Enter change token relays through the same String carrier");
  check(submit_probe.calls == 3, "Enter emits on_submit directly before the relayed change");
  flight_free_input_keyboard_data(key);

  flight_dispose_text_input_controller(controller);
  check(flight_is_signal_connection_connected(change_connection) &&
            flight_is_signal_connection_connected(submit_connection),
        "retained cells outlive controller disposal");
  check(flight_has_string_signal_slots(change) && flight_has_string_signal_slots(submit),
        "retained cells keep their externally owned slots");
  check(change_probe.releases == 0 && submit_probe.releases == 0,
        "controller disposal does not release external contexts");

  flight_disconnect_signal_connection(change_connection);
  flight_disconnect_signal_connection(submit_connection);
  check(change_probe.releases == 1 && submit_probe.releases == 1,
        "explicit disconnect releases both contexts once");
  flight_free_signal_connection(change_connection);
  flight_free_signal_connection(submit_connection);
  check(change_probe.releases == 1 && submit_probe.releases == 1,
        "free does not release disconnected contexts twice");
  flight_free_string_signal(change);
  flight_free_string_signal(submit);
  flight_free_text_input_controller(controller);
  flight_free_node(field);

  if (failures != 0) {
    return 1;
  }
  printf("flight-ffi text input controller signal: ok\n");
  return 0;
}
