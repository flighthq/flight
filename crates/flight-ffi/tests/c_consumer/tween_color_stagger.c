/* Strict C proofs of packed RGB color tweens and staggered 2D node tweens.
 *
 * Color: each channel of the packed target interpolates separately under the manager's default
 * easing and is rounded back into the 24-bit value on every update; a second tween on the same color
 * overwrites the first and starts from the value the first left; the end value is exact.
 *
 * Stagger: tween i of n waits delay + eased(position) * each * (n - 1), where position runs from the
 * stagger origin (Start, End, Center or an index) across the targets. Node x values and per-tween
 * progress, which stays 0 through the delay, are checked against that timing after each update. */

#include <math.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>

#include "flight_ffi.h"

#define CHECK(condition)                                                                        \
  do {                                                                                          \
    if (!(condition)) {                                                                         \
      fprintf(stderr, "check failed at line %d: %s\n", __LINE__, #condition);                    \
      return 1;                                                                                 \
    }                                                                                           \
  } while (0)

static const double END_X = 10.0;
static const double DURATION = 1.0;

static double eased(double t) {
  if (t <= 0.0) return 0.0;
  if (t >= 1.0) return 1.0;
  return (double)flight_ease_out_exponential((float)t);
}

static bool near(double actual, double expected) { return fabs(actual - expected) < 1e-6; }

/* The packed color the tween writes at linear time t: each channel interpolated, then rounded. */
static uint32_t color_at(uint32_t from, uint32_t to, double t) {
  double e = eased(t);
  uint32_t out = 0;
  for (int shift = 16; shift >= 0; shift -= 8) {
    double a = (double)((from >> shift) & 0xff);
    double b = (double)((to >> shift) & 0xff);
    uint32_t channel = (uint32_t)round(a + (b - a) * e) & 0xff;
    out |= channel << shift;
  }
  return out;
}

/* Every node's x matches a tween that started at 0 and waits delays[i] before its duration. */
static int check_stagger(FlightNodeArray *nodes, FlightNode2DTweenList *tweens, const double *delays,
                         double elapsed) {
  for (size_t i = 0; i < 3; i += 1) {
    FlightNode *node = flight_node_array_get(nodes, i);
    double local = (elapsed - delays[i]) / DURATION;
    bool matches = near(flight_get_node2d_x(node), END_X * eased(local));
    flight_free_node(node);
    CHECK(matches);
    FlightNode2DTween *tween = flight_get_node_2d_tween_list_at(tweens, i);
    double progress = (elapsed - delays[i]) / DURATION;
    if (progress < 0.0) progress = 0.0;
    if (progress > 1.0) progress = 1.0;
    bool on_time = fabsf(flight_get_node_2d_tween_progress(tween) - (float)progress) < 1e-6f;
    flight_free_node_2d_tween(tween);
    CHECK(on_time);
  }
  return 0;
}

/* Staggers x from 0 to END_X over three fresh nodes and steps the manager through `steps`. */
static int run_stagger(int64_t from_kind, double origin, double each, double base_delay, const double *delays) {
  void *manager = flight_create_tween_manager(NULL);
  FlightNodeArray *nodes = flight_node_array_create();
  CHECK(manager != NULL && nodes != NULL);
  for (int i = 0; i < 3; i += 1) {
    FlightNode *node = flight_create_display_object();
    CHECK(node != NULL && flight_node_array_push(nodes, node));
    flight_free_node(node);
  }
  void *stagger = flight_create_tween_stagger_options();
  CHECK(flight_set_tween_stagger_options_each(stagger, each));
  CHECK(flight_set_tween_stagger_options_from(stagger, from_kind, origin));
  CHECK(flight_get_tween_stagger_options_from_kind(stagger) == from_kind);
  double read_origin = -1.0;
  CHECK(flight_get_tween_stagger_options_from_origin(stagger, &read_origin) == (from_kind == 3));
  CHECK(from_kind != 3 || read_origin == origin);
  void *options = flight_create_tween_options();
  CHECK(flight_set_tween_options_delay(options, base_delay));
  const char *key[] = {"x"};
  double end[] = {END_X};
  FlightNode2DTweenList *tweens =
      flight_create_node_2d_tween_stagger(manager, nodes, DURATION, key, end, 1, stagger, options);
  CHECK(tweens != NULL && flight_get_node_2d_tween_list_len(tweens) == 3);
  CHECK(check_stagger(nodes, tweens, delays, 0.0) == 0);
  const double steps[] = {0.25, 0.25, 0.25, 0.5, 1.0};
  double elapsed = 0.0;
  for (size_t i = 0; i < sizeof steps / sizeof steps[0]; i += 1) {
    flight_update_tweens(manager, steps[i]);
    elapsed += steps[i];
    CHECK(check_stagger(nodes, tweens, delays, elapsed) == 0);
  }
  for (size_t i = 0; i < 3; i += 1) {
    FlightNode *node = flight_node_array_get(nodes, i);
    bool done = flight_get_node2d_x(node) == END_X;
    flight_free_node(node);
    CHECK(done);
  }
  flight_free_node_2d_tween_list(tweens);
  flight_free_tween_options(options);
  flight_free_tween_stagger_options(stagger);
  flight_free_node_array(nodes);
  flight_free_tween_manager(manager);
  return 0;
}

static int prove_color(void) {
  void *manager = flight_create_tween_manager(NULL);
  CHECK(manager != NULL);
  CHECK(flight_create_tween_color(0x1000000) == NULL);
  const uint32_t from = 0x102030;
  const uint32_t to = 0xf0e040;
  FlightTweenColor *color = flight_create_tween_color(from);
  CHECK(color != NULL && flight_get_tween_color(color) == from);
  CHECK(flight_create_color_tween(manager, color, 1.0, 0x1000000, NULL) == NULL);
  CHECK(flight_create_color_tween(NULL, color, 1.0, to, NULL) == NULL);

  FlightColorTween *tween = flight_create_color_tween(manager, color, 1.0, to, NULL);
  CHECK(tween != NULL);
  CHECK(flight_get_tween_color(color) == from);
  flight_update_tweens(manager, 0.25);
  CHECK(flight_get_tween_color(color) == color_at(from, to, 0.25));
  flight_update_tweens(manager, 0.125);
  CHECK(flight_get_tween_color(color) == color_at(from, to, 0.375));
  /* The rounded value is not the start or end color, so every channel really moved. */
  uint32_t midway = flight_get_tween_color(color);
  CHECK(midway != from && midway != to);

  /* A second tween on the color overwrites the first and starts from where it stopped. */
  const uint32_t back = 0x000000;
  FlightColorTween *overwrite = flight_create_color_tween(manager, color, 0.5, back, NULL);
  CHECK(overwrite != NULL);
  flight_update_tweens(manager, 0.25);
  CHECK(flight_get_tween_color(color) == color_at(midway, back, 0.5));
  flight_update_tweens(manager, 1.0);
  CHECK(flight_get_tween_color(color) == back);
  flight_update_tweens(manager, 1.0);
  CHECK(flight_get_tween_color(color) == back);

  /* The active tween retains its target, so the caller may release the color handle early. */
  FlightColorTween *last = flight_create_color_tween(manager, color, 1.0, 0x00ff00, NULL);
  CHECK(last != NULL);
  flight_free_tween_color(color);
  flight_update_tweens(manager, 0.5);
  flight_update_tweens(manager, 1.0);

  flight_free_color_tween(last);
  flight_free_color_tween(overwrite);
  flight_free_color_tween(tween);
  flight_free_tween_manager(manager);
  return 0;
}

int main(void) {
  CHECK(prove_color() == 0);

  /* each 0.25 over three targets spreads delays across 0.5 seconds. */
  const double start[] = {0.0, 0.25, 0.5};
  const double end[] = {0.5, 0.25, 0.0};
  const double center[] = {0.5, 0.0, 0.5};
  const double delayed[] = {0.1, 0.35, 0.6};
  CHECK(run_stagger(0, 0.0, 0.25, 0.0, start) == 0);
  CHECK(run_stagger(1, 0.0, 0.25, 0.0, end) == 0);
  CHECK(run_stagger(2, 0.0, 0.25, 0.0, center) == 0);
  CHECK(run_stagger(3, 2.0, 0.25, 0.0, end) == 0);
  CHECK(run_stagger(0, 0.0, 0.25, 0.1, delayed) == 0);

  /* Unknown kinds and NULL handles are refused without changing the options. */
  void *stagger = flight_create_tween_stagger_options();
  CHECK(!flight_has_tween_stagger_options_from(stagger));
  CHECK(!flight_set_tween_stagger_options_from(stagger, 4, 0.0));
  CHECK(!flight_has_tween_stagger_options_from(stagger));
  CHECK(!flight_set_tween_stagger_options_from(NULL, 0, 0.0));
  CHECK(!flight_get_tween_stagger_options_from_origin(stagger, NULL));
  flight_free_tween_stagger_options(stagger);

  printf("flight-ffi tween color stagger: ok\n");
  return 0;
}
