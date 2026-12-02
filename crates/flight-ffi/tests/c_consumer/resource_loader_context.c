/* Strict C use of the loader context constructor. The context bundles two host-supplied
 * capabilities, borrowed from the caller's host and cloned; without both it is refused, and no
 * loader is created from a NULL context. */

#include <stdio.h>

#include "flight_ffi.h"

static int check(int ok, const char *what) {
  if (!ok) {
    printf("flight-ffi resource loader context: FAILED %s\n", what);
  }
  return ok;
}

int main(void) {
  int ok = 1;
  ok &= check(flight_create_resource_loader_context(NULL, NULL) == NULL,
              "a context needs both host capabilities");
  flight_free_resource_loader_context(NULL);
  if (ok) {
    printf("flight-ffi resource loader context: ok\n");
  }
  return ok ? 0 : 1;
}
