/* Strict C rumble through the SDL service host's lent gamepad rumble capability. An SDL virtual
 * gamepad stands in for a controller: its rumble callback records exactly what SDL was asked to
 * play, so the test sees the request C made arrive at the device, then stop on reset. Every call on
 * a NULL token, a token of another kind or a stale token fails closed. */

#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "flight_ffi.h"

#define CHECK(condition)                                             \
  do {                                                               \
    if (!(condition)) {                                              \
      fprintf(stderr, "check failed at line %d: %s\n", __LINE__,     \
              #condition);                                           \
      return 1;                                                      \
    }                                                                \
  } while (0)

/* The SDL 3 virtual joystick descriptor, declared here so the test needs no SDL headers. */
typedef struct {
  uint32_t version;
  uint16_t type;
  uint16_t padding;
  uint16_t vendor_id;
  uint16_t product_id;
  uint16_t naxes;
  uint16_t nbuttons;
  uint16_t nballs;
  uint16_t nhats;
  uint16_t ntouchpads;
  uint16_t nsensors;
  uint16_t padding2[2];
  uint32_t button_mask;
  uint32_t axis_mask;
  const char *name;
  const void *touchpads;
  const void *sensors;
  void *userdata;
  void (*Update)(void *userdata);
  void (*SetPlayerIndex)(void *userdata, int player_index);
  bool (*Rumble)(void *userdata, uint16_t low, uint16_t high);
  bool (*RumbleTriggers)(void *userdata, uint16_t left, uint16_t right);
  bool (*SetLED)(void *userdata, uint8_t red, uint8_t green, uint8_t blue);
  bool (*SendEffect)(void *userdata, const void *data, int size);
  bool (*SetSensorsEnabled)(void *userdata, bool enabled);
  void (*Cleanup)(void *userdata);
} virtual_joystick_desc;

extern uint32_t SDL_AttachVirtualJoystick(const virtual_joystick_desc *desc);
extern bool SDL_DetachVirtualJoystick(uint32_t instance_id);
extern void *SDL_OpenJoystick(uint32_t instance_id);
extern void SDL_CloseJoystick(void *joystick);
extern bool SDL_SetJoystickVirtualButton(void *joystick, int button, bool down);
extern void SDL_UpdateJoysticks(void);

enum { JOYSTICK_TYPE_GAMEPAD = 1, GAMEPAD_AXIS_COUNT = 6, GAMEPAD_BUTTON_COUNT = 26 };

struct rumble_record {
  unsigned calls;
  uint16_t low;
  uint16_t high;
};

static bool record_rumble(void *userdata, uint16_t low, uint16_t high) {
  struct rumble_record *record = userdata;
  record->calls++;
  record->low = low;
  record->high = high;
  return true;
}

static int check_failure_paths(void *options) {
  CHECK(flight_get_sdl_service_host_gamepad_rumble(NULL) == NULL);
  CHECK(!flight_play_input_gamepad_rumble(NULL, 0, options));
  CHECK(!flight_reset_input_gamepad_rumble(NULL, 0));
  return 0;
}

int main(int argc, char **argv) {
  CHECK(argc == 2);
  void *options = flight_create_gamepad_rumble_options();
  CHECK(options != NULL);
  flight_set_gamepad_rumble_options_duration_ms(options, 100.0f);
  flight_set_gamepad_rumble_options_strong_magnitude(options, 0.5f);
  flight_set_gamepad_rumble_options_weak_magnitude(options, 0.25f);
  if (check_failure_paths(options) != 0) return 1;

  FlightSdlServiceHost *host = flight_create_sdl_service_host(argv[1], "flight-gamepad-rumble");
  CHECK(host != NULL);
  void *rumble = flight_get_sdl_service_host_gamepad_rumble(host);
  CHECK(rumble != NULL);
  CHECK(flight_get_sdl_service_host_gamepad_rumble(host) == rumble);
  /* A live token of another kind is refused before anything is read. */
  void *wrong_kind = flight_get_sdl_service_host_gamepad_input_source(host);
  CHECK(wrong_kind != NULL && wrong_kind != rumble);
  CHECK(!flight_play_input_gamepad_rumble(wrong_kind, 0, options));
  CHECK(!flight_reset_input_gamepad_rumble(wrong_kind, 0));
  /* No controller is connected yet, so slot 0 cannot rumble. */
  CHECK(!flight_play_input_gamepad_rumble(rumble, 0, options));

  struct rumble_record record = {0};
  virtual_joystick_desc desc;
  memset(&desc, 0, sizeof desc);
  desc.version = (uint32_t)sizeof desc;
  desc.type = JOYSTICK_TYPE_GAMEPAD;
  desc.naxes = GAMEPAD_AXIS_COUNT;
  desc.nbuttons = GAMEPAD_BUTTON_COUNT;
  desc.name = "Flight C rumble pad";
  desc.userdata = &record;
  desc.Rumble = record_rumble;
  uint32_t pad = SDL_AttachVirtualJoystick(&desc);
  CHECK(pad != 0);
  CHECK(flight_pump_sdl_service_host(host));

  CHECK(flight_get_sdl_service_host_gamepad_instance_id(host, 0) == pad);
  CHECK(flight_get_sdl_service_host_gamepad_axis_count(host, 0) == desc.naxes);
  CHECK(flight_get_sdl_service_host_gamepad_button_count(host, 0) == desc.nbuttons);
  CHECK(flight_get_sdl_service_host_gamepad_hat_count(host, 0) == 0);
  char *model = flight_get_sdl_service_host_gamepad_model_id(host, 0);
  CHECK(model && strlen(model) == 32);
  flight_free_string(model);
  CHECK(flight_get_sdl_service_host_gamepad_instance_id(host, 1) == -1);
  CHECK(flight_get_sdl_service_host_gamepad_model_id(host, 1) == NULL);
  void *joystick = SDL_OpenJoystick(pad);
  CHECK(joystick);
  CHECK(flight_set_sdl_service_host_gamepad_raw_mapped(host, true));
  CHECK(SDL_SetJoystickVirtualButton(joystick, 0, true));
  SDL_UpdateJoysticks();
  CHECK(SDL_SetJoystickVirtualButton(joystick, 0, false));
  SDL_UpdateJoysticks();
  CHECK(flight_pump_sdl_service_host(host));
  CHECK(flight_get_sdl_service_host_gamepad_event_count(host) == 2);
  CHECK(flight_get_sdl_service_host_gamepad_event_kind(host, 0) == 2);
  CHECK(flight_get_sdl_service_host_gamepad_event_slot(host, 0) == 0);
  CHECK(flight_get_sdl_service_host_gamepad_event_instance_id(host, 0) == pad);
  CHECK(flight_get_sdl_service_host_gamepad_event_index(host, 0) == 0);
  CHECK(flight_get_sdl_service_host_gamepad_event_value(host, 0) == 1);
  CHECK(flight_get_sdl_service_host_gamepad_event_value(host, 1) == 0);
  CHECK(flight_get_sdl_service_host_gamepad_event_time_stamp(host, 0) <=
        flight_get_sdl_service_host_gamepad_event_time_stamp(host, 1));
  CHECK(flight_get_sdl_service_host_gamepad_event_kind(host, 2) == -1);
  CHECK(flight_set_sdl_service_host_gamepad_raw_mapped(host, false));
  SDL_CloseJoystick(joystick);

  /* The request is queued on the capability and reaches SDL on the next pump. */
  CHECK(flight_play_input_gamepad_rumble(rumble, 0, options));
  CHECK(record.calls == 0);
  CHECK(flight_pump_sdl_service_host(host));
  CHECK(record.calls >= 1);
  CHECK(record.low == 32768 && record.high == 16384);

  CHECK(flight_reset_input_gamepad_rumble(rumble, 0));
  CHECK(flight_pump_sdl_service_host(host));
  CHECK(record.low == 0 && record.high == 0);
  CHECK(!flight_play_input_gamepad_rumble(rumble, 1, options));

  CHECK(SDL_DetachVirtualJoystick(pad));
  CHECK(flight_destroy_sdl_service_host(host));
  CHECK(!flight_destroy_sdl_service_host(host));
  CHECK(flight_get_sdl_service_host_gamepad_rumble(host) == NULL);
  CHECK(!flight_set_sdl_service_host_gamepad_raw_mapped(host, true));
  CHECK(flight_get_sdl_service_host_gamepad_instance_id(host, 0) == -1);
  /* The token dies with its host. */
  CHECK(!flight_play_input_gamepad_rumble(rumble, 0, options));
  CHECK(!flight_reset_input_gamepad_rumble(rumble, 0));
  flight_free_gamepad_rumble_options(options);
  puts("flight-ffi sdl gamepad rumble: ok");
  return 0;
}
