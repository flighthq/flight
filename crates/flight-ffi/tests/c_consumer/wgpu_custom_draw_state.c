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

/* Two quads into a caller target, each over one half: instance 0 at depth 0.5 on the left, instance 1
 * at depth 0.125 on the right, tested less than the caller's own depth. */
static const char CALLER_TARGET_WGSL[] =
    "struct Out { @builtin(position) position : vec4f, @location(0) color : vec4f };\n"
    "@vertex fn vs(@builtin(vertex_index) i : u32, @builtin(instance_index) n : u32) -> Out {\n"
    "  let left = select(-1.0, 0.0, n == 1u);\n"
    "  let x = select(left, left + 1.0, i == 1u || i == 2u || i == 4u);\n"
    "  let y = select(1.0, -1.0, i == 2u || i == 4u || i == 5u);\n"
    "  var out : Out;\n"
    "  out.position = vec4f(x, y, select(0.5, 0.125, n == 1u), 1.0);\n"
    "  out.color = select(vec4f(1.0, 0.0, 0.0, 1.0), vec4f(0.0, 1.0, 0.0, 1.0), n == 1u);\n"
    "  return out;\n"
    "}\n"
    "@fragment fn fs(in : Out) -> @location(0) vec4f { return in.color; }\n";

/* A full-frame quad that samples a texture, texel for pixel. */
static const char SAMPLE_WGSL[] =
    "@group(0) @binding(0) var tex : texture_2d<f32>;\n"
    "@group(0) @binding(1) var smp : sampler;\n"
    "struct Out { @builtin(position) position : vec4f, @location(0) uv : vec2f };\n"
    "@vertex fn vs(@builtin(vertex_index) i : u32) -> Out {\n"
    "  let x = select(-1.0, 1.0, i == 1u || i == 2u || i == 4u);\n"
    "  let y = select(1.0, -1.0, i == 2u || i == 4u || i == 5u);\n"
    "  var out : Out;\n"
    "  out.position = vec4f(x, y, 0.5, 1.0);\n"
    "  out.uv = vec2f(x * 0.5 + 0.5, 0.5 - y * 0.5);\n"
    "  return out;\n"
    "}\n"
    "@fragment fn fs(in : Out) -> @location(0) vec4f { return textureSample(tex, smp, in.uv); }\n";

static void *composite_texture_with(void *state, void *target, void *texture,
                                    FlightWgpuSamplerDescriptor *sampler_descriptor, const char *wgsl,
                                    FlightWgpuRenderPipeline *refused);

/* Samples texture onto target's frame in a Flight pass and reads the frame back, or NULL. A non-NULL
 * refused pipeline must be refused by that pass's draw. */
static void *composite_texture(void *state, void *target, void *texture,
                               FlightWgpuRenderPipeline *refused) {
  return composite_texture_with(state, target, texture, NULL, SAMPLE_WGSL, refused);
}

/* composite_texture through sampler_descriptor (NULL for nearest, clamped) and the sampling wgsl. */
static void *composite_texture_with(void *state, void *target, void *texture,
                                    FlightWgpuSamplerDescriptor *sampler_descriptor, const char *wgsl,
                                    FlightWgpuRenderPipeline *refused) {
  void *bitmap = NULL;
  FlightWgpuTextureView *view = flight_create_wgpu_texture_view(state, texture, 0, 0, 0, 0, 0);
  FlightWgpuSamplerDescriptor *nearest =
      sampler_descriptor == NULL ? flight_create_wgpu_sampler_descriptor(0, 0) : NULL;
  FlightWgpuSampler *sampler =
      flight_create_wgpu_sampler(state, sampler_descriptor == NULL ? nearest : sampler_descriptor);
  flight_free_wgpu_sampler_descriptor(nearest);
  FlightWgpuShaderModule *sample = flight_create_wgpu_shader_module(state, wgsl);
  FlightWgpuBindGroupLayoutDescriptor *layout_descriptor =
      flight_create_wgpu_bind_group_layout_descriptor();
  FlightWgpuBindGroupLayout *layout = NULL;
  FlightWgpuBindGroup *group = NULL;
  FlightWgpuRenderPipeline *composite = NULL;
  if (view == NULL || sampler == NULL || sample == NULL || layout_descriptor == NULL ||
      !flight_append_wgpu_bind_group_layout_texture(layout_descriptor, 0, 2, 0) ||
      !flight_append_wgpu_bind_group_layout_sampler(layout_descriptor, 1, 2, true)) {
    goto done;
  }
  layout = flight_create_wgpu_bind_group_layout(state, layout_descriptor);
  FlightWgpuBindGroupDescriptor *group_descriptor =
      layout == NULL ? NULL : flight_create_wgpu_bind_group_descriptor(layout);
  if (group_descriptor != NULL && flight_append_wgpu_bind_group_texture_view(group_descriptor, 0, view) &&
      flight_append_wgpu_bind_group_sampler(group_descriptor, 1, sampler)) {
    group = flight_create_wgpu_bind_group(state, group_descriptor);
  }
  flight_free_wgpu_bind_group_descriptor(group_descriptor);
  if (group == NULL) {
    goto done;
  }
  FlightWgpuRenderPassHandle *pass = NULL;
  FlightWgpuCustomDrawHandle *flight = begin_draw(state, target, UINT32_C(0x000000ff), &pass);
  if (flight == NULL) {
    goto done;
  }
  FlightWgpuRenderPipelineDescriptor *descriptor =
      flight_create_wgpu_render_pipeline_descriptor(sample, "vs", "fs");
  if (descriptor != NULL && flight_append_wgpu_render_pipeline_bind_group_layout(descriptor, layout)) {
    composite = flight_create_wgpu_custom_draw_render_pipeline(flight, descriptor);
  }
  flight_free_wgpu_render_pipeline_descriptor(descriptor);
  bool drawn = composite != NULL && (refused == NULL || !flight_set_wgpu_custom_draw_pipeline(flight, refused)) &&
               flight_set_wgpu_custom_draw_pipeline(flight, composite) &&
               flight_set_wgpu_custom_draw_bind_group(flight, 0, group, NULL, 0) &&
               flight_draw_wgpu_custom(flight, 6, 1, 0, 0);
  bitmap = end_draw(state, target, flight, pass);
  if (!drawn && bitmap != NULL) {
    flight_free_bitmap_ref(bitmap);
    bitmap = NULL;
  }
done:
  if (bitmap == NULL) {
    fprintf(stderr, "composite_texture failed\n");
  }
  flight_free_wgpu_render_pipeline(composite);
  flight_free_wgpu_bind_group(group);
  flight_free_wgpu_bind_group_layout(layout);
  flight_free_wgpu_bind_group_layout_descriptor(layout_descriptor);
  flight_free_wgpu_shader_module(sample);
  flight_free_wgpu_sampler(sampler);
  flight_free_wgpu_texture_view(view);
  return bitmap;
}

