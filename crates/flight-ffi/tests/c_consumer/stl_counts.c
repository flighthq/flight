/* STL counts cross as int64_t: the count when the source is well formed, -1 when it is not or an
 * argument is refused. */

#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "flight_ffi.h"

static int failures = 0;

static void check(bool ok, const char *what) {
  if (!ok) {
    printf("flight-ffi STL counts: FAILED %s\n", what);
    failures += 1;
  }
}

int main(void) {
  const char *ascii = "solid pair\n"
                      "facet normal 0 0 1\n outer loop\n"
                      "  vertex 0 0 0\n  vertex 1 0 0\n  vertex 0 1 0\n endloop\nendfacet\n"
                      "facet normal 0 0 1\n outer loop\n"
                      "  vertex 1 0 0\n  vertex 1 1 0\n  vertex 0 1 0\n endloop\nendfacet\n"
                      "endsolid pair\n";
  check(flight_count_ascii_stl_facets(ascii) == 2, "count two ASCII facets");
  check(flight_count_ascii_stl_facets("not an stl") == -1, "a non-STL text has no count");
  check(flight_count_ascii_stl_facets("solid broken\nfacet normal 0 0 1\n") == -1,
        "a truncated ASCII facet has no partial count");
  check(flight_count_ascii_stl_facets(NULL) == -1, "NULL text is refused");

  /* An 80-byte header, a little-endian u32 triangle count, then 50 bytes per triangle. */
  uint8_t binary[84 + 50];
  memset(binary, 0, sizeof binary);
  binary[80] = 1;
  check(flight_read_binary_stl_triangle_count(binary, sizeof binary) == 1,
        "read one binary triangle");
  check(flight_read_binary_stl_triangle_count(binary, sizeof binary - 1) == -1,
        "a truncated binary STL has no count");
  check(flight_read_binary_stl_triangle_count(binary, 10) == -1, "a short header has no count");
  binary[80] = 0;
  check(flight_read_binary_stl_triangle_count(binary, 84) == -1,
        "a zero-triangle binary STL has no count");
  check(flight_read_binary_stl_triangle_count(NULL, 0) == -1, "NULL bytes have no count");

  if (failures != 0) {
    return 1;
  }
  printf("flight-ffi STL counts: ok\n");
  return 0;
}
