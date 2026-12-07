/* createSkin2D from C: influence counts and influences copied from caller arrays into a Skin2D,
 * moved into the shared handle attachment skinning reads, and used to skin points over an authored
 * rig. One vertex follows the root alone; another blends the root and the arm half and half. Deform
 * offsets move each influence's local point, and a deform stream of the wrong length is ignored,
 * as the deform-length explanation reports. A NULL array with a nonzero length, a length too large
 * to address, or counts that do not address exactly the influences make no skin; a skin the field
 * setters left inconsistent does not move into the skinning handle; and skinning refuses influences
 * naming no bone and output too short for its points. */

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
    printf("flight-ffi skin2d deform: FAILED %s\n", what);
    failures += 1;
  }
}

static bool near(float actual, double expected) {
  return fabs((double)actual - expected) < 1e-4;
}

static void *author_bone(void *bones, const char *name, int32_t parent, double x, double y,
                         double rotation) {
  void *bone = flight_create_bone_2d();
  flight_set_bone2_d_name(bone, name);
  flight_set_bone2_d_parent_index(bone, parent);
  flight_set_bone2_d_x(bone, x);
  flight_set_bone2_d_y(bone, y);
  flight_set_bone2_d_rotation(bone, rotation);
  bool pushed = flight_push_bone_2d_list(bones, bone);
  flight_free_bone_2d(bone);
  return pushed ? bones : NULL;
}

static bool explained(void *skin, float *deform, size_t length, bool accepted) {
  void *explanation = flight_explain_skeleton_2d_deform_length(skin, NULL, 0, deform, length);
  char *addressing = flight_get_skeleton2_ddeform_length_explanation_addressing(explanation);
  bool ok = flight_get_skeleton2_ddeform_length_explanation_accepted(explanation) == accepted &&
            flight_get_skeleton2_ddeform_length_explanation_addressed(explanation) == 6 &&
            flight_get_skeleton2_ddeform_length_explanation_offsets(explanation) == length &&
            addressing != NULL && strcmp(addressing, "weighted") == 0;
  flight_free_string(addressing);
  flight_free_skeleton2_ddeform_length_explanation(explanation);
  return ok;
}

