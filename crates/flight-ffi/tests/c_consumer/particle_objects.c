/* Builds a caller-owned ParticleObject pool from C: one template object filled through its setters
 * and copied into a vec handle. The template is released before simulation, so the pool must own
 * independent copies. One burst spawns into the free slots, the particles die at their lifetime,
 * and the emitter completes after its duration. Every handle is released exactly once. */

#include <stdbool.h>
#include <stdio.h>

#include "flight_ffi.h"

static int failures = 0;

static void check(bool ok, const char *what) {
  if (!ok) {
    printf("flight-ffi particle objects: FAILED %s\n", what);
    failures += 1;
  }
}

static int count_visible(void *pool) {
  int visible = 0;
  for (size_t i = 0; i < flight_vec_particle_object_len(pool); i += 1) {
    if (flight_get_particle_object_visible(flight_vec_particle_object_get(pool, i))) {
      visible += 1;
    }
  }
  return visible;
}

int main(void) {
  void *template_object = flight_create_particle_object();
  check(template_object != NULL, "create a default particle object");
  check(flight_get_particle_object_alpha(template_object) == 1.0f &&
            flight_get_particle_object_scale_x(template_object) == 1.0f &&
            !flight_get_particle_object_visible(template_object) &&
            !flight_has_particle_object_blend_mode(template_object),
        "the default object is a free, opaque, unit-scale slot");
  check(flight_set_particle_object_alpha(template_object, 0.25f) == 0.25f,
        "set the template alpha");
  flight_set_particle_object_x(template_object, 7.0f);

  void *pool = flight_vec_particle_object_create();
  for (int i = 0; i < 4; i += 1) {
    check(flight_vec_particle_object_push(pool, template_object), "copy the template into the pool");
  }
  check(!flight_vec_particle_object_push(pool, NULL), "pushing NULL is refused");
  check(flight_vec_particle_object_len(pool) == 4, "the pool has four slots");
  check(flight_vec_particle_object_len(NULL) == 0 && flight_vec_particle_object_get(pool, 4) == NULL,
        "NULL handles and out-of-range slots read as empty");

  /* The pool holds copies: editing or releasing the template leaves every slot intact. */
  flight_set_particle_object_alpha(template_object, 0.75f);
  flight_free_particle_object(template_object);
  template_object = NULL;
  check(flight_get_particle_object_alpha(flight_vec_particle_object_get(pool, 3)) == 0.25f &&
            flight_get_particle_object_x(flight_vec_particle_object_get(pool, 3)) == 7.0f,
        "slots keep the values copied at push time");

  void *config = flight_create_particle_emitter_config(NULL);
  flight_set_particle_emitter_config_spawn_rate(config, 0.0f);
  flight_set_particle_emitter_config_burst_count(config, 2.0f);
  flight_set_particle_emitter_config_burst_interval(config, 0.0f);
  flight_set_particle_emitter_config_lifetime_min(config, 0.5f);
  flight_set_particle_emitter_config_lifetime_max(config, 0.5f);
  flight_set_particle_emitter_config_duration(config, 1.0f);
  flight_set_particle_emitter_config_looping(config, false);
  void *state = flight_create_particle_objects_state();

  check(!flight_is_particle_objects_complete(pool, state, config),
        "a fresh emitter is not complete");
  flight_update_particle_objects(pool, state, config, 0.1f, NULL);
  check(count_visible(pool) == 2, "one burst spawns two particles into free slots");
  check(!flight_get_particle_object_visible(flight_vec_particle_object_get(pool, 3)) &&
            flight_get_particle_object_alpha(flight_vec_particle_object_get(pool, 3)) == 0.25f,
        "unspawned slots are untouched");

  flight_update_particle_objects(pool, state, config, 0.5f, NULL);
  check(count_visible(pool) == 0, "particles die at their lifetime");
  check(!flight_is_particle_objects_complete(pool, state, config),
        "the emitter is not complete before its duration");

  flight_update_particle_objects(pool, state, config, 0.5f, NULL);
  check(flight_is_particle_objects_complete(pool, state, config),
        "the emitter completes once its duration passes with no live particles");

  void *empty = flight_vec_particle_object_create();
  flight_update_particle_objects(empty, state, config, 0.1f, NULL);
  check(flight_vec_particle_object_len(empty) == 0, "an empty pool updates as a no-op");

  flight_vec_particle_object_free(empty);
  flight_free_particle_objects_state(state);
  flight_free_particle_emitter_config(config);
  flight_vec_particle_object_free(pool);
  flight_vec_particle_object_free(NULL);
  flight_free_particle_object(NULL);

  if (failures != 0) {
    return 1;
  }
  puts("flight-ffi particle objects: ok");
  return 0;
}
