/* MorphShape paint endpoints are caller-owned opaque records. Appenders retain value copies, so
 * the shape remains sampleable after all endpoint handles are released. Run under sanitizers. */

#include <math.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>

#include "flight_ffi.h"

static int failures = 0;

static void check(bool ok, const char *what) {
  if (!ok) {
    printf("flight-ffi morph shape paint: FAILED %s\n", what);
    failures += 1;
  }
}

int main(void) {
  void *color_start = flight_create_empty_morph_shape_color_endpoint();
  void *color_end = flight_create_empty_morph_shape_color_endpoint();
  flight_set_morph_shape_color_endpoint_color(color_start, 0xff0000ffu);
  flight_set_morph_shape_color_endpoint_color(color_end, 0x0000ffffu);
  check(flight_set_morph_shape_color_endpoint_alpha(color_start, 0.25f), "start alpha sets");
  check(flight_set_morph_shape_color_endpoint_alpha(color_end, 0.75f), "end alpha sets");

  double start_alphas[2] = {0.25, 0.5};
  double end_alphas[2] = {0.75, 1.0};
  uint32_t start_colors[2] = {0x000000ffu, 0xff0000ffu};
  uint32_t end_colors[2] = {0xffffffffu, 0x0000ffffu};
  double start_ratios[2] = {0.0, 100.0};
  double end_ratios[2] = {100.0, 200.0};
  void *gradient_start = flight_create_empty_morph_shape_gradient_endpoint();
  void *gradient_end = flight_create_empty_morph_shape_gradient_endpoint();
  check(flight_set_morph_shape_gradient_endpoint_alphas(gradient_start, start_alphas, 2),
        "start alphas set");
  check(flight_set_morph_shape_gradient_endpoint_colors(gradient_start, start_colors, 2),
        "start colors set");
  check(flight_set_morph_shape_gradient_endpoint_ratios(gradient_start, start_ratios, 2),
        "start ratios set");
  check(flight_set_morph_shape_gradient_endpoint_alphas(gradient_end, end_alphas, 2),
        "end alphas set");
  check(flight_set_morph_shape_gradient_endpoint_colors(gradient_end, end_colors, 2),
        "end colors set");
  check(flight_set_morph_shape_gradient_endpoint_ratios(gradient_end, end_ratios, 2),
        "end ratios set");

  check(flight_get_morph_shape_gradient_endpoint_issue(gradient_start, gradient_end) == 0,
        "matching gradients report no issue");
  void *explanation =
      flight_explain_morph_shape_gradient_endpoints(gradient_start, gradient_end);
  check(explanation != NULL, "gradient explanation is owned");
  check(flight_get_morph_shape_gradient_endpoint_explanation_supported(explanation),
        "matching gradients are supported");
  check(flight_get_morph_shape_gradient_endpoint_explanation_start_stop_count(explanation) == 2 &&
            flight_get_morph_shape_gradient_endpoint_explanation_end_stop_count(explanation) == 2,
        "gradient explanation reports both stop counts");
  flight_free_morph_shape_gradient_endpoint_explanation(explanation);

  void *line_start = flight_create_empty_morph_shape_line_endpoint();
  void *line_end = flight_create_empty_morph_shape_line_endpoint();
  flight_set_morph_shape_line_endpoint_color(line_start, 0xffffffffu);
  flight_set_morph_shape_line_endpoint_color(line_end, 0x000000ffu);
  flight_set_morph_shape_line_endpoint_thickness(line_start, 2.0);
  flight_set_morph_shape_line_endpoint_thickness(line_end, 6.0);

  void *morph = flight_create_empty_path_morph_ref();
  FlightNode *shape = flight_create_morph_shape(morph);
  flight_free_path_morph_ref(morph);
  flight_append_morph_shape_begin_fill(shape, color_start, color_end);
  check(flight_append_morph_shape_begin_gradient_fill(shape, 0, gradient_start, gradient_end, -1, -1),
        "gradient fill appends");
  flight_append_morph_shape_line_style(shape, line_start, line_end, -1, -1, -1, -1, NAN);
  check(flight_get_shape_command_count(shape) == 3, "three paint commands append");
  FlightMorphShapePaintBindings *bindings = flight_get_morph_shape_paint_bindings(shape);
  check(flight_get_morph_shape_paint_bindings_len(bindings) == 3, "snapshot owns three bindings");
  void *commands = flight_get_morph_shape_commands(shape);
  check(flight_set_morph_shape_commands(shape, commands), "copies the original command layout");
  FlightMorphShapePaintBindings *cleared = flight_get_morph_shape_paint_bindings(shape);
  check(flight_get_morph_shape_paint_bindings_len(cleared) == 0, "command replacement clears paint");
  flight_free_morph_shape_paint_bindings(cleared);
  check(flight_set_morph_shape_paint_bindings(shape, bindings), "restores bindings to original layout");
  flight_vec_shape_command_token_free(commands);

  flight_free_morph_shape_color_endpoint(color_start);
  flight_free_morph_shape_color_endpoint(color_end);
  flight_free_morph_shape_gradient_endpoint(gradient_start);
  flight_free_morph_shape_gradient_endpoint(gradient_end);
  flight_free_morph_shape_line_endpoint(line_start);
  flight_free_morph_shape_line_endpoint(line_end);
  flight_set_morph_shape_progress(shape, 0.5);
  check(flight_get_morph_shape_progress(shape) == 0.5,
        "retained paint bindings survive endpoint release");
  flight_clear_shape_commands(shape);
  check(!flight_set_morph_shape_paint_bindings(shape, bindings),
        "paint snapshot requires the original command layout");
  flight_free_morph_shape_paint_bindings(bindings);
  flight_free_node(shape);

  flight_free_morph_shape_color_endpoint(NULL);
  flight_free_morph_shape_gradient_endpoint(NULL);
  flight_free_morph_shape_line_endpoint(NULL);

  if (failures == 0) {
    printf("flight-ffi morph shape paint: ok\n");
  }
  return failures == 0 ? 0 : 1;
}
