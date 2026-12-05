// A C caller publishes adjustments, pushes shares of them into a tagged adjustment list, releases its
// own handles at once, and bakes a color LUT from the run the list still holds. A list of another
// family refuses the push.

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>

#include "flight_ffi.h"

static bool check(bool condition, const char *message) {
  if (!condition) {
    fprintf(stderr, "adjustment runs: %s\n", message);
  }
  return condition;
}

static bool near(float value, float expected) {
  float delta = value > expected ? value - expected : expected - value;
  return delta < 1e-4f;
}

// Bakes the list's run through cache at size and samples one color.
static void *bake_list(void *cache, void *list, int64_t size) {
  size_t len = flight_vec_ref_dyn_adjustment_len(list);
  const void *run[4] = {NULL, NULL, NULL, NULL};
  for (size_t i = 0; i < len && i < 4; i++) {
    run[i] = flight_vec_ref_dyn_adjustment_get(list, i);
  }
  return flight_bake_color_lut_for_run(cache, run, len, size);
}

int main(void) {
  bool ok = true;
  void *list = flight_vec_ref_dyn_adjustment_create();
  void *invert = flight_publish_invert_adjustment(flight_create_invert_adjustment(NULL));
  ok &= check(invert != NULL, "an invert adjustment publishes");

  void *effects = flight_vec_ref_dyn_effect_create();
  ok &= check(!flight_vec_ref_dyn_adjustment_push((void *)effects, invert) &&
                  flight_vec_ref_dyn_effect_len(effects) == 0,
              "an effect list refuses an adjustment push and stays empty");
  flight_vec_ref_dyn_effect_free(effects);
  ok &= check(!flight_vec_ref_dyn_adjustment_push(list, NULL) &&
                  !flight_vec_ref_dyn_adjustment_push(NULL, invert),
              "NULL list or adjustment pushes nothing");

  ok &= check(flight_vec_ref_dyn_adjustment_push(list, invert), "the adjustment list takes a share");
  flight_free_adjustment_ref(invert);
  ok &= check(flight_vec_ref_dyn_adjustment_len(list) == 1,
              "the list keeps the adjustment after the caller releases its handle");

  void *cache = flight_create_color_lut_cache();
  void *lut = bake_list(cache, list, 17);
  float out[3] = {0.0f, 0.0f, 0.0f};
  ok &= check(lut != NULL && flight_get_color_lut_size(lut) == 17, "the run bakes a 17-point LUT");
  flight_sample_color_lut(lut, out, 0.25f, 0.5f, 0.75f);
  ok &= check(near(out[0], 0.75f) && near(out[1], 0.5f) && near(out[2], 0.25f),
              "the baked LUT inverts each channel");
  ok &= check(flight_has_color_lut_cache_signature(cache), "baking records the run in the cache");
  flight_free_color_lut(lut);

  void *again = flight_publish_invert_adjustment(flight_create_invert_adjustment(NULL));
  ok &= check(flight_vec_ref_dyn_adjustment_push(list, again), "a second adjustment joins the run");
  flight_free_adjustment_ref(again);
  lut = bake_list(cache, list, 17);
  flight_sample_color_lut(lut, out, 0.25f, 0.5f, 0.75f);
  ok &= check(near(out[0], 0.25f) && near(out[1], 0.5f) && near(out[2], 0.75f),
              "inverting twice bakes the identity");
  flight_free_color_lut(lut);

  flight_free_color_lut_cache(cache);
  flight_vec_ref_dyn_adjustment_free(list);
  if (!ok) {
    return 1;
  }
  printf("flight-ffi adjustment runs: ok\n");
  return 0;
}
