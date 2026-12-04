#include "flight_ffi.h"

/* A node's interaction-state cell and the owned interaction-state record are distinct opaque C
 * types: neither is read, written or freed through the other's functions. */

bool record_reader_refuses_a_state_cell(FlightNodeInteractionStateRef *cell) {
  return flight_get_node_interaction_state_focusable(cell);
}

void cell_free_refuses_a_record(FlightNodeInteractionState *record) {
  flight_free_node_interaction_state_ref(record);
}

void record_free_refuses_a_state_cell(FlightNodeInteractionStateRef *cell) {
  flight_free_node_interaction_state(cell);
}

FlightNodeInteractionState *record_refuses_a_state_cell_result(FlightNode *node) {
  return flight_enable_node_interaction_state(node);
}
