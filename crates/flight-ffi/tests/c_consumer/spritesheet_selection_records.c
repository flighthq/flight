// A C caller builds a spritesheet over a named atlas, makes an animation from a frame name pattern,
// validates the sheet and its data into tagged diagnostic lists, and drives the pointer selection
// policies with modifier records it built.

#include <stdbool.h>
#include <stddef.h>
#include <stdio.h>
#include <string.h>

#include "flight_ffi.h"

static bool check(bool condition, const char *message) {
  if (!condition) {
    fprintf(stderr, "spritesheet selection records: %s\n", message);
  }
  return condition;
}

static bool check_spritesheet(void) {
  bool ok = true;
  void *atlas = flight_create_texture_atlas();
  flight_add_texture_atlas_region(atlas, 0.0f, 0.0f, 8.0f, 8.0f, 0.0f, 0.0f, "walk_0");
  flight_add_texture_atlas_region(atlas, 8.0f, 0.0f, 8.0f, 8.0f, 0.0f, 0.0f, "walk_1");
  // "ghost" names no atlas region, so its frame falls back to region id 2, which does not exist.
  static const char xml[] =
      "<TextureAtlas imagePath=\"atlas.png\">"
      "<SubTexture name=\"walk_0\" x=\"0\" y=\"0\" width=\"8\" height=\"8\"/>"
      "<SubTexture name=\"walk_1\" x=\"8\" y=\"0\" width=\"8\" height=\"8\"/>"
      "<SubTexture name=\"ghost\" x=\"16\" y=\"0\" width=\"8\" height=\"8\"/>"
      "</TextureAtlas>";
  void *data = flight_parse_starling_spritesheet(xml, NULL, NULL);
  void *sheet = data ? flight_create_spritesheet_from_data(data, atlas) : NULL;
  ok &= check(sheet != NULL, "a sheet is built over the named atlas");

  void *name = flight_create_spritesheet_frame_pattern_name("walk");
  ok &= check(name != NULL && flight_create_spritesheet_frame_pattern_name(NULL) == NULL,
              "a frame name pattern is built from a string");
  void *pattern = flight_create_spritesheet_frame_pattern_from_name(name);
  flight_free_spritesheet_frame_pattern_name(name);
  void *walk = flight_create_spritesheet_animation_from_frame_names(sheet, pattern, NULL);
  double frames[4] = {-1.0, -1.0, -1.0, -1.0};
  size_t frame_count = 0;
  ok &= check(walk != NULL &&
                  flight_get_spritesheet_animation_frames(walk, frames, 4, &frame_count) &&
                  frame_count == 2 && frames[0] == 0.0 && frames[1] == 1.0,
              "the walk prefix matches the sheet's first two frames");
  flight_free_spritesheet_animation_ref(walk);
  flight_free_spritesheet_frame_pattern(pattern);

  void *jump_name = flight_create_spritesheet_frame_pattern_name("jump");
  void *jump = flight_create_spritesheet_frame_pattern_from_name(jump_name);
  flight_free_spritesheet_frame_pattern_name(jump_name);
  ok &= check(flight_create_spritesheet_animation_from_frame_names(sheet, jump, NULL) == NULL,
              "a pattern matching no frame makes no animation");
  flight_free_spritesheet_frame_pattern(jump);

  void *diagnostics = flight_vec_spritesheet_validation_diagnostic_create();
  ok &= check(flight_validate_spritesheet(diagnostics, sheet) &&
                  flight_vec_spritesheet_validation_diagnostic_len(diagnostics) == 1,
              "the frame without an atlas region is the one diagnostic");
  // The header declares the record getters' pointer non-const although they only read.
  void *issue = (void *)flight_vec_spritesheet_validation_diagnostic_get(diagnostics, 0);
  size_t frame_index = 99;
  char *message = issue ? flight_get_spritesheet_validation_diagnostic_message(issue) : NULL;
  ok &= check(issue != NULL &&
                  flight_get_spritesheet_validation_diagnostic_frame_index(issue, &frame_index) &&
                  frame_index == 2 && message != NULL && strstr(message, "region id 2") != NULL,
              "the diagnostic names frame 2 and its missing region");
  flight_free_string(message);
  ok &= check(!flight_validate_spritesheet_data(diagnostics, data) &&
                  flight_vec_spritesheet_validation_diagnostic_len(diagnostics) == 0,
              "data without animations validates clean and clears the list");
  flight_vec_spritesheet_validation_diagnostic_free(diagnostics);

  flight_free_spritesheet(sheet);
  flight_free_spritesheet_data(data);
  flight_free_texture_atlas_ref(atlas);
  return ok;
}

static bool check_selection(void) {
  bool ok = true;
  void *state = flight_create_selection_state();
  FlightNode *a = flight_create_node2d(NULL);
  FlightNode *b = flight_create_node2d(NULL);
  void *none = flight_create_selection_modifier_state(false, false, false, false);
  void *shift = flight_create_selection_modifier_state(false, false, false, true);
  void *ctrl = flight_create_selection_modifier_state(false, true, false, false);
  void *alt = flight_create_selection_modifier_state(true, false, false, false);

  flight_apply_pointer_selection_policy(state, a, none);
  flight_apply_pointer_selection_policy(state, b, none);
  ok &= check(flight_get_selection_count(state) == 1 && flight_is_node_selected(state, b),
              "a plain click replaces the selection");
  flight_apply_pointer_selection_policy(state, a, shift);
  ok &= check(flight_get_selection_count(state) == 2, "shift adds to the selection");
  flight_apply_pointer_selection_policy(state, a, alt);
  ok &= check(flight_get_selection_count(state) == 2, "alt leaves the selection alone");

  flight_apply_pointer_up_selection_policy(state, a, none, true);
  ok &= check(flight_get_selection_count(state) == 2, "a drag's pointer up keeps the selection");
  flight_apply_pointer_up_selection_policy(state, a, none, false);
  ok &= check(flight_get_selection_count(state) == 1 && flight_is_node_selected(state, a),
              "a plain pointer up on a selected node narrows to it");
  flight_apply_pointer_selection_policy(state, a, ctrl);
  ok &= check(flight_get_selection_count(state) == 0, "ctrl toggles the node off");
  flight_apply_pointer_selection_policy(state, b, none);
  flight_apply_pointer_selection_policy(state, NULL, none);
  ok &= check(flight_get_selection_count(state) == 0, "a plain click on nothing clears");

  flight_free_selection_modifier_state(alt);
  flight_free_selection_modifier_state(ctrl);
  flight_free_selection_modifier_state(shift);
  flight_free_selection_modifier_state(none);
  flight_free_node(b);
  flight_free_node(a);
  flight_free_selection_state_ref(state);
  return ok;
}

int main(void) {
  bool ok = check_spritesheet();
  ok &= check_selection();
  if (!ok) {
    return 1;
  }
  printf("flight-ffi spritesheet selection records: ok\n");
  return 0;
}
