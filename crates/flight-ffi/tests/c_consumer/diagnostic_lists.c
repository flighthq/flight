// A C caller reads diagnostic lists into caller-owned tagged lists. Validating a particle config
// fills one issue per invalid field, and each call clears the list first. Explaining a physics
// world's joints yields one explanation per joint. A missing screen-query capability leaves the
// screen list untouched, and each list frees once.

#include <math.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdio.h>
#include <string.h>

#include "flight_ffi.h"

static bool check(bool condition, const char *message) {
  if (!condition) {
    fprintf(stderr, "diagnostic lists: %s\n", message);
  }
  return condition;
}

static bool has_field(void *issues, const char *field) {
  size_t len = flight_vec_particle_config_issue_len(issues);
  for (size_t i = 0; i < len; i++) {
    void *issue = flight_vec_particle_config_issue_get(issues, i);
    char *name = flight_get_particle_config_issue_field(issue);
    bool match = name != NULL && strcmp(name, field) == 0;
    flight_free_string(name);
    if (match) {
      return true;
    }
  }
  return false;
}

static bool check_particle_issues(void) {
  bool ok = true;
  void *issues = flight_vec_particle_config_issue_create();
  void *config = flight_create_particle_emitter_config(NULL);
  flight_validate_particle_emitter_config(issues, config);
  ok &= check(flight_vec_particle_config_issue_len(issues) == 0, "a default config has no issues");

  flight_set_particle_emitter_config_max_particles(config, NAN);
  flight_validate_particle_emitter_config(issues, config);
  ok &= check(flight_vec_particle_config_issue_len(issues) >= 1 && has_field(issues, "max_particles"),
              "a NaN max_particles is reported by field name");
  char *message =
      flight_get_particle_config_issue_message(flight_vec_particle_config_issue_get(issues, 0));
  ok &= check(message != NULL && message[0] != '\0', "the issue carries a message");
  flight_free_string(message);

  flight_set_particle_emitter_config_max_particles(config, 10.0f);
  flight_validate_particle_emitter_config(issues, config);
  ok &= check(flight_vec_particle_config_issue_len(issues) == 0,
              "validating again clears the previous issues");
  flight_free_particle_emitter_config(config);
  flight_vec_particle_config_issue_free(issues);
  return ok;
}

static bool check_joint_explanations(void) {
  bool ok = true;
  void *world = flight_create_physics_3d_world();
  void *explanations = flight_vec_physics3_djoint_explanation_create();
  flight_explain_physics_3d_joints(explanations, world);
  ok &= check(flight_vec_physics3_djoint_explanation_len(explanations) == 0,
              "a world without joints explains none");

  void *hinge = flight_create_physics_3d_hinge_joint();
  flight_add_physics_3d_joint_physics_3d_hinge_joint(world, hinge);
  flight_explain_physics_3d_joints(explanations, world);
  ok &= check(flight_vec_physics3_djoint_explanation_len(explanations) == 1,
              "one joint yields one explanation");
  void *explanation = flight_vec_physics3_djoint_explanation_get(explanations, 0);
  char *kind = flight_get_physics3_djoint_explanation_kind(explanation);
  ok &= check(kind != NULL && kind[0] != '\0', "the explanation names the joint kind");
  flight_free_string(kind);
  ok &= check(flight_get_physics3_djoint_explanation_index(explanation) == 0,
              "the explanation indexes the joint");
  ok &= check(!flight_get_physics3_djoint_explanation_bodies_resolvable(explanation),
              "a joint whose bodies are not in the world is unresolvable");
  ok &= check(flight_vec_physics3_djoint_explanation_get(explanations, 1) == NULL,
              "reading past the end returns NULL");

  flight_vec_physics3_djoint_explanation_free(explanations);
  flight_free_physics3_dhinge_joint_ref(hinge);
  flight_free_physics3_dworld(world);
  return ok;
}

static bool check_screens(void) {
  void *screens = flight_vec_screen_info_create();
  flight_get_screens(screens, NULL);
  bool ok = check(flight_vec_screen_info_len(screens) == 0,
                  "a missing screen-query capability leaves the list empty");
  flight_vec_screen_info_free(screens);
  return ok;
}

int main(void) {
  bool ok = check_particle_issues();
  ok &= check_joint_explanations();
  ok &= check_screens();
  if (!ok) {
    return 1;
  }
  printf("flight-ffi diagnostic lists: ok\n");
  return 0;
}
