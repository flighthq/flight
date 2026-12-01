/* Strict C use of the render-state projection: every public function generic over one
 * `S: RenderState` crosses once per backend state, named with the backend after its verb. The
 * wgpu instantiations run here against a state from the `stand-in-wgpu-host` build; each one claims
 * the state, so a NULL state is refused with the function's failure value, and owned returns are
 * released through their paired frees under the sanitizers. */

#include <stdbool.h>
#include <stdio.h>

#include "flight_ffi.h"

void *flight_stand_in_create_wgpu_render_state(void);
void flight_stand_in_destroy_wgpu_render_state(void *state);

static int check(int ok, const char *what) {
  if (!ok) {
    printf("flight-ffi render state instantiation: FAILED %s\n", what);
  }
  return ok;
}

int main(void) {
  int ok = 1;
  void *state = flight_stand_in_create_wgpu_render_state();
  ok &= check(state != NULL, "stand-in wgpu state");

  /* Color adjustments: off by default, enabled through the instantiation, refused for NULL. */
  ok &= check(!flight_are_wgpu_color_adjustments_enabled(state), "color adjustments start disabled");
  flight_enable_wgpu_color_adjustments(state);
  ok &= check(flight_are_wgpu_color_adjustments_enabled(state), "color adjustments enabled");
  flight_enable_wgpu_color_adjustments(NULL);
  ok &= check(!flight_are_wgpu_color_adjustments_enabled(NULL), "a NULL state reads as disabled");

  /* Scene render guards bracket without a log state; NULL states are no-ops. */
  flight_enable_wgpu_scene_render_guards(state, NULL);
  flight_disable_wgpu_scene_render_guards(state);
  flight_enable_wgpu_scene_render_guards(NULL, NULL);
  flight_disable_wgpu_scene_render_guards(NULL);

  /* Effect padding resolvers register per state; NULL is refused before anything is read. */
  flight_register_wgpu_blur_effect_padding_resolver(state);
  flight_register_wgpu_drop_shadow_effect_padding_resolver(state);
  flight_register_wgpu_blur_effect_padding_resolver(NULL);

  /* Owned returns cross with their paired frees; a NULL state returns NULL. */
  void *misses = flight_explain_wgpu_render_registries_misses(state);
  ok &= check(misses != NULL, "registry miss explanation");
  flight_free_render_registries_miss_explanation(misses);
  ok &= check(flight_explain_wgpu_render_registries_misses(NULL) == NULL,
              "a NULL state has no miss explanation");
  void *signals = flight_enable_wgpu_render_registry_signals(state);
  void *again = flight_enable_wgpu_render_registry_signals(state);
  ok &= check(signals != NULL && again != NULL && signals != again,
              "each enable returns its own owned signals handle");
  flight_free_render_registry_signals(signals);
  flight_free_render_registry_signals(again);
  ok &= check(flight_enable_wgpu_render_registry_signals(NULL) == NULL,
              "a NULL state enables no signals");

  flight_stand_in_destroy_wgpu_render_state(state);
  if (ok) {
    printf("flight-ffi render state instantiation: ok\n");
  }
  return ok ? 0 : 1;
}
