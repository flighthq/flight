/* TransformInherit2D from C: the five TRANSFORM_MODE_2D presets and a mode C authors flag by flag,
 * copied into a child bone of an authored rig, each give the child its own world matrix. The rig's
 * root sits at (10, 20), turned 90 degrees and scaled 2, and the child sits at local (1, 0):
 *
 *   Normal                  inherits everything:          (0, 2, -2, 0) at (10, 22)
 *   OnlyTranslation         keeps only the position:      (1, 0, 0, 1)  at (10, 22)
 *   NoRotationOrReflection  keeps the scale, not the turn: (2, 0, 0, 2)  at (10, 22)
 *   NoScale                 keeps the turn, not the scale: (0, 1, -1, 0) at (10, 22)
 *   authored, no translation: rotation and scale only:   (0, 2, -2, 0) at (1, 0)
 *
 * The mode crosses by copy both ways: a bone keeps no reference to the mode it was given, and the
 * getter returns an owned copy whose edits do not reach the bone. */

#include <math.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "flight_ffi.h"

static int failures = 0;

static void check(bool ok, const char *what) {
  if (!ok) {
    printf("flight-ffi transform inherit 2d: FAILED %s\n", what);
    failures += 1;
  }
}

static bool near(double actual, double expected) {
  return fabs(actual - expected) < 1e-9;
}

enum { NORMAL, ONLY_TRANSLATION, NO_ROTATION_OR_REFLECTION, NO_SCALE, NO_SCALE_OR_REFLECTION };

static void *bone(const char *name, int32_t parent, double x, double y, double rotation,
                  double scale) {
  void *out = flight_create_bone_2d();
  flight_set_bone2_d_name(out, name);
  flight_set_bone2_d_parent_index(out, parent);
  flight_set_bone2_d_x(out, x);
  flight_set_bone2_d_y(out, y);
  flight_set_bone2_d_rotation(out, rotation);
  flight_set_bone2_d_scale_x(out, scale);
  flight_set_bone2_d_scale_y(out, scale);
  return out;
}

