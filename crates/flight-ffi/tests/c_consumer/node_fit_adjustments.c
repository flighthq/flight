// A C caller publishes a tint adjustment into a node's color adjustment stack, and fits a measured
// Scene2D root into a view with the align offsets and the fit transform.

#include <stdbool.h>
#include <stddef.h>
#include <stdio.h>

#include "flight_ffi.h"

// ViewportAlign and ViewportScaleMode discriminants, in declaration order.
enum {
  ALIGN_BOTTOM = 0,
  ALIGN_BOTTOM_LEFT = 1,
  ALIGN_BOTTOM_RIGHT = 2,
  ALIGN_LEFT = 3,
  ALIGN_RIGHT = 4,
  ALIGN_TOP = 5,
  ALIGN_TOP_LEFT = 6,
  ALIGN_TOP_RIGHT = 7,
};
enum { SCALE_EXACT_FIT = 0, SCALE_NO_BORDER = 1, SCALE_NO_SCALE = 2, SCALE_SHOW_ALL = 3 };

static bool check(bool condition, const char *message) {
  if (!condition) {
    fprintf(stderr, "node fit adjustments: %s\n", message);
  }
  return condition;
}

static bool check_adjustments(void) {
  bool ok = true;
  FlightNode *node = flight_create_node2d(NULL);
  ok &= check(flight_get_node_color_adjustments(node) == NULL, "a new node has no adjustments");
  void *tint = flight_publish_tint_adjustment(flight_create_tint_adjustment(0xff0000ffu));
  void *grayscale = flight_publish_grayscale_adjustment(flight_create_grayscale_adjustment(NULL));
  ok &= check(tint != NULL && grayscale != NULL && flight_publish_tint_adjustment(NULL) == NULL,
              "constructed adjustments publish into shared handles");
  flight_add_node_color_adjustment(node, tint);
  flight_add_node_color_adjustment(node, grayscale);
  void *stack = flight_get_node_color_adjustments(node);
  ok &= check(stack != NULL, "adding adjustments gives the node a color adjustment stack");
  flight_free_adjustment_ref_vec_ref(stack);
  flight_free_adjustment_ref(tint);
  flight_free_adjustment_ref(grayscale);
  flight_free_node(node);
  return ok;
}

static bool check_align(void) {
  bool ok = true;
  ok &= check(flight_compute_scene2d_fit_align_x(50.0, 100.0, ALIGN_LEFT) == 0.0 &&
                  flight_compute_scene2d_fit_align_x(50.0, 100.0, ALIGN_TOP_RIGHT) == 50.0 &&
                  flight_compute_scene2d_fit_align_x(50.0, 100.0, ALIGN_TOP) == 25.0,
              "horizontal align offsets: left, right, centered");
  ok &= check(flight_compute_scene2d_fit_align_y(50.0, 100.0, ALIGN_TOP_LEFT) == 0.0 &&
                  flight_compute_scene2d_fit_align_y(50.0, 100.0, ALIGN_BOTTOM) == 50.0 &&
                  flight_compute_scene2d_fit_align_y(50.0, 100.0, ALIGN_RIGHT) == 25.0,
              "vertical align offsets: top, bottom, centered");
  return ok;
}

static bool check_transform(void) {
  bool ok = true;
  FlightNode *root = flight_create_html_view();
  flight_set_html_view_size(root, 200.0, 100.0);
  void *context = flight_create_scene2d_fit_context(root, SCALE_SHOW_ALL, ALIGN_LEFT);
  ok &= check(context != NULL && flight_get_scene2_dfit_context_scale_mode(context) == SCALE_SHOW_ALL,
              "a fit context keeps its scale mode");
  ok &= check(flight_create_scene2d_fit_context(root, 9, ALIGN_LEFT) == NULL &&
                  flight_create_scene2d_fit_context(root, SCALE_SHOW_ALL, 9) == NULL,
              "an unknown scale mode or align builds no context");

  void *matrix = flight_create_matrix(0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
  flight_compute_scene2d_fit_transform(matrix, context, 400.0, 400.0);
  ok &= check(flight_get_matrix_a(matrix) == 2.0 && flight_get_matrix_d(matrix) == 2.0 &&
                  flight_get_matrix_tx(matrix) == 0.0 && flight_get_matrix_ty(matrix) == 100.0,
              "show-all scales 200x100 into 400x400 by 2 and centers it vertically");
  flight_free_scene2_dfit_context(context);

  context = flight_create_scene2d_fit_context(root, SCALE_EXACT_FIT, ALIGN_TOP_LEFT);
  flight_compute_scene2d_fit_transform(matrix, context, 400.0, 400.0);
  ok &= check(flight_get_matrix_a(matrix) == 2.0 && flight_get_matrix_d(matrix) == 4.0,
              "exact-fit stretches each axis independently");
  flight_free_scene2_dfit_context(context);

  context = flight_create_scene2d_fit_context(NULL, SCALE_SHOW_ALL, ALIGN_LEFT);
  flight_compute_scene2d_fit_transform(matrix, context, 400.0, 400.0);
  ok &= check(flight_get_matrix_a(matrix) == 1.0 && flight_get_matrix_ty(matrix) == 0.0,
              "a context without a root fits with identity");
  flight_free_scene2_dfit_context(context);
  flight_free_matrix(matrix);
  flight_free_node(root);
  return ok;
}

int main(void) {
  bool ok = check_adjustments();
  ok &= check_align();
  ok &= check_transform();
  if (!ok) {
    return 1;
  }
  printf("flight-ffi node fit adjustments: ok\n");
  return 0;
}
