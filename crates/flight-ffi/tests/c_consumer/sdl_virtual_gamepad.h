#ifndef FLIGHT_TEST_SDL_VIRTUAL_GAMEPAD_H
#define FLIGHT_TEST_SDL_VIRTUAL_GAMEPAD_H

#include <stdbool.h>
#include <stdint.h>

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

#endif
