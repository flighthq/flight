/* Strict-C end-to-end proof for the bounded WGPU-only native Y4M video host. A tiny authored
 * two-pixel frame crosses the asynchronous data-URL loader and all six VideoTexture roots. A
 * second owner cannot attach the first owner's element. The concrete Texture2D handle then moves
 * through the explicit generic Texture bridge and renders through headless WGPU. Repeated resource
 * and owner teardown leaves retained handles and stale capability loans inert. A second copy of
 * the frame crosses the portable Blob loader through a host-owned object URL; resource teardown
 * revokes that URL and owner teardown clears another live one. GL textures, audio and streaming
 * codecs intentionally remain outside this provider. */

#define _POSIX_C_SOURCE 200809L

#include <pthread.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <time.h>

#include "flight_ffi.h"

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

int main(void) {
  /* YUV4MPEG2 W2 H1 F1:1 Ip C444, followed by Y={81,145}, U={90,54}, V={240,34}.
   * The bounded decoder produces opaque RGBA red and green pixels. */
  const char *url = "data:video/x-yuv4mpeg;base64,"
                    "WVVWNE1QRUcyIFcyIEgxIEYxOjEgSXAgQzQ0NApGUkFNRQpRkVo28CI=";
  uint8_t blob_bytes[] = "YUV4MPEG2 W2 H1 F1:1 Ip C444\n"
                         "FRAME\n"
                         "\x51\x91\x5a\x36\xf0\x22";

  FlightWgpuVideoHost *owner = flight_create_wgpu_video_host();
  FlightWgpuVideoHost *foreign_owner = flight_create_wgpu_video_host();
  CHECK(owner != NULL && foreign_owner != NULL);
  CHECK(!flight_is_wgpu_video_host_destroyed(owner));
  CHECK(!flight_is_wgpu_video_host_destroyed(foreign_owner));
  void *video = flight_get_wgpu_video_host_capability(owner);
  void *foreign_video = flight_get_wgpu_video_host_capability(foreign_owner);
  CHECK(video != NULL && foreign_video != NULL && video != foreign_video);
  CHECK(flight_get_wgpu_video_host_capability(owner) == video);
  CHECK(flight_can_play_video_type(video, "video/x-yuv4mpeg"));
  CHECK(flight_can_play_video_type(video, "video/mp4"));
  CHECK(!flight_can_play_video_type(video, "video/quicktime"));

  Completion loaded;
  init_completion(&loaded);
  flight_load_video_resource_from_url(video, url, NULL, NULL, complete_pointer, &loaded);
  CHECK(wait_for_completion(&loaded));
  CHECK(loaded.error == NULL && loaded.value != NULL);
  void *url_resource = loaded.value;
  destroy_completion(&loaded);
  CHECK(flight_has_video_resource_element(url_resource));
  CHECK(flight_is_video_resource_ready(video, url_resource));
  CHECK(flight_get_video_resource_width(video, url_resource) == 2.0f);
  CHECK(flight_get_video_resource_height(video, url_resource) == 1.0f);

  /* The Blob handle is ordinary Arc<Blob> ownership. The portable loader synchronously creates a
   * host-owned object URL clone before scheduling its read, so the caller can release its handle
   * immediately while the async operation remains live. */
  void *blob = flight_create_wgpu_video_blob_from_bytes(
      owner, "video/x-yuv4mpeg", blob_bytes, sizeof(blob_bytes) - 1);
  CHECK(blob != NULL);
  Completion blob_loaded;
  init_completion(&blob_loaded);
  flight_load_video_resource_from_blob(video, blob, NULL, NULL, complete_pointer, &blob_loaded);
  flight_free_wgpu_video_blob(blob);
  CHECK(wait_for_completion(&blob_loaded));
  CHECK(blob_loaded.error == NULL && blob_loaded.value != NULL);
  void *resource = blob_loaded.value;
  destroy_completion(&blob_loaded);
  CHECK(flight_has_video_resource_element(resource));
  CHECK(flight_has_video_resource_object_url(resource));
  CHECK(flight_is_video_resource_ready(video, resource));
  CHECK(flight_get_video_resource_width(video, resource) == 2.0f);
  CHECK(flight_get_video_resource_height(video, resource) == 1.0f);
  char *blob_url = flight_get_video_resource_object_url(resource);
  CHECK(blob_url != NULL);
  CHECK(strncmp(blob_url, "blob:flight-wgpu-video/", 23) == 0);

  flight_dispose_video_resource(video, url_resource);
  flight_dispose_video_resource(video, url_resource);
  flight_free_video_resource(url_resource);

  /* A texture starts attached under the owning capability. Replacing its source through another
   * owner's capability must detach it rather than accepting a cross-provider element. */
  void *isolated_2d = flight_create_video_texture(video, resource, NULL);
  CHECK(isolated_2d != NULL);
  flight_set_video_texture_source__texture2_d(foreign_video, isolated_2d, resource);
  void *isolated = flight_texture2_d_ref_into_texture_ref(isolated_2d);
  CHECK(isolated != NULL);
  CHECK(flight_get_video_texture_width__texture(video, isolated) == -1.0f);
  CHECK(flight_get_video_texture_height__texture(video, isolated) == -1.0f);
  CHECK(!flight_is_video_texture_frame_ready__texture(video, isolated));
  flight_free_texture_ref(isolated);

  /* The same-provider path exercises create, set source, dimensions, readiness and advance before
   * moving the concrete 2D texture into the renderer's canonical generic texture carrier. */
  void *render_texture_2d = flight_create_video_texture(video, resource, NULL);
  CHECK(render_texture_2d != NULL);
  flight_set_video_texture_source__texture2_d(video, render_texture_2d, resource);
  void *render_texture = flight_texture2_d_ref_into_texture_ref(render_texture_2d);
  CHECK(render_texture != NULL);
  CHECK(flight_get_video_texture_width__texture(video, render_texture) == 2.0f);
  CHECK(flight_get_video_texture_height__texture(video, render_texture) == 1.0f);
  CHECK(flight_is_video_texture_frame_ready__texture(video, render_texture));
  CHECK(flight_advance_video_texture__texture(video, render_texture) == 0u);

  FlightNode *root = flight_create_display_object();
  FlightNode *sprite = flight_create_sprite();
  CHECK(root != NULL && sprite != NULL);
  CHECK(flight_set_sprite_texture(sprite, render_texture));
  FlightNode *added = flight_add_node_child(root, sprite);
  CHECK(added != NULL);
  flight_free_node(added);
  flight_free_node(sprite);

  FlightHeadlessHost *headless = flight_create_headless_host(NULL);
  if (headless == NULL) {
    fprintf(stderr, "pinned software Vulkan driver produced no headless adapter\n");
    return 1;
  }
  void *device = flight_get_headless_host_wgpu_device(headless);
  void *target = flight_create_headless_host_render_target(headless, 2, 1);
  CHECK(device != NULL && target != NULL);
  void *state = flight_create_wgpu_render_state(device, NULL);
  void *proxies = flight_create_wgpu_scene_2d_render_proxies();
  CHECK(state != NULL && proxies != NULL);
  flight_register_wgpu_standard_material(state);
  flight_register_standard_wgpu_texture_resolvers(state);
  flight_register_wgpu_scene2d_render_preset(state);
  CHECK(flight_prepare_wgpu_scene_2d_render(state, proxies, root));
  FlightWgpuRenderPassHandle *pass = flight_begin_wgpu_render_pass(state, target, NULL);
  CHECK(pass != NULL);
  CHECK(flight_render_wgpu_scene2d(pass, proxies, root, NULL));
  CHECK(flight_end_wgpu_render_pass(pass));
  flight_free_wgpu_render_pass_handle(pass);
  flight_submit_wgpu_frame(state);
  void *frame = flight_create_bitmap_from_headless_screen_render_target(target, 10000);
  CHECK(frame != NULL);
  CHECK(flight_get_bitmap_pixel(frame, 0, 0) == 0xff0000ffu);
  CHECK(flight_get_bitmap_pixel(frame, 1, 0) == 0x00ff01ffu);
  flight_free_bitmap_ref(frame);

  /* Resource teardown is idempotent. The texture deliberately retains the element Arc, so these
   * checks prove that released session storage is refused rather than merely losing the pointer. */
  flight_dispose_video_resource(video, resource);
  flight_dispose_video_resource(video, resource);
  CHECK(!flight_has_video_resource_element(resource));
  CHECK(flight_get_video_texture_width__texture(video, render_texture) == -1.0f);
  CHECK(flight_get_video_texture_height__texture(video, render_texture) == -1.0f);
  CHECK(!flight_is_video_texture_frame_ready__texture(video, render_texture));

  /* Revocation removes the host-owned Blob clone. Reusing the captured URL must fail even though
   * the owner and its URL loader are still live. */
  Completion revoked;
  init_completion(&revoked);
  flight_load_video_resource_from_url(video, blob_url, NULL, NULL, complete_pointer, &revoked);
  CHECK(wait_for_completion(&revoked));
  CHECK(revoked.value == NULL && revoked.error != NULL);
  flight_free_string(revoked.error);
  flight_free_string(blob_url);
  destroy_completion(&revoked);

  /* Leave a second object URL live across owner destruction. The Rust owner test asserts the
   * retained Blob Arc is dropped there; strict C proves the resource itself remains safely freeable
   * after the capability loan and every session have been invalidated. */
  void *shutdown_blob = flight_create_wgpu_video_blob_from_bytes(
      owner, "video/x-yuv4mpeg", blob_bytes, sizeof(blob_bytes) - 1);
  CHECK(shutdown_blob != NULL);
  Completion shutdown_loaded;
  init_completion(&shutdown_loaded);
  flight_load_video_resource_from_blob(video, shutdown_blob, NULL, NULL, complete_pointer,
                                       &shutdown_loaded);
  flight_free_wgpu_video_blob(shutdown_blob);
  CHECK(wait_for_completion(&shutdown_loaded));
  CHECK(shutdown_loaded.error == NULL && shutdown_loaded.value != NULL);
  void *shutdown_resource = shutdown_loaded.value;
  CHECK(flight_has_video_resource_object_url(shutdown_resource));
  destroy_completion(&shutdown_loaded);

  flight_destroy_wgpu_video_host(owner);
  flight_destroy_wgpu_video_host(owner);
  CHECK(flight_is_wgpu_video_host_destroyed(owner));
  CHECK(flight_get_wgpu_video_host_capability(owner) == NULL);
  CHECK(!flight_can_play_video_type(video, "video/x-yuv4mpeg"));
  CHECK(flight_get_video_texture_width__texture(video, render_texture) == 0.0f);
  CHECK(!flight_is_video_texture_frame_ready__texture(video, render_texture));
  CHECK(flight_create_video_texture(video, resource, NULL) == NULL);

  Completion refused;
  init_completion(&refused);
  flight_load_video_resource_from_url(video, url, NULL, NULL, complete_pointer, &refused);
  CHECK(wait_for_completion(&refused));
  CHECK(refused.value == NULL && refused.error != NULL);
  flight_free_string(refused.error);
  destroy_completion(&refused);

  flight_destroy_wgpu_video_host(foreign_owner);
  flight_destroy_wgpu_video_host(foreign_owner);
  CHECK(flight_is_wgpu_video_host_destroyed(foreign_owner));

  flight_free_video_resource(resource);
  flight_free_video_resource(shutdown_resource);
  flight_destroy_wgpu_render_state(state, proxies);
  flight_free_wgpu_scene_2d_render_proxies(proxies);
  flight_free_wgpu_render_state(state);
  flight_free_node(root);
  flight_free_texture_ref(render_texture);
  flight_destroy_headless_host(headless);
  printf("flight-ffi WGPU video: ok\n");
  return 0;
}
