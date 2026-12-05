// A C caller publishes constraints into the shared handles a solve takes a list of, solves them
// with a C solver registered under the constraint's kind, wraps a C animation target binder into
// a registrable handle, and resolves a Spine draw order from move records it built.

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "flight_ffi.h"

struct solver_context {
  int calls;
  int releases;
  int32_t target_bone_index;
  double mix;
  void *skeleton;
};

struct binder_context {
  int releases;
};

static bool check(bool condition, const char *message) {
  if (!condition) {
    fprintf(stderr, "skeleton2d solvers: %s\n", message);
  }
  return condition;
}

static void record_solve(void *ctx, void *skeleton, void *constraint) {
  struct solver_context *context = ctx;
  context->calls += 1;
  context->skeleton = skeleton;
  context->target_bone_index = flight_get_skeleton2_dik_constraint_target_bone_index(constraint);
  context->mix = flight_get_skeleton2_dik_constraint_mix(constraint);
}

static void release_solver(void *ctx) {
  struct solver_context *context = ctx;
  context->releases += 1;
}

static void record_bind(void *ctx, void *channel, void *setup, void *pose, void *target, double time,
                        void *guards) {
  (void)ctx;
  (void)channel;
  (void)setup;
  (void)pose;
  (void)target;
  (void)time;
  (void)guards;
}

static bool sample_black(void *ctx, float t, float *out_rgb) {
  (void)ctx;
  (void)t;
  out_rgb[0] = 0.0f;
  out_rgb[1] = 0.0f;
  out_rgb[2] = 0.0f;
  return true;
}

static void release_binder(void *ctx) {
  struct binder_context *context = ctx;
  context->releases += 1;
}

int main(void) {
  bool ok = true;

  void *record = flight_create_skeleton_2d_ik_constraint();
  flight_set_skeleton2_dik_constraint_target_bone_index(record, 3);
  flight_set_skeleton2_dik_constraint_mix(record, 0.25);
  void *ik = flight_publish_skeleton_2d_ik_constraint(record);
  char *kind = flight_get_skeleton_2d_constraint_ref_kind(ik);
  ok &= check(ik != NULL && kind != NULL && strcmp(kind, "Skeleton2D.IkConstraint") == 0,
              "a published IK constraint keeps its kind");
  ok &= check(flight_publish_skeleton_2d_ik_constraint(NULL) == NULL &&
                  flight_get_skeleton_2d_constraint_ref_kind(NULL) == NULL,
              "NULL publishes and reads nothing");

  struct solver_context solved = {0};
  void *solver = flight_create_skeleton_2d_constraint_solver(record_solve, &solved, release_solver);
  ok &= check(solver != NULL, "a C solver wraps into a handle");
  ok &= check(flight_create_skeleton_2d_constraint_solver(NULL, &solved, release_solver) == NULL &&
                  solved.releases == 0,
              "a NULL solver wraps nothing and releases nothing");
  void *registry = flight_create_skeleton_2d_constraint_registry();
  flight_register_skeleton_2d_constraint_solver(registry, kind, solver);
  flight_free_skeleton2_dconstraint_solver(solver);
  ok &= check(solved.releases == 0, "the registry keeps the solver context alive");

  void *skeleton = flight_create_empty_skeleton_2d();
  const void *constraints[] = {ik, ik};
  flight_solve_skeleton_2d_constraints(registry, skeleton, constraints, 2);
  ok &= check(solved.calls == 2 && solved.skeleton == skeleton,
              "the C solver runs once per listed constraint on the solved skeleton");
  ok &= check(solved.target_bone_index == 3 && solved.mix == 0.25,
              "the C solver reads the constraint record C published");
  flight_solve_skeleton_2d_constraints(registry, skeleton, NULL, 0);
  ok &= check(solved.calls == 2, "an empty constraint list solves nothing");

  void *fetched = flight_get_skeleton_2d_constraint_solver(registry, kind);
  flight_register_skeleton_2d_constraint_solver(registry, "vendor:alias", fetched);
  flight_free_skeleton2_dconstraint_solver(fetched);
  flight_unregister_skeleton_2d_constraint_solver(registry, kind);
  flight_solve_skeleton_2d_constraints(registry, skeleton, constraints, 1);
  ok &= check(solved.calls == 2, "an unregistered kind is skipped");
  flight_free_skeleton2_dconstraint_registry(registry);
  ok &= check(solved.releases == 1, "the solver context is released once its last entry drops");
  flight_free_string(kind);
  flight_free_skeleton_2d_constraint_ref(ik);
  flight_free_skeleton_2d(skeleton);

  struct binder_context bound = {0};
  void *binder = flight_create_skeleton_2d_animation_target_binder(record_bind, &bound, release_binder);
  ok &= check(binder != NULL, "a C binder wraps into a handle");
  void *binders = flight_create_skeleton_2d_animation_target_registry();
  flight_register_skeleton_2d_animation_target_binder(binders, "vendor:test", binder);
  flight_free_skeleton2_danimation_target_binder(binder);
  void *found = flight_get_skeleton_2d_animation_target_binder(binders, "vendor:test");
  ok &= check(found != NULL && bound.releases == 0, "the registered binder is found again");
  flight_free_skeleton2_danimation_target_binder(found);
  flight_unregister_skeleton_2d_animation_target_binder(binders, "vendor:test");
  ok &= check(flight_get_skeleton_2d_animation_target_binder(binders, "vendor:test") == NULL &&
                  bound.releases == 1,
              "unregistering the last share releases the binder context");
  flight_free_skeleton_2d_animation_target_registry(binders);

  // The particle color curve is the float vector C can hold; resolving clears and refills it.
  void *keys = flight_build_particle_color_curve(sample_black, NULL, 2);
  ok &= check(keys != NULL, "a float vector to resolve into");
  void *move = flight_create_spine_draw_order_move(0, 2);
  ok &= check(flight_get_spine_draw_order_move_slot_index(move) == 0 &&
                  flight_get_spine_draw_order_move_offset(move) == 2,
              "a draw-order move keeps its fields");
  const void *moves[] = {move};
  ok &= check(flight_resolve_spine_draw_ordering(keys, moves, 1, 3), "a valid move resolves");
  const float *first = flight_build_particle_color_curve_result_get(keys, 0);
  const float *second = flight_build_particle_color_curve_result_get(keys, 1);
  const float *third = flight_build_particle_color_curve_result_get(keys, 2);
  ok &= check(flight_build_particle_color_curve_result_len(keys) == 3 && first && second && third &&
                  *first == 2.0f && *second == 0.0f && *third == 1.0f,
              "slot 0 sorts last and the others close up in order");
  flight_set_spine_draw_order_move_offset(move, 5);
  ok &= check(!flight_resolve_spine_draw_ordering(keys, moves, 1, 3) &&
                  flight_build_particle_color_curve_result_len(keys) == 0,
              "a move past the last slot fails and leaves the keys empty");
  flight_free_spine_draw_order_move(move);
  flight_build_particle_color_curve_result_free(keys);

  if (!ok) {
    return 1;
  }
  printf("flight-ffi skeleton2d solvers: ok\n");
  return 0;
}
