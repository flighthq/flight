/* Strict C use of options constructors for options structs with no derived default. Required
 * fields are arguments and every optional field starts absent; a string is copied; a value holding
 * shared handles is cloned, so the options keep their own handles after the caller frees its value.
 * NULL or invalid UTF-8 inputs return NULL. */

#include <math.h>
#include <stdbool.h>
#include <stdio.h>
#include <string.h>

#include "flight_ffi.h"

static int check(int ok, const char *what) {
  if (!ok) {
    printf("flight-ffi options field constructor: FAILED %s\n", what);
  }
  return ok;
}

int main(void) {
  int ok = 1;

  /* Every field optional: the constructor takes nothing and starts every field absent. */
  void *pack = flight_create_bin_pack_options();
  ok &= check(pack != NULL && !flight_has_bin_pack_options_padding(pack), "absent padding");
  ok &= check(flight_set_bin_pack_options_padding(pack, 2.0f) &&
                  flight_has_bin_pack_options_padding(pack),
              "optional field set after construction");
  float padding = 0.0f;
  ok &= check(flight_get_bin_pack_options_padding(pack, &padding) && padding == 2.0f,
              "padding read back");
  flight_free_bin_pack_options(pack);

  /* Required scalars are arguments in declaration order. */
  void *sink = flight_create_rate_limited_log_sink_options(true, 7, 250.0);
  ok &= check(flight_get_rate_limited_log_sink_options_per_channel(sink) &&
                  flight_get_rate_limited_log_sink_options_max_per_interval(sink) == 7 &&
                  flight_get_rate_limited_log_sink_options_interval_ms(sink) == 250.0,
              "required scalars");
  flight_free_rate_limited_log_sink_options(sink);

  /* A required string is copied; the optional style starts absent. */
  char family[] = "Mono";
  void *glyph = flight_create_glyph_rasterize_options(family, 12.0f);
  family[0] = 'X';
  char *read_family = flight_get_glyph_rasterize_options_font_family(glyph);
  ok &= check(read_family != NULL && strcmp(read_family, "Mono") == 0,
              "the string is copied, not borrowed");
  flight_free_string(read_family);
  ok &= check(flight_get_glyph_rasterize_options_font_size(glyph) == 12.0f &&
                  !flight_has_glyph_rasterize_options_font_style(glyph),
              "required size and absent style");
  flight_free_glyph_rasterize_options(glyph);
  ok &= check(flight_create_glyph_rasterize_options(NULL, 12.0f) == NULL &&
                  flight_create_glyph_rasterize_options("\xff", 12.0f) == NULL,
              "NULL and invalid UTF-8 strings are refused");

  /* A value field holding shared handles is cloned: the caller frees its projection first, and
   * the options still own a live projection until they are freed. */
  void *projection = flight_create_identity_projection();
  void *camera = flight_create_camera_3d_options(100.0, 0.5, projection);
  flight_free_projection(projection);
  ok &= check(camera != NULL && flight_get_camera3_doptions_far(camera) == 100.0 &&
                  flight_get_camera3_doptions_near(camera) == 0.5,
              "options outlive the caller's projection value");
  flight_free_camera3_doptions(camera);
  ok &= check(flight_create_camera_3d_options(100.0, 0.5, NULL) == NULL,
              "a NULL value field is refused");

  if (ok) {
    printf("flight-ffi options field constructor: ok\n");
  }
  return ok ? 0 : 1;
}