int main(void) {
  /* The rig: a root at (10, 20) turned 90 degrees, and an arm 5 units along the root's x axis. */
  void *bones = flight_create_bone_2d_list();
  check(author_bone(bones, "root", -1, 10.0, 20.0, 90.0) != NULL &&
            author_bone(bones, "arm", 0, 5.0, 0.0, 0.0) != NULL,
        "the rig's bones are authored");
  void *skeleton = flight_create_skeleton_2d(bones);
  flight_compute_skeleton_2d_world_transforms(skeleton);

  /* Vertex 0: the root alone at local (1, 0). Vertex 1: the root at local (0, 2) and the arm at
   * its origin, half and half. Each influence is bone index, x, y, weight. */
  uint16_t counts[] = {1, 2};
  float influences[] = {0.0f, 1.0f, 0.0f, 1.0f, 0.0f, 0.0f, 2.0f, 0.5f, 1.0f, 0.0f, 0.0f, 0.5f};
  void *skin = flight_create_skin_2d(counts, 2, influences, 12);
  check(skin != NULL, "a skin copies its counts and influences");
  counts[0] = 9;
  influences[1] = 99.0f;
  float stored[12] = {0};
  size_t stored_len = 0;
  check(flight_get_skin2_d_influences(skin, stored, 12, &stored_len) && stored_len == 12 &&
            stored[1] == 1.0f,
        "the skin keeps its own copy after the caller's arrays change");
  counts[0] = 1;
  influences[1] = 1.0f;

  float deform[] = {1.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f};
  check(explained(skin, deform, 6, true),
        "a weighted deform of one offset pair per influence fits");
  check(explained(skin, deform, 4, false), "a deform of the wrong length is explained as ignored");

  void *shared = flight_skin_2d_into_ref(skin);
  check(shared != NULL, "the skin moves into the handle skinning reads");
  check(flight_skin_2d_into_ref(NULL) == NULL, "a NULL skin moves into nothing");
  void *guards = flight_create_skeleton_2d_guard_state();

  float points[4] = {0};
  flight_skin_skeleton_2d_attachment_points(points, 4, shared, NULL, 0, skeleton, 0, NULL, 0,
                                            "mesh", guards);
  check(near(points[0], 10.0) && near(points[1], 21.0), "a single influence follows its bone");
  check(near(points[2], 9.0) && near(points[3], 22.5), "two influences blend by weight");

  flight_skin_skeleton_2d_attachment_points(points, 4, shared, NULL, 0, skeleton, 0, deform, 6,
                                            "mesh", guards);
  check(near(points[0], 10.0) && near(points[1], 22.0), "a deform offset moves the local point");
  check(near(points[2], 9.0) && near(points[3], 22.5), "zero offsets leave a vertex in place");

  flight_skin_skeleton_2d_attachment_points(points, 4, shared, NULL, 0, skeleton, 0, deform, 4,
                                            "mesh", guards);
  check(near(points[0], 10.0) && near(points[1], 21.0), "a wrong-length deform is ignored");

  /* Malformed streams make no skin; an empty skin is valid. */
  check(flight_create_skin_2d(NULL, 2, influences, 12) == NULL, "NULL counts with a length");
  check(flight_create_skin_2d(counts, 2, NULL, 12) == NULL, "NULL influences with a length");
  check(flight_create_skin_2d(counts, SIZE_MAX, influences, 12) == NULL,
        "a count length too large to address");
  check(flight_create_skin_2d(counts, 2, influences, SIZE_MAX / 2) == NULL,
        "an influence length too large to address");
  void *empty = flight_create_skin_2d(NULL, 0, NULL, 0);
  check(empty != NULL, "an empty skin is valid");
  size_t empty_len = SIZE_MAX;
  check(flight_get_skin2_d_influence_counts(empty, NULL, 0, &empty_len) && empty_len == 0,
        "an empty skin has no vertices");
  flight_free_skin2_d(empty);

  /* Layouts the skinning loop cannot read are refused: the counts must address exactly the
   * influences given, four floats each. A vertex with no influences is a valid layout. */
  check(flight_create_skin_2d(counts, 2, influences, 8) == NULL,
        "counts addressing more influences than given");
  check(flight_create_skin_2d(counts, 1, influences, 12) == NULL,
        "influences left over past the counts");
  check(flight_create_skin_2d(counts, 2, influences, 11) == NULL,
        "influences that are not whole groups of four");
  uint16_t huge[] = {UINT16_MAX, UINT16_MAX};
  check(flight_create_skin_2d(huge, 2, influences, 12) == NULL, "counts far past the influences");
  uint16_t none[] = {0, 1};
  void *sparse = flight_create_skin_2d(none, 2, influences, 4);
  check(sparse != NULL, "a vertex with no influences is a valid layout");
  flight_free_skin2_d(sparse);

  /* The influence field setters can break a valid skin; the move into the shared handle refuses
   * it and leaves it with the caller, and a repaired skin moves. */
  void *edited = flight_create_skin_2d(counts, 2, influences, 12);
  uint16_t too_many[] = {3, 2};
  check(flight_set_skin2_d_influence_counts(edited, too_many, 2),
        "the counts setter takes a value");
  check(flight_skin_2d_into_ref(edited) == NULL, "an inconsistent skin does not move");
  check(flight_set_skin2_d_influence_counts(edited, counts, 2), "the counts are repaired");
  float short_influences[] = {0.0f, 1.0f, 0.0f, 1.0f};
  check(flight_set_skin2_d_influences(edited, short_influences, 4),
        "the influences setter takes a value");
  check(flight_skin_2d_into_ref(edited) == NULL, "too few influences do not move");
  check(flight_set_skin2_d_influences(edited, influences, 12), "the influences are repaired");
  void *repaired = flight_skin_2d_into_ref(edited);
  check(repaired != NULL, "a repaired skin moves");

  /* Skinning refuses, leaving out untouched, influences that name no bone of the skeleton and
   * output too short for the vertices. */
  float sentinel[4] = {-7.0f, -7.0f, -7.0f, -7.0f};
  float bad_bones[][12] = {
      {2.0f, 1.0f, 0.0f, 1.0f, 0.0f, 0.0f, 2.0f, 0.5f, 1.0f, 0.0f, 0.0f, 0.5f},
      {0.5f, 1.0f, 0.0f, 1.0f, 0.0f, 0.0f, 2.0f, 0.5f, 1.0f, 0.0f, 0.0f, 0.5f},
      {-1.0f, 1.0f, 0.0f, 1.0f, 0.0f, 0.0f, 2.0f, 0.5f, 1.0f, 0.0f, 0.0f, 0.5f},
  };
  for (size_t i = 0; i < 3; i += 1) {
    void *stray = flight_skin_2d_into_ref(flight_create_skin_2d(counts, 2, bad_bones[i], 12));
    check(stray != NULL, "a skin with any bone index has a valid layout");
    flight_skin_skeleton_2d_attachment_points(sentinel, 4, stray, NULL, 0, skeleton, 0, NULL, 0,
                                              "mesh", guards);
    check(sentinel[0] == -7.0f && sentinel[3] == -7.0f,
          "an influence naming no bone of the skeleton is refused");
    flight_free_skin_2d_ref(stray);
  }
  flight_skin_skeleton_2d_attachment_points(sentinel, 3, repaired, NULL, 0, skeleton, 0, NULL, 0,
                                            "mesh", guards);
  check(sentinel[0] == -7.0f, "output shorter than two floats per vertex is refused");
  flight_skin_skeleton_2d_attachment_points(NULL, 4, repaired, NULL, 0, skeleton, 0, NULL, 0,
                                            "mesh", guards);
  float rigid[3] = {1.0f, 2.0f, 3.0f};
  flight_skin_skeleton_2d_attachment_points(sentinel, 4, NULL, rigid, 3, skeleton, 0, NULL, 0,
                                            "region", guards);
  check(sentinel[0] == -7.0f, "rigid vertices of odd length are refused");
  flight_skin_skeleton_2d_attachment_points(sentinel, 1, NULL, rigid, 2, skeleton, 0, NULL, 0,
                                            "region", guards);
  check(sentinel[0] == -7.0f, "rigid output shorter than the vertices is refused");
  flight_skin_skeleton_2d_attachment_points(sentinel, 2, NULL, rigid, 2, skeleton, 0, NULL, 0,
                                            "region", guards);
  check(near(sentinel[0], 8.0) && near(sentinel[1], 21.0),
        "valid rigid vertices still follow their bone");
  flight_free_skin_2d_ref(repaired);

  flight_free_skeleton2_dguard_state(guards);
  flight_free_skin_2d_ref(shared);
  flight_free_skin_2d_ref(NULL);
  flight_free_skeleton_2d(skeleton);
  if (failures != 0) {
    return 1;
  }
  printf("flight-ffi skin2d deform: ok\n");
  return 0;
}
