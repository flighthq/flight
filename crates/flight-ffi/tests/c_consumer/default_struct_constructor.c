/* Strict C use of the default struct constructors: an options struct TypeScript writes as a
 * literal is created at its default, filled field by field and passed to the function that reads
 * it. The constructor's value is owned by the caller and released by its own free; the consumer
 * copies what it reads, so the options may be freed before the result is used. */

#include <stdbool.h>
#include <stdio.h>

#include "flight_ffi.h"

static int check(int ok, const char *what) {
  if (!ok) {
    printf("flight-ffi default struct constructor: FAILED %s\n", what);
  }
  return ok;
}

int main(void) {
  int ok = 1;
  void *options = flight_create_spot_light_options();
  ok &= check(options != NULL, "default options");
  ok &= check(flight_set_spot_light_options_intensity(options, 3.5) &&
                  flight_set_spot_light_options_range(options, 12.0),
              "fill options");

  void *light = flight_create_spot_light(options);
  flight_free_spot_light_options(options);
  ok &= check(light != NULL, "light from options");
  ok &= check(flight_get_spot_light_intensity(light) == 3.5 &&
                  flight_get_spot_light_range(light) == 12.0,
              "the light reads the filled fields after the options are freed");

  /* A default options value creates the same light as no options at all. */
  void *defaults = flight_create_spot_light_options();
  void *from_defaults = flight_create_spot_light(defaults);
  void *from_null = flight_create_spot_light(NULL);
  ok &= check(flight_get_spot_light_intensity(from_defaults) ==
                      flight_get_spot_light_intensity(from_null) &&
                  flight_get_spot_light_range(from_defaults) == flight_get_spot_light_range(from_null),
              "default options match absent options");
  flight_free_spot_light_options(defaults);
  flight_free_spot_light_options(NULL);

  flight_free_spot_light(from_null);
  flight_free_spot_light(from_defaults);
  flight_free_spot_light(light);
  if (ok) {
    printf("flight-ffi default struct constructor: ok\n");
  }
  return ok ? 0 : 1;
}
