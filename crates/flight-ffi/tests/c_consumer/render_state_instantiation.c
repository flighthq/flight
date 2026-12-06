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

  /* Effect out-records have owned default constructors instead of requiring C to fabricate Rust
   * layouts. The explanation changes from a missing resolver on the bare state to complete on the
   * registered state. A real shape then captures its bounds plus the registered blur padding. */
  void *explanation = flight_create_effect_padding_explanation();
  flight_explain_wgpu_effect_padding(explanation, bare, effects, 1);
  ok &= check(flight_get_effect_padding_explanation_status(explanation) == 1,
              "unregistered effect padding is explained");
  flight_explain_wgpu_effect_padding(explanation, state, effects, 1);
  ok &= check(flight_get_effect_padding_explanation_status(explanation) == 0,
              "registered effect padding is complete");
  flight_free_effect_padding_explanation(explanation);

  void *capture = flight_create_effect_capture_geometry();
  FlightNode *capture_shape = flight_create_shape();
  void *shape_bounds = flight_get_shape_bounds_state(capture_shape);
  ok &= check(shape_bounds != NULL, "effect capture shape bounds state");
  flight_register_default_shape_bounds_commands(shape_bounds);
  flight_free_shape_bounds_state_ref(shape_bounds);
  flight_append_shape_begin_fill(capture_shape, 0xffffffffu, 1.0);
  flight_append_shape_rectangle(capture_shape, 0.0, 0.0, 10.0, 20.0);
  flight_append_shape_end_fill(capture_shape);
  ok &= check(capture != NULL && capture_shape != NULL, "effect capture output and shape");
  ok &= check(flight_compute_wgpu_effect_capture_geometry(capture, state, capture_shape, effects, 1),
              "a bounded source has effect capture geometry");
  ok &= check(flight_get_effect_capture_geometry_target_width(capture) == 58.0 &&
                  flight_get_effect_capture_geometry_target_height(capture) == 68.0,
              "effect capture includes the registered blur padding");

  /* A false result preserves the caller-owned output instead of partially resetting it. */
  FlightNode *empty_sprite = flight_create_sprite();
  ok &= check(empty_sprite != NULL, "empty effect capture source");
  ok &= check(!flight_compute_wgpu_effect_capture_geometry(capture, state, empty_sprite, effects, 1),
              "an empty source has no effect capture geometry");
  ok &= check(flight_get_effect_capture_geometry_target_width(capture) == 58.0 &&
                  flight_get_effect_capture_geometry_target_height(capture) == 68.0,
              "failed effect capture preserves its output");
  flight_free_node(empty_sprite);
  flight_free_node(capture_shape);
  flight_free_effect_capture_geometry(capture);

  void *defaults = flight_create_effect_defaults();
  ok &= check(defaults != NULL && flight_get_effect_defaults_length(defaults) == 0,
              "empty effect defaults output");
  flight_get_effect_defaults(defaults, "BlurEffect");
  ok &= check(flight_get_effect_defaults_length(defaults) == 2 &&
                  flight_has_effect_default(defaults, "blurX") &&
                  flight_has_effect_default(defaults, "blurY"),
              "blur effect defaults");
  flight_get_effect_defaults(defaults, "acme.UnknownEffect");
  ok &= check(flight_get_effect_defaults_length(defaults) == 0,
              "unknown effect clears the defaults output");
  flight_free_effect_defaults(defaults);

  /* validateEffectList borrows a contiguous EffectInput list built by the ABI. Bloom requires HDR:
   * the invalid empty-input list reports that missing input, while the HDR list is valid. */
  void *bloom = flight_create_bloom_effect();
  void *bloom_effect = flight_upcast_bloom_effect(bloom);
  const void *bloom_effects[1] = {bloom_effect};
  void *no_inputs = flight_create_effect_input_list(false, false, false, false);
  ok &= check(flight_get_effect_input_list_length(no_inputs) == 0 &&
                  flight_get_effect_input_list_data(no_inputs) == NULL &&
                  flight_validate_effect_list(bloom_effects, 1,
                                              flight_get_effect_input_list_data(no_inputs),
                                              flight_get_effect_input_list_length(no_inputs)) == 0,
              "missing HDR effect input");
  void *hdr_input = flight_create_effect_input_list(true, false, false, false);
  ok &= check(flight_get_effect_input_list_length(hdr_input) == 1 &&
                  flight_get_effect_input_list_data(hdr_input) != NULL &&
                  flight_validate_effect_list(bloom_effects, 1,
                                              flight_get_effect_input_list_data(hdr_input),
                                              flight_get_effect_input_list_length(hdr_input)) == -1,
              "available HDR effect input");
  flight_free_effect_input_list(no_inputs);
  flight_free_effect_input_list(hdr_input);
  flight_free_bloom_effect_ref(bloom);
  flight_free_effect_ref(bloom_effect);

  /* The skipped native-layout target constructor is not needed: a public WGPU target producer
   * yields an owned value, which transfers once into the shared handle the effect registry takes. */
  void *owned_target = flight_create_wgpu_velocity_target(state, 4.0, 4.0);
  void *shared_target = flight_wgpu_texture_render_target_into_ref(owned_target);
  ok &= check(shared_target != NULL && flight_wgpu_texture_render_target_into_ref(NULL) == NULL,
              "shared WGPU texture target");
  flight_register_wgpu_blend_effect_backdrop(state, "fixture", shared_target);
  flight_destroy_wgpu_texture_render_target_ref(shared_target);
  flight_free_wgpu_texture_render_target_ref(shared_target);

  /* Empty render textures and an empty effect list still exercise the application explanation's
   * canonical Texture2D handles without requiring a host render-texture source. */
  void *source_texture = flight_create_texture_2d();
  void *dest_texture = flight_create_texture_2d();
  void *application =
      flight_explain_wgpu_effect_application(state, source_texture, dest_texture, NULL, 0);
  ok &= check(application != NULL &&
                  flight_get_wgpu_effect_application_explanation_requested_count(application) == 0,
              "WGPU effect application explanation");
  flight_free_wgpu_effect_application_explanation(application);
  flight_free_texture2_d_ref(source_texture);
  flight_free_texture2_d_ref(dest_texture);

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
