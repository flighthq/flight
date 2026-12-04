/* Strict C use of the command family through its shared CommandRef handles. Concrete commands
 * upcast to CommandRef; a history with no bindings explains the missing kind and refuses to execute,
 * and once the default bindings are registered a composite of an add and a reorder applies as one
 * entry, undoes as one and redoes as one. History entries read back as new handles that outlive
 * their list. A property batch is built from assignment records C constructs; with an empty
 * property-access registry it executes as a recorded no-op. */

#include <stdbool.h>
#include <stdio.h>
#include <string.h>

#include "flight_ffi.h"

static int check(int ok, const char *what) {
  if (!ok) {
    printf("flight-ffi command history: FAILED %s\n", what);
  }
  return ok;
}

static bool child_is(FlightNode *parent, int index, FlightNode *expected) {
  FlightNode *child = flight_get_node_child_at(parent, index);
  bool same = child != NULL && flight_node_equals(child, expected);
  flight_free_node(child);
  return same;
}

int main(void) {
  int ok = 1;
  FlightNode *parent = flight_create_display_object();
  FlightNode *first = flight_create_display_object();
  FlightNode *second = flight_create_display_object();
  flight_free_node(flight_add_node_child(parent, first));
  ok &= check(flight_get_node_child_count(parent) == 1, "one child to start");

  void *history = flight_create_command_history();
  void *access = flight_create_command_property_access();
  void *add = flight_create_add_node_child_command(parent, second);
  void *reorder = flight_create_reorder_node_child_command(parent, second, 0);
  void *add_ref = flight_upcast_add_node_child_command(add);
  void *reorder_ref = flight_upcast_reorder_node_child_command(reorder);
  ok &= check(history != NULL && access != NULL && add_ref != NULL && reorder_ref != NULL,
              "commands upcast to CommandRef");
  ok &= check(flight_upcast_add_node_child_command(NULL) == NULL, "a NULL command upcasts to NULL");

  const void *children[] = {add_ref, reorder_ref};
  void *composite = flight_create_composite_command(children, 2);
  void *composite_ref = flight_upcast_composite_command(composite);
  ok &= check(composite_ref != NULL, "the composite upcasts");

  void *unbound = flight_explain_command_dispatch(history, composite_ref);
  char *missing = flight_get_command_dispatch_explanation_missing_kind(unbound);
  ok &= check(!flight_get_command_dispatch_explanation_resolved(unbound) && missing != NULL &&
                  strcmp(missing, "CompositeCommand") == 0,
              "an unbound history names the missing kind");
  flight_free_string(missing);
  flight_free_command_dispatch_explanation(unbound);
  ok &= check(!flight_execute_command(history, composite_ref), "an unbound history refuses");
  ok &= check(flight_get_node_child_count(parent) == 1, "a refused command changes nothing");

  flight_register_default_command_bindings(history, access);
  void *bound = flight_explain_command_dispatch(history, composite_ref);
  ok &= check(flight_get_command_dispatch_explanation_resolved(bound), "a bound history resolves");
  flight_free_command_dispatch_explanation(bound);

  ok &= check(flight_execute_command(history, composite_ref), "the composite executes");
  ok &= check(flight_get_node_child_count(parent) == 2 && child_is(parent, 0, second) &&
                  child_is(parent, 1, first),
              "the add and the reorder both applied");
  ok &= check(flight_get_command_history_index(history) == 1, "one history entry");

  void *entries = flight_create_command_list();
  flight_get_command_history_entries(entries, history);
  ok &= check(flight_get_command_list_length(entries) == 1, "the history lists one entry");
  void *entry = flight_get_command_list_item(entries, 0);
  ok &= check(entry != NULL && flight_get_command_list_item(entries, 1) == NULL &&
                  flight_get_command_list_item(NULL, 0) == NULL,
              "an index past the end or a NULL list reads nothing");
  flight_free_command_list(entries);
  void *listed = flight_explain_command_dispatch(history, entry);
  ok &= check(flight_get_command_dispatch_explanation_resolved(listed),
              "a listed entry outlives its list");
  flight_free_command_dispatch_explanation(listed);
  flight_free_command_ref(entry);

  ok &= check(flight_undo_command(history), "the composite undoes");
  ok &= check(flight_get_node_child_count(parent) == 1 && child_is(parent, 0, first),
              "undo reverses both children");
  ok &= check(flight_redo_command(history), "the composite redoes");
  ok &= check(flight_get_node_child_count(parent) == 2 && child_is(parent, 0, second),
              "redo reapplies both children");

  void *null_value = flight_create_null_unknown();
  void *assignment = flight_create_command_property_assignment(first, "alpha", null_value);
  ok &= check(assignment != NULL, "an assignment record");
  ok &= check(flight_create_command_property_assignment(NULL, "alpha", NULL) == NULL &&
                  flight_create_command_property_assignment(first, NULL, NULL) == NULL,
              "an assignment needs a target and a property");
  char *property = flight_get_command_property_assignment_property(assignment);
  ok &= check(property != NULL && strcmp(property, "alpha") == 0, "the assignment's property");
  flight_free_string(property);
  const void *assignments[] = {assignment};
  void *batch = flight_create_set_node_property_command_batch(assignments, 1, access);
  void *batch_ref = flight_upcast_set_node_property_command(batch);
  ok &= check(batch_ref != NULL, "the batch command");
  ok &= check(flight_execute_command(history, batch_ref) &&
                  flight_get_command_history_index(history) == 2,
              "an unregistered property executes as a recorded no-op");
  ok &= check(flight_get_node_child_count(parent) == 2, "the no-op leaves the graph");

  flight_free_command_ref(batch_ref);
  flight_free_set_node_property_command_ref(batch);
  flight_free_command_property_assignment(assignment);
  flight_free_unknown(null_value);
  flight_free_command_ref(composite_ref);
  flight_free_composite_command_ref(composite);
  flight_free_command_ref(reorder_ref);
  flight_free_command_ref(add_ref);
  flight_free_reorder_node_child_command_ref(reorder);
  flight_free_add_node_child_command_ref(add);
  flight_free_command_property_access_ref(access);
  flight_free_command_history_ref(history);
  flight_free_node(second);
  flight_free_node(first);
  flight_free_node(parent);
  if (ok) {
    printf("flight-ffi command history: ok\n");
  }
  return ok ? 0 : 1;
}