/* A 4x multisampled caller target with its own depth-stencil, cleared to #336699 and depth 0.25 and
 * resolved into a single-sample texture, which a Flight pass then samples onto the frame. The left
 * quad (depth 0.5) fails the caller depth test and leaves the clear; the right one (0.125) passes.
 * A depth clear of 1, a Flight depth in place of the caller's, or no resolve each change the frame. */
static int verify_caller_target(void *state, void *target) {
  void *color = flight_create_wgpu_attachment_texture(state, SIZE, SIZE, 0, 4);
  void *depth = flight_create_wgpu_attachment_texture(state, SIZE, SIZE, 62, 4);
  void *resolve = flight_create_wgpu_attachment_texture(state, SIZE, SIZE, 0, 1);
  CHECK(color != NULL && depth != NULL && resolve != NULL);
  /* Code 66 is past the format table, 8 (BC1) is compressed and 3 is not a sample count. */
  CHECK(flight_create_wgpu_attachment_texture(state, SIZE, SIZE, 66, 1) == NULL);
  CHECK(flight_create_wgpu_attachment_texture(state, SIZE, SIZE, 8, 1) == NULL);
  CHECK(flight_create_wgpu_attachment_texture(state, SIZE, SIZE, 0, 3) == NULL);
  /* A multisampled color needs its resolve; a resolve needs a multisampled color. */
  CHECK(flight_create_wgpu_custom_render_target(state, color, depth, NULL) == NULL);
  CHECK(flight_create_wgpu_custom_render_target(state, resolve, depth, resolve) == NULL);
  FlightWgpuCustomRenderTarget *caller =
      flight_create_wgpu_custom_render_target(state, color, depth, resolve);
  CHECK(caller != NULL);

  void *clear = flight_create_render_target_clear_color(0.2f, 0.4f, 0.6f, 1.0f);
  CHECK(clear != NULL && flight_set_render_target_clear_depth(clear, 0.25f));
  FlightWgpuCustomDrawHandle *draw = flight_begin_wgpu_custom_render_target_draw(state, caller, clear);
  flight_free_render_target_clear(clear);
  CHECK(draw != NULL);
  FlightWgpuShaderModule *module = flight_create_wgpu_shader_module(state, CALLER_TARGET_WGSL);
  CHECK(module != NULL);
  FlightWgpuRenderPipelineDescriptor *descriptor =
      flight_create_wgpu_render_pipeline_descriptor(module, "vs", "fs");
  CHECK(descriptor != NULL && flight_set_wgpu_render_pipeline_depth(descriptor, false, 1));
  FlightWgpuRenderPipeline *pipeline = flight_create_wgpu_custom_draw_render_pipeline(draw, descriptor);
  flight_free_wgpu_render_pipeline_descriptor(descriptor);
  CHECK(pipeline != NULL);
  CHECK(flight_set_wgpu_custom_draw_pipeline(draw, pipeline));
  CHECK(flight_draw_wgpu_custom(draw, 6, 2, 0, 0));
  /* The caller draw ends on its own state, and not through a pass's end. */
  CHECK(!flight_end_wgpu_custom_draw(draw));
  CHECK(flight_end_wgpu_custom_render_target_draw(state, draw));
  CHECK(!flight_end_wgpu_custom_render_target_draw(state, draw));
  flight_free_wgpu_custom_draw(draw);
  /* A pipeline built for the 4x caller target does not fit Flight's single-sample pass. */
  void *bitmap = composite_texture(state, target, resolve, pipeline);
  CHECK(bitmap != NULL);
  CHECK(near_rgba(flight_get_bitmap_pixel(bitmap, 8, 16), UINT32_C(0x336699ff)));
  CHECK(near_rgba(flight_get_bitmap_pixel(bitmap, 24, 16), UINT32_C(0x00ff00ff)));
  flight_free_bitmap_ref(bitmap);

  flight_free_wgpu_render_pipeline(pipeline);
  flight_free_wgpu_shader_module(module);
  flight_free_wgpu_custom_render_target(caller);
  flight_free_wgpu_texture_handle(resolve);
  flight_free_wgpu_texture_handle(depth);
  flight_free_wgpu_texture_handle(color);
  return 0;
}

