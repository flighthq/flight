/* Builds ParticleForce values from C, copies them into force-list handles, and applies them to one
 * live particle: wind accelerates it by an exact amount, drag then cancels that velocity, and a
 * turbulence list stepped twice from identical state gives identical results. The force values are released before they are applied, so
 * the lists must own their copies. Every handle is released exactly once. */

#include <math.h>
#include <stdbool.h>
#include <stdio.h>

#include "flight_ffi.h"

static int failures = 0;

static void check(bool ok, const char *what) {
  if (!ok) {
    printf("flight-ffi particle forces: FAILED %s\n", what);
    failures += 1;
  }
}

static bool near(float actual, float expected) { return fabsf(actual - expected) < 1e-4f; }

/* One still particle at the origin: no gravity, no spawn speed, a long lifetime. */
static void *create_still_config(void) {
  void *config = flight_create_particle_emitter_config(NULL);
  flight_set_particle_emitter_config_spawn_rate(config, 0.0f);
  flight_set_particle_emitter_config_burst_count(config, 1.0f);
  flight_set_particle_emitter_config_burst_interval(config, 0.0f);
  flight_set_particle_emitter_config_lifetime_min(config, 100.0f);
  flight_set_particle_emitter_config_lifetime_max(config, 100.0f);
  flight_set_particle_emitter_config_speed_min(config, 0.0f);
  flight_set_particle_emitter_config_speed_max(config, 0.0f);
  flight_set_particle_emitter_config_gravity_x(config, 0.0f);
  flight_set_particle_emitter_config_gravity_y(config, 0.0f);
  return config;
}

static void *create_pool(void) {
  void *slot = flight_create_particle_object();
  void *pool = flight_vec_particle_object_create();
  flight_vec_particle_object_push(pool, slot);
  flight_free_particle_object(slot);
  return pool;
}

static float particle_x(void *pool) {
  return flight_get_particle_object_x(flight_vec_particle_object_get(pool, 0));
}

int main(void) {
  void *config = create_still_config();
  void *pool = create_pool();
  void *state = flight_create_particle_objects_state();
  flight_update_particle_objects(pool, state, config, 0.01f, NULL);
  check(flight_get_particle_object_visible(flight_vec_particle_object_get(pool, 0)) &&
            near(particle_x(pool), 0.0f),
        "one still particle spawns at the origin");

  void *wind = flight_create_particle_force_from_wind_force(10.0f, 0.0f, 0.0f);
  void *drag = flight_create_particle_force_from_drag_force(2.0f);
  void *turbulence = flight_create_particle_force_from_turbulence_force(3.0f, 0.5f);
  check(wind != NULL && drag != NULL && turbulence != NULL, "create wind, drag and turbulence");

  void *winds = flight_vec_particle_force_create();
  void *drags = flight_vec_particle_force_create();
  void *turbulences = flight_vec_particle_force_create();
  check(flight_vec_particle_force_push(winds, wind) && flight_vec_particle_force_push(drags, drag) &&
            flight_vec_particle_force_push(turbulences, turbulence),
        "copy each force into its list");
  check(!flight_vec_particle_force_push(winds, NULL), "pushing NULL is refused");
  flight_free_particle_force(wind);
  flight_free_particle_force(drag);
  flight_free_particle_force(turbulence);

  /* Wind (10, 0) for 0.5 s gives velocity 5; the next 0.4 s update moves the particle to x = 2. */
  flight_apply_particle_object_forces(pool, state, winds, 0.5f);
  flight_update_particle_objects(pool, state, config, 0.4f, NULL);
  check(near(particle_x(pool), 2.0f), "wind accelerates the particle by exactly its strength");

  /* Drag 2 for 0.5 s removes strength * velocity * time = 5: the particle stops. */
  flight_apply_particle_object_forces(pool, state, drags, 0.5f);
  flight_update_particle_objects(pool, state, config, 0.4f, NULL);
  check(near(particle_x(pool), 2.0f), "drag cancels the velocity exactly");

  /* An empty list and a zero step apply nothing. */
  void *none = flight_vec_particle_force_create();
  flight_apply_particle_object_forces(pool, state, none, 0.5f);
  flight_apply_particle_object_forces(pool, state, winds, 0.0f);
  flight_update_particle_objects(pool, state, config, 0.4f, NULL);
  check(near(particle_x(pool), 2.0f), "empty lists and zero steps apply no force");

  /* Turbulence is deterministic noise: two identical fresh pools stepped with the same list stay
   * identical, and step accepts NULL where it takes optional forces and colliders. */
  void *first_pool = create_pool();
  void *first_state = flight_create_particle_objects_state();
  void *twin_pool = create_pool();
  void *twin_state = flight_create_particle_objects_state();
  flight_update_particle_objects(first_pool, first_state, config, 0.01f, NULL);
  flight_update_particle_objects(twin_pool, twin_state, config, 0.01f, NULL);
  for (int i = 0; i < 4; i += 1) {
    flight_step_particle_objects(first_pool, first_state, config, 0.25f, turbulences, NULL, NULL);
    flight_step_particle_objects(twin_pool, twin_state, config, 0.25f, turbulences, NULL, NULL);
  }
  float first_x = particle_x(first_pool);
  check(isfinite(first_x) && first_x == particle_x(twin_pool) &&
            flight_get_particle_object_y(flight_vec_particle_object_get(first_pool, 0)) ==
                flight_get_particle_object_y(flight_vec_particle_object_get(twin_pool, 0)),
        "turbulence is deterministic through the list handle");
  flight_step_particle_objects(pool, state, config, 0.4f, NULL, NULL, NULL);
  check(near(particle_x(pool), 2.0f), "step with NULL lists applies no force");
  check(flight_vec_particle_force_len(turbulences) == 1 &&
            flight_vec_particle_force_get(turbulences, 0) != NULL &&
            flight_vec_particle_force_get(turbulences, 1) == NULL,
        "the turbulence list holds one borrowed value");

  flight_vec_particle_force_free(none);
  flight_vec_particle_force_free(turbulences);
  flight_vec_particle_force_free(drags);
  flight_vec_particle_force_free(winds);
  flight_vec_particle_force_free(NULL);
  flight_free_particle_force(NULL);
  flight_free_particle_objects_state(twin_state);
  flight_vec_particle_object_free(twin_pool);
  flight_free_particle_objects_state(first_state);
  flight_vec_particle_object_free(first_pool);
  flight_free_particle_objects_state(state);
  flight_vec_particle_object_free(pool);
  flight_free_particle_emitter_config(config);

  if (failures != 0) {
    return 1;
  }
  puts("flight-ffi particle forces: ok");
  return 0;
}
