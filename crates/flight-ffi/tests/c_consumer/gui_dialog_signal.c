/* Strict-C proof for the nested Option<Ref<GuiDialogEntry>> signal carrier. A real dialog entry
 * activates the source owner, whose borrow-scoped payload token relays into a second dialog's
 * retained signal. The caller can also read the active shared entry through its owned Ref handle,
 * and every signal callback context is released exactly once. */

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
    printf("flight-ffi gui dialog signal: FAILED %s\n", what);
    failures += 1;
  }
}

static void on_active(void *ctx, const FlightSignalPayloadRef *payload) {
  struct CallbackProbe *probe = ctx;
  check(payload != NULL, "active callback carries a borrow-scoped token");
  probe->calls += 1;
}

static void release_callback(void *ctx) {
  struct CallbackProbe *probe = ctx;
  probe->releases += 1;
}

static void relay_active(void *ctx, const FlightSignalPayloadRef *payload) {
  struct RelayProbe *probe = ctx;
  probe->calls += 1;
  probe->relayed +=
      flight_emit_option_ref_gui_dialog_entry_signal(probe->target, payload) ? 1 : 0;
}

static void release_relay(void *ctx) {
  struct RelayProbe *probe = ctx;
  probe->releases += 1;
}

static void *active_signal(void *dialog) {
  void *owner = flight_get_gui_dialog_signals(dialog);
  check(owner != NULL, "get shared dialog signal owner");
  void *signal = flight_retain_gui_dialog_signals_on_active_change(owner);
  flight_free_gui_dialog_signals_ref(owner);
  return signal;
}

int main(void) {
  FlightNode *root = flight_create_display_object();
  void *entry = flight_create_gui_dialog_entry("settings", root);
  void *source_dialog = flight_create_gui_dialog(NULL);
  void *target_dialog = flight_create_gui_dialog(NULL);
  void *source = active_signal(source_dialog);
  void *target = active_signal(target_dialog);
  check(root != NULL && entry != NULL, "create a real dialog entry");
  check(source_dialog != NULL && target_dialog != NULL, "create dialog owners");
  check(source != NULL && target != NULL, "retain both nested-payload signals");

  struct CallbackProbe target_probe = {0};
  struct RelayProbe source_probe = {target, 0, 0, 0};
  void *target_connection = flight_connect_option_ref_gui_dialog_entry_signal(
      target, on_active, &target_probe, release_callback, 0, false, NULL);
  void *source_connection = flight_connect_option_ref_gui_dialog_entry_signal(
      source, relay_active, &source_probe, release_relay, 0, false, NULL);
  check(target_connection != NULL && source_connection != NULL,
        "connect both nested-payload signals");
  check(flight_get_option_ref_gui_dialog_entry_signal_slot_count(source) == 1 &&
            flight_get_option_ref_gui_dialog_entry_signal_slot_count(target) == 1,
        "retained handles expose their owner slots");

  check(flight_enqueue_gui_dialog(source_dialog, entry), "enqueue and activate the real entry");
  check(source_probe.calls == 1 && source_probe.relayed == 1,
        "active change token relays through the same payload family");
  check(target_probe.calls == 1, "relayed nested entry token reaches the target callback");
  void *active = flight_get_active_gui_dialog_entry(source_dialog);
  check(active != NULL, "active entry is readable as an owned shared handle");
  char *id = flight_get_gui_dialog_entry_id(active);
  check(id != NULL && strcmp(id, "settings") == 0, "active shared entry preserves its id");
  flight_free_string(id);
  flight_free_gui_dialog_entry_ref(active);

  flight_dispose_gui_dialog(source_dialog);
  flight_dispose_gui_dialog(target_dialog);
  check(flight_is_signal_connection_connected(source_connection) &&
            flight_is_signal_connection_connected(target_connection),
        "retained signal cells outlive their dialog owners");
  check(source_probe.releases == 0 && target_probe.releases == 0,
        "dialog disposal does not release external callbacks");

  flight_disconnect_signal_connection(source_connection);
  flight_disconnect_signal_connection(target_connection);
  check(source_probe.releases == 1 && target_probe.releases == 1,
        "explicit disconnect releases both contexts once");
  flight_free_signal_connection(source_connection);
  flight_free_signal_connection(target_connection);
  check(source_probe.releases == 1 && target_probe.releases == 1,
        "free does not release disconnected contexts twice");

  flight_free_option_ref_gui_dialog_entry_signal(source);
  flight_free_option_ref_gui_dialog_entry_signal(target);
  flight_free_gui_dialog(source_dialog);
  flight_free_gui_dialog(target_dialog);
  flight_free_gui_dialog_entry_ref(entry);
  flight_free_node(root);

  if (failures != 0) {
    return 1;
  }
  printf("flight-ffi gui dialog signal: ok\n");
  return 0;
}
