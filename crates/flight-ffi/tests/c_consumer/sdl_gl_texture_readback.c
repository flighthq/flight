/* Strict C caller reading its GL textures back to bytes and copying between them on the SDL GL host.
 *
 * Bytes written with flight_write_gl_custom_texture read back unchanged from
 * flight_read_gl_custom_texture, whole or as a region, for RGBA8, R8 (read through RGBA and packed)
 * and RGBA16F (read as floats and rounded back to the same half-precision bits). A copy between two
 * 2D array textures moves one region of one layer to another layer and position, and the destination
 * reads back the copied texels with its other texels untouched. A caller render target cleared green
 * by a Flight pass reads back green. A short buffer, a multisampled texture and a copy between
 * different formats are refused.
 *
 * Prints a skip line when SDL cannot open a GL window. */

#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "flight_ffi.h"

#define CHECK(condition)                                                                          \
  do {                                                                                            \
    if (!(condition)) {                                                                           \
      fprintf(stderr, "check failed at line %d: %s\n", __LINE__, #condition);                    \
      return 1;                                                                                   \
    }                                                                                             \
  } while (0)

/* Codes are the declaration order of the Rust enums they cross as. */
enum {
  DIMENSION_2D = 0,
  DIMENSION_2D_ARRAY = 1,
  FORMAT_RGBA8UNORM = 0,
  FORMAT_RGBA16FLOAT = 2,
  FORMAT_R8UNORM = 4,
  FORMAT_DEPTH24PLUS = 59,
};

static void *create_texture(void *state, uint32_t dimension, uint32_t format, uint32_t width,
                            uint32_t height, uint32_t layers) {
  void *descriptor =
      flight_create_gl_custom_texture_descriptor(dimension, format, width, height, layers, 1);
  if (descriptor == NULL) return NULL;
  void *texture = flight_create_gl_custom_texture(state, descriptor);
  flight_free_gl_custom_texture_descriptor(descriptor);
  return texture;
}

static bool write_region(void *state, void *texture, uint32_t x, uint32_t y, uint32_t z,
                         uint32_t width, uint32_t height, uint32_t depth, const void *bytes,
                         size_t size) {
  const uint32_t origin[3] = {x, y, z};
  const uint32_t extent[3] = {width, height, depth};
  return flight_write_gl_custom_texture(state, texture, 0, (void *)origin, (void *)extent,
                                        (void *)bytes, size);
}

int main(void) {
  void *options =
      flight_create_sdl_host_options("flight-ffi sdl gl texture readback", 16, 16, true);
  CHECK(options != NULL);
  FlightSdlGlHost *host = flight_create_sdl_host(options);
  flight_free_sdl_host_options(options);
  if (host == NULL) {
    char *reason = flight_explain_sdl_host_failure();
    printf("flight-ffi sdl gl texture readback: skipped (%s)\n",
           reason == NULL ? "no reason" : reason);
    flight_free_string(reason);
    return 0;
  }
  CHECK(flight_make_sdl_host_gl_context_current(host));
  void *state_options = flight_gl_render_infrastructure();
  void *state = flight_create_gl_render_state(host, state_options);
  flight_free_gl_render_state_options(state_options);
  CHECK(state != NULL);

  /* RGBA8: the whole texture and one region round-trip. */
  unsigned char rgba[4 * 2 * 4];
  for (size_t index = 0; index < sizeof rgba; index++) rgba[index] = (unsigned char)(index * 7 + 3);
  void *rgba_texture = create_texture(state, DIMENSION_2D, FORMAT_RGBA8UNORM, 4, 2, 1);
  CHECK(rgba_texture != NULL);
  CHECK(write_region(state, rgba_texture, 0, 0, 0, 4, 2, 1, rgba, sizeof rgba));
  unsigned char read_rgba[sizeof rgba];
  memset(read_rgba, 0, sizeof read_rgba);
  CHECK(flight_read_gl_custom_texture(state, rgba_texture, 0, 0, 0, 0, 4, 2, 1, read_rgba,
                                      sizeof read_rgba));
  CHECK(memcmp(read_rgba, rgba, sizeof rgba) == 0);
  unsigned char region[4 * 2];
  CHECK(flight_read_gl_custom_texture(state, rgba_texture, 0, 1, 1, 0, 2, 1, 1, region,
                                      sizeof region));
  CHECK(memcmp(region, rgba + (1 * 4 + 1) * 4, sizeof region) == 0);
  CHECK(!flight_read_gl_custom_texture(state, rgba_texture, 0, 0, 0, 0, 4, 2, 1, read_rgba,
                                       sizeof read_rgba - 1));
  CHECK(!flight_read_gl_custom_texture(state, rgba_texture, 0, 1, 0, 0, 4, 2, 1, read_rgba,
                                       sizeof read_rgba));

  /* R8: read through RGBA and packed back to one byte a texel. */
  const unsigned char red[4] = {10, 20, 30, 250};
  void *red_texture = create_texture(state, DIMENSION_2D, FORMAT_R8UNORM, 4, 1, 1);
  CHECK(red_texture != NULL);
  CHECK(write_region(state, red_texture, 0, 0, 0, 4, 1, 1, red, sizeof red));
  unsigned char read_red[4] = {0};
  CHECK(flight_read_gl_custom_texture(state, red_texture, 0, 0, 0, 0, 4, 1, 1, read_red,
                                      sizeof read_red));
  CHECK(memcmp(read_red, red, sizeof red) == 0);

  /* RGBA16F: read as floats and rounded back to the same half-precision bits. */
  const uint16_t halves[8] = {0x3c00, 0x3800, 0xc000, 0x7bff, 0x0001, 0x3555, 0x8000, 0x0000};
  void *half_texture = create_texture(state, DIMENSION_2D, FORMAT_RGBA16FLOAT, 2, 1, 1);
  CHECK(half_texture != NULL);
  CHECK(write_region(state, half_texture, 0, 0, 0, 2, 1, 1, halves, sizeof halves));
  uint16_t read_halves[8] = {0};
  CHECK(flight_read_gl_custom_texture(state, half_texture, 0, 0, 0, 0, 2, 1, 1, read_halves,
                                      sizeof read_halves));
  CHECK(memcmp(read_halves, halves, sizeof halves) == 0);

  /* Copy a 2x2 region of layer 1 of one array texture to (1, 2) of layer 0 of another. */
  unsigned char layers[4 * 4 * 2 * 4];
  for (size_t index = 0; index < sizeof layers; index++) layers[index] = (unsigned char)(index + 1);
  void *source = create_texture(state, DIMENSION_2D_ARRAY, FORMAT_RGBA8UNORM, 4, 4, 2);
  void *destination = create_texture(state, DIMENSION_2D_ARRAY, FORMAT_RGBA8UNORM, 4, 4, 2);
  CHECK(source != NULL && destination != NULL);
  CHECK(write_region(state, source, 0, 0, 0, 4, 4, 2, layers, sizeof layers));
  unsigned char zeros[sizeof layers];
  memset(zeros, 0, sizeof zeros);
  CHECK(write_region(state, destination, 0, 0, 0, 4, 4, 2, zeros, sizeof zeros));
  CHECK(flight_copy_gl_custom_texture_to_texture(state, source, 0, 0, 1, 1, destination, 0, 1, 2,
                                                 0, 2, 2, 1));
  unsigned char copied[4 * 4 * 4];
  CHECK(flight_read_gl_custom_texture(state, destination, 0, 0, 0, 0, 4, 4, 1, copied,
                                      sizeof copied));
  for (int y = 0; y < 4; y++) {
    for (int x = 0; x < 4; x++) {
      const unsigned char *texel = copied + (y * 4 + x) * 4;
      bool inside = x >= 1 && x < 3 && y >= 2 && y < 4;
      const unsigned char *expected =
          inside ? layers + (16 + (y - 2 + 1) * 4 + (x - 1)) * 4 : zeros;
      CHECK(memcmp(texel, expected, 4) == 0);
    }
  }
  CHECK(!flight_copy_gl_custom_texture_to_texture(state, source, 0, 0, 0, 0, red_texture, 0, 0, 0,
                                                  0, 1, 1, 1));

  /* A caller render target cleared green by a Flight pass reads back green; a multisampled
   * attachment cannot be read. */
  void *color = flight_create_gl_attachment_texture(state, 4, 4, FORMAT_RGBA8UNORM, 1);
  void *depth = flight_create_gl_attachment_texture(state, 4, 4, FORMAT_DEPTH24PLUS, 1);
  void *multisampled = flight_create_gl_attachment_texture(state, 4, 4, FORMAT_RGBA8UNORM, 4);
  CHECK(color != NULL && depth != NULL && multisampled != NULL);
  void *target = flight_create_gl_custom_render_target(state, color, depth, NULL);
  CHECK(target != NULL);
  void *green = flight_create_render_target_clear_color(0.0f, 1.0f, 0.0f, 1.0f);
  CHECK(green != NULL);
  void *pass = flight_begin_gl_render_pass(state, target, green);
  flight_free_render_target_clear(green);
  CHECK(pass != NULL);
  CHECK(flight_end_gl_render_pass(state, pass));
  flight_free_gl_render_pass(pass);
  unsigned char target_bytes[4 * 4 * 4];
  CHECK(flight_read_gl_custom_texture(state, color, 0, 0, 0, 0, 4, 4, 1, target_bytes,
                                      sizeof target_bytes));
  for (size_t texel = 0; texel < 16; texel++) {
    const unsigned char *bytes = target_bytes + texel * 4;
    CHECK(bytes[0] == 0 && bytes[1] == 255 && bytes[2] == 0 && bytes[3] == 255);
  }
  CHECK(!flight_read_gl_custom_texture(state, multisampled, 0, 0, 0, 0, 4, 4, 1, target_bytes,
                                       sizeof target_bytes));

  flight_free_gl_texture_render_target(target);
  flight_free_gl_custom_texture(multisampled);
  flight_free_gl_custom_texture(depth);
  flight_free_gl_custom_texture(color);
  flight_free_gl_custom_texture(destination);
  flight_free_gl_custom_texture(source);
  flight_free_gl_custom_texture(half_texture);
  flight_free_gl_custom_texture(red_texture);
  flight_free_gl_custom_texture(rgba_texture);
  flight_free_gl_render_state(state);
  flight_destroy_sdl_host(host);
  printf("flight-ffi sdl gl texture readback: ok\n");
  return 0;
}
