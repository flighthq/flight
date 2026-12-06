/* Strict-C proof for shared LightProbe ownership, grid construction and sampling. */

#include <stdbool.h>
#include <stddef.h>
#include <stdio.h>

#include "flight_ffi.h"

static int check(int ok, const char *what) {
  if (!ok) {
    printf("flight-ffi light probe grid: FAILED %s\n", what);
  }
  return ok;
}

int main(void) {
  int ok = 1;
  float coefficients[27];
  for (size_t index = 0; index < 27; ++index) {
    coefficients[index] = (float)(index + 1);
  }

  void *position = flight_create_vector3(0.0, 0.0, 0.0);
  void *probe = flight_create_light_probe(position, coefficients, 27);
  void *shared_probe = flight_share_light_probe(probe);
  void *bounds = flight_create_aabb(0.0, 0.0, 0.0, 1.0, 1.0, 1.0);
  void *resolution = flight_create_vector3(1.0, 1.0, 1.0);
  const void *probes[] = {shared_probe};
  void *grid = flight_create_light_probe_grid(probes, 1, bounds, resolution);
  ok &= check(position != NULL && probe != NULL && shared_probe != NULL &&
                  bounds != NULL && resolution != NULL && grid != NULL,
              "known probe inputs construct an owned 1x1x1 grid");

  flight_free_light_probe(probe);
  flight_free_light_probe_ref(shared_probe);
  float sampled[27] = {0.0f};
  ok &= check(flight_sample_light_probe_grid(sampled, 27, position, grid),
              "the grid retains its shared probe after caller handles are freed");
  for (size_t index = 0; index < 27; ++index) {
    ok &= check(sampled[index] == coefficients[index],
                "sampling copies the known SH coefficient");
  }

  ok &= check(flight_get_light_probe_grid_enabled(grid),
              "a new grid is enabled");
  flight_set_light_probe_grid_enabled(grid, false);
  ok &= check(!flight_get_light_probe_grid_enabled(grid) &&
                  !flight_sample_light_probe_grid(sampled, 27, position, grid),
              "the enabled accessors gate sampling on the owned grid");
  ok &= check(flight_share_light_probe(NULL) == NULL &&
                  !flight_sample_light_probe_grid(sampled, 27, position, NULL),
              "NULL carrier inputs are refused");

  flight_free_light_probe_grid(grid);
  flight_free_aabb(bounds);
  flight_free_vector3(resolution);
  flight_free_vector3(position);
  flight_free_light_probe_ref(NULL);

  if (!ok) {
    return 1;
  }
  puts("flight-ffi light probe grid: ok");
  return 0;
}