/* vs_left covers the left half, vs_full the whole target; fs is green. */
static const char STENCIL_WGSL[] =
    "fn corner(i : u32, left : f32, right : f32) -> vec4f {\n"
    "  let x = select(left, right, i == 1u || i == 2u || i == 4u);\n"
    "  let y = select(1.0, -1.0, i == 2u || i == 4u || i == 5u);\n"
    "  return vec4f(x, y, 0.5, 1.0);\n"
    "}\n"
    "@vertex fn vs_left(@builtin(vertex_index) i : u32) -> @builtin(position) vec4f {\n"
    "  return corner(i, -1.0, 0.0);\n"
    "}\n"
    "@vertex fn vs_full(@builtin(vertex_index) i : u32) -> @builtin(position) vec4f {\n"
    "  return corner(i, -1.0, 1.0);\n"
    "}\n"
    "@fragment fn fs() -> @location(0) vec4f { return vec4f(0.0, 1.0, 0.0, 1.0); }\n";

/* A caller stencil test on a caller-owned target cleared to black and stencil 0. The left half writes
 * reference 1 with replace and no color; a full quad then draws green only where the stencil equals
 * the reference, so the left half is green and the right keeps the clear. The reference set before
 * either pipeline holds through both. Not-equal instead of equal, or a zero write mask, changes the
 * frame. Flight's own pass refuses a caller stencil pipeline and reference: its stencil is the clip's. */
static int verify_stencil(void *state, void *target) {
  void *color = flight_create_wgpu_attachment_texture(state, SIZE, SIZE, 0, 1);
  void *depth = flight_create_wgpu_attachment_texture(state, SIZE, SIZE, 62, 1);
  CHECK(color != NULL && depth != NULL);
  FlightWgpuCustomRenderTarget *caller = flight_create_wgpu_custom_render_target(state, color, depth, NULL);
  CHECK(caller != NULL);
  FlightWgpuShaderModule *module = flight_create_wgpu_shader_module(state, STENCIL_WGSL);
  CHECK(module != NULL);
  FlightWgpuRenderPipelineDescriptor *mark =
      flight_create_wgpu_render_pipeline_descriptor(module, "vs_left", "fs");
  FlightWgpuRenderPipelineDescriptor *fill =
      flight_create_wgpu_render_pipeline_descriptor(module, "vs_full", "fs");
  CHECK(mark != NULL && fill != NULL);
  /* Face 3, compare 8 and operation 8 are past their tables. */
  CHECK(!flight_set_wgpu_render_pipeline_stencil_face(mark, 3, 0, 0, 0, 2));
  CHECK(!flight_set_wgpu_render_pipeline_stencil_face(mark, 2, 8, 0, 0, 2));
  CHECK(!flight_set_wgpu_render_pipeline_stencil_face(mark, 2, 0, 0, 0, 8));
  CHECK(flight_set_wgpu_render_pipeline_stencil_face(mark, 2, 0, 0, 0, 2));
  CHECK(flight_set_wgpu_render_pipeline_stencil_masks(mark, 0xff, 0xff));
  CHECK(flight_set_wgpu_render_pipeline_color_write_mask(mark, 0));
  CHECK(flight_set_wgpu_render_pipeline_stencil_face(fill, 2, 5, 0, 0, 0));

  /* Flight's pass keeps its stencil for the clip. */
  FlightWgpuRenderPassHandle *pass = NULL;
  FlightWgpuCustomDrawHandle *flight = begin_draw(state, target, UINT32_C(0x000000ff), &pass);
  CHECK(flight != NULL);
  CHECK(flight_create_wgpu_custom_draw_render_pipeline(flight, fill) == NULL);
  CHECK(!flight_set_wgpu_custom_draw_stencil_reference(flight, 1));
  void *unused = end_draw(state, target, flight, pass);
  CHECK(unused != NULL);
  flight_free_bitmap_ref(unused);

  void *clear = flight_create_render_target_clear_color(0.0f, 0.0f, 0.0f, 1.0f);
  CHECK(clear != NULL && flight_set_render_target_clear_depth(clear, 1.0f) &&
        flight_set_render_target_clear_stencil(clear, 0));
  FlightWgpuCustomDrawHandle *draw = flight_begin_wgpu_custom_render_target_draw(state, caller, clear);
  flight_free_render_target_clear(clear);
  CHECK(draw != NULL);
  FlightWgpuRenderPipeline *marking = flight_create_wgpu_custom_draw_render_pipeline(draw, mark);
  FlightWgpuRenderPipeline *filling = flight_create_wgpu_custom_draw_render_pipeline(draw, fill);
  flight_free_wgpu_render_pipeline_descriptor(mark);
  flight_free_wgpu_render_pipeline_descriptor(fill);
  CHECK(marking != NULL && filling != NULL);
  CHECK(flight_set_wgpu_custom_draw_stencil_reference(draw, 1));
  CHECK(flight_set_wgpu_custom_draw_pipeline(draw, marking));
  CHECK(flight_draw_wgpu_custom(draw, 6, 1, 0, 0));
  CHECK(flight_set_wgpu_custom_draw_pipeline(draw, filling));
  CHECK(flight_draw_wgpu_custom(draw, 6, 1, 0, 0));
  CHECK(flight_end_wgpu_custom_render_target_draw(state, draw));
  flight_free_wgpu_custom_draw(draw);

  void *bitmap = composite_texture(state, target, color, NULL);
  CHECK(bitmap != NULL);
  CHECK(near_rgba(flight_get_bitmap_pixel(bitmap, 8, 16), UINT32_C(0x00ff00ff)));
  CHECK(near_rgba(flight_get_bitmap_pixel(bitmap, 24, 16), UINT32_C(0x000000ff)));
  flight_free_bitmap_ref(bitmap);

  flight_free_wgpu_render_pipeline(filling);
  flight_free_wgpu_render_pipeline(marking);
  flight_free_wgpu_shader_module(module);
  flight_free_wgpu_custom_render_target(caller);
  flight_free_wgpu_texture_handle(depth);
  flight_free_wgpu_texture_handle(color);
  return 0;
}

