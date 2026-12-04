/* Strict C use of the interactive state binding, the interaction package's typed owner of its entity
 * binding slot. C authors the document's states field by field, copies a per-phase state into
 * them, and binds them to a node: applying the hovered flag sets the hover alpha on the node,
 * clearing it restores the node's own alpha, and a disposed binding refuses further flags. A valid
 * configuration has no refusal to explain, and every record C built is released by its own free. */

#include <stdbool.h>
#include <stdio.h>

#include "flight_ffi.h"

static int check(int ok, const char *what) {
  if (!ok) {
    printf("flight-ffi node interactive state binding: FAILED %s\n", what);
  }
  return ok;
}

int main(void) {
  int ok = 1;
  FlightNode *node = flight_create_display_object();
  ok &= check(node != NULL && flight_set_node2d_alpha(node, 1.0f), "a node with its own alpha");

  void *hover = flight_create_flight_document_interactive_state();
  ok &= check(flight_set_flight_document_interactive_state_alpha(hover, 0.25), "hover alpha");
  void *states = flight_create_flight_document_interactive_states();
  ok &= check(!flight_has_flight_document_interactive_states_hover(states), "no hover state yet");
  ok &= check(flight_set_flight_document_interactive_states_hover(states, hover), "hover state set");
  ok &= check(!flight_set_flight_document_interactive_states_hover(states, NULL),
              "a NULL state is refused");
  flight_free_flight_document_interactive_state(hover);
  void *copied = flight_get_flight_document_interactive_states_hover(states);
  double copied_alpha = 0.0;
  ok &= check(copied != NULL && flight_get_flight_document_interactive_state_alpha(copied, &copied_alpha) &&
                  copied_alpha == 0.25,
              "the states keep their own copy of the hover state");
  flight_free_flight_document_interactive_state(copied);
  ok &= check(flight_get_flight_document_interactive_states_pressed(states) == NULL,
              "an absent phase reads as NULL");

  void *schemas = flight_create_flight_document_schema_registry();
  ok &= check(flight_explain_node_interactive_state_binding(node, states, schemas, NULL) == NULL,
              "a valid configuration has no refusal");
  void *binding = flight_create_node_interactive_state_binding(node, states, schemas, NULL);
  ok &= check(binding != NULL, "the binding is created");

  void *flags = flight_create_node_interactive_state_flags();
  ok &= check(flight_set_node_interactive_state_flags_hovered(flags, true), "hovered flag");
  ok &= check(flight_apply_node_interactive_states(binding, flags), "hover applies");
  ok &= check(flight_get_node2d_alpha(node) == 0.25f, "the hover alpha is on the node");
  ok &= check(!flight_set_node_interactive_state_flags_hovered(flags, false),
              "a scalar setter returns the value it wrote");
  ok &= check(flight_apply_node_interactive_states(binding, flags), "clearing applies");
  ok &= check(flight_get_node2d_alpha(node) == 1.0f, "the node's own alpha is restored");

  flight_dispose_node_interactive_state_binding(binding);
  ok &= check(flight_set_node_interactive_state_flags_hovered(flags, true), "hovered again");
  ok &= check(!flight_apply_node_interactive_states(binding, flags), "a disposed binding refuses flags");
  ok &= check(flight_get_node2d_alpha(node) == 1.0f, "a refused apply leaves the node");

  flight_free_node_interactive_state_flags(flags);
  flight_free_node_interactive_state_binding(binding);
  flight_free_flight_document_schema_registry(schemas);
  flight_free_flight_document_interactive_states(states);
  flight_free_node(node);
  if (ok) {
    printf("flight-ffi node interactive state binding: ok\n");
  }
  return ok ? 0 : 1;
}
