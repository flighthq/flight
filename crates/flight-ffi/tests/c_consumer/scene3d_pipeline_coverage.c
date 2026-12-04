/* Strict C use of explainScene3DPipelineCoverage on a live wgpu state, read back through the
 * explanation's text lists. A scene's kind is used and uncovered until a renderer is bound to it,
 * then registered and covered; a renderer bound to a kind the scene never uses is reported as an
 * unused registration. Every entry is an owned copy, and the call claims the state, so a NULL state
 * or one an open render pass borrows explains nothing. */

#include <stdbool.h>
#include <stddef.h>
#include <stdio.h>
#include <string.h>

#include "flight_ffi.h"

void *flight_stand_in_create_wgpu_render_state(void);
void *flight_stand_in_create_wgpu_texture_target(const void *state, double width, double height);
void flight_stand_in_destroy_wgpu_render_state(void *state);
void flight_stand_in_destroy_wgpu_render_target(void *target);

typedef size_t (*list_len)(void *);
typedef char *(*list_at)(void *, size_t);

static int check(int ok, const char *what) {
  if (!ok) {
    printf("flight-ffi scene3d pipeline coverage: FAILED %s\n", what);
  }
  return ok;
}

static bool contains(void *explanation, list_len len, list_at at, const char *kind) {
  bool found = false;
  for (size_t index = 0; index < len(explanation); index += 1) {
    char *entry = at(explanation, index);
    found = found || (entry != NULL && strcmp(entry, kind) == 0);
    flight_free_string(entry);
  }
  return found;
}

#define USED flight_get_scene3_dpipeline_coverage_explanation_used_kinds_len, \
             flight_get_scene3_dpipeline_coverage_explanation_used_kinds_at
#define UNCOVERED flight_get_scene3_dpipeline_coverage_explanation_uncovered_kinds_len, \
                  flight_get_scene3_dpipeline_coverage_explanation_uncovered_kinds_at
#define REGISTERED flight_get_scene3_dpipeline_coverage_explanation_registered_kinds_len, \
                   flight_get_scene3_dpipeline_coverage_explanation_registered_kinds_at
#define UNUSED flight_get_scene3_dpipeline_coverage_explanation_unused_registrations_len, \
               flight_get_scene3_dpipeline_coverage_explanation_unused_registrations_at

int main(void) {
  int ok = 1;
  void *state = flight_stand_in_create_wgpu_render_state();
  FlightNode *root = flight_create_display_object();
  char *root_kind = flight_get_node_kind(root);
  ok &= check(state != NULL && root != NULL && root_kind != NULL, "inputs");

  void *before = flight_explain_wgpu_scene_3d_pipeline_coverage(state, root, NULL);
  ok &= check(before != NULL, "the coverage explanation");
  ok &= check(contains(before, USED, root_kind), "the root kind is used");
  ok &= check(contains(before, UNCOVERED, root_kind), "an unbound kind is uncovered");
  ok &= check(!contains(before, REGISTERED, root_kind), "an unbound kind is not registered");
  ok &= check(flight_get_scene3_dpipeline_coverage_explanation_used_kinds_at(before, 1u << 20) == NULL &&
                  flight_get_scene3_dpipeline_coverage_explanation_used_kinds_len(NULL) == 0 &&
                  flight_get_scene3_dpipeline_coverage_explanation_used_kinds_at(NULL, 0) == NULL,
              "an index past the end or a NULL explanation reads nothing");
  ok &= check(flight_get_scene3_dpipeline_coverage_explanation_used_material_kinds_len(before) == 0,
              "a scene without meshes uses no material kinds");
  flight_free_scene3_dpipeline_coverage_explanation(before);

  flight_register_wgpu_node_renderer(state, root_kind, flight_get_wgpu_scene2d_renderer());
  flight_register_wgpu_node_renderer(state, "probe.Unused", flight_get_wgpu_shape_renderer());
  void *after = flight_explain_wgpu_scene_3d_pipeline_coverage(state, root, NULL);
  ok &= check(after != NULL, "the second explanation");
  ok &= check(contains(after, REGISTERED, root_kind), "the bound kind is registered");
  ok &= check(!contains(after, UNCOVERED, root_kind), "the bound kind is covered");
  ok &= check(contains(after, UNUSED, "probe.Unused"), "a kind the scene never uses is unused");
  ok &= check(!contains(after, UNUSED, root_kind), "a used registration is not unused");
  flight_free_scene3_dpipeline_coverage_explanation(after);

  ok &= check(flight_explain_wgpu_scene_3d_pipeline_coverage(NULL, root, NULL) == NULL,
              "a NULL state explains nothing");
  void *target = flight_stand_in_create_wgpu_texture_target(state, 4.0, 4.0);
  FlightWgpuRenderPassHandle *pass = flight_begin_wgpu_render_pass(state, target, NULL);
  ok &= check(pass != NULL, "pass begins");
  ok &= check(flight_explain_wgpu_scene_3d_pipeline_coverage(state, root, NULL) == NULL,
              "a state an open pass borrows explains nothing");
  ok &= check(flight_end_wgpu_render_pass(pass), "pass ends");
  flight_free_wgpu_render_pass_handle(pass);

  flight_stand_in_destroy_wgpu_render_target(target);
  flight_free_string(root_kind);
  flight_free_node(root);
  flight_stand_in_destroy_wgpu_render_state(state);
  if (ok) {
    printf("flight-ffi scene3d pipeline coverage: ok\n");
  }
  return ok ? 0 : 1;
}
