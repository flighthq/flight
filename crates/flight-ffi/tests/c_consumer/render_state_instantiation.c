/* Strict C use of the render-state projection: every public function generic over one
 * `S: RenderState` crosses once per backend state, named with the backend after its verb. The
 * wgpu instantiations run here against a state from the `stand-in-wgpu-host` build; each one claims
 * the state, so a NULL state is refused with the function's failure value, and owned returns are
 * released through their paired frees under the sanitizers. */

#include <stdbool.h>
#include <stdio.h>
#include <string.h>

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

  /* A concrete effect handle upcasts to an owned EffectRef; consumers take arrays of those. The
   * blur resolver registered above pads by the blur, and an unregistered state does not. */
  void *blur = flight_create_blur_effect();
  ok &= check(flight_set_blur_effect_blur_x(blur, 8.0) && flight_set_blur_effect_blur_y(blur, 8.0),
              "blur fields");
  void *blur_effect = flight_upcast_blur_effect(blur);
  ok &= check(blur_effect != NULL && flight_upcast_blur_effect(NULL) == NULL, "effect upcast");
  const void *effects[1] = {blur_effect};
  void *padding = flight_create_effect_padding();
  flight_compute_wgpu_effect_padding(padding, state, effects, 1);
  ok &= check(flight_get_effect_padding_left(padding) > 0.0 &&
                  flight_get_effect_padding_top(padding) > 0.0,
              "the registered blur resolver pads");
  void *bare = flight_stand_in_create_wgpu_render_state();
  void *unpadded = flight_create_effect_padding();
  flight_compute_wgpu_effect_padding(unpadded, bare, effects, 1);
  ok &= check(flight_get_effect_padding_left(unpadded) == 0.0, "an unregistered state does not pad");
  flight_free_effect_padding(unpadded);
  flight_stand_in_destroy_wgpu_render_state(bare);
  flight_free_effect_padding(padding);
  /* The upcast shares the effect: freeing the concrete handle first leaves the EffectRef live. */
  flight_free_blur_effect_ref(blur);
  flight_free_effect_ref(blur_effect);

  /* Built-in modifiers cross from their concrete shared handles to one owned open-family handle.
   * The four public stack consumers all accept arrays of those handles, and the ordered output
   * retains its own shared reference after the two input handles are released. */
  void *rim = flight_create_rim_modifier();
  void *modifier = flight_upcast_rim_modifier(rim);
  ok &= check(rim != NULL && modifier != NULL && flight_upcast_rim_modifier(NULL) == NULL,
              "modifier upcast");
  const void *modifiers[1] = {modifier};
  void *registry = flight_create_modifier_registry();
  flight_register_built_in_modifiers(registry);
  ok &= check(flight_is_modifier_stack_valid(registry, modifiers, 1), "modifier stack valid");
  char *define_key = flight_get_modifier_define_key(modifiers, 1, registry);
  ok &= check(define_key != NULL && strcmp(define_key, "RimModifier") == 0,
              "modifier define key");
  flight_free_string(define_key);
  void *unregistered = flight_vec_string_create();
  flight_get_unregistered_modifier_kinds(unregistered, registry, modifiers, 1);
  ok &= check(flight_vec_string_len(unregistered) == 0, "registered modifier kinds");
  flight_vec_string_free(unregistered);
  void *ordered = flight_vec_ref_dyn_modifier_create();
  flight_order_modifier_stack(ordered, modifiers, 1);
  ok &= check(flight_vec_ref_dyn_modifier_len(ordered) == 1 &&
                  flight_vec_ref_dyn_modifier_get(ordered, 0) != NULL,
              "ordered modifier stack");
  flight_free_rim_modifier_ref(rim);
  flight_free_modifier_ref(modifier);
  ok &= check(flight_vec_ref_dyn_modifier_len(ordered) == 1,
              "ordered stack retains the modifier");
  flight_vec_ref_dyn_modifier_free(ordered);
  flight_free_modifier_registry(registry);

  /* Fixed-kind renderer registration borrows the SDK's static and never takes ownership. */
  flight_register_wgpu_render_cache_node_renderer(state, flight_get_wgpu_render_cache_renderer());
  flight_register_wgpu_render_cache_node_renderer(NULL, flight_get_wgpu_render_cache_renderer());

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
