/* The entity binding calls take typed handles, so a strict C compiler refuses a handle of the wrong
 * kind. Without WRONG_KIND this probe compiles cleanly; each WRONG_KIND case must fail to compile. */

#include <stddef.h>

#include "flight_ffi.h"

void probe(FlightNode *node, FlightEntityBinding *binding, FlightJsonOrdinalTable *table) {
#if !defined(WRONG_KIND)
  (void)table;
  (void)flight_attach_entity_binding(node, binding);
  (void)flight_has_entity_binding(node);
  flight_detach_entity_binding(node);
  flight_free_entity_binding(flight_get_entity_binding(node));
#elif WRONG_KIND == 1
  (void)table;
  /* A binding in the entity position and a node in the binding position. */
  (void)flight_attach_entity_binding(binding, node);
#elif WRONG_KIND == 2
  (void)node;
  (void)binding;
  /* An entity that is not a node. */
  (void)flight_has_entity_binding(table);
#elif WRONG_KIND == 3
  (void)binding;
  (void)table;
  /* A node where a binding is expected. */
  (void)flight_get_entity_binding_context(node);
#endif
}
