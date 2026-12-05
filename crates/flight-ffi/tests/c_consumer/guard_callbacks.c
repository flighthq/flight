// A C caller installs context-carrying guards. Each layout state warns only its own callback, and
// replacing or freeing a state's guard releases the prior context exactly once. The entity guard is
// per thread: replacing or disabling it releases the context once, another thread starts without
// it, and a thread that exits with a guard installed releases that guard's context on exit.

#define _POSIX_C_SOURCE 200809L

#include <pthread.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>

#include "flight_ffi.h"

struct sink {
  int calls;
  int releases;
  uint32_t last_kind;
};

static bool check(bool condition, const char *message) {
  if (!condition) {
    fprintf(stderr, "guard callbacks: %s\n", message);
  }
  return condition;
}

static void on_entity_write(void *ctx, uint32_t slot) {
  (void)slot;
  ((struct sink *)ctx)->calls++;
}

static void on_layout_warning(void *ctx, void *explanation) {
  struct sink *sink = ctx;
  sink->calls++;
  sink->last_kind = flight_get_layout_resolution_explanation_kind(explanation);
}

static void on_release(void *ctx) { ((struct sink *)ctx)->releases++; }

// A one-node tree resolved into a buffer too short for its node warns OutputTooSmall.
static void resolve_too_small(void *state, void *tree) {
  float out[3] = {0};
  double intrinsic_sizes[2] = {0};
  flight_resolve_layout_tree(out, 3, state, tree, intrinsic_sizes, 2, 100.0, 100.0);
}

static bool check_layout(void) {
  bool ok = true;
  uint32_t too_small = flight_get_layout_resolution_failure_kind_output_too_small();
  void *tree = flight_create_layout_tree();
  void *root = flight_create_layout_node("acme.Root", -1, NULL, NULL);
  ok &= check(flight_add_layout_tree_node(tree, root) == 0, "the root is node 0");
  flight_free_layout_node(root);

  struct sink first = {0}, second = {0}, replacement = {0};
  void *first_state = flight_create_layout_state();
  void *second_state = flight_create_layout_state();
  flight_enable_layout_guards_with(first_state, on_layout_warning, &first, on_release);
  flight_enable_layout_guards_with(second_state, on_layout_warning, &second, on_release);
  resolve_too_small(first_state, tree);
  resolve_too_small(first_state, tree);
  resolve_too_small(second_state, tree);
  ok &= check(first.calls == 2 && second.calls == 1, "each state warns only its own callback");
  ok &= check(first.last_kind == too_small && second.last_kind == too_small,
              "the explanation names OutputTooSmall");

  flight_enable_layout_guards_with(first_state, on_layout_warning, &replacement, on_release);
  ok &= check(first.releases == 1 && replacement.releases == 0,
              "replacing a state's guard releases the prior context once");
  resolve_too_small(first_state, tree);
  ok &= check(first.calls == 2 && replacement.calls == 1, "the replacement receives the warning");

  flight_free_layout_state(first_state);
  ok &= check(replacement.releases == 1 && first.releases == 1 && second.releases == 0,
              "freeing a state releases its own guard's context once");
  flight_free_layout_state(second_state);
  ok &= check(second.releases == 1, "freeing the other state releases its context");
  flight_free_layout_tree(tree);
  return ok;
}

struct thread_result {
  bool started_disabled;
  bool enabled_after_install;
  struct sink sink;
};

static void *install_and_exit(void *arg) {
  struct thread_result *result = arg;
  result->started_disabled = !flight_are_entity_runtime_guards_enabled();
  flight_enable_entity_runtime_guards_with(on_entity_write, &result->sink, on_release);
  result->enabled_after_install = flight_are_entity_runtime_guards_enabled();
  return NULL;
}

static bool check_entity(void) {
  bool ok = true;
  struct sink first = {0}, second = {0};
  flight_enable_entity_runtime_guards_with(on_entity_write, &first, on_release);
  ok &= check(flight_are_entity_runtime_guards_enabled(), "installing a callback enables guards");
  flight_enable_entity_runtime_guards_with(on_entity_write, &second, on_release);
  ok &= check(first.releases == 1 && second.releases == 0,
              "replacing the guard releases the prior context once");

  struct thread_result result = {0};
  pthread_t thread;
  ok &= check(pthread_create(&thread, NULL, install_and_exit, &result) == 0, "thread starts");
  ok &= check(pthread_join(thread, NULL) == 0, "thread joins");
  ok &= check(result.started_disabled && result.enabled_after_install,
              "another thread starts without this thread's guard and installs its own");
  ok &= check(result.sink.releases == 1, "a thread's guard context is released when it exits");
  ok &= check(second.releases == 0 && flight_are_entity_runtime_guards_enabled(),
              "another thread's guard leaves this thread's guard installed");

  flight_disable_entity_runtime_guards();
  ok &= check(second.releases == 1 && !flight_are_entity_runtime_guards_enabled(),
              "disabling releases the installed context once");
  flight_disable_entity_runtime_guards();
  ok &= check(first.releases == 1 && second.releases == 1, "disabling again releases nothing");
  ok &= check(first.calls == 0 && second.calls == 0, "no runtime slot write was reported");
  return ok;
}

int main(void) {
  bool ok = check_layout();
  ok &= check_entity();
  if (!ok) {
    return 1;
  }
  printf("flight-ffi guard callbacks: ok\n");
  return 0;
}