/* A full-frame quad that samples a texture twice over in each axis: uv runs from 0 to 2. */
static const char SAMPLE_TWICE_WGSL[] =
    "@group(0) @binding(0) var tex : texture_2d<f32>;\n"
    "@group(0) @binding(1) var smp : sampler;\n"
    "struct Out { @builtin(position) position : vec4f, @location(0) uv : vec2f };\n"
    "@vertex fn vs(@builtin(vertex_index) i : u32) -> Out {\n"
    "  let x = select(-1.0, 1.0, i == 1u || i == 2u || i == 4u);\n"
    "  let y = select(1.0, -1.0, i == 2u || i == 4u || i == 5u);\n"
    "  var out : Out;\n"
    "  out.position = vec4f(x, y, 0.5, 1.0);\n"
    "  out.uv = vec2f(x + 1.0, 1.0 - y);\n"
    "  return out;\n"
    "}\n"
    "@fragment fn fs(in : Out) -> @location(0) vec4f { return textureSample(tex, smp, in.uv); }\n";

/* Per-axis addressing: a 2x2 texture (red, green / blue, white) sampled at uv 0 to 2. Pixel (20, 20)
 * samples near uv (1.28, 1.28); clamping u and repeating v reads the top-right texel, green. Repeating u
 * or clamping v reads another texel, and the clamp at both reads white. Anisotropy with a nearest filter,
 * a nonzero LOD bias and an inverted LOD range are refused. */
static int verify_sampler(void *state, void *target) {
  void *texture_descriptor = flight_create_wgpu_texture_descriptor(2, 2);
  CHECK(texture_descriptor != NULL && flight_set_wgpu_texture_descriptor_format(texture_descriptor, 0) &&
        flight_set_wgpu_texture_descriptor_mip_level_count(texture_descriptor, 1));
  void *texture = flight_create_wgpu_texture(state, texture_descriptor);
  flight_free_wgpu_texture_descriptor(texture_descriptor);
  CHECK(texture != NULL);
  static const uint8_t TEXELS[] = {255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 255, 255, 255, 255};
  CHECK(flight_write_wgpu_texture(state, texture, 0, 0, 0, 0, 2, 2, 1, (void *)TEXELS, sizeof TEXELS, 8, 2));

  FlightWgpuSamplerDescriptor *descriptor = flight_create_wgpu_sampler_descriptor(0, 0);
  CHECK(descriptor != NULL);
  /* Address code 3 is past its table. */
  CHECK(!flight_set_wgpu_sampler_descriptor_address_modes(descriptor, 3, 1, 0));
  CHECK(flight_set_wgpu_sampler_descriptor_address_modes(descriptor, 0, 1, 0));
  CHECK(!flight_set_wgpu_sampler_descriptor_lod_bias(descriptor, 0.5f));
  char *bias = flight_explain_wgpu_sampler_lod_bias(0.5f);
  CHECK(bias != NULL && strcmp(bias, "unsupported") == 0);
  flight_free_string(bias);
  CHECK(flight_set_wgpu_sampler_descriptor_lod_bias(descriptor, 0.0f));
  CHECK(!flight_set_wgpu_sampler_descriptor_lod_clamps(descriptor, 2.0f, 1.0f));
  CHECK(!flight_set_wgpu_sampler_descriptor_max_anisotropy(descriptor, 17));
  /* Anisotropy needs every filter linear. */
  CHECK(flight_set_wgpu_sampler_descriptor_max_anisotropy(descriptor, 4));
  CHECK(flight_create_wgpu_sampler(state, descriptor) == NULL);
  CHECK(flight_set_wgpu_sampler_descriptor_max_anisotropy(descriptor, 1));

  void *bitmap = composite_texture_with(state, target, texture, descriptor, SAMPLE_TWICE_WGSL, NULL);
  flight_free_wgpu_sampler_descriptor(descriptor);
  CHECK(bitmap != NULL);
  CHECK(near_rgba(flight_get_bitmap_pixel(bitmap, 4, 4), UINT32_C(0xff0000ff)));
  CHECK(near_rgba(flight_get_bitmap_pixel(bitmap, 20, 20), UINT32_C(0x00ff00ff)));
  flight_free_bitmap_ref(bitmap);
  flight_free_wgpu_texture_handle(texture);
  return 0;
}