/* Builds the rig with the child's mode copied from mode and checks the child's world matrix. */
static bool child_world_is(const void *mode, double a, double b, double c, double d, double tx,
                           double ty) {
  void *root = bone("root", -1, 10.0, 20.0, 90.0, 2.0);
  void *child = bone("child", 0, 1.0, 0.0, 0.0, 1.0);
  bool set = flight_set_bone2_d_transform_mode(child, (void *)mode);
  void *bones = flight_create_bone_2d_list();
  flight_push_bone_2d_list(bones, root);
  flight_push_bone_2d_list(bones, child);
  flight_free_bone_2d(child);
  flight_free_bone_2d(root);
  void *skeleton = flight_create_skeleton_2d(bones);
  flight_compute_skeleton_2d_world_transforms(skeleton);
  void *world = flight_create_matrix(0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
  bool ok = set && flight_get_skeleton_2d_bone_world_matrix(world, skeleton, 1) &&
            near(flight_get_matrix_a(world), a) && near(flight_get_matrix_b(world), b) &&
            near(flight_get_matrix_c(world), c) && near(flight_get_matrix_d(world), d) &&
            near(flight_get_matrix_tx(world), tx) && near(flight_get_matrix_ty(world), ty);
  flight_free_matrix(world);
  flight_free_skeleton_2d(skeleton);
  return ok;
}

static bool flags_are(void *mode, bool reflection, bool rotation, bool scale, bool translation) {
  return flight_get_transform_inherit2_d_reflection(mode) == reflection &&
         flight_get_transform_inherit2_d_rotation(mode) == rotation &&
         flight_get_transform_inherit2_d_scale(mode) == scale &&
         flight_get_transform_inherit2_d_translation(mode) == translation;
}

int main(void) {
  static const char *const names[] = {"Normal", "OnlyTranslation", "NoRotationOrReflection",
                                      "NoScale", "NoScaleOrReflection"};
  check(flight_get_transform_mode_2d_len() == 5, "the preset table has five modes");
  void *presets[5] = {0};
  for (size_t i = 0; i < 5; i += 1) {
    char *key = flight_get_transform_mode_2d_key_at(i);
    check(key != NULL && strcmp(key, names[i]) == 0, "the presets keep their Spine names in order");
    flight_free_string(key);
    presets[i] = flight_get_transform_mode_2d_value_at(i);
    check(presets[i] != NULL && flight_get_transform_mode_2d_value_at(i) == presets[i],
          "each preset lends a stable value");
  }
  check(flight_get_transform_mode_2d_value_at(5) == NULL, "an index past the table reads nothing");

  /* The preset flags as C reads them. */
  check(flags_are(presets[NORMAL], true, true, true, true), "Normal inherits every axis");
  check(flags_are(presets[ONLY_TRANSLATION], false, false, false, true),
        "OnlyTranslation inherits only translation");
  check(flags_are(presets[NO_ROTATION_OR_REFLECTION], false, false, true, true),
        "NoRotationOrReflection keeps scale and translation");
  check(flags_are(presets[NO_SCALE], true, true, false, true),
        "NoScale keeps rotation, reflection and translation");
  check(flags_are(presets[NO_SCALE_OR_REFLECTION], false, true, false, true),
        "NoScaleOrReflection keeps rotation and translation");

  /* Distinct inheritance through the authored rig. */
  check(child_world_is(presets[NORMAL], 0.0, 2.0, -2.0, 0.0, 10.0, 22.0),
        "Normal turns, scales and places the child");
  check(child_world_is(presets[ONLY_TRANSLATION], 1.0, 0.0, 0.0, 1.0, 10.0, 22.0),
        "OnlyTranslation places the child without turning or scaling it");
  check(child_world_is(presets[NO_ROTATION_OR_REFLECTION], 2.0, 0.0, 0.0, 2.0, 10.0, 22.0),
        "NoRotationOrReflection scales the child without turning it");
  check(child_world_is(presets[NO_SCALE], 0.0, 1.0, -1.0, 0.0, 10.0, 22.0),
        "NoScale turns the child without scaling it");

  /* A mode C authors: rotation and scale, but neither translation nor reflection. */
  void *authored = flight_create_transform_inherit_2d();
  check(flags_are(authored, false, false, false, false), "a new mode inherits nothing");
  flight_set_transform_inherit2_d_rotation(authored, true);
  flight_set_transform_inherit2_d_scale(authored, true);
  check(flags_are(authored, false, true, true, false), "the authored flags read back");
  check(child_world_is(authored, 0.0, 2.0, -2.0, 0.0, 1.0, 0.0),
        "an authored mode without translation keeps the child at its local position");

  /* The mode crosses by copy both ways. */
  void *child = bone("child", 0, 1.0, 0.0, 0.0, 1.0);
  check(flight_set_bone2_d_transform_mode(child, authored), "a bone takes the authored mode");
  flight_set_transform_inherit2_d_translation(authored, true);
  void *copy = flight_get_bone2_d_transform_mode(child);
  check(copy != NULL && flags_are(copy, false, true, true, false),
        "the bone keeps the mode as it was set");
  flight_set_transform_inherit2_d_rotation(copy, false);
  void *again = flight_get_bone2_d_transform_mode(child);
  check(flags_are(again, false, true, true, false),
        "editing a read copy leaves the bone unchanged");
  check(!flight_set_bone2_d_transform_mode(child, NULL) &&
            !flight_set_bone2_d_transform_mode(NULL, authored),
        "a NULL bone or mode is refused");
  check(flight_get_bone2_d_transform_mode(NULL) == NULL, "a NULL bone has no mode");
  void *fresh = bone("fresh", -1, 0.0, 0.0, 0.0, 1.0);
  void *fresh_mode = flight_get_bone2_d_transform_mode(fresh);
  check(flags_are(fresh_mode, true, true, true, true), "a new bone starts at Normal");

  flight_free_transform_inherit_2d(fresh_mode);
  flight_free_bone_2d(fresh);
  flight_free_transform_inherit_2d(again);
  flight_free_transform_inherit_2d(copy);
  flight_free_bone_2d(child);
  flight_free_transform_inherit_2d(authored);
  flight_free_transform_inherit_2d(NULL);
  if (failures != 0) {
    return 1;
  }
  printf("flight-ffi transform inherit 2d: ok\n");
  return 0;
}
