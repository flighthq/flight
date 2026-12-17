/* Strict C proof of the WGPU caller-drawing state surface on the headless host: each check draws
 * through caller-owned resources inside an explicit custom draw on a small offscreen target, reads
 * the frame back and compares pixels the state under test decides. Prints a skip line when no
 * adapter exists. */

#include <math.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "flight_ffi.h"

#define SIZE 32u

#define CHECK(condition)                                                                          \
  do {                                                                                            \
    if (!(condition)) {                                                                           \
      fprintf(stderr, "check failed at line %d: %s\n", __LINE__, #condition);                    \
      return 1;                                                                                   \
    }                                                                                             \
  } while (0)

static bool near_rgba(uint32_t actual, uint32_t expected) {
  for (int shift = 0; shift < 32; shift += 8) {
    int a = (int)((actual >> shift) & 0xffu);
    int e = (int)((expected >> shift) & 0xffu);
    if (a - e > 1 || e - a > 1) {
      fprintf(stderr, "pixel #%08x, expected #%08x\n", (unsigned)actual, (unsigned)expected);
      return false;
    }
  }
  return true;
}

/* Opens a pass on target cleared to clear_rgba, then a custom draw inside it. */
static FlightWgpuCustomDrawHandle *begin_draw(void *state, void *target, uint32_t clear_rgba,
                                              FlightWgpuRenderPassHandle **pass) {
  void *clear = flight_create_render_target_clear_color(
      (float)(clear_rgba >> 24) / 255.0f, (float)((clear_rgba >> 16) & 0xffu) / 255.0f,
      (float)((clear_rgba >> 8) & 0xffu) / 255.0f, (float)(clear_rgba & 0xffu) / 255.0f);
  if (clear == NULL || !flight_set_render_target_clear_depth(clear, 1.0f) ||
      !flight_set_render_target_clear_stencil(clear, 0)) {
    return NULL;
  }
  *pass = flight_begin_wgpu_render_pass(state, target, clear);
  flight_free_render_target_clear(clear);
  if (*pass == NULL) {
    return NULL;
  }
  return flight_begin_wgpu_custom_draw(*pass);
}

/* Ends the draw and its pass, submits, and reads the frame back. */
static void *end_draw(void *state, void *target, FlightWgpuCustomDrawHandle *draw,
                      FlightWgpuRenderPassHandle *pass) {
  bool ended = flight_end_wgpu_custom_draw(draw);
  flight_free_wgpu_custom_draw(draw);
  ended = flight_end_wgpu_render_pass(pass) && ended;
  flight_free_wgpu_render_pass_handle(pass);
  flight_submit_wgpu_frame(state);
  if (!ended) {
    return NULL;
  }
  return flight_create_bitmap_from_headless_screen_render_target(target, 10000);
}

static const char VERTEX_FORMAT_WGSL[] =
    "struct VOut { @builtin(position) pos : vec4f, @location(0) color : vec4f, }\n"
    "@vertex fn vs(@location(0) px : vec2i, @location(1) rg : vec2f, @location(2) alpha : u32,\n"
    "              @location(3) neg : f32, @location(4) b : f32, @location(5) one16 : f32,\n"
    "              @location(6) half : f32, @location(7) tag16 : u32, @location(8) tag8 : i32)\n"
    "    -> VOut {\n"
    "  var out : VOut;\n"
    "  out.pos = vec4f(f32(px.x) / 16.0 - 1.0, 1.0 - f32(px.y) / 16.0, 0.5, 1.0);\n"
    "  let ok = tag16 == 513u && tag8 == -2;\n"
    "  out.color = select(vec4f(0.0, 0.0, 0.0, 1.0),\n"
    "                     vec4f(rg.x * -neg, rg.y * one16, b * half * 2.0, f32(alpha)), ok);\n"
    "  return out;\n"
    "}\n"
    "@fragment fn fs(in : VOut) -> @location(0) vec4f { return in.color; }\n";

/* One 20-byte vertex holding every 8- and 16-bit family: Sint16x2 pixel position, Unorm8x2 red
 * and green, a Uint8 alpha, a Snorm8 that must read -1, a Unorm16 blue, a Snorm16 that must read
 * 1, a Float16 that must read 0.5, and Uint16 and Sint8 tags the shader checks exactly. A wrong
 * decode of any of them changes the quad's colour. */
typedef struct {
  int16_t px[2];
  uint8_t rg[2];
  uint8_t alpha;
  int8_t neg;
  uint16_t b;
  int16_t one16;
  uint16_t half;
  uint16_t tag16;
  int8_t tag8;
  uint8_t pad[3];
} FormatVertex;

static int verify_vertex_formats(void *state, void *target) {
  FlightWgpuShaderModule *module = flight_create_wgpu_shader_module(state, VERTEX_FORMAT_WGSL);
  CHECK(module != NULL);
  FlightWgpuRenderPipelineDescriptor *descriptor =
      flight_create_wgpu_render_pipeline_descriptor(module, "vs", "fs");
  CHECK(descriptor != NULL);
  CHECK(flight_append_wgpu_render_pipeline_vertex_buffer(descriptor, sizeof(FormatVertex), 0));
  CHECK(flight_append_wgpu_render_pipeline_vertex_attribute(descriptor, 21, 0, 0));  /* Sint16x2 */
  CHECK(flight_append_wgpu_render_pipeline_vertex_attribute(descriptor, 13, 4, 1));  /* Unorm8x2 */
  CHECK(flight_append_wgpu_render_pipeline_vertex_attribute(descriptor, 6, 6, 2));   /* Uint8 */
  CHECK(flight_append_wgpu_render_pipeline_vertex_attribute(descriptor, 14, 7, 3));  /* Snorm8 */
  CHECK(flight_append_wgpu_render_pipeline_vertex_attribute(descriptor, 23, 8, 4));  /* Unorm16 */
  CHECK(flight_append_wgpu_render_pipeline_vertex_attribute(descriptor, 26, 10, 5)); /* Snorm16 */
  CHECK(flight_append_wgpu_render_pipeline_vertex_attribute(descriptor, 29, 12, 6)); /* Float16 */
  CHECK(flight_append_wgpu_render_pipeline_vertex_attribute(descriptor, 17, 14, 7)); /* Uint16 */
  CHECK(flight_append_wgpu_render_pipeline_vertex_attribute(descriptor, 9, 16, 8));  /* Sint8 */
  /* Unknown codes and an offset off the format's alignment are refused. */
  CHECK(!flight_append_wgpu_render_pipeline_vertex_attribute(descriptor, 39, 0, 9));
  CHECK(!flight_append_wgpu_render_pipeline_vertex_attribute(descriptor, -1, 0, 9));
  CHECK(!flight_append_wgpu_render_pipeline_vertex_attribute(descriptor, 18, 2, 9));
  CHECK(!flight_append_wgpu_render_pipeline_vertex_attribute(descriptor, 20, 1, 9));

  /* Every listed code is accepted on its own layout. */
  FlightWgpuRenderPipelineDescriptor *every =
      flight_create_wgpu_render_pipeline_descriptor(module, "vs", "fs");
  CHECK(every != NULL);
  for (int code = 0; code < 39; ++code) {
    CHECK(flight_append_wgpu_render_pipeline_vertex_buffer(every, 16, 0));
    CHECK(flight_append_wgpu_render_pipeline_vertex_attribute(every, code, 0, (uint32_t)code));
  }
  flight_free_wgpu_render_pipeline_descriptor(every);

  FormatVertex corner = {{0, 0}, {255, 128}, 1, -127, 0x8080, 32767, 0x3800, 513, -2, {0}};
  FormatVertex vertices[6];
  const int16_t xy[6][2] = {{4, 4}, {20, 4}, {20, 20}, {4, 4}, {20, 20}, {4, 20}};
  for (int i = 0; i < 6; ++i) {
    vertices[i] = corner;
    vertices[i].px[0] = xy[i][0];
    vertices[i].px[1] = xy[i][1];
  }
  FlightWgpuBuffer *buffer = flight_create_wgpu_buffer(state, sizeof vertices, 1);
  CHECK(buffer != NULL);
  CHECK(flight_write_wgpu_buffer(state, buffer, 0, (uint8_t *)vertices, sizeof vertices));

  FlightWgpuRenderPassHandle *pass = NULL;
  FlightWgpuCustomDrawHandle *draw = begin_draw(state, target, UINT32_C(0x000000ff), &pass);
  CHECK(draw != NULL);
  FlightWgpuRenderPipeline *pipeline = flight_create_wgpu_custom_draw_render_pipeline(draw, descriptor);
  flight_free_wgpu_render_pipeline_descriptor(descriptor);
  CHECK(pipeline != NULL);
  CHECK(flight_set_wgpu_custom_draw_pipeline(draw, pipeline));
  CHECK(flight_set_wgpu_custom_draw_vertex_buffer(draw, 0, buffer, 0));
  CHECK(flight_draw_wgpu_custom(draw, 6, 1, 0, 0));
  void *bitmap = end_draw(state, target, draw, pass);
  CHECK(bitmap != NULL);
  CHECK(near_rgba(flight_get_bitmap_pixel(bitmap, 12, 12), UINT32_C(0xff8080ff)));
  CHECK(near_rgba(flight_get_bitmap_pixel(bitmap, 26, 26), UINT32_C(0x000000ff)));
  flight_free_bitmap_ref(bitmap);

  flight_free_wgpu_render_pipeline(pipeline);
  flight_free_wgpu_buffer(buffer);
  flight_free_wgpu_shader_module(module);
  return 0;
}

static const char BLEND_WGSL[] =
    "@vertex fn vs(@builtin(vertex_index) i : u32) -> @builtin(position) vec4f {\n"
    "  let x = select(-0.75, 0.25, i == 1u || i == 2u || i == 4u);\n"
    "  let y = select(0.75, -0.25, i == 2u || i == 4u || i == 5u);\n"
    "  return vec4f(x, y, 0.5, 1.0);\n"
    "}\n"
    "@fragment fn fs() -> @location(0) vec4f { return vec4f(0.8, 0.6, 0.2, 0.25); }\n";

/* Separate color and alpha blending over a known destination. Color is reverse-subtract with the
 * blend constant as source factor and one as destination factor: destination minus source times
 * constant. Alpha is max with both factors one. Destination #336699 alpha 0x80, source (0.8, 0.6,
 * 0.2, 0.25), constant (0.0625, 0.25, 1, 1): color 0.2 - 0.05, 0.4 - 0.15, 0.6 - 0.2 and alpha
 * max(0.5, 0.25). Add instead of reverse-subtract, a zero constant, or alpha blended by the color
 * component each change the pixel. */
static int verify_blend(void *state, void *target) {
  FlightWgpuShaderModule *module = flight_create_wgpu_shader_module(state, BLEND_WGSL);
  CHECK(module != NULL);
  FlightWgpuRenderPipelineDescriptor *descriptor =
      flight_create_wgpu_render_pipeline_descriptor(module, "vs", "fs");
  CHECK(descriptor != NULL);
  /* Min and max take no factors, and codes outside the tables are refused. */
  CHECK(!flight_set_wgpu_render_pipeline_blend_components(descriptor, 2, 1, 3, 1, 1, 0));
  CHECK(!flight_set_wgpu_render_pipeline_blend_components(descriptor, 1, 1, 0, 1, 0, 4));
  CHECK(!flight_set_wgpu_render_pipeline_blend_components(descriptor, 13, 1, 0, 1, 1, 0));
  CHECK(!flight_set_wgpu_render_pipeline_blend_components(descriptor, 1, 1, 5, 1, 1, 0));
  CHECK(!flight_set_wgpu_render_pipeline_blend_components(descriptor, -1, 1, 0, 1, 1, 0));
  CHECK(flight_set_wgpu_render_pipeline_blend_components(descriptor, 11, 1, 2, 1, 1, 4));

  FlightWgpuRenderPassHandle *pass = NULL;
  FlightWgpuCustomDrawHandle *draw = begin_draw(state, target, UINT32_C(0x33669980), &pass);
  CHECK(draw != NULL);
  FlightWgpuRenderPipeline *pipeline = flight_create_wgpu_custom_draw_render_pipeline(draw, descriptor);
  flight_free_wgpu_render_pipeline_descriptor(descriptor);
  CHECK(pipeline != NULL);
  CHECK(!flight_set_wgpu_custom_draw_blend_constant(draw, 0.0625, 0.25, NAN, 1.0));
  CHECK(flight_set_wgpu_custom_draw_blend_constant(draw, 0.0625, 0.25, 1.0, 1.0));
  CHECK(flight_set_wgpu_custom_draw_pipeline(draw, pipeline));
  CHECK(flight_draw_wgpu_custom(draw, 6, 1, 0, 0));
  void *bitmap = end_draw(state, target, draw, pass);
  CHECK(bitmap != NULL);
  CHECK(near_rgba(flight_get_bitmap_pixel(bitmap, 12, 12), UINT32_C(0x26406680)));
  CHECK(near_rgba(flight_get_bitmap_pixel(bitmap, 26, 26), UINT32_C(0x33669980)));
  flight_free_bitmap_ref(bitmap);

  flight_free_wgpu_render_pipeline(pipeline);
  flight_free_wgpu_shader_module(module);
  return 0;
}

/* Only red and alpha written over a known destination, no blending: destination #336699 alpha 0x80,
 * source (0.8, 0.6, 0.2, 0.25) gives red 0xcc and alpha 0x40 with green and blue kept. Writing every
 * channel gives #cc9933; writing none keeps the clear. */
static int verify_color_write_mask(void *state, void *target) {
  FlightWgpuShaderModule *module = flight_create_wgpu_shader_module(state, BLEND_WGSL);
  CHECK(module != NULL);
  FlightWgpuRenderPipelineDescriptor *descriptor =
      flight_create_wgpu_render_pipeline_descriptor(module, "vs", "fs");
  CHECK(descriptor != NULL);
  CHECK(!flight_set_wgpu_render_pipeline_color_write_mask(descriptor, 16));
  CHECK(flight_set_wgpu_render_pipeline_color_write_mask(descriptor, 1 | 8));

  FlightWgpuRenderPassHandle *pass = NULL;
  FlightWgpuCustomDrawHandle *draw = begin_draw(state, target, UINT32_C(0x33669980), &pass);
  CHECK(draw != NULL);
  FlightWgpuRenderPipeline *pipeline = flight_create_wgpu_custom_draw_render_pipeline(draw, descriptor);
  flight_free_wgpu_render_pipeline_descriptor(descriptor);
  CHECK(pipeline != NULL);
  CHECK(flight_set_wgpu_custom_draw_pipeline(draw, pipeline));
  CHECK(flight_draw_wgpu_custom(draw, 6, 1, 0, 0));
  void *bitmap = end_draw(state, target, draw, pass);
  CHECK(bitmap != NULL);
  CHECK(near_rgba(flight_get_bitmap_pixel(bitmap, 12, 12), UINT32_C(0xcc669940)));
  CHECK(near_rgba(flight_get_bitmap_pixel(bitmap, 26, 26), UINT32_C(0x33669980)));
  flight_free_bitmap_ref(bitmap);

  flight_free_wgpu_render_pipeline(pipeline);
  flight_free_wgpu_shader_module(module);
  return 0;
}

int main(void) {
  FlightHeadlessHost *host = flight_create_headless_host(NULL);
  if (host == NULL) {
    printf("flight-ffi WGPU custom draw state: skipped (no adapter)\n");
    return 0;
  }
  void *device = flight_get_headless_host_wgpu_device(host);
  void *target = flight_create_headless_host_render_target(host, SIZE, SIZE);
  CHECK(device != NULL && target != NULL);
  void *options = flight_create_wgpu_render_state_options();
  CHECK(options != NULL);
  CHECK(flight_set_wgpu_render_state_options_format(options, 0));
  void *state = flight_create_wgpu_render_state(device, options);
  flight_free_wgpu_render_state_options(options);
  CHECK(state != NULL);

  int failed = verify_vertex_formats(state, target);
  if (!failed) {
    failed = verify_blend(state, target);
  }
  if (!failed) {
    failed = verify_color_write_mask(state, target);
  }

  flight_destroy_headless_host(host);
  flight_free_wgpu_render_state(state);
  if (failed) {
    return failed;
  }
  printf("flight-ffi WGPU custom draw state: ok\n");
  return 0;
}