/* An 8x8 rgba8unorm texture with `levels` mip levels, or NULL. */
static void *rgba_texture(void *state, uint32_t levels) {
  void *descriptor = flight_create_wgpu_texture_descriptor(8, 8);
  if (descriptor == NULL || !flight_set_wgpu_texture_descriptor_format(descriptor, 0) ||
      !flight_set_wgpu_texture_descriptor_mip_level_count(descriptor, levels)) {
    flight_free_wgpu_texture_descriptor(descriptor);
    return NULL;
  }
  void *texture = flight_create_wgpu_texture(state, descriptor);
  flight_free_wgpu_texture_descriptor(descriptor);
  return texture;
}

/* Read-back and copies. A 3x2 region written at (5, 6) reads back byte for byte as tightly packed
 * rows; copied to (1, 1) of another texture's level 1, it reads back the same there; and a caller
 * target cleared to #336699 reads back its clear. Reads and copies outside a level, from a depth
 * attachment, onto an overlapping region, into a short buffer, or while a render pass is open are
 * refused. */
static int verify_read_copy(void *state, void *target) {
  uint8_t region[24];
  for (int index = 0; index < 24; index++) {
    region[index] = (uint8_t)(index * 10 + 1);
  }
  void *source = rgba_texture(state, 1);
  void *destination = rgba_texture(state, 2);
  CHECK(source != NULL && destination != NULL);
  CHECK(flight_write_wgpu_texture(state, source, 0, 5, 6, 0, 3, 2, 1, region, sizeof region, 12, 2));
  uint8_t out[24] = {0};
  CHECK(flight_read_wgpu_texture(state, source, 0, 5, 6, 0, 3, 2, 1, out, sizeof out));
  CHECK(memcmp(out, region, sizeof region) == 0);
  CHECK(flight_copy_wgpu_texture_to_texture(state, source, 0, 5, 6, 0, destination, 1, 1, 1, 0, 3, 2, 1));
  memset(out, 0, sizeof out);
  CHECK(flight_read_wgpu_texture(state, destination, 1, 1, 1, 0, 3, 2, 1, out, sizeof out));
  CHECK(memcmp(out, region, sizeof region) == 0);

  CHECK(!flight_read_wgpu_texture(state, source, 0, 6, 6, 0, 3, 2, 1, out, sizeof out));
  CHECK(!flight_read_wgpu_texture(state, source, 0, 5, 6, 0, 3, 2, 1, out, sizeof out - 1));
  CHECK(!flight_copy_wgpu_texture_to_texture(state, destination, 1, 0, 0, 0, destination, 1, 1, 1, 0, 3, 2, 1));
  CHECK(!flight_copy_wgpu_texture_to_texture(state, source, 0, 0, 0, 0, destination, 1, 2, 0, 0, 3, 2, 1));
  void *depth = flight_create_wgpu_attachment_texture(state, 8, 8, 62, 1);
  CHECK(depth != NULL);
  CHECK(!flight_read_wgpu_texture(state, depth, 0, 0, 0, 0, 1, 1, 1, out, sizeof out));

  void *color = flight_create_wgpu_attachment_texture(state, 8, 8, 0, 1);
  CHECK(color != NULL);
  FlightWgpuCustomRenderTarget *caller = flight_create_wgpu_custom_render_target(state, color, depth, NULL);
  CHECK(caller != NULL);
  void *clear = flight_create_render_target_clear_color(0.2f, 0.4f, 0.6f, 1.0f);
  CHECK(clear != NULL);
  FlightWgpuCustomDrawHandle *draw = flight_begin_wgpu_custom_render_target_draw(state, caller, clear);
  flight_free_render_target_clear(clear);
  CHECK(draw != NULL && flight_end_wgpu_custom_render_target_draw(state, draw));
  flight_free_wgpu_custom_draw(draw);
  uint8_t texel[4] = {0};
  CHECK(flight_read_wgpu_texture(state, color, 0, 7, 7, 0, 1, 1, 1, texel, sizeof texel));
  CHECK(texel[0] == 0x33 && texel[1] == 0x66 && texel[2] == 0x99 && texel[3] == 0xff);

  /* A render pass open on the state holds it: no read until the pass ends. */
  FlightWgpuRenderPassHandle *pass = NULL;
  FlightWgpuCustomDrawHandle *flight = begin_draw(state, target, UINT32_C(0x000000ff), &pass);
  CHECK(flight != NULL);
  CHECK(!flight_read_wgpu_texture(state, source, 0, 5, 6, 0, 3, 2, 1, out, sizeof out));
  void *bitmap = end_draw(state, target, flight, pass);
  CHECK(bitmap != NULL);
  flight_free_bitmap_ref(bitmap);

  flight_free_wgpu_custom_render_target(caller);
  flight_free_wgpu_texture_handle(color);
  flight_free_wgpu_texture_handle(depth);
  flight_free_wgpu_texture_handle(destination);
  flight_free_wgpu_texture_handle(source);
  return 0;
}

