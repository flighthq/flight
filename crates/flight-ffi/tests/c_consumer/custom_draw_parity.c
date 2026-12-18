/* One caller drawing, from strict C, on GL and on wgpu: the same scene, built once per backend from
 * the same numbers, read back top-down to the file named by argv[1] so the test can compare the two.
 *
 * Compiled with FLIGHT_PARITY_GL against a library with the SDL GL host it draws through the GL caller
 * objects; without it, against a library with the headless host, it draws through the wgpu ones. Either way, inside one Flight pass cleared white:
 *
 * - Flight draws a blue rectangle at (2, 2) sized 24x20 before the caller draw.
 * - The caller draws an indexed quad over pixels x 12..35, y 8..27 with its own vertex, index and
 *   uniform buffers, a 2x1 texture with a view and a nearest sampler, and its own shader. The left
 *   texel is red and the right white, both multiplied by a uniform tint of (1, 1, 0, 1): red on the
 *   left half, yellow on the right. A scissor of x 0..31 clips the quad's last four columns.
 * - Flight draws a green rectangle at (30, 2) sized 16x10 after the caller draw ends, which lands
 *   whole only if Flight restored its own scissor and pipeline state.
 *
 * Each program checks its own frame at known pixels; the test then compares the two frames. */

#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "flight_ffi.h"

#define WIDTH 48
#define HEIGHT 32

