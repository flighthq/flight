/* Shared native callback for hxcpp and HLC. The test runs layout synchronously on one thread. */
#include <stddef.h>

static int flight_measure_calls;
static int flight_measure_releases;

static float flight_test_measure(void *context, const char *text, size_t length, void *format) {
  (void)context;
  if (text && length && format) ++flight_measure_calls;
  return (float)length * 8.0f;
}

static void flight_test_release(void *context) {
  (void)context;
  ++flight_measure_releases;
}

#ifdef FLIGHT_MEASURE_HLC
#include <hl.h>
HL_PRIM vbyte *flight_test_measure_address(void) { return (vbyte *)flight_test_measure; }
HL_PRIM vbyte *flight_test_release_address(void) { return (vbyte *)flight_test_release; }
HL_PRIM int flight_test_measure_calls(void) { return flight_measure_calls; }
HL_PRIM int flight_test_measure_releases(void) { return flight_measure_releases; }
#endif
