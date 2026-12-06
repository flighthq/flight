// A C caller builds context-carrying color transforms and bakes a run of them, mixed with an
// adjustment's own transform, into a ColorLut. The run applies left to right at every cell, the
// bake keeps no share of the transforms, and each context is released exactly once when the
// caller frees its last handle. Malformed runs return NULL before any transform runs.

#include <math.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>

#include "flight_ffi.h"

struct transform {
  float bias;
  float scale;
  int calls;
  int releases;
};

static bool check(bool condition, const char *message) {
  if (!condition) {
    fprintf(stderr, "color lut bake: %s\n", message);
  }
  return condition;
}

static bool near(float value, float expected) { return fabsf(value - expected) < 1e-5f; }

static bool sample_is(void *lut, float r, float g, float b, float er, float eg, float eb) {
  float out[3] = {-1.0f, -1.0f, -1.0f};
  flight_sample_color_lut(lut, out, r, g, b);
  return near(out[0], er) && near(out[1], eg) && near(out[2], eb);
}

// out starts as the cell's input, so a transform may read it before writing.
static void on_transform(void *ctx, void *out, float r, float g, float b) {
  struct transform *transform = ctx;
  float *rgb = out;
  transform->calls++;
  bool input_matches = rgb[0] == r && rgb[1] == g && rgb[2] == b;
  for (int i = 0; i < 3; i++) {
    rgb[i] = input_matches ? rgb[i] * transform->scale + transform->bias : NAN;
  }
}

static void on_release(void *ctx) { ((struct transform *)ctx)->releases++; }

static bool check_bake(void) {
  bool ok = true;
  struct transform bias = {.bias = 0.25f, .scale = 1.0f};
  struct transform half = {.bias = 0.0f, .scale = 0.5f};
  struct transform unused = {0};
  ok &= check(flight_create_color_transform_function(NULL, &unused, on_release) == NULL &&
                  unused.releases == 0,
              "a NULL transform function creates nothing and releases nothing");

  void *bias_fn = flight_create_color_transform_function(on_transform, &bias, on_release);
  void *half_fn = flight_create_color_transform_function(on_transform, &half, on_release);
  const void *bias_then_half[2] = {bias_fn, half_fn};
  void *lut = flight_bake_color_lut(bias_then_half, 2, 2);
  ok &= check(lut != NULL && flight_get_color_lut_size(lut) == 2, "a size-2 run bakes");
  ok &= check(bias.calls == 8 && half.calls == 8, "each transform runs once per cell");
  ok &= check(sample_is(lut, 0.0f, 0.0f, 0.0f, 0.125f, 0.125f, 0.125f) &&
                  sample_is(lut, 1.0f, 1.0f, 1.0f, 0.625f, 0.625f, 0.625f),
              "the run applies left to right, clamped after the last transform");
  flight_free_color_lut(lut);

  const void *half_then_bias[2] = {half_fn, bias_fn};
  lut = flight_bake_color_lut(half_then_bias, 2, 2);
  ok &= check(lut != NULL && sample_is(lut, 0.0f, 0.0f, 0.0f, 0.25f, 0.25f, 0.25f) &&
                  sample_is(lut, 1.0f, 1.0f, 1.0f, 0.75f, 0.75f, 0.75f),
              "reordering the run reorders the transforms");
  ok &= check(bias.releases == 0 && half.releases == 0, "baking keeps no share of the run");

  void *invert = flight_create_invert_adjustment(NULL);
  void *invert_fn = flight_get_adjustment_color_transform__invert_adjustment(invert);
  ok &= check(invert_fn != NULL, "the invert adjustment contributes a transform");
  const void *invert_then_half[2] = {invert_fn, half_fn};
  void *mixed = flight_bake_color_lut(invert_then_half, 2, 2);
  ok &= check(mixed != NULL && sample_is(mixed, 0.0f, 0.0f, 0.0f, 0.5f, 0.5f, 0.5f) &&
                  sample_is(mixed, 1.0f, 1.0f, 1.0f, 0.0f, 0.0f, 0.0f),
              "an adjustment's transform and a C transform bake in one run");
  flight_free_color_transform_function(invert_fn);
  flight_free_invert_adjustment(invert);

  flight_free_color_transform_function(bias_fn);
  flight_free_color_transform_function(half_fn);
  ok &= check(bias.releases == 1 && half.releases == 1,
              "freeing the last handle releases each context once");
  ok &= check(sample_is(lut, 1.0f, 1.0f, 1.0f, 0.75f, 0.75f, 0.75f) &&
                  sample_is(mixed, 0.0f, 0.0f, 0.0f, 0.5f, 0.5f, 0.5f),
              "a baked LUT outlives the transforms it was baked from");
  flight_free_color_lut(lut);
  flight_free_color_lut(mixed);
  return ok;
}

static bool check_run_shapes(void) {
  bool ok = true;
  struct transform probe = {.bias = 0.0f, .scale = 1.0f};
  void *probe_fn = flight_create_color_transform_function(on_transform, &probe, on_release);

  void *identity = flight_bake_color_lut(NULL, 0, 0);
  ok &= check(identity != NULL && flight_get_color_lut_size(identity) == 2,
              "an empty run bakes the identity, and sizes below 2 bake 2");
  ok &= check(sample_is(identity, 0.25f, 0.5f, 0.75f, 0.25f, 0.5f, 0.75f),
              "the identity LUT returns its input");
  flight_free_color_lut(identity);

  void *defaulted = flight_bake_color_lut(NULL, 0, -1);
  ok &= check(defaulted != NULL &&
                  flight_get_color_lut_size(defaulted) == flight_color_lut_default_size(),
              "a negative size bakes the default size");
  flight_free_color_lut(defaulted);

  const void *with_null[2] = {probe_fn, NULL};
  ok &= check(flight_bake_color_lut(with_null, 2, 2) == NULL, "a NULL handle in the run is NULL");
  ok &= check(flight_bake_color_lut(NULL, 1, 2) == NULL, "a NULL run with a length is NULL");
  ok &= check(probe.calls == 0, "a rejected run calls no transform");

  flight_free_color_transform_function(probe_fn);
  ok &= check(probe.releases == 1, "an unused transform releases once");
  return ok;
}

int main(void) {
  bool ok = check_bake();
  ok &= check_run_shapes();
  if (!ok) {
    return 1;
  }
  printf("flight-ffi color lut bake: ok\n");
  return 0;
}
