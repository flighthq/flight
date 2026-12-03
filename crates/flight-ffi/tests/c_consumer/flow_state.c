/* Creates shared FlowState handles from C, fills their data fields, and drives a FlowStack through
 * push, replace, visible-state and pop. Push and replace clone the handle, so an edit through the
 * caller's handle is visible through the stack, and every handle is released exactly once. */

#include <stdbool.h>
#include <stdio.h>
#include <string.h>

#include "flight_ffi.h"

static int failures = 0;

static void check(bool ok, const char *what) {
  if (!ok) {
    printf("flight-ffi flow state: FAILED %s\n", what);
    failures += 1;
  }
}

static bool name_is(void *state, const char *expected) {
  char *name = flight_get_flow_state_name(state);
  bool same = name != NULL && strcmp(name, expected) == 0;
  flight_free_string(name);
  return same;
}

int main(void) {
  void *menu = flight_create_empty_flow_state_ref();
  void *overlay = flight_create_empty_flow_state_ref();
  void *game = flight_create_empty_flow_state_ref();
  check(menu != NULL && overlay != NULL && game != NULL, "create empty FlowState handles");
  check(!flight_has_flow_state_name(menu), "a new state has no name");
  bool flag = true;
  check(!flight_get_flow_state_render_below(menu, &flag) && flag,
        "an absent render_below leaves the out value untouched");

  check(flight_set_flow_state_name(menu, "menu"), "name the menu state");
  check(flight_set_flow_state_name(overlay, "overlay"), "name the overlay state");
  check(flight_set_flow_state_name(game, "game"), "name the game state");
  flight_set_flow_state_render_below(overlay, true);
  flight_set_flow_state_update_below(overlay, false);
  check(flight_get_flow_state_render_below(overlay, &flag) && flag, "read render_below back");
  check(flight_get_flow_state_update_below(overlay, &flag) && !flag, "read update_below back");

  void *stack = flight_create_flow_stack();
  void *guards = flight_create_flow_guard_state();
  flight_push_flow_state(stack, menu, guards);
  flight_push_flow_state(stack, overlay, guards);
  check(flight_get_flow_stack_depth(stack) == 2, "push two states");

  void *visible = flight_vec_ref_flow_state_create();
  flight_get_flow_stack_visible_states(visible, stack);
  check(flight_vec_ref_flow_state_len(visible) == 2, "render_below reveals the state beneath");
  check(name_is(flight_vec_ref_flow_state_get(visible, 0), "menu") &&
            name_is(flight_vec_ref_flow_state_get(visible, 1), "overlay"),
        "visible states are ordered bottom to top");

  /* The stack holds a clone of the caller's handle: one shared identity. */
  flight_set_flow_state_name(overlay, "pause");
  void *active = flight_get_active_flow_state(stack);
  check(name_is(active, "pause"), "an edit through the caller handle is visible on the stack");
  flight_free_flow_state_ref(active);

  flight_replace_flow_state(stack, game, guards);
  check(flight_get_flow_stack_depth(stack) == 2, "replace keeps the depth");
  flight_free_flow_state_ref(game);
  game = NULL;

  void *popped = flight_pop_flow_state(stack);
  check(name_is(popped, "game"), "the replacement outlives the caller's released handle");
  flight_free_flow_state_ref(popped);
  popped = flight_pop_flow_state(stack);
  check(name_is(popped, "menu"), "pop reveals the bottom state");
  flight_free_flow_state_ref(popped);
  check(flight_pop_flow_state(stack) == NULL, "an empty stack pops NULL");

  check(flight_clear_flow_state_name(menu) && !flight_has_flow_state_name(menu),
        "clear the name");

  flight_vec_ref_flow_state_free(visible);
  flight_free_flow_state_ref(overlay);
  flight_free_flow_state_ref(menu);
  flight_free_flow_guard_state_ref(guards);
  flight_free_flow_stack_ref(stack);
  flight_free_flow_state_ref(NULL);

  if (failures != 0) {
    return 1;
  }
  puts("flight-ffi flow state: ok");
  return 0;
}