/* explain_wgpu_texture's status and missing family for a width x width 2D texture in format. */
static bool explain_texture(void *state, uint32_t width, int32_t format, uint32_t *status, uint32_t *missing) {
  void *descriptor = flight_create_wgpu_texture_descriptor(width, width);
  if (descriptor == NULL || !flight_set_wgpu_texture_descriptor_format(descriptor, format)) {
    flight_free_wgpu_texture_descriptor(descriptor);
    return false;
  }
  void *explanation = flight_explain_wgpu_texture(state, descriptor);
  flight_free_wgpu_texture_descriptor(descriptor);
  if (explanation == NULL) {
    return false;
  }
  *status = flight_get_wgpu_custom_texture_explanation_status(explanation);
  *missing = flight_get_wgpu_custom_texture_explanation_missing_compression(explanation);
  flight_free_wgpu_custom_texture_explanation(explanation);
  return true;
}

/* Block-compressed textures. Status codes: 0 creatable, 5 unaligned compressed extent, 6 missing
 * compression, 7 attachment-only format; family codes 0 none, 1 BC. A depth format is
 * attachment-only and a 6x6 BC1 texture is not whole blocks. On a device with BC, an 8x8 BC1 texture
 * of four solid blocks (red top-left, blue elsewhere) written in whole blocks samples onto the
 * frame block for block; without BC the explain names BC as missing. */
static int verify_compressed(void *state, void *target) {
  uint32_t status = 99;
  uint32_t missing = 99;
  CHECK(explain_texture(state, 8, 62, &status, &missing) && status == 7 && missing == 0);
  CHECK(explain_texture(state, 6, 8, &status, &missing) && status == 5);
  CHECK(explain_texture(state, 8, 8, &status, &missing));
  if (status == 6) {
    CHECK(missing == 1);
    return 0;
  }
  CHECK(status == 0 && missing == 0);
  void *descriptor = flight_create_wgpu_texture_descriptor(8, 8);
  CHECK(descriptor != NULL && flight_set_wgpu_texture_descriptor_format(descriptor, 8) &&
        flight_set_wgpu_texture_descriptor_mip_level_count(descriptor, 1));
  void *texture = flight_create_wgpu_texture(state, descriptor);
  flight_free_wgpu_texture_descriptor(descriptor);
  CHECK(texture != NULL);
  /* BC1 blocks: two RGB565 endpoints then 2-bit indices; index 0 everywhere takes endpoint 0. */
  static const uint8_t RED[8] = {0x00, 0xf8, 0x00, 0xf8, 0, 0, 0, 0};
  static const uint8_t BLUE[8] = {0x1f, 0x00, 0x1f, 0x00, 0, 0, 0, 0};
  uint8_t blocks[32];
  memcpy(blocks, RED, 8);
  memcpy(blocks + 8, BLUE, 8);
  memcpy(blocks + 16, BLUE, 8);
  memcpy(blocks + 24, BLUE, 8);
  /* Off a block boundary, or too few block rows, is refused. */
  CHECK(!flight_write_wgpu_texture(state, texture, 0, 2, 0, 0, 4, 4, 1, blocks, sizeof blocks, 8, 1));
  CHECK(!flight_write_wgpu_texture(state, texture, 0, 0, 0, 0, 8, 8, 1, blocks, sizeof blocks, 16, 1));
  CHECK(flight_write_wgpu_texture(state, texture, 0, 0, 0, 0, 8, 8, 1, blocks, sizeof blocks, 16, 2));

  void *bitmap = composite_texture(state, target, texture, NULL);
  CHECK(bitmap != NULL);
  CHECK(near_rgba(flight_get_bitmap_pixel(bitmap, 8, 8), UINT32_C(0xff0000ff)));
  CHECK(near_rgba(flight_get_bitmap_pixel(bitmap, 24, 8), UINT32_C(0x0000ffff)));
  CHECK(near_rgba(flight_get_bitmap_pixel(bitmap, 24, 24), UINT32_C(0x0000ffff)));
  flight_free_bitmap_ref(bitmap);
  flight_free_wgpu_texture_handle(texture);

  /* Levels 2 and 3 of an 8x8 BC1 texture are 2x2 and 1x1 texels in one physical block each: a region
   * reaching the level's edge is written and copied as that whole block. */
  void *levels[2];
  for (int i = 0; i < 2; i++) {
    void *mipped = flight_create_wgpu_texture_descriptor(8, 8);
    CHECK(mipped != NULL && flight_set_wgpu_texture_descriptor_format(mipped, 8) &&
          flight_set_wgpu_texture_descriptor_mip_level_count(mipped, 4));
    levels[i] = flight_create_wgpu_texture(state, mipped);
    flight_free_wgpu_texture_descriptor(mipped);
    CHECK(levels[i] != NULL);
  }
  CHECK(flight_write_wgpu_texture(state, levels[0], 2, 0, 0, 0, 2, 2, 1, blocks, 8, 8, 1));
  CHECK(flight_write_wgpu_texture(state, levels[0], 3, 0, 0, 0, 1, 1, 1, blocks + 8, 8, 8, 1));
  CHECK(!flight_write_wgpu_texture(state, levels[0], 1, 0, 0, 0, 2, 2, 1, blocks, 8, 8, 1));
  CHECK(flight_copy_wgpu_texture_to_texture(state, levels[0], 2, 0, 0, 0, levels[1], 2, 0, 0, 0, 2, 2, 1));
  CHECK(flight_copy_wgpu_texture_to_texture(state, levels[0], 3, 0, 0, 0, levels[1], 3, 0, 0, 0, 1, 1, 1));
  flight_free_wgpu_texture_handle(levels[0]);
  flight_free_wgpu_texture_handle(levels[1]);
  return 0;
}

