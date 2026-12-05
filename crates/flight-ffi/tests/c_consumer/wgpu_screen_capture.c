/* Strict C proof for the generic WGPU screen-capture path: create the SDK screen target over a
 * real headless surface, move it into the shared carrier the async consumer requires, render and
 * submit one red frame through its generic target view, then read every pixel back after the host
 * that supplied the device and surface has been destroyed. */

#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>

#include "flight_ffi.h"

#define WIDTH 5u
#define HEIGHT 3u
#define RED UINT32_C(0xff0000ff)

#define CHECK(condition)                                                                          \
  do {                                                                                            \
    if (!(condition)) {                                                                           \
      fprintf(stderr, "check failed at line %d: %s\n", __LINE__, #condition);                    \
      return 1;                                                                                   \
    }                                                                                             \
  } while (0)

typedef struct CaptureCompletion {
  void *bitmap;
  char *error;
  unsigned calls;
} CaptureCompletion;

static void complete_capture(void *opaque, void *bitmap, char *error) {
  CaptureCompletion *completion = opaque;
  completion->calls += 1;
  completion->bitmap = bitmap;
  completion->error = error;
}

static bool take_expected_error(CaptureCompletion *completion) {
  bool expected = completion->calls == 1 && completion->bitmap == NULL &&
                  completion->error != NULL && completion->error[0] != '\0';
  flight_free_bitmap_ref(completion->bitmap);
  flight_free_string(completion->error);
  completion->bitmap = NULL;
  completion->error = NULL;
  return expected;
}

typedef struct RenderFrameProbe {
  void *state;
  void *screen;
  unsigned calls;
  bool rejected_before_submit;
} RenderFrameProbe;

static bool render_and_submit_frame(void *opaque, void *target) {
  RenderFrameProbe *probe = opaque;
  probe->calls += 1;
  void *clear = flight_create_render_target_clear_color(1.0f, 0.0f, 0.0f, 1.0f);
  if (target == NULL || clear == NULL) {
    flight_free_render_target_clear(clear);
    return false;
  }
  FlightWgpuRenderPassHandle *pass = flight_begin_wgpu_render_pass(probe->state, target, clear);
  flight_free_render_target_clear(clear);
  if (pass == NULL) {
    return false;
  }
  /* An open pass has acquired the frame, but capture becomes readable only after its end submits. */
  CaptureCompletion early = {NULL, NULL, 0};
  flight_create_bitmap_from_wgpu_screen_render_target(probe->screen, 1000, complete_capture,
                                                       &early);
  probe->rejected_before_submit = take_expected_error(&early);
  if (!probe->rejected_before_submit) {
    flight_free_wgpu_render_pass_handle(pass);
    return false;
  }
  bool ended = flight_end_wgpu_render_pass(pass);
  flight_free_wgpu_render_pass_handle(pass);
  return ended;
}

int main(void) {
  FlightHeadlessHost *host = flight_create_headless_host(NULL);
  if (host == NULL) {
    printf("flight-ffi WGPU screen capture: skipped (no adapter)\n");
    return 0;
  }
  void *capability = flight_get_headless_host_wgpu_capability(host);
  void *device = flight_get_headless_host_wgpu_device(host);
  void *surface = flight_create_headless_host_surface(host, WIDTH, HEIGHT);
  void *state = flight_create_wgpu_render_state(device, NULL);
  CHECK(capability != NULL && device != NULL && surface != NULL && state != NULL);

  void *owned = flight_create_wgpu_screen_render_target(capability, device, surface, NULL);
  CHECK(owned != NULL);
  flight_enable_wgpu_screen_render_target_capture(owned);
  CHECK(flight_wgpu_screen_render_target_into_ref(NULL) == NULL);
  void *screen = flight_wgpu_screen_render_target_into_ref(owned);
  CHECK(screen != NULL);

  CaptureCompletion before_frame = {NULL, NULL, 0};
  flight_create_bitmap_from_wgpu_screen_render_target(screen, 1000, complete_capture,
                                                       &before_frame);
  CHECK(take_expected_error(&before_frame));
  CHECK(!flight_with_wgpu_screen_render_target(screen, NULL, NULL));

  RenderFrameProbe render = {state, screen, 0, false};
  CHECK(flight_with_wgpu_screen_render_target(screen, render_and_submit_frame, &render));
  CHECK(render.calls == 1 && render.rejected_before_submit);

  /* The shared target and state own the GPU objects needed for read-back independently of host. */
  flight_destroy_headless_host(host);
  CaptureCompletion captured = {NULL, NULL, 0};
  flight_create_bitmap_from_wgpu_screen_render_target(screen, 10000, complete_capture, &captured);
  CHECK(captured.calls == 1 && captured.bitmap != NULL && captured.error == NULL);
  for (uint32_t y = 0; y < HEIGHT; ++y) {
    for (uint32_t x = 0; x < WIDTH; ++x) {
      CHECK(flight_get_bitmap_pixel(captured.bitmap, x, y) == RED);
    }
  }
  flight_free_bitmap_ref(captured.bitmap);

  flight_destroy_wgpu_screen_render_target_ref(screen);
  flight_free_wgpu_screen_render_target_ref(screen);
  flight_destroy_wgpu_render_state(state, NULL);
  flight_free_wgpu_render_state(state);
  printf("flight-ffi WGPU screen capture: ok\n");
  return 0;
}
