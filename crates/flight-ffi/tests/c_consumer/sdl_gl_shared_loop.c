/* Two SDL GL hosts share one caller-owned SDL native event loop.
 *
 * A close request naming the first window reaches only that window, even when the second host
 * pumps first. The closed host is destroyed while the second keeps pumping, clearing and
 * presenting known pixels, through the loop-level pump as well. The loop outlives both windows and
 * is destroyed last.
 */

#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "flight_ffi.h"
#include "sdl_virtual_gamepad.h"

#define WIDTH 48
#define HEIGHT 32
#define TOLERANCE 8
#define SDL_EVENT_WINDOW_CLOSE_REQUESTED_CODE 0x210u

/* The SDL symbols this proof needs from the statically linked SDL inside libflight. */
extern bool SDL_PushEvent(void *event);
extern void **SDL_GetWindows(int *count);
extern const char *SDL_GetWindowTitle(void *window);
extern uint32_t SDL_GetWindowID(void *window);
extern void SDL_free(void *memory);

#define CHECK(condition)                                                                          \
  do {                                                                                            \
    if (!(condition)) {                                                                           \
      fprintf(stderr, "check failed at line %d: %s\n", __LINE__, #condition);                    \
      return 1;                                                                                   \
    }                                                                                             \
  } while (0)

static uint32_t window_id_titled(const char *title) {
  int count = 0;
  void **windows = SDL_GetWindows(&count);
  uint32_t found = 0;
  for (int index = 0; windows != NULL && index < count; ++index) {
    const char *name = SDL_GetWindowTitle(windows[index]);
    if (name != NULL && strcmp(name, title) == 0) {
      found = SDL_GetWindowID(windows[index]);
    }
  }
  SDL_free(windows);
  return found;
}

/* SDL_Event is a 128-byte union; a window event is its type, a reserved word, a timestamp and the
 * window id at byte 16. */
static bool push_close_request(uint32_t window_id) {
  union {
    uint8_t bytes[128];
    uint64_t align;
  } event;
  uint32_t type = SDL_EVENT_WINDOW_CLOSE_REQUESTED_CODE;
  memset(&event, 0, sizeof event);
  memcpy(event.bytes, &type, sizeof type);
  memcpy(event.bytes + 16, &window_id, sizeof window_id);
  return SDL_PushEvent(&event);
}

static bool near_channel(unsigned char actual, unsigned char expected) {
  int difference = (int)actual - (int)expected;
  return difference >= -TOLERANCE && difference <= TOLERANCE;
}

/* Clears the host's window to a colour over three pumped and presented frames and checks the
 * centre pixel each time. */
static int render_frames(FlightSdlGlHost *host, float red, float green, float blue,
                         uint32_t rgba) {
  CHECK(flight_make_sdl_host_gl_context_current(host));
  void *state_options = flight_gl_render_infrastructure();
  CHECK(state_options != NULL);
  void *state = flight_create_gl_render_state(host, state_options);
  flight_free_gl_render_state_options(state_options);
  CHECK(state != NULL);
  void *target = flight_create_gl_screen_render_target(host, WIDTH, HEIGHT);
  void *clear = flight_create_render_target_clear_color(red, green, blue, 1.0f);
  unsigned char pixel[4];
  CHECK(target != NULL && clear != NULL);
  for (int frame = 0; frame < 3; ++frame) {
    int exit_code = -1;
    CHECK(flight_pump_sdl_host(host, &exit_code) == 0);
    CHECK(flight_make_sdl_host_gl_context_current(host));
    CHECK(flight_clear_gl_render_target(target, clear));
    CHECK(flight_read_sdl_host_gl_pixels(host, WIDTH / 2, HEIGHT / 2, 1, 1, pixel, sizeof pixel));
    CHECK(near_channel(pixel[0], (unsigned char)(rgba >> 24)) &&
          near_channel(pixel[1], (unsigned char)(rgba >> 16)) &&
          near_channel(pixel[2], (unsigned char)(rgba >> 8)));
    CHECK(flight_present_sdl_host_gl(host));
  }
  flight_free_render_target_clear(clear);
  flight_free_gl_screen_render_target(target);
  flight_free_gl_render_state(state);
  return 0;
}

/* Use the GL loader from the SDL already linked into the tested native library. */
extern void (*SDL_GL_GetProcAddress(const char *name))(void);

static int create_texture(FlightSdlGlHost *host, unsigned *texture) {
  CHECK(flight_make_sdl_host_gl_context_current(host));
  void (*gen)(int, unsigned *) = (void (*)(int, unsigned *))SDL_GL_GetProcAddress("glGenTextures");
  void (*bind)(unsigned, unsigned) =
      (void (*)(unsigned, unsigned))SDL_GL_GetProcAddress("glBindTexture");
  typedef void (*Upload)(unsigned, int, int, int, int, int, unsigned, unsigned, const void *);
  Upload upload = (Upload)SDL_GL_GetProcAddress("glTexImage2D");
  void (*finish)(void) = SDL_GL_GetProcAddress("glFinish");
  CHECK(gen && bind && upload && finish);
  const unsigned char pixel[] = {29, 163, 217, 255};
  gen(1, texture);
  CHECK(*texture);
  bind(0x0de1, *texture); /* TEXTURE_2D, RGBA8, RGBA, UNSIGNED_BYTE */
  upload(0x0de1, 0, 0x8058, 1, 1, 0, 0x1908, 0x1401, pixel);
  bind(0x0de1, 0);
  finish();
  return 0;
}

static int draw_shared_texture(FlightSdlGlHost *host, unsigned texture) {
  CHECK(flight_make_sdl_host_gl_context_current(host));
  if (!flight_sdl_host_shares_gl_objects(host)) {
    puts("flight-ffi SDL GL sharing: unsupported");
    return 0;
  }
  /* A framebuffer is context-local. Attach the other context's texture here and draw it
   * into this window's back buffer, then read the destination through Flight. */
  typedef void (*Names)(int, unsigned *);
  typedef void (*Bind)(unsigned, unsigned);
  typedef void (*Attach)(unsigned, unsigned, unsigned, unsigned, int);
  typedef void (*Blit)(int, int, int, int, int, int, int, int, unsigned, unsigned);
  typedef void (*Delete)(int, const unsigned *);
  Names gen = (Names)SDL_GL_GetProcAddress("glGenFramebuffers");
  Bind bind = (Bind)SDL_GL_GetProcAddress("glBindFramebuffer");
  Attach attach = (Attach)SDL_GL_GetProcAddress("glFramebufferTexture2D");
  Blit blit = (Blit)SDL_GL_GetProcAddress("glBlitFramebuffer");
  Delete release = (Delete)SDL_GL_GetProcAddress("glDeleteFramebuffers");
  Delete release_texture = (Delete)SDL_GL_GetProcAddress("glDeleteTextures");
  CHECK(gen && bind && attach && blit && release && release_texture);
  unsigned framebuffer = 0;
  gen(1, &framebuffer);
  bind(0x8ca8, framebuffer); /* READ_FRAMEBUFFER */
  attach(0x8ca8, 0x8ce0, 0x0de1, texture, 0); /* COLOR_ATTACHMENT0 */
  blit(0, 0, 1, 1, 0, 0, WIDTH, HEIGHT, 0x4000, 0x2600); /* COLOR_BUFFER_BIT, NEAREST */
  bind(0x8ca8, 0);
  unsigned char pixel[4];
  CHECK(flight_read_sdl_host_gl_pixels(host, WIDTH / 2, HEIGHT / 2, 1, 1, pixel, sizeof pixel));
  CHECK(near_channel(pixel[0], 29) && near_channel(pixel[1], 163) &&
        near_channel(pixel[2], 217) && near_channel(pixel[3], 255));
  release(1, &framebuffer);
  release_texture(1, &texture);
  puts("flight-ffi SDL GL sharing: pixels ok");
  return 0;
}

int main(void) {
  void *event_loop = flight_create_sdl_native_event_loop();
  CHECK(event_loop != NULL);
  CHECK(flight_create_sdl_host_on_native_event_loop(NULL, NULL) == NULL);

  void *first_options =
      flight_create_sdl_host_options("flight-ffi shared first", WIDTH, HEIGHT, true);
  void *second_options =
      flight_create_sdl_host_options("flight-ffi shared second", WIDTH, HEIGHT, true);
  CHECK(first_options != NULL && second_options != NULL);
  CHECK(flight_set_sdl_host_options_transparent(first_options, true));
  FlightSdlGlHost *first = flight_create_sdl_host_on_native_event_loop(event_loop, first_options);
  if (first == NULL) {
    char *reason = flight_explain_sdl_host_failure();
    printf("flight-ffi SDL shared loop: skipped (%s)\n", reason == NULL ? "no reason" : reason);
    flight_free_string(reason);
    return 0;
  }
  CHECK(!flight_sdl_host_shares_gl_objects(first));
  unsigned texture = 0;
  CHECK(create_texture(first, &texture) == 0);
  CHECK(flight_set_sdl_host_options_gl_share_with(second_options, first));
  /* Put a different, isolated context on the thread before opening the sharing window. */
  FlightSdlGlHost *other = flight_create_sdl_host_on_native_event_loop(event_loop, first_options);
  CHECK(other && !flight_sdl_host_shares_gl_objects(other));
  CHECK(flight_make_sdl_host_gl_context_current(other));
  FlightSdlGlHost *second =
      flight_create_sdl_host_on_native_event_loop(event_loop, second_options);
  flight_free_sdl_host_options(first_options);

  CHECK(second != NULL && second != first);
  CHECK(draw_shared_texture(second, texture) == 0);
  flight_destroy_sdl_host(other);
  CHECK(flight_is_sdl_host_transparent(first));
  CHECK(!flight_is_sdl_host_transparent(second));
  void *first_rumble = flight_get_sdl_host_gamepad_rumble_capability(first);
  CHECK(first_rumble != NULL);
  void *second_rumble = flight_get_sdl_host_gamepad_rumble_capability(second);
  CHECK(second_rumble != NULL && second_rumble != first_rumble);
  /* The private-loop single-call host cannot claim SDL while the shared loop holds it. */
  CHECK(flight_create_sdl_host(NULL) == NULL);

  uint32_t first_id = window_id_titled("flight-ffi shared first");
  uint32_t second_id = window_id_titled("flight-ffi shared second");
  CHECK(first_id != 0 && second_id != 0 && first_id != second_id);

  int exit_code = -1;
  CHECK(flight_pump_sdl_host(first, &exit_code) == 0);
  CHECK(flight_pump_sdl_host(second, &exit_code) == 0);
  CHECK(push_close_request(first_id));
  CHECK(flight_pump_sdl_host(second, &exit_code) == 0);
  CHECK(flight_pump_sdl_host(first, &exit_code) == 1);
  CHECK(flight_pump_sdl_host(second, &exit_code) == 0);
  /* The loop pump keeps running for the open window. */
  CHECK(flight_pump_native_event_loop(event_loop, &exit_code) == 0);
  flight_destroy_sdl_host(first);
  /* Expired source: creation still succeeds with an independent context. */
  FlightSdlGlHost *fallback = flight_create_sdl_host_on_native_event_loop(event_loop, second_options);
  CHECK(fallback && !flight_sdl_host_shares_gl_objects(fallback));
  flight_destroy_sdl_host(fallback);
  flight_free_sdl_host_options(second_options);

  CHECK(render_frames(second, 0.2f, 0.8f, 0.4f, UINT32_C(0x33cc66ff)) == 0);
  CHECK(flight_pump_native_event_loop(event_loop, &exit_code) == 0);
  CHECK(render_frames(second, 0.2f, 0.4f, 0.8f, UINT32_C(0x3366ccff)) == 0);
  /* The loop cannot be destroyed under a live window. A close request for the destroyed first
   * window reaches nobody; one for the second ends it. */
  CHECK(!flight_destroy_native_event_loop(event_loop));
  CHECK(push_close_request(first_id));
  CHECK(flight_pump_sdl_host(second, &exit_code) == 0);
  CHECK(push_close_request(second_id));
  CHECK(flight_pump_sdl_host(second, &exit_code) == 1);
  flight_destroy_sdl_host(second);

  /* The loop outlives its windows: it still pumps, then is destroyed last. */
  CHECK(flight_pump_native_event_loop(event_loop, &exit_code) == 0);
  CHECK(flight_destroy_native_event_loop(event_loop));

  FlightSdlGlHost *single = flight_create_sdl_host(NULL);
  if (single == NULL) {
    char *reason = flight_explain_sdl_host_failure();
    fprintf(stderr, "failed to create SDL host after shared loop teardown: %s\n",
            reason != NULL ? reason : "unknown error");
    flight_free_string(reason);
    return 1;
  }
  CHECK(flight_get_sdl_host_gamepad_rumble_capability(NULL) == NULL);
  void *rumble = flight_get_sdl_host_gamepad_rumble_capability(single);
  CHECK(rumble != NULL && rumble != first_rumble);
  CHECK(flight_get_sdl_host_gamepad_rumble_capability(single) == rumble);
  void *options = flight_create_gamepad_rumble_options();
  CHECK(options != NULL);
  flight_set_gamepad_rumble_options_duration_ms(options, 1000.0f);
  flight_set_gamepad_rumble_options_strong_magnitude(options, 0.5f);
  flight_set_gamepad_rumble_options_weak_magnitude(options, 0.25f);
  CHECK(!flight_play_input_gamepad_rumble(rumble, -1, options));

  struct rumble_record record = {0};
  virtual_joystick_desc desc = {0};
  desc.version = (uint32_t)sizeof desc;
  desc.type = JOYSTICK_TYPE_GAMEPAD;
  desc.naxes = GAMEPAD_AXIS_COUNT;
  desc.nbuttons = GAMEPAD_BUTTON_COUNT;
  desc.name = "Flight window rumble pad";
  desc.userdata = &record;
  desc.Rumble = record_rumble;
  uint32_t pad = SDL_AttachVirtualJoystick(&desc);
  CHECK(pad != 0);
  CHECK(flight_pump_sdl_host(single, &exit_code) == 0);
  void *wrong = flight_get_sdl_host_input_ingress_capability(single);
  CHECK(wrong != NULL);
  CHECK(!flight_play_input_gamepad_rumble(wrong, 0, options));
  CHECK(!flight_reset_input_gamepad_rumble(first_rumble, 0));
  CHECK(flight_play_input_gamepad_rumble(rumble, 0, options));
  CHECK(record.calls == 0);
  CHECK(flight_pump_sdl_host(single, &exit_code) == 0);
  CHECK(record.calls > 0 && record.low == 32768 && record.high == 16384);
  CHECK(flight_reset_input_gamepad_rumble(rumble, 0));
  CHECK(flight_pump_sdl_host(single, &exit_code) == 0);
  CHECK(record.low == 0 && record.high == 0);
  CHECK(SDL_DetachVirtualJoystick(pad));
  CHECK(flight_pump_sdl_host(single, &exit_code) == 0);
  CHECK(!flight_play_input_gamepad_rumble(rumble, 0, options));
  flight_destroy_sdl_host(single);
  CHECK(!flight_play_input_gamepad_rumble(rumble, 0, options));
  CHECK(!flight_reset_input_gamepad_rumble(rumble, 0));
  flight_free_gamepad_rumble_options(options);
  printf("flight-ffi SDL shared loop: ok\n");
  return 0;
}