#define CHECK(condition)                                                                          \
  do {                                                                                            \
    if (!(condition)) {                                                                           \
      fprintf(stderr, "check failed at line %d: %s\n", __LINE__, #condition);                    \
      return 1;                                                                                   \
    }                                                                                             \
  } while (0)

static const char BEFORE_SVG[] =
    "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"48\" height=\"32\">"
    "<rect x=\"2\" y=\"2\" width=\"24\" height=\"20\" fill=\"#0000ff\"/>"
    "</svg>";

static const char AFTER_SVG[] =
    "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"48\" height=\"32\">"
    "<rect x=\"30\" y=\"2\" width=\"16\" height=\"10\" fill=\"#00ff00\"/>"
    "</svg>";

/* The quad in clip space, pixels x 12..36 and y 8..28 of the 48x32 target, with u across the two
 * texels and v at the texel row's centre. */
static const float VERTICES[] = {-0.5f, 0.5f,   0.0f, 0.5f, 0.5f,  0.5f,   1.0f, 0.5f,
                                 0.5f,  -0.75f, 1.0f, 0.5f, -0.5f, -0.75f, 0.0f, 0.5f};
static const uint16_t INDICES[] = {0, 1, 2, 0, 2, 3};
static const float TINT[] = {1.0f, 1.0f, 0.0f, 1.0f};
static const unsigned char TEXELS[] = {255, 0, 0, 255, 255, 255, 255, 255};
static const uint32_t SCISSOR[4] = {0, 0, 32, 32};

/* Expected top-down pixels, as 0xRRGGBB. */
static const struct {
  int x, y;
  uint32_t rgb;
} KNOWN[] = {
    {5, 5, 0x0000ff},   /* Flight before, beside the quad */
    {14, 5, 0x0000ff},  /* Flight before, above the quad */
    {16, 12, 0xff0000}, /* caller red over Flight before */
    {16, 26, 0xff0000}, /* caller red over the clear */
    {28, 20, 0xffff00}, /* caller yellow */
    {34, 20, 0xffffff}, /* scissored off the quad */
    {31, 10, 0x00ff00}, /* Flight after over caller yellow */
    {40, 6, 0x00ff00},  /* Flight after beyond the caller scissor */
    {31, 14, 0xffff00}, /* caller yellow below Flight after */
    {5, 28, 0xffffff},  /* the clear */
};

static unsigned char frame[WIDTH * HEIGHT * 4];

static int check_known_pixels(void) {
  int failures = 0;
  for (size_t i = 0; i < sizeof KNOWN / sizeof KNOWN[0]; i++) {
    const unsigned char *pixel = frame + ((size_t)KNOWN[i].y * WIDTH + (size_t)KNOWN[i].x) * 4;
    uint32_t rgb = ((uint32_t)pixel[0] << 16) | ((uint32_t)pixel[1] << 8) | pixel[2];
    if (rgb != KNOWN[i].rgb) {
      fprintf(stderr, "pixel %d,%d is %06x, expected %06x\n", KNOWN[i].x, KNOWN[i].y, rgb,
              KNOWN[i].rgb);
      failures++;
    }
  }
  return failures;
}

static int write_frame(const char *path) {
  FILE *file = fopen(path, "wb");
  CHECK(file != NULL);
  CHECK(fwrite(frame, 1, sizeof frame, file) == sizeof frame);
  CHECK(fclose(file) == 0);
  return 0;
}

#ifdef FLIGHT_PARITY_GL

enum {
  STEP_VERTEX = 0,
  FORMAT_FLOAT32X2 = 1,
  INDEX_UINT16 = 0,
  DIMENSION_2D = 0,
  FORMAT_RGBA8UNORM = 0,
  FILTER_NEAREST = 0,
  ADDRESS_CLAMP = 0,
  USAGE_VERTEX = 1,
  USAGE_INDEX = 2,
  USAGE_UNIFORM = 4,
  TINT_BINDING = 0,
  IMAGE_UNIT = 0,
};

static const char VERTEX_SOURCE[] =
    "#version 300 es\n"
    "layout(location = 0) in vec2 a_position;\n"
    "layout(location = 1) in vec2 a_uv;\n"
    "out vec2 v_uv;\n"
    "void main() { v_uv = a_uv; gl_Position = vec4(a_position, 0.0, 1.0); }\n";

static const char FRAGMENT_SOURCE[] =
    "#version 300 es\n"
    "precision mediump float;\n"
    "uniform sampler2D u_image;\n"
    "layout(std140) uniform Tint { vec4 u_tint; };\n"
    "in vec2 v_uv;\n"
    "out vec4 o_color;\n"
    "void main() { o_color = texture(u_image, v_uv) * u_tint; }\n";

static int draw_scene(const char *path) {
  void *options = flight_create_sdl_host_options("flight-ffi custom draw parity", WIDTH, HEIGHT,
                                                 true);
  CHECK(options != NULL);
  FlightSdlGlHost *host = flight_create_sdl_host(options);
  flight_free_sdl_host_options(options);
  if (host == NULL) {
    char *reason = flight_explain_sdl_host_failure();
    printf("flight-ffi custom draw parity: skipped (%s)\n", reason == NULL ? "no reason" : reason);
    flight_free_string(reason);
    return 0;
  }
  CHECK(flight_make_sdl_host_gl_context_current(host));
  void *state_options = flight_gl_scene2d_render_preset();
  void *state = flight_create_gl_render_state(host, state_options);
  flight_free_gl_render_state_options(state_options);
  CHECK(state != NULL);
  flight_register_gl_standard_material(state);

  void *program = flight_create_gl_custom_shader_program(state, VERTEX_SOURCE, FRAGMENT_SOURCE);
  CHECK(program != NULL);
  void *descriptor = flight_create_gl_custom_render_pipeline_descriptor(program);
  CHECK(descriptor != NULL);
  CHECK(flight_append_gl_custom_render_pipeline_vertex_buffer(descriptor, 16, STEP_VERTEX));
  CHECK(flight_append_gl_custom_render_pipeline_vertex_attribute(descriptor, FORMAT_FLOAT32X2, 0,
                                                                 0));
  CHECK(flight_append_gl_custom_render_pipeline_vertex_attribute(descriptor, FORMAT_FLOAT32X2, 8,
                                                                 1));
  CHECK(flight_append_gl_custom_render_pipeline_uniform_block(descriptor, "Tint", TINT_BINDING));
  CHECK(flight_append_gl_custom_render_pipeline_texture_unit(descriptor, "u_image", IMAGE_UNIT));
  void *pipeline = flight_create_gl_custom_render_pipeline(state, descriptor);
  flight_free_gl_custom_render_pipeline_descriptor(descriptor);
  flight_free_gl_custom_shader_program(program);
  CHECK(pipeline != NULL);

  void *vertex_buffer = flight_create_gl_custom_buffer(state, sizeof VERTICES, USAGE_VERTEX);
  void *index_buffer = flight_create_gl_custom_buffer(state, sizeof INDICES, USAGE_INDEX);
  void *uniform_buffer = flight_create_gl_custom_buffer(state, 256, USAGE_UNIFORM);
  CHECK(vertex_buffer != NULL && index_buffer != NULL && uniform_buffer != NULL);
  CHECK(flight_write_gl_custom_buffer(state, vertex_buffer, 0, (void *)VERTICES, sizeof VERTICES));
  CHECK(flight_write_gl_custom_buffer(state, index_buffer, 0, (void *)INDICES, sizeof INDICES));
  CHECK(flight_write_gl_custom_buffer(state, uniform_buffer, 0, (void *)TINT, sizeof TINT));
  void *texture_descriptor =
      flight_create_gl_custom_texture_descriptor(DIMENSION_2D, FORMAT_RGBA8UNORM, 2, 1, 1, 1);
  CHECK(texture_descriptor != NULL);
  void *texture = flight_create_gl_custom_texture(state, texture_descriptor);
  flight_free_gl_custom_texture_descriptor(texture_descriptor);
  CHECK(texture != NULL);
  const uint32_t origin[3] = {0, 0, 0};
  const uint32_t extent[3] = {2, 1, 1};
  CHECK(flight_write_gl_custom_texture(state, texture, 0, (void *)origin, (void *)extent,
                                       (void *)TEXELS, sizeof TEXELS));
  void *view = flight_create_gl_custom_texture_view(texture, 0, 1);
  void *sampler_descriptor = flight_create_gl_custom_sampler_descriptor(FILTER_NEAREST, ADDRESS_CLAMP);
  void *sampler = flight_create_gl_custom_sampler(state, sampler_descriptor);
  flight_free_gl_custom_sampler_descriptor(sampler_descriptor);
  CHECK(view != NULL && sampler != NULL);

  FlightNode *before = flight_create_scene2d_from_svg_document(BEFORE_SVG, NULL, NULL);
  FlightNode *after = flight_create_scene2d_from_svg_document(AFTER_SVG, NULL, NULL);
  void *before_proxies = flight_create_gl_scene_2d_render_proxies(host);
  void *after_proxies = flight_create_gl_scene_2d_render_proxies(host);
  void *target = flight_create_gl_screen_render_target(host, WIDTH, HEIGHT);
  void *white = flight_create_render_target_clear_color(1.0f, 1.0f, 1.0f, 1.0f);
  CHECK(before != NULL && after != NULL && before_proxies != NULL && after_proxies != NULL &&
        target != NULL && white != NULL);
  CHECK(flight_prepare_gl_scene_2d_render(state, before_proxies, before));
  CHECK(flight_prepare_gl_scene_2d_render(state, after_proxies, after));
  void *pass = flight_begin_gl_render_pass(state, target, white);
  flight_free_render_target_clear(white);
  CHECK(pass != NULL);
  flight_render_gl_scene2d(state, before_proxies, pass, before, NULL);

  void *draw = flight_begin_gl_custom_draw(state);
  CHECK(draw != NULL);
  CHECK(flight_set_gl_custom_draw_pipeline(draw, pipeline));
  CHECK(flight_set_gl_custom_draw_vertex_buffer(draw, 0, vertex_buffer, 0));
  CHECK(flight_set_gl_custom_draw_index_buffer(draw, index_buffer, INDEX_UINT16, 0));
  CHECK(flight_set_gl_custom_draw_uniform_buffer(draw, TINT_BINDING, uniform_buffer, 0, 16));
  CHECK(flight_set_gl_custom_draw_texture(draw, IMAGE_UNIT, view, sampler));
  CHECK(flight_set_gl_custom_draw_scissor_rect(draw, SCISSOR[0], SCISSOR[1], SCISSOR[2],
                                               SCISSOR[3]));
  CHECK(flight_draw_gl_custom_indexed(draw, 6, 1, 0, 0, 0));
  CHECK(flight_end_gl_custom_draw(draw));
  flight_free_gl_custom_draw(draw);

  flight_render_gl_scene2d(state, after_proxies, pass, after, NULL);
  CHECK(flight_end_gl_render_pass(state, pass));
  flight_free_gl_render_pass(pass);

  /* GL reads bottom-up; the file is top-down. */
  unsigned char bottom_up[WIDTH * HEIGHT * 4];
  CHECK(flight_read_sdl_host_gl_pixels(host, 0, 0, WIDTH, HEIGHT, bottom_up, sizeof bottom_up));
  for (int y = 0; y < HEIGHT; y++) {
    memcpy(frame + (size_t)y * WIDTH * 4, bottom_up + (size_t)(HEIGHT - 1 - y) * WIDTH * 4,
           WIDTH * 4);
  }
  CHECK(write_frame(path) == 0);
  CHECK(check_known_pixels() == 0);

  flight_free_gl_scene_2d_render_proxies(after_proxies);
  flight_free_gl_scene_2d_render_proxies(before_proxies);
  flight_free_node(after);
  flight_free_node(before);
  flight_free_gl_custom_sampler(sampler);
  flight_free_gl_custom_texture_view(view);
  flight_free_gl_custom_texture(texture);
  flight_free_gl_custom_buffer(uniform_buffer);
  flight_free_gl_custom_buffer(index_buffer);
  flight_free_gl_custom_buffer(vertex_buffer);
  flight_free_gl_custom_render_pipeline(pipeline);
  flight_free_gl_screen_render_target(target);
  flight_free_gl_render_state(state);
  flight_destroy_sdl_host(host);
  printf("flight-ffi custom draw parity: ok\n");
  return 0;
}

#else

/* The shared wgpu caller codes: visibility 2 fragment, view dimension 0 D2, filter 0 nearest,
 * address 0 clamp, vertex format 1 Float32x2, step 0 vertex, index format 0 Uint16, texture
 * format 0 Rgba8Unorm. */
enum {
  VISIBILITY_FRAGMENT = 2,
  VIEW_D2 = 0,
  FILTER_NEAREST = 0,
  ADDRESS_CLAMP = 0,
  FORMAT_FLOAT32X2 = 1,
  STEP_VERTEX = 0,
  INDEX_UINT16 = 0,
  FORMAT_RGBA8UNORM = 0,
  USAGE_VERTEX = 1,
  USAGE_INDEX = 2,
  USAGE_UNIFORM = 4,
};

static const char SHADER_SOURCE[] =
    "struct Tint { color: vec4<f32> };\n"
    "@group(0) @binding(0) var<uniform> tint: Tint;\n"
    "@group(0) @binding(1) var image: texture_2d<f32>;\n"
    "@group(0) @binding(2) var image_sampler: sampler;\n"
    "struct Varyings { @builtin(position) position: vec4<f32>, @location(0) uv: vec2<f32> };\n"
    "@vertex fn vs(@location(0) position: vec2<f32>, @location(1) uv: vec2<f32>) -> Varyings {\n"
    "  var out: Varyings;\n"
    "  out.position = vec4<f32>(position, 0.0, 1.0);\n"
    "  out.uv = uv;\n"
    "  return out;\n"
    "}\n"
    "@fragment fn fs(in: Varyings) -> @location(0) vec4<f32> {\n"
    "  return textureSample(image, image_sampler, in.uv) * tint.color;\n"
    "}\n";

static int draw_scene(const char *path) {
  FlightHeadlessHost *host = flight_create_headless_host(NULL);
  if (host == NULL) {
    printf("flight-ffi custom draw parity: skipped (no adapter)\n");
    return 0;
  }
  void *device = flight_get_headless_host_wgpu_device(host);
  void *target = flight_create_headless_host_render_target(host, WIDTH, HEIGHT);
  CHECK(device != NULL && target != NULL);
  void *state_options = flight_create_wgpu_render_state_options();
  CHECK(state_options != NULL);
  CHECK(flight_set_wgpu_render_state_options_format(state_options, 0));
  void *state = flight_create_wgpu_render_state(device, state_options);
  flight_free_wgpu_render_state_options(state_options);
  CHECK(state != NULL);
  flight_register_wgpu_standard_material(state);
  flight_register_wgpu_scene2d_render_preset(state);

  FlightWgpuShaderModule *module = flight_create_wgpu_shader_module(state, SHADER_SOURCE);
  CHECK(module != NULL);
  FlightWgpuBuffer *vertex_buffer = flight_create_wgpu_buffer(state, sizeof VERTICES, USAGE_VERTEX);
  FlightWgpuBuffer *index_buffer = flight_create_wgpu_buffer(state, sizeof INDICES, USAGE_INDEX);
  FlightWgpuBuffer *uniform_buffer = flight_create_wgpu_buffer(state, 256, USAGE_UNIFORM);
  CHECK(vertex_buffer != NULL && index_buffer != NULL && uniform_buffer != NULL);
  CHECK(flight_write_wgpu_buffer(state, vertex_buffer, 0, (uint8_t *)VERTICES, sizeof VERTICES));
  CHECK(flight_write_wgpu_buffer(state, index_buffer, 0, (uint8_t *)INDICES, sizeof INDICES));
  CHECK(flight_write_wgpu_buffer(state, uniform_buffer, 0, (uint8_t *)TINT, sizeof TINT));

  void *texture_descriptor = flight_create_wgpu_texture_descriptor(2, 1);
  CHECK(texture_descriptor != NULL);
  CHECK(flight_set_wgpu_texture_descriptor_format(texture_descriptor, FORMAT_RGBA8UNORM));
  void *texture = flight_create_wgpu_texture(state, texture_descriptor);
  flight_free_wgpu_texture_descriptor(texture_descriptor);
  CHECK(texture != NULL);
  CHECK(flight_write_wgpu_texture(state, texture, 0, 0, 0, 0, 2, 1, 1, (void *)TEXELS,
                                  sizeof TEXELS, 8, 1));
  FlightWgpuTextureView *view = flight_create_wgpu_texture_view(state, texture, VIEW_D2, 0, 0, 0, 0);
  FlightWgpuSamplerDescriptor *sampler_descriptor =
      flight_create_wgpu_sampler_descriptor(FILTER_NEAREST, ADDRESS_CLAMP);
  FlightWgpuSampler *sampler = flight_create_wgpu_sampler(state, sampler_descriptor);
  flight_free_wgpu_sampler_descriptor(sampler_descriptor);
  CHECK(view != NULL && sampler != NULL);

  FlightWgpuBindGroupLayoutDescriptor *layout_descriptor =
      flight_create_wgpu_bind_group_layout_descriptor();
  CHECK(layout_descriptor != NULL);
  CHECK(flight_append_wgpu_bind_group_layout_buffer(layout_descriptor, 0, VISIBILITY_FRAGMENT,
                                                    false, false));
  CHECK(flight_append_wgpu_bind_group_layout_texture(layout_descriptor, 1, VISIBILITY_FRAGMENT,
                                                     VIEW_D2));
  CHECK(flight_append_wgpu_bind_group_layout_sampler(layout_descriptor, 2, VISIBILITY_FRAGMENT,
                                                     true));
  FlightWgpuBindGroupLayout *layout = flight_create_wgpu_bind_group_layout(state, layout_descriptor);
  flight_free_wgpu_bind_group_layout_descriptor(layout_descriptor);
  CHECK(layout != NULL);
  FlightWgpuBindGroupDescriptor *group_descriptor = flight_create_wgpu_bind_group_descriptor(layout);
  CHECK(group_descriptor != NULL);
  CHECK(flight_append_wgpu_bind_group_buffer(group_descriptor, 0, uniform_buffer, 0, 16));
  CHECK(flight_append_wgpu_bind_group_texture_view(group_descriptor, 1, view));
  CHECK(flight_append_wgpu_bind_group_sampler(group_descriptor, 2, sampler));
  FlightWgpuBindGroup *group = flight_create_wgpu_bind_group(state, group_descriptor);
  flight_free_wgpu_bind_group_descriptor(group_descriptor);
  CHECK(group != NULL);

  FlightWgpuRenderPipelineDescriptor *pipeline_descriptor =
      flight_create_wgpu_render_pipeline_descriptor(module, "vs", "fs");
  CHECK(pipeline_descriptor != NULL);
  CHECK(flight_append_wgpu_render_pipeline_bind_group_layout(pipeline_descriptor, layout));
  CHECK(flight_append_wgpu_render_pipeline_vertex_buffer(pipeline_descriptor, 16, STEP_VERTEX));
  CHECK(flight_append_wgpu_render_pipeline_vertex_attribute(pipeline_descriptor, FORMAT_FLOAT32X2,
                                                            0, 0));
  CHECK(flight_append_wgpu_render_pipeline_vertex_attribute(pipeline_descriptor, FORMAT_FLOAT32X2,
                                                            8, 1));

  FlightNode *before = flight_create_scene2d_from_svg_document(BEFORE_SVG, NULL, NULL);
  FlightNode *after = flight_create_scene2d_from_svg_document(AFTER_SVG, NULL, NULL);
  void *before_proxies = flight_create_wgpu_scene_2d_render_proxies();
  void *after_proxies = flight_create_wgpu_scene_2d_render_proxies();
  void *white = flight_create_render_target_clear_color(1.0f, 1.0f, 1.0f, 1.0f);
  CHECK(before != NULL && after != NULL && before_proxies != NULL && after_proxies != NULL &&
        white != NULL);
  CHECK(flight_prepare_wgpu_scene_2d_render(state, before_proxies, before));
  CHECK(flight_prepare_wgpu_scene_2d_render(state, after_proxies, after));
  FlightWgpuRenderPassHandle *pass = flight_begin_wgpu_render_pass(state, target, white);
  flight_free_render_target_clear(white);
  CHECK(pass != NULL);
  CHECK(flight_render_wgpu_scene2d(pass, before_proxies, before, NULL));

  FlightWgpuCustomDrawHandle *draw = flight_begin_wgpu_custom_draw(pass);
  CHECK(draw != NULL);
  FlightWgpuRenderPipeline *pipeline =
      flight_create_wgpu_custom_draw_render_pipeline(draw, pipeline_descriptor);
  flight_free_wgpu_render_pipeline_descriptor(pipeline_descriptor);
  CHECK(pipeline != NULL);
  CHECK(flight_set_wgpu_custom_draw_pipeline(draw, pipeline));
  CHECK(flight_set_wgpu_custom_draw_bind_group(draw, 0, group, NULL, 0));
  CHECK(flight_set_wgpu_custom_draw_vertex_buffer(draw, 0, vertex_buffer, 0));
  CHECK(flight_set_wgpu_custom_draw_index_buffer(draw, index_buffer, INDEX_UINT16, 0));
  CHECK(flight_set_wgpu_custom_draw_scissor_rect(draw, SCISSOR[0], SCISSOR[1], SCISSOR[2],
                                                 SCISSOR[3]));
  CHECK(flight_draw_wgpu_custom_indexed(draw, 6, 1, 0, 0, 0));
  CHECK(flight_end_wgpu_custom_draw(draw));
  flight_free_wgpu_custom_draw(draw);

  CHECK(flight_render_wgpu_scene2d(pass, after_proxies, after, NULL));
  CHECK(flight_end_wgpu_render_pass(pass));
  flight_free_wgpu_render_pass_handle(pass);
  flight_submit_wgpu_frame(state);

  void *bitmap = flight_create_bitmap_from_headless_screen_render_target(target, 10000);
  CHECK(bitmap != NULL);
  for (uint32_t y = 0; y < HEIGHT; y++) {
    for (uint32_t x = 0; x < WIDTH; x++) {
      uint32_t rgba = flight_get_bitmap_pixel(bitmap, x, y);
      unsigned char *pixel = frame + ((size_t)y * WIDTH + x) * 4;
      pixel[0] = (unsigned char)(rgba >> 24);
      pixel[1] = (unsigned char)(rgba >> 16);
      pixel[2] = (unsigned char)(rgba >> 8);
      pixel[3] = (unsigned char)rgba;
    }
  }
  flight_free_bitmap_ref(bitmap);
  CHECK(write_frame(path) == 0);
  CHECK(check_known_pixels() == 0);

  flight_free_wgpu_scene_2d_render_proxies(after_proxies);
  flight_free_wgpu_scene_2d_render_proxies(before_proxies);
  flight_free_node(after);
  flight_free_node(before);
  flight_free_wgpu_render_pipeline(pipeline);
  flight_free_wgpu_bind_group(group);
  flight_free_wgpu_bind_group_layout(layout);
  flight_free_wgpu_sampler(sampler);
  flight_free_wgpu_texture_view(view);
  flight_free_wgpu_texture_handle(texture);
  flight_free_wgpu_buffer(uniform_buffer);
  flight_free_wgpu_buffer(index_buffer);
  flight_free_wgpu_buffer(vertex_buffer);
  flight_free_wgpu_shader_module(module);
  flight_free_wgpu_render_state(state);
  flight_destroy_headless_host(host);
  printf("flight-ffi custom draw parity: ok\n");
  return 0;
}

#endif

int main(int argc, char **argv) {
  CHECK(argc == 2);
  return draw_scene(argv[1]);
}
