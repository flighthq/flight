/* Shape command streams from C: a real shape's commands are rewritten through a nine-slice mapper
 * built from two C functions (x -> 2x + 1, y -> 3y) into another list and in place, leaving the
 * source list unchanged in the first case. The mapped stream drives a second shape, and each
 * geometry command's end position is read back with writeShapeGeometryCommandEnd: line ends at
 * their mapped point, a rectangle at its mapped origin, a circle at its rightmost point, while a
 * fill command reports no geometry. Refused inputs change nothing. Every handle is released once. */

#include <math.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "flight_ffi.h"

static int failures = 0;

static void check(bool ok, const char *what) {
  if (!ok) {
    printf("flight-ffi shape scale9 commands: FAILED %s\n", what);
    failures += 1;
  }
}

static bool near(double actual, double expected) { return fabs(actual - expected) < 1e-9; }

struct MapperProbe {
  int calls;
  int releases;
};

static double map_x(void *ctx, double x) {
  ((struct MapperProbe *)ctx)->calls += 1;
  return 2.0 * x + 1.0;
}

static double map_y(void *ctx, double y) {
  ((struct MapperProbe *)ctx)->calls += 1;
  return 3.0 * y;
}

static void release_mapper(void *ctx) { ((struct MapperProbe *)ctx)->releases += 1; }

static double number_at(void *commands, size_t index) {
  double value = NAN;
  flight_get_shape_command_token_number(flight_vec_shape_command_token_get(commands, index), &value);
  return value;
}

/* The token index of the first command named name, or SIZE_MAX. */
static size_t find_command(void *commands, const char *name) {
  size_t index = 0;
  size_t length = flight_vec_shape_command_token_len(commands);
  while (index + 1 < length) {
    char *key = flight_get_shape_command_token_string(flight_vec_shape_command_token_get(commands, index));
    bool found = key != NULL && strcmp(key, name) == 0;
    flight_free_string(key);
    if (found) {
      return index;
    }
    index += 2 + (size_t)number_at(commands, index + 1);
  }
  return SIZE_MAX;
}

static bool args_are(void *commands, const char *name, const double *expected, size_t count) {
  size_t index = find_command(commands, name);
  if (index == SIZE_MAX) {
    printf("no %s command\n", name);
    return false;
  }
  for (size_t arg = 0; arg < count; arg += 1) {
    if (!near(number_at(commands, index + 2 + arg), expected[arg])) {
      printf("%s argument %zu is %g, expected %g\n", name, arg, number_at(commands, index + 2 + arg),
             expected[arg]);
      return false;
    }
  }
  return true;
}

/* How many commands in commands are named name. */
static size_t count_commands(void *commands, const char *name) {
  size_t count = 0;
  size_t index = 0;
  size_t length = flight_vec_shape_command_token_len(commands);
  while (index + 1 < length) {
    char *key = flight_get_shape_command_token_string(flight_vec_shape_command_token_get(commands, index));
    count += key != NULL && strcmp(key, name) == 0;
    flight_free_string(key);
    index += 2 + (size_t)number_at(commands, index + 1);
  }
  return count;
}

/* Copies the vertices of the first drawTriangles command into out; false when absent. */
static bool triangle_vertices(void *commands, double *out, size_t count) {
  size_t index = find_command(commands, "drawTriangles");
  if (index == SIZE_MAX) {
    return false;
  }
  void *numbers = flight_get_shape_command_token_numbers(flight_vec_shape_command_token_get(commands, index + 2));
  size_t length = 0;
  bool read = flight_get_shape_command_numbers_values(numbers, out, count, &length);
  flight_free_shape_command_numbers(numbers);
  return read && length == count;
}

/* Writes a command's end into end and returns whether it is geometry. */
static bool end_of(void *end, void *commands, const char *name) {
  size_t index = find_command(commands, name);
  return index != SIZE_MAX &&
         flight_write_shape_geometry_command_end(end, 0.0, 0.0, name, commands, index + 2);
}

