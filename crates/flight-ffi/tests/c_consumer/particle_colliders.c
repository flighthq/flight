/* Builds every ParticleCollider variant from C, copies them into collider-list handles, and
 * resolves one moving particle against them: a containing circle clamps and reflects it exactly, a
 * plane clamps and reflects it with restitution, and colliders the particle already satisfies
 * leave it untouched. Collider values are released before use, so the lists own their copies;
 * an out-of-range ColliderMode is refused. Every handle is released exactly once. */

#include <math.h>
#include <stdbool.h>
#include <stdio.h>

#include "flight_ffi.h"

enum { CONTAIN = 0, EXCLUDE = 1 };

static int failures = 0;

static void check(bool ok, const char *what) {
  if (!ok) {
    printf("flight-ffi particle colliders: FAILED %s\n", what);
    failures += 1;
  }
}

static bool near(float actual, float expected) { return fabsf(actual - expected) < 1e-4f; }

static float particle_x(void *pool) {
  return flight_get_particle_object_x(flight_vec_particle_object_get(pool, 0));
}

static void *list_of(void *collider) {
  void *list = flight_vec_particle_collider_create();
  check(collider != NULL && flight_vec_particle_collider_push(list, collider),
        "copy a collider into its list");
  flight_free_particle_collider(collider);
  return list;
}

int main(void) {
  check(flight_create_particle_collider_from_circle_collider(0, 0, 1, 2, 1, 0) == NULL &&
            flight_create_particle_collider_from_rectangle_collider(0, 0, 1, 1, 7, 1, 0) == NULL &&
            flight_create_particle_collider_from_sphere_collider(0, 0, 0, 1, 2, 1, 0) == NULL,
        "an out-of-range ColliderMode is refused");

  /* One still particle at the origin with a long lifetime and no gravity. */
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
  void *slot = flight_create_particle_object();
  void *pool = flight_vec_particle_object_create();
  flight_vec_particle_object_push(pool, slot);
  flight_free_particle_object(slot);
  void *state = flight_create_particle_objects_state();
  flight_update_particle_objects(pool, state, config, 0.01f, NULL);
  check(near(particle_x(pool), 0.0f), "one still particle spawns at the origin");

  /* Give it velocity +5 with a wind force and let it leave the unit circle: x = 2. */
  void *winds = flight_vec_particle_force_create();
  void *wind = flight_create_particle_force_from_wind_force(10.0f, 0.0f, 0.0f);
  flight_vec_particle_force_push(winds, wind);
  flight_free_particle_force(wind);
  flight_apply_particle_object_forces(pool, state, winds, 0.5f);
  flight_update_particle_objects(pool, state, config, 0.4f, NULL);
  check(near(particle_x(pool), 2.0f), "the particle leaves the unit circle");

  /* An elastic containing unit circle clamps it to x = 1 and reflects velocity +5 to -5. */
  void *circle = list_of(flight_create_particle_collider_from_circle_collider(0, 0, 1, CONTAIN, 1, 0));
  flight_apply_particle_object_collisions(pool, state, circle);
  check(near(particle_x(pool), 1.0f), "the containing circle clamps the particle to its edge");
  flight_update_particle_objects(pool, state, config, 0.1f, NULL);
  check(near(particle_x(pool), 0.5f), "the containing circle reflects the velocity");

  /* Colliders the particle already satisfies change nothing: a plane far to its left, a large
   * containing rectangle centred on it, and an excluding sphere far away. */
  void *satisfied = flight_vec_particle_collider_create();
  void *plane_far = flight_create_particle_collider_from_plane_collider(1, 0, 0, -10, 1, 0);
  void *rectangle = flight_create_particle_collider_from_rectangle_collider(0, 0, 100, 100, CONTAIN, 1, 0);
  void *sphere = flight_create_particle_collider_from_sphere_collider(50, 50, 0, 1, EXCLUDE, 1, 0);
  check(plane_far != NULL && rectangle != NULL && sphere != NULL, "create plane, rectangle and sphere");
  flight_vec_particle_collider_push(satisfied, plane_far);
  flight_vec_particle_collider_push(satisfied, rectangle);
  flight_vec_particle_collider_push(satisfied, sphere);
  flight_free_particle_collider(plane_far);
  flight_free_particle_collider(rectangle);
  flight_free_particle_collider(sphere);
  check(flight_vec_particle_collider_len(satisfied) == 3, "the satisfied list holds three colliders");
  flight_apply_particle_object_collisions(pool, state, satisfied);
  check(near(particle_x(pool), 0.5f), "satisfied colliders leave the particle in place");

  /* Moving at -5 it crosses x = 0 to x = -1.5; the plane x >= 0 with restitution 0.5 clamps it to
   * 0 and reflects the velocity to +2.5, so the next 0.4 s update lands at x = 1. */
  flight_update_particle_objects(pool, state, config, 0.4f, NULL);
  check(near(particle_x(pool), -1.5f), "the particle crosses the plane");
  void *plane = list_of(flight_create_particle_collider_from_plane_collider(1, 0, 0, 0, 0.5f, 0));
  flight_apply_particle_object_collisions(pool, state, plane);
  check(near(particle_x(pool), 0.0f), "the plane clamps the particle onto it");
  flight_update_particle_objects(pool, state, config, 0.4f, NULL);
  check(near(particle_x(pool), 1.0f), "the plane reflects the velocity with restitution");

  /* step takes the collider list too, and an empty list resolves nothing. */
  void *none = flight_vec_particle_collider_create();
  flight_apply_particle_object_collisions(pool, state, none);
  flight_step_particle_objects(pool, state, config, 0.0f, NULL, satisfied, NULL);
  check(near(particle_x(pool), 1.0f), "an empty list and a zero step resolve nothing");

  flight_vec_particle_collider_free(none);
  flight_vec_particle_collider_free(plane);
  flight_vec_particle_collider_free(satisfied);
  flight_vec_particle_collider_free(circle);
  flight_vec_particle_collider_free(NULL);
  flight_free_particle_collider(NULL);
  flight_vec_particle_force_free(winds);
  flight_free_particle_objects_state(state);
  flight_vec_particle_object_free(pool);
  flight_free_particle_emitter_config(config);

  if (failures != 0) {
    return 1;
  }
  puts("flight-ffi particle colliders: ok");
  return 0;
}
