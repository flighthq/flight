/* Strict-C proof for the TreeView controller's shared item carriers. C builds a real two-level
 * tree, retains all three owner-backed signals, and produces the typed item, erased tuple and
 * erased optional payloads. Retained signal cells outlive controller disposal, and every callback
 * context is released exactly once. */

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
    printf("flight-ffi tree view controller signal: FAILED %s\n", what);
    failures += 1;
  }
}

static void on_activate(void *ctx, void *payload) {
  struct CallbackProbe *probe = ctx;
  check(payload != NULL, "activate callback carries a borrowed shared item");
  check(!flight_has_tree_view_controller_item_expanded(payload),
        "activate callback item handle is readable");
  probe->calls += 1;
}

static void on_erased(void *ctx, const FlightSignalPayloadRef *payload) {
  struct CallbackProbe *probe = ctx;
  check(payload != NULL, "erased callback carries a borrow-scoped token");
  probe->calls += 1;
}

static void release_probe(void *ctx) {
  struct CallbackProbe *probe = ctx;
  probe->releases += 1;
}

int main(void) {
  FlightNode *child_visual = flight_create_display_object();
  FlightNode *root_visual = flight_create_display_object();
  void *child = flight_create_tree_view_controller_item(child_visual, NULL);
  void *root = flight_create_tree_view_controller_item(root_visual, child);
  void *options = flight_create_tree_view_controller_options();
  check(child_visual != NULL && root_visual != NULL, "create tree visuals");
  check(child != NULL && root != NULL && options != NULL, "create tree item carriers");
  check(flight_create_tree_view_controller_item(NULL, NULL) == NULL,
        "reject a missing item visual");
  check(!flight_append_tree_view_controller_options_item(NULL, root) &&
            !flight_append_tree_view_controller_options_item(options, NULL),
        "reject missing options and item handles");
  check(flight_append_tree_view_controller_options_item(options, root),
        "append a cloned root item");

  void *controller = flight_create_tree_view_controller(options);
  flight_free_tree_view_controller_options(options);
  check(controller != NULL, "create a non-empty tree controller");
  void *owner = flight_get_tree_view_controller_signals(controller);
  void *activate = flight_retain_tree_view_controller_signals_on_activate(owner);
  void *expand = flight_retain_tree_view_controller_signals_on_expand_change(owner);
  void *select = flight_retain_tree_view_controller_signals_on_select(owner);
  flight_free_tree_view_controller_signals_ref(owner);
  check(activate != NULL && expand != NULL && select != NULL,
        "retain all owner-backed tree signals");

  struct CallbackProbe activate_probe = {0};
  struct CallbackProbe expand_probe = {0};
  struct CallbackProbe select_probe = {0};
  void *activate_connection = flight_connect_tree_view_controller_item_signal(
      activate, on_activate, &activate_probe, release_probe, 0, false, NULL);
  void *expand_connection = flight_connect_ref_tree_view_controller_item_bool_signal(
      expand, on_erased, &expand_probe, release_probe, 0, false, NULL);
  void *select_connection = flight_connect_option_ref_tree_view_controller_item_signal(
      select, on_erased, &select_probe, release_probe, 0, false, NULL);
  check(activate_connection != NULL && expand_connection != NULL && select_connection != NULL,
        "connect all tree payload families");
  check(flight_get_tree_view_controller_item_signal_slot_count(activate) == 1 &&
            flight_get_ref_tree_view_controller_item_bool_signal_slot_count(expand) == 1 &&
            flight_get_option_ref_tree_view_controller_item_signal_slot_count(select) == 1,
        "retained signals expose their owner slots");

  flight_emit_tree_view_controller_item_signal(activate, root);
  flight_set_tree_view_controller_selected_item(controller, root);
  flight_set_tree_view_controller_item_expanded(controller, root, true);
  check(activate_probe.calls == 1, "typed item payload reaches its callback");
  check(select_probe.calls == 1, "optional item payload reaches its callback");
  check(expand_probe.calls == 1, "item and bool tuple payload reaches its callback");
  check(flight_is_tree_view_controller_item_expanded(controller, root),
        "real tree owner records the expansion");

  flight_dispose_tree_view_controller(controller);
  flight_free_tree_view_controller(controller);
  check(flight_is_signal_connection_connected(activate_connection) &&
            flight_is_signal_connection_connected(expand_connection) &&
            flight_is_signal_connection_connected(select_connection),
        "retained signal cells outlive their tree controller");
  check(activate_probe.releases == 0 && expand_probe.releases == 0 &&
            select_probe.releases == 0,
        "controller disposal does not release external callbacks");

  flight_disconnect_signal_connection(activate_connection);
  flight_disconnect_signal_connection(expand_connection);
  flight_disconnect_signal_connection(select_connection);
  check(activate_probe.releases == 1 && expand_probe.releases == 1 &&
            select_probe.releases == 1,
        "explicit disconnect releases every context once");
  flight_free_signal_connection(activate_connection);
  flight_free_signal_connection(expand_connection);
  flight_free_signal_connection(select_connection);
  check(activate_probe.releases == 1 && expand_probe.releases == 1 &&
            select_probe.releases == 1,
        "free does not release disconnected contexts twice");

  flight_free_tree_view_controller_item_signal(activate);
  flight_free_ref_tree_view_controller_item_bool_signal(expand);
  flight_free_option_ref_tree_view_controller_item_signal(select);
  flight_free_tree_view_controller_item_ref(root);
  flight_free_tree_view_controller_item_ref(child);
  flight_free_node(root_visual);
  flight_free_node(child_visual);

  if (failures != 0) {
    return 1;
  }
  printf("flight-ffi tree view controller signal: ok\n");
  return 0;
}