/* Each draw reads its quad's left edge and color from the uniform at its dynamic offset. */
static const char BATCH_WGSL[] =
    "struct U { left : f32, color : vec4f };\n"
    "@group(0) @binding(0) var<uniform> u : U;\n"
    "@vertex fn vs(@builtin(vertex_index) i : u32) -> @builtin(position) vec4f {\n"
    "  let x = select(u.left, u.left + 0.5, i == 1u || i == 2u || i == 4u);\n"
    "  let y = select(1.0, -1.0, i == 2u || i == 4u || i == 5u);\n"
    "  return vec4f(x, y, 0.5, 1.0);\n"
    "}\n"
    "@fragment fn fs() -> @location(0) vec4f { return u.color; }\n";

/* Batched draws on a 16x4 caller target. A uniform buffer holds three slots 256 bytes apart (left
 * edge -1, -0.5, 0; red, green, blue). One non-indexed batch draws two quads at offsets 0 and 256 and
 * one indexed batch the third at 512, so the first three quarters read red, green and blue and the
 * last keeps the clear. A wrong offset count, a misaligned offset, an overrunning range or a NULL
 * array with a non-zero count refuses the whole batch. */
static int verify_batch(void *state) {
  const uint32_t width = 16;
  void *color = flight_create_wgpu_attachment_texture(state, width, 4, 0, 1);
  void *depth = flight_create_wgpu_attachment_texture(state, width, 4, 62, 1);
  CHECK(color != NULL && depth != NULL);
  FlightWgpuCustomRenderTarget *caller = flight_create_wgpu_custom_render_target(state, color, depth, NULL);
  CHECK(caller != NULL);
  FlightWgpuBuffer *uniform = flight_create_wgpu_buffer(state, 768, 4);
  FlightWgpuBuffer *indices = flight_create_wgpu_buffer(state, 24, 2);
  CHECK(uniform != NULL && indices != NULL);
  static const float SLOTS[3][8] = {
      {-1.0f, 0, 0, 0, 1, 0, 0, 1}, {-0.5f, 0, 0, 0, 0, 1, 0, 1}, {0.0f, 0, 0, 0, 0, 0, 1, 1}};
  for (int slot = 0; slot < 3; slot++) {
    CHECK(flight_write_wgpu_buffer(state, uniform, (uint64_t)slot * 256, (void *)SLOTS[slot], sizeof SLOTS[slot]));
  }
  static const uint32_t INDICES[6] = {0, 1, 2, 3, 4, 5};
  CHECK(flight_write_wgpu_buffer(state, indices, 0, (void *)INDICES, sizeof INDICES));

  FlightWgpuBindGroupLayoutDescriptor *layout_descriptor = flight_create_wgpu_bind_group_layout_descriptor();
  CHECK(layout_descriptor != NULL && flight_append_wgpu_bind_group_layout_buffer(layout_descriptor, 0, 1 | 2, false, true));
  FlightWgpuBindGroupLayout *layout = flight_create_wgpu_bind_group_layout(state, layout_descriptor);
  flight_free_wgpu_bind_group_layout_descriptor(layout_descriptor);
  CHECK(layout != NULL);
  FlightWgpuBindGroupDescriptor *group_descriptor = flight_create_wgpu_bind_group_descriptor(layout);
  CHECK(group_descriptor != NULL && flight_append_wgpu_bind_group_buffer(group_descriptor, 0, uniform, 0, 32));
  FlightWgpuBindGroup *group = flight_create_wgpu_bind_group(state, group_descriptor);
  flight_free_wgpu_bind_group_descriptor(group_descriptor);
  CHECK(group != NULL);
  FlightWgpuShaderModule *module = flight_create_wgpu_shader_module(state, BATCH_WGSL);
  CHECK(module != NULL);
  FlightWgpuRenderPipelineDescriptor *descriptor = flight_create_wgpu_render_pipeline_descriptor(module, "vs", "fs");
  CHECK(descriptor != NULL && flight_append_wgpu_render_pipeline_bind_group_layout(descriptor, layout));

  void *clear = flight_create_render_target_clear_color(0.0f, 0.0f, 0.0f, 1.0f);
  CHECK(clear != NULL);
  FlightWgpuCustomDrawHandle *draw = flight_begin_wgpu_custom_render_target_draw(state, caller, clear);
  flight_free_render_target_clear(clear);
  CHECK(draw != NULL);
  FlightWgpuRenderPipeline *pipeline = flight_create_wgpu_custom_draw_render_pipeline(draw, descriptor);
  flight_free_wgpu_render_pipeline_descriptor(descriptor);
  CHECK(pipeline != NULL && flight_set_wgpu_custom_draw_pipeline(draw, pipeline));
  uint32_t first_offset = 0;
  CHECK(flight_set_wgpu_custom_draw_bind_group(draw, 0, group, &first_offset, 1));
  CHECK(flight_set_wgpu_custom_draw_index_buffer(draw, indices, 1, 0));

  uint32_t ranges[8] = {6, 1, 0, 0, 6, 1, 0, 0};
  uint32_t offsets[2] = {0, 256};
  CHECK(!flight_draw_wgpu_custom_batch(draw, ranges, 2, offsets, 1));
  uint32_t misaligned[2] = {0, 4};
  CHECK(!flight_draw_wgpu_custom_batch(draw, ranges, 2, misaligned, 2));
  uint32_t overrun[5] = {7, 1, 0, 0, 0};
  CHECK(!flight_draw_wgpu_custom_indexed_batch(draw, overrun, 1, NULL, 0));
  CHECK(!flight_draw_wgpu_custom_batch(draw, NULL, 2, NULL, 0));
  CHECK(flight_draw_wgpu_custom_batch(draw, NULL, 0, NULL, 0));
  CHECK(flight_draw_wgpu_custom_batch(draw, ranges, 2, offsets, 2));
  uint32_t indexed[5] = {6, 1, 0, 0, 0};
  uint32_t third = 512;
  CHECK(flight_draw_wgpu_custom_indexed_batch(draw, indexed, 1, &third, 1));
  CHECK(flight_end_wgpu_custom_render_target_draw(state, draw));
  flight_free_wgpu_custom_draw(draw);

  uint8_t row[64] = {0};
  CHECK(flight_read_wgpu_texture(state, color, 0, 0, 0, 0, width, 1, 1, row, sizeof row));
  static const uint8_t EXPECTED[4][4] = {{255, 0, 0, 255}, {0, 255, 0, 255}, {0, 0, 255, 255}, {0, 0, 0, 255}};
  for (int quarter = 0; quarter < 4; quarter++) {
    const uint8_t *pixel = row + (quarter * 4 + 2) * 4;
    if (memcmp(pixel, EXPECTED[quarter], 4) != 0) {
      fprintf(stderr, "quarter %d: %u %u %u %u\n", quarter, pixel[0], pixel[1], pixel[2], pixel[3]);
      return 1;
    }
  }

  flight_free_wgpu_render_pipeline(pipeline);
  flight_free_wgpu_shader_module(module);
  flight_free_wgpu_bind_group(group);
  flight_free_wgpu_bind_group_layout(layout);
  flight_free_wgpu_buffer(indices);
  flight_free_wgpu_buffer(uniform);
  flight_free_wgpu_custom_render_target(caller);
  flight_free_wgpu_texture_handle(depth);
  flight_free_wgpu_texture_handle(color);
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
  if (!failed) {
    failed = verify_caller_target(state, target);
  }
  if (!failed) {
    failed = verify_stencil(state, target);
  }
  if (!failed) {
    failed = verify_sampler(state, target);
  }
  if (!failed) {
    failed = verify_read_copy(state, target);
  }
  if (!failed) {
    failed = verify_compressed(state, target);
  }
  if (!failed) {
    failed = verify_batch(state);
  }

  flight_destroy_headless_host(host);
  flight_free_wgpu_render_state(state);
  if (failed) {
    return failed;
  }
  printf("flight-ffi WGPU custom draw state: ok\n");
  return 0;
}
