/* Benchmark only. This loop is not part of the Flight API. */
#include "flight_ffi.h"

bool test_set_x(FlightNode *const *nodes, size_t count, double x) {
  for (size_t i = 0; i < count; ++i) {
    if (!flight_set_node2d_x(nodes[i], x)) return false;
  }
  return true;
}
