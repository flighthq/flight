/* Strict C use of the skeleton2d bone and slot records. C builds bones and slots at their default
 * fields, names them through their accessors, and finds one by name in an array of record handles,
 * which each call copies, so the records stay C's. A slot with no attachment takes deform offsets
 * authored for no attachment, reads them back through the slot and through the deform record the
 * write returns, and clears them with NULL offsets. A published attachment is a shared identity: a
 * slot shows it, and offsets authored for it apply only while the slot shows that same one. */

#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "flight_ffi.h"

static int check(int ok, const char *what) {
  if (!ok) {
    printf("flight-ffi skeleton2d rig records: FAILED %s\n", what);
  }
  return ok;
}

int main(void) {
  int ok = 1;
  void *root = flight_create_bone_2d();
  void *arm = flight_create_bone_2d();
  ok &= check(root != NULL && arm != NULL && flight_get_bone2_d_parent_index(root) == -1 &&
                  flight_get_bone2_d_scale_x(root) == 1.0 && !flight_has_bone2_d_name(root),
              "bones start at their default fields");
  flight_set_bone2_d_name(root, "root");
  flight_set_bone2_d_name(arm, "arm");
  flight_set_bone2_d_parent_index(arm, 0);
  flight_set_bone2_d_length(arm, 12.5);
  char *arm_name = flight_get_bone2_d_name(arm);
  ok &= check(arm_name != NULL && strcmp(arm_name, "arm") == 0 &&
                  flight_get_bone2_d_parent_index(arm) == 0 && flight_get_bone2_d_length(arm) == 12.5,
              "a bone's fields read back");
  flight_free_string(arm_name);
  const void *bones[] = {root, arm};
  ok &= check(flight_index_of_bone(bones, 2, "arm") == 1 &&
                  flight_index_of_bone(bones, 2, "root") == 0 &&
                  flight_index_of_bone(bones, 2, "leg") == -1 &&
                  flight_index_of_bone(NULL, 0, "arm") == -1,
              "a bone is found by name");

  void *body = flight_create_slot_2d();
  void *hand = flight_create_slot_2d();
  flight_set_slot2_d_name(body, "body");
  flight_set_slot2_d_name(hand, "hand");
  flight_set_slot2_d_bone_index(hand, 1);
  flight_set_slot2_d_color(hand, 0xff8040ffu);
  uint32_t color = 0;
  ok &= check(flight_get_slot2_d_bone_index(hand) == 1 && flight_has_slot2_d_color(hand) &&
                  flight_get_slot2_d_color(hand, &color) && color == 0xff8040ffu &&
                  !flight_has_slot2_d_color(body),
              "a slot's fields read back");
  const void *slots[] = {body, hand};
  ok &= check(flight_index_of_spine_slot(slots, 2, "hand") == 1 &&
                  flight_index_of_spine_slot(slots, 2, "tail") == -1,
              "a slot is found by name");

  ok &= check(flight_get_skeleton_2d_slot_deform_offsets(hand) == NULL, "a fresh slot has no deform");
  float offsets[] = {0.5f, -0.5f, 1.0f, 2.0f};
  void *deform = flight_set_skeleton_2d_slot_deform(hand, NULL, offsets, 4);
  float copied[4] = {0};
  size_t copied_len = 0;
  ok &= check(deform != NULL &&
                  flight_get_skeleton2_dslot_deform_offsets(deform, copied, 4, &copied_len) &&
                  copied_len == 4 && copied[0] == 0.5f && copied[3] == 2.0f,
              "the written deform reads back");
  const float *shown = flight_get_skeleton_2d_slot_deform_offsets(hand);
  ok &= check(shown != NULL && shown[1] == -0.5f && shown[2] == 1.0f,
              "offsets authored for no attachment apply to a slot showing none");
  ok &= check(flight_set_skeleton_2d_slot_deform(hand, NULL, NULL, 0) == NULL &&
                  flight_get_skeleton_2d_slot_deform_offsets(hand) == NULL,
              "NULL offsets clear the deform");

  void *plate_record = flight_create_region_attachment_2d();
  flight_set_region_attachment2_d_name(plate_record, "plate");
  void *plate = flight_publish_region_attachment_2d(plate_record);
  void *glove = flight_publish_mesh_attachment_2d(flight_create_mesh_attachment_2d());
  char *plate_kind = flight_get_attachment_2d_ref_kind(plate);
  char *region_kind = flight_region_attachment_2d_kind();
  char *plate_name = flight_get_attachment_2d_ref_name(plate);
  ok &= check(plate != NULL && glove != NULL && plate_kind != NULL && region_kind != NULL &&
                  strcmp(plate_kind, region_kind) == 0 && plate_name != NULL &&
                  strcmp(plate_name, "plate") == 0 && flight_get_attachment_2d_ref_name(glove) == NULL,
              "a published attachment keeps its kind and name");
  flight_free_string(plate_name);
  flight_free_string(region_kind);
  flight_free_string(plate_kind);
  ok &= check(flight_publish_region_attachment_2d(NULL) == NULL && flight_get_slot2_d_attachment(hand) == NULL,
              "nothing publishes from NULL and a fresh slot shows nothing");

  flight_set_slot2_d_attachment(hand, plate);
  void *shown_attachment = flight_get_slot2_d_attachment(hand);
  ok &= check(flight_equals_attachment_2d_ref(shown_attachment, plate) &&
                  !flight_equals_attachment_2d_ref(shown_attachment, glove) &&
                  !flight_equals_attachment_2d_ref(NULL, plate),
              "the slot shows the published attachment itself");
  flight_free_attachment_2d_ref(shown_attachment);
  flight_set_skeleton_2d_slot_deform(hand, plate, offsets, 4);
  const float *plate_offsets = flight_get_skeleton_2d_slot_deform_offsets(hand);
  ok &= check(plate_offsets != NULL && plate_offsets[3] == 2.0f,
              "offsets authored for the shown attachment apply");
  flight_set_slot2_d_attachment(hand, glove);
  ok &= check(flight_get_skeleton_2d_slot_deform_offsets(hand) == NULL,
              "offsets authored for another attachment do not apply");
  flight_set_slot2_d_attachment(hand, NULL);
  ok &= check(flight_get_slot2_d_attachment(hand) == NULL, "NULL shows nothing");

  flight_free_attachment_2d_ref(glove);
  flight_free_attachment_2d_ref(plate);
  flight_free_slot_2d(hand);
  flight_free_slot_2d(body);
  flight_free_bone_2d(arm);
  flight_free_bone_2d(root);
  if (ok) {
    printf("flight-ffi skeleton2d rig records: ok\n");
  }
  return ok ? 0 : 1;
}