int main(void) {
  FlightNode *shape = flight_create_shape();
  flight_append_shape_begin_fill(shape, 0x336699ffu);
  flight_append_shape_move_to(shape, 10.0, 20.0);
  flight_append_shape_line_to(shape, 30.0, 40.0);
  flight_append_shape_rectangle(shape, 5.0, 5.0, 10.0, 10.0);
  flight_append_shape_circle(shape, 50.0, 60.0, 5.0);
  flight_append_shape_end_fill(shape);
  void *source = flight_get_shape_commands(shape);

  struct MapperProbe probe = {0, 0};
  check(flight_create_shape_scale9_mapper(NULL, map_y, &probe, release_mapper) == NULL &&
            flight_create_shape_scale9_mapper(map_x, NULL, &probe, release_mapper) == NULL &&
            probe.releases == 0,
        "a mapper needs both axes and retains nothing otherwise");
  void *mapper = flight_create_shape_scale9_mapper(map_x, map_y, &probe, release_mapper);
  check(mapper != NULL, "a mapper is built from two C functions");

  void *mapped = flight_vec_shape_command_token_create();
  void *bounds = flight_create_rectangle(0, 0, 100, 100);
  void *grid = flight_create_rectangle(10, 10, 80, 80);
  check(flight_create_shape_scale9_mapper_from_grid(bounds, grid, 0, 1) == NULL,
        "invalid scale is refused");
  void *values = flight_create_shape_scale9_mapper_from_grid(bounds, grid, 2, 0.1);
  flight_free_rectangle(grid);
  flight_free_rectangle(bounds);
  check(values != NULL, "a mapper snapshots its rectangles");
  flight_map_scale9_shape_commands(mapped, source, values, NULL);
  const double grid_line[] = {55.0, 5.0};
  const double grid_rect[] = {5.0, 2.5, 16.25, 2.5};
  check(args_are(mapped, "lineTo", grid_line, 2) && args_are(mapped, "drawRectangle", grid_rect, 4),
        "grid mapping preserves corners and collapses a narrow centre");
  flight_free_shape_scale9_mapper(values);

  flight_map_scale9_shape_commands(mapped, source, mapper, NULL);
  check(probe.calls > 0, "the C functions map the coordinates");
  check(flight_vec_shape_command_token_len(mapped) == flight_vec_shape_command_token_len(source),
        "mapping keeps the token stream's shape");
  const double moved[] = {21.0, 60.0};
  const double lined[] = {61.0, 120.0};
  const double rectangle[] = {11.0, 15.0, 20.0, 30.0};
  check(args_are(mapped, "moveTo", moved, 2) && args_are(mapped, "lineTo", lined, 2),
        "move and line points map through both axes");
  check(args_are(mapped, "drawRectangle", rectangle, 4),
        "a rectangle maps its origin and re-measures its mapped corners");
  const double source_move[] = {10.0, 20.0};
  check(args_are(source, "moveTo", source_move, 2), "mapping into another list leaves the source");

  FlightNode *copy = flight_create_shape();
  check(flight_set_shape_commands(copy, mapped) &&
            flight_get_shape_command_count(copy) == flight_get_shape_command_count(shape),
        "the mapped stream drives another shape");

  /* Command termination: each geometry command's end position. */
  void *end = flight_create_shape_geometry_end();
  check(end_of(end, mapped, "lineTo") && near(flight_get_shape_geometry_end_x(end), 61.0) &&
            near(flight_get_shape_geometry_end_y(end), 120.0),
        "a line ends at its mapped point");
  check(end_of(end, mapped, "drawRectangle") && near(flight_get_shape_geometry_end_x(end), 11.0) &&
            near(flight_get_shape_geometry_end_y(end), 15.0),
        "a rectangle ends at its mapped origin");
  size_t circle = find_command(mapped, "drawCircle");
  check(end_of(end, mapped, "drawCircle") &&
            near(flight_get_shape_geometry_end_x(end),
                 number_at(mapped, circle + 2) + number_at(mapped, circle + 4)) &&
            near(flight_get_shape_geometry_end_y(end), number_at(mapped, circle + 3)),
        "a circle ends at its rightmost point");
  check(!end_of(end, mapped, "beginFill"), "a fill command reports no geometry");
  check(!flight_write_shape_geometry_command_end(NULL, 0.0, 0.0, "lineTo", mapped, 0) &&
            !flight_write_shape_geometry_command_end(end, 0.0, 0.0, NULL, mapped, 0),
        "NULL ends and names are refused");

  /* In place: the same list is both source and destination. */
  flight_map_scale9_shape_commands(source, source, mapper, NULL);
  check(args_are(source, "moveTo", moved, 2) && args_are(source, "drawRectangle", rectangle, 4),
        "mapping a list onto itself maps it in place");

  int calls = probe.calls;
  flight_map_scale9_shape_commands(mapped, source, NULL, NULL);
  void *wrong_family = flight_vec_u8_create();
  flight_map_scale9_shape_commands(wrong_family, source, mapper, NULL);
  flight_map_scale9_shape_commands(mapped, wrong_family, mapper, NULL);
  check(probe.calls == calls && args_are(mapped, "moveTo", moved, 2),
        "a NULL mapper or another list family changes nothing");
  flight_vec_u8_free(wrong_family);

  /* Registered rules run from C: the triangle read path registered on a bounds state remaps its
   * vertices when that state is passed, and is left alone without one. */
  FlightNode *triangles = flight_create_shape();
  const double vertices[] = {0.0, 0.0, 100.0, 0.0, 0.0, 100.0};
  flight_append_shape_draw_triangles(triangles, (void *)vertices, 6, NULL, 0, NULL, 0, -1);
  void *triangle_source = flight_get_shape_commands(triangles);
  void *registry = flight_create_shape_bounds_state();
  flight_register_shape_draw_triangles(registry);
  void *triangle_mapped = flight_vec_shape_command_token_create();
  double read[6] = {0};
  flight_map_scale9_shape_commands(triangle_mapped, triangle_source, mapper, NULL);
  check(triangle_vertices(triangle_mapped, read, 6) && near(read[2], 100.0) && near(read[5], 100.0),
        "without a registry triangle vertices keep their coordinates");
  flight_map_scale9_shape_commands(triangle_source, triangle_source, mapper, registry);
  const double expected[] = {1.0, 0.0, 201.0, 0.0, 1.0, 300.0};
  check(triangle_vertices(triangle_source, read, 6) && near(read[0], expected[0]) &&
            near(read[2], expected[2]) && near(read[5], expected[5]),
        "a registered rule maps triangle vertices in place");
  flight_vec_shape_command_token_free(triangle_mapped);
  flight_vec_shape_command_token_free(triangle_source);
  flight_free_shape_bounds_state_ref(registry);
  flight_free_node(triangles);

  /* Paint mapping from C: with the preset registered on a shape's bounds state, a gradient-filled
   * panel mapped through a grid mapper is cut into nine pieces, each under its own gradient; without
   * it the explanation names the unmapped paint and the panel keeps one gradient. */
  FlightNode *panel = flight_create_shape();
  const uint32_t colors[] = {0x000000ffu, 0xffffffffu};
  const double ratios[] = {0.0, 255.0};
  flight_append_shape_begin_gradient_fill(panel, 0, (void *)colors, 2, (void *)ratios, 2, NULL, -1, -1, 0.0);
  flight_append_shape_rectangle(panel, 0.0, 0.0, 100.0, 100.0);
  flight_append_shape_end_fill(panel);
  void *panel_source = flight_get_shape_commands(panel);
  void *panel_bounds = flight_create_rectangle(0, 0, 100, 100);
  void *panel_grid = flight_create_rectangle(20, 20, 60, 60);
  void *grid_mapper = flight_create_shape_scale9_mapper_from_grid(panel_bounds, panel_grid, 4, 2);
  flight_free_rectangle(panel_grid);
  flight_free_rectangle(panel_bounds);
  void *paint_state = flight_create_shape_bounds_state();
  void *unmapped = flight_explain_scale9_shape_paint(panel_source, grid_mapper, paint_state);
  check(unmapped != NULL && !flight_get_scale9_shape_paint_explanation_complete(unmapped) &&
            flight_get_scale9_shape_paint_explanation_missing_split(unmapped),
        "unregistered paint is explained as unmapped");
  flight_free_scale9_shape_paint_explanation(unmapped);
  void *panel_mapped = flight_vec_shape_command_token_create();
  flight_map_scale9_shape_commands(panel_mapped, panel_source, grid_mapper, paint_state);
  check(count_commands(panel_mapped, "beginGradientFill") == 1, "without the preset the gradient stays whole");
  flight_register_scale9_shape_paint_commands(paint_state);
  void *mapped_paint = flight_explain_scale9_shape_paint(panel_source, grid_mapper, paint_state);
  check(mapped_paint != NULL && flight_get_scale9_shape_paint_explanation_complete(mapped_paint),
        "the preset maps every paint in the panel");
  flight_free_scale9_shape_paint_explanation(mapped_paint);
  flight_map_scale9_shape_commands(panel_source, panel_source, grid_mapper, paint_state);
  check(count_commands(panel_source, "beginGradientFill") == 9 && count_commands(panel_source, "drawPath") == 9,
        "with the preset the panel maps in place into nine gradient pieces");
  flight_vec_shape_command_token_free(panel_mapped);
  flight_vec_shape_command_token_free(panel_source);
  flight_free_shape_bounds_state_ref(paint_state);
  flight_free_shape_scale9_mapper(grid_mapper);
  flight_free_node(panel);

  flight_free_shape_geometry_end(end);
  flight_free_node(copy);
  flight_vec_shape_command_token_free(mapped);
  check(probe.releases == 0, "the mapper keeps its context while alive");
  flight_free_shape_scale9_mapper(mapper);
  check(probe.releases == 1, "freeing the mapper releases its context once");
  flight_vec_shape_command_token_free(source);
  flight_free_node(shape);

  if (failures != 0) {
    return 1;
  }
  puts("flight-ffi shape scale9 commands: ok");
  return 0;
}
