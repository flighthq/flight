// A C caller connects its own dispatch layer to an interaction manager, sees it consulted for the
// node a pointer hits, and describes a graph hit into a result record it owns.

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>

#include "flight_ffi.h"

#define ON_POINTER_DOWN 9u

struct layer_context {
  FlightNode *expected;
  int calls;
  int expected_hits;
  uint32_t last_name;
  int releases;
};

static bool check(bool condition, const char *message) {
  if (!condition) {
    fprintf(stderr, "interaction dispatch: %s\n", message);
  }
  return condition;
}

static bool record_layer(void *ctx, const FlightNode *target, uint32_t name, void *data) {
  struct layer_context *context = ctx;
  (void)data;
  context->calls += 1;
  context->last_name = name;
  if (flight_node_equals(target, context->expected)) {
    context->expected_hits += 1;
  }
  return true;
}

static void release_layer(void *ctx) {
  struct layer_context *context = ctx;
  context->releases += 1;
}

int main(void) {
  bool ok = true;
  FlightNode *root = flight_create_node2d(NULL);
  FlightNode *button = flight_create_node2d(NULL);
  flight_free_node(flight_add_node_child(root, button));
  flight_set_node2d_x(button, 50.0);
  void *rect = flight_create_rectangle(0.0, 0.0, 20.0, 20.0);
  void *area = flight_create_hit_area_from_rect(rect);
  flight_free_rectangle(rect);
  flight_set_node_hit_area(button, area); // the node takes the hit area
  flight_set_node_hit_test_enabled(button, true);

  struct layer_context context = {0};
  context.expected = button;
  ok &= check(flight_create_interaction_dispatch_layer(NULL, &context, release_layer) == NULL &&
                  context.releases == 0,
              "a NULL layer wraps nothing and releases nothing");
  void *layer = flight_create_interaction_dispatch_layer(record_layer, &context, release_layer);
  void *manager = flight_create_interaction_manager(root, NULL);
  void *options = flight_create_interaction_dispatch_layer_options();
  flight_connect_interaction_dispatch_layer(manager, layer, options);
  flight_free_interaction_dispatch_layer_options(options);
  flight_free_interaction_dispatch_layer(layer);
  ok &= check(context.releases == 0, "the manager keeps the layer context alive");

  flight_dispatch_interaction_pointer_down(manager, 55.0, 5.0, 0, NULL);
  ok &= check(context.calls >= 1 && context.expected_hits == context.calls,
              "the layer is consulted for the node the pointer hits");
  ok &= check(context.last_name == ON_POINTER_DOWN, "the layer sees the pointer-down signal");
  int calls = context.calls;
  flight_dispatch_interaction_pointer_down(manager, 10.0, 5.0, 0, NULL);
  ok &= check(context.calls == calls, "a pointer that hits nothing consults no layer");

  void *hit_context = flight_create_hit_test_context();
  void *result = flight_create_hit_test_result();
  ok &= check(flight_get_hit_test_result_node(result) == NULL &&
                  flight_get_hit_test_result_sub_index(result) == -1,
              "a new hit result describes nothing");
  flight_describe_graph_hit(hit_context, button, 55.0, 5.0, result);
  FlightNode *described = flight_get_hit_test_result_node(result);
  ok &= check(described != NULL && flight_node_equals(described, button) &&
                  flight_get_hit_test_result_local_x(result) == 5.0 &&
                  flight_get_hit_test_result_local_y(result) == 5.0,
              "the hit description names the node and the point in its local space");
  flight_free_node(described);
  flight_free_hit_test_result(result);
  flight_free_hit_test_context(hit_context);

  flight_free_interaction_manager_ref(manager);
  ok &= check(context.releases == 1, "dropping the manager releases the layer context once");
  flight_free_node(button);
  flight_free_node(root);
  if (!ok) {
    return 1;
  }
  printf("flight-ffi interaction dispatch: ok\n");
  return 0;
}
