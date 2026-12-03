/* Creates a PointerEventData through the crate-owned C producer, fills every scalar field through
 * its generated setter, reads each field back and releases the owned event exactly once. */

#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>

#include "flight_ffi.h"

enum { POINTER_MOUSE = 0, POINTER_PEN = 1 };

static int failures = 0;

static void check(bool ok, const char *what) {
  if (!ok) {
    printf("flight-ffi pointer event data: FAILED %s\n", what);
    failures += 1;
  }
}

int main(void) {
  void *event = flight_create_pointer_event_data();
  check(event != NULL, "create event");
  if (event == NULL) {
    return 1;
  }

  check(!flight_get_pointer_event_data_alt_key(event), "default alt key");
  check(flight_get_pointer_event_data_button(event) == 0, "default button");
  check(flight_get_pointer_event_data_buttons(event) == 0, "default buttons");
  check(!flight_get_pointer_event_data_ctrl_key(event), "default control key");
  check(flight_get_pointer_event_data_delta_x(event) == 0.0, "default delta x");
  check(flight_get_pointer_event_data_delta_y(event) == 0.0, "default delta y");
  check(flight_get_pointer_event_data_local_x(event) == 0.0, "default local x");
  check(flight_get_pointer_event_data_local_y(event) == 0.0, "default local y");
  check(!flight_get_pointer_event_data_meta_key(event), "default meta key");
  check(flight_get_pointer_event_data_pointer_id(event) == 0, "default pointer id");
  check(flight_get_pointer_event_data_pointer_type(event) == POINTER_MOUSE,
        "default pointer type");
  check(!flight_get_pointer_event_data_shift_key(event), "default shift key");
  check(flight_get_pointer_event_data_world_x(event) == 0.0, "default world x");
  check(flight_get_pointer_event_data_world_y(event) == 0.0, "default world y");
  check(flight_get_pointer_event_data_x(event) == 0.0, "default x");
  check(flight_get_pointer_event_data_y(event) == 0.0, "default y");

  check(flight_set_pointer_event_data_alt_key(event, true), "set alt key");
  check(flight_set_pointer_event_data_button(event, 2) == 2, "set button");
  check(flight_set_pointer_event_data_buttons(event, 5) == 5, "set buttons");
  check(flight_set_pointer_event_data_ctrl_key(event, true), "set control key");
  check(flight_set_pointer_event_data_delta_x(event, 1.25) == 1.25, "set delta x");
  check(flight_set_pointer_event_data_delta_y(event, -2.5) == -2.5, "set delta y");
  check(flight_set_pointer_event_data_local_x(event, 3.25) == 3.25, "set local x");
  check(flight_set_pointer_event_data_local_y(event, 4.5) == 4.5, "set local y");
  check(flight_set_pointer_event_data_meta_key(event, true), "set meta key");
  check(flight_set_pointer_event_data_pointer_id(event, 17) == 17, "set pointer id");
  check(flight_set_pointer_event_data_pointer_type(event, POINTER_PEN), "set pointer type");
  check(flight_set_pointer_event_data_shift_key(event, true), "set shift key");
  check(flight_set_pointer_event_data_world_x(event, 5.25) == 5.25, "set world x");
  check(flight_set_pointer_event_data_world_y(event, 6.5) == 6.5, "set world y");
  check(flight_set_pointer_event_data_x(event, 7.25) == 7.25, "set x");
  check(flight_set_pointer_event_data_y(event, 8.5) == 8.5, "set y");

  check(flight_get_pointer_event_data_alt_key(event), "read alt key");
  check(flight_get_pointer_event_data_button(event) == 2, "read button");
  check(flight_get_pointer_event_data_buttons(event) == 5, "read buttons");
  check(flight_get_pointer_event_data_ctrl_key(event), "read control key");
  check(flight_get_pointer_event_data_delta_x(event) == 1.25, "read delta x");
  check(flight_get_pointer_event_data_delta_y(event) == -2.5, "read delta y");
  check(flight_get_pointer_event_data_local_x(event) == 3.25, "read local x");
  check(flight_get_pointer_event_data_local_y(event) == 4.5, "read local y");
  check(flight_get_pointer_event_data_meta_key(event), "read meta key");
  check(flight_get_pointer_event_data_pointer_id(event) == 17, "read pointer id");
  check(flight_get_pointer_event_data_pointer_type(event) == POINTER_PEN, "read pointer type");
  check(flight_get_pointer_event_data_shift_key(event), "read shift key");
  check(flight_get_pointer_event_data_world_x(event) == 5.25, "read world x");
  check(flight_get_pointer_event_data_world_y(event) == 6.5, "read world y");
  check(flight_get_pointer_event_data_x(event) == 7.25, "read x");
  check(flight_get_pointer_event_data_y(event) == 8.5, "read y");

  check(!flight_set_pointer_event_data_pointer_type(event, UINT32_MAX),
        "reject invalid pointer type");
  check(flight_get_pointer_event_data_pointer_type(event) == POINTER_PEN,
        "invalid pointer type preserves value");

  flight_free_pointer_event_data(event);
  if (failures != 0) {
    return 1;
  }
  puts("flight-ffi pointer event data: ok");
  return 0;
}
