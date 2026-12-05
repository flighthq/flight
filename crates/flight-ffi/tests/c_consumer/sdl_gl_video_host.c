/* Strict-C end-to-end proof for the bounded native GL Y4M video host. One retained source renders
 * two distinct decoded frames through SDL/Mesa GL. Resource release then invalidates the session
 * while the texture still retains its host image; a forced later revision safely refuses upload,
 * and owner destruction leaves its capability loan inert. */

#define _POSIX_C_SOURCE 200809L

#include <pthread.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

#include "flight_ffi.h"

#define WIDTH 2
#define HEIGHT 1
#define FRAME_BYTES ((size_t)WIDTH * HEIGHT * 4)
#define TOLERANCE 3

#define CHECK(condition)                                                                          \
  do {                                                                                            \
    if (!(condition)) {                                                                           \
      fprintf(stderr, "check failed at line %d: %s\n", __LINE__, #condition);                    \
      return 1;                                                                                   \
    }                                                                                             \
  } while (0)

typedef struct Completion {
  pthread_mutex_t lock;
  pthread_cond_t settled;
  int calls;
  void *value;
  char *error;
} Completion;

static void init_completion(Completion *completion) {
  pthread_mutex_init(&completion->lock, NULL);
  pthread_cond_init(&completion->settled, NULL);
  completion->calls = 0;
  completion->value = NULL;
  completion->error = NULL;
}

static void destroy_completion(Completion *completion) {
  pthread_cond_destroy(&completion->settled);
  pthread_mutex_destroy(&completion->lock);
}

static void complete_pointer(void *context, void *value, char *error) {
  Completion *completion = context;
  pthread_mutex_lock(&completion->lock);
  completion->calls++;
  completion->value = value;
  completion->error = error;
  pthread_cond_signal(&completion->settled);
  pthread_mutex_unlock(&completion->lock);
}

static bool wait_for_completion(Completion *completion) {
  struct timespec deadline;
  clock_gettime(CLOCK_REALTIME, &deadline);
  deadline.tv_sec += 30;
  pthread_mutex_lock(&completion->lock);
  int status = 0;
  while (completion->calls == 0 && status == 0) {
    status = pthread_cond_timedwait(&completion->settled, &completion->lock, &deadline);
  }
  bool settled = completion->calls == 1;
  pthread_mutex_unlock(&completion->lock);
  return settled;
}

static bool near_channel(unsigned char actual, unsigned char expected) {
  int difference = (int)actual - (int)expected;
  return difference >= -TOLERANCE && difference <= TOLERANCE;
}

static bool pixel_matches(const unsigned char *frame, int x, uint32_t rgba) {
  const unsigned char *pixel = frame + (size_t)x * 4;
  return near_channel(pixel[0], (unsigned char)(rgba >> 24)) &&
         near_channel(pixel[1], (unsigned char)(rgba >> 16)) &&
         near_channel(pixel[2], (unsigned char)(rgba >> 8)) &&
         near_channel(pixel[3], (unsigned char)rgba);
}

static bool draw_frame(FlightSdlGlHost *window, void *state, void *target, void *proxies,
                       const FlightNode *root, unsigned char *frame) {
  void *clear = flight_create_render_target_clear_color(0.0f, 0.0f, 0.0f, 1.0f);
  if (clear == NULL || !flight_clear_gl_render_target(target, clear)) {
    flight_free_render_target_clear(clear);
    return false;
  }
  flight_free_render_target_clear(clear);
  if (!flight_prepare_gl_scene_2d_render(state, proxies, root)) {
    return false;
  }
  void *pass = flight_begin_gl_render_pass(state, target, NULL);
  if (pass == NULL) {
    return false;
  }
  flight_render_gl_scene2d(state, proxies, pass, root, NULL);
  bool ended = flight_end_gl_render_pass(state, pass);
  flight_free_gl_render_pass(pass);
  return ended && flight_read_sdl_host_gl_pixels(window, 0, 0, WIDTH, HEIGHT, frame, FRAME_BYTES);
}

int main(void) {
  /* Two C444 frames at 2 fps: opaque red/green, then opaque blue/white. */
  uint8_t y4m[] = "YUV4MPEG2 W2 H1 F2:1 Ip C444\n"
                  "FRAME\n"
                  "\x51\x91\x5a\x36\xf0\x22"
                  "FRAME\n"
                  "\x29\xeb\xf0\x80\x6e\x80";

  FlightGlVideoHost *owner = flight_create_gl_video_host();
  CHECK(owner != NULL && !flight_is_gl_video_host_destroyed(owner));
  void *video = flight_get_gl_video_host_capability(owner);
  CHECK(video != NULL && flight_can_play_video_type(video, "video/x-yuv4mpeg"));

  void *blob = flight_create_gl_video_blob_from_bytes(owner, "video/x-yuv4mpeg", y4m,
                                                       sizeof(y4m) - 1);
  CHECK(blob != NULL);
  Completion loaded;
  init_completion(&loaded);
  flight_load_video_resource_from_blob(video, blob, NULL, NULL, complete_pointer, &loaded);
  flight_free_gl_video_blob(blob);
  CHECK(wait_for_completion(&loaded));
  CHECK(loaded.error == NULL && loaded.value != NULL);
  void *resource = loaded.value;
  destroy_completion(&loaded);
  CHECK(flight_is_video_resource_ready(video, resource));
  CHECK(flight_get_video_resource_width(video, resource) == 2.0f);
  CHECK(flight_get_video_resource_height(video, resource) == 1.0f);
  char *blob_url = flight_get_video_resource_object_url(resource);
  CHECK(blob_url != NULL && strncmp(blob_url, "blob:flight-gl-video/", 21) == 0);
  flight_free_string(blob_url);

  void *texture_2d = flight_create_video_texture(video, resource, NULL);
  CHECK(texture_2d != NULL);
  void *texture = flight_texture2_d_ref_into_texture_ref(texture_2d);
  CHECK(texture != NULL);
  CHECK(flight_advance_video_texture__texture(video, texture) == 0u);

  FlightNode *root = flight_create_display_object();
  FlightNode *sprite = flight_create_sprite();
  CHECK(root != NULL && sprite != NULL && flight_set_sprite_texture(sprite, texture));
  FlightNode *added = flight_add_node_child(root, sprite);
  CHECK(added != NULL);
  flight_free_node(added);
  flight_free_node(sprite);

  void *options = flight_create_sdl_host_options("flight-ffi GL video", WIDTH, HEIGHT, true);
  CHECK(options != NULL);
  FlightSdlGlHost *window = flight_create_sdl_host(options);
  flight_free_sdl_host_options(options);
  CHECK(window != NULL && flight_make_sdl_host_gl_context_current(window));

  void *state_options = flight_gl_scene2d_render_preset();
  CHECK(state_options != NULL);
  void *state = flight_create_gl_render_state(window, state_options);
  flight_free_gl_render_state_options(state_options);
  void *target = flight_create_gl_screen_render_target(window, WIDTH, HEIGHT);
  void *proxies = flight_create_gl_scene_2d_render_proxies(window);
  CHECK(state != NULL && target != NULL && proxies != NULL);

  unsigned char frame[FRAME_BYTES];
  CHECK(draw_frame(window, state, target, proxies, root, frame));
  CHECK(pixel_matches(frame, 0, UINT32_C(0xff0000ff)));
  CHECK(pixel_matches(frame, 1, UINT32_C(0x00ff01ff)));

  CHECK(flight_set_gl_video_host_current_time(owner, resource, 0.75));
  CHECK(flight_advance_video_texture__texture(video, texture) == 1u);
  CHECK(draw_frame(window, state, target, proxies, root, frame));
  CHECK(pixel_matches(frame, 0, UINT32_C(0x0000ffff)));
  CHECK(pixel_matches(frame, 1, UINT32_C(0xffffffff)));

  /* The texture retains the external source. Releasing its resource clears decoded storage; an
   * advanced revision forces GL to ask again and refuse without reading stale bytes. */
  flight_dispose_video_resource(video, resource);
  flight_dispose_video_resource(video, resource);
  CHECK(!flight_has_video_resource_element(resource));
  CHECK(!flight_is_video_texture_frame_ready__texture(video, texture));
  CHECK(!flight_set_gl_video_host_current_time(owner, resource, 0.0));
  CHECK(flight_advance_video_texture__texture(video, texture) == 2u);
  CHECK(draw_frame(window, state, target, proxies, root, frame));

  flight_destroy_gl_video_host(owner);
  flight_destroy_gl_video_host(owner);
  CHECK(flight_is_gl_video_host_destroyed(owner));
  CHECK(flight_get_gl_video_host_capability(owner) == NULL);
  CHECK(!flight_can_play_video_type(video, "video/x-yuv4mpeg"));
  CHECK(!flight_set_gl_video_host_current_time(owner, resource, 0.0));
  CHECK(draw_frame(window, state, target, proxies, root, frame));

  flight_free_video_resource(resource);
  flight_free_node(root);
  flight_free_texture_ref(texture);
  flight_free_gl_scene_2d_render_proxies(proxies);
  flight_free_gl_screen_render_target(target);
  flight_free_gl_render_state(state);
  flight_destroy_sdl_host(window);
  puts("flight-ffi SDL GL video: ok");
  return 0;
}
