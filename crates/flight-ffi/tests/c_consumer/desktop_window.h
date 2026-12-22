/* Shared X11 assertions for a live SDL or winit native window. */
static void observe_drop(void *context, uint64_t id, uint32_t kind, const uint8_t *bytes,
                         size_t length) {
  (void)context;
  (void)id;
  (void)kind;
  (void)bytes;
  (void)length;
}

static int check_desktop_window(FlightNativeWindow *window, bool text_drops) {
  CHECK(flight_supports_native_window_feature(window, 12));
  CHECK(flight_supports_native_window_feature(window, 13) == text_drops);
  CHECK(flight_set_native_window_drop_listener(window, observe_drop, NULL));
  CHECK(flight_set_native_window_drop_listener(window, NULL, NULL));
  uint32_t width = 0, height = 0;
  double scale = 0.0;
  CHECK(flight_get_native_window_metrics(window, &width, &height, &scale));
  CHECK(width > 0 && height > 0 && scale > 0.0);
  CHECK(flight_get_native_window_fullscreen(window) == 0);
  for (uint32_t feature = 1; feature <= 13; ++feature) {
    bool supported = flight_supports_native_window_feature(window, feature);
    char *reason = flight_explain_native_window_feature(window, feature);
    CHECK(supported == (reason == NULL));
    if (!supported) {
      CHECK(*reason != 0);
      flight_free_string(reason);
    }
    if (feature == 6) {
      CHECK(supported == (flight_get_native_window_theme(window) != 0));
    }
  }
  CHECK(!flight_supports_native_window_feature(window, 99));
  char *unknown = flight_explain_native_window_feature(window, 99);
  CHECK(unknown != NULL && *unknown != 0);
  flight_free_string(unknown);
  CHECK(!flight_begin_native_window_drag(window, 9));
  const uint8_t rgba[] = {255, 0, 0, 255, 0, 0, 255, 255};
  CHECK(!flight_set_native_window_pixel_cursor(window, rgba, 4, 2, 1, 1, 0));
  CHECK(!flight_set_native_window_pixel_cursor(window, rgba, 8, 2, 1, 2, 0));
  CHECK(flight_set_native_window_pixel_cursor(window, rgba, 8, 2, 1, 1, 0));
  CHECK(flight_set_native_window_not_allowed_cursor(window));
  CHECK(!flight_set_native_window_pointer_rectangle(window, true, 0, 0, 0, 0));
  CHECK(flight_set_native_window_pointer_rectangle(window, true, 1, 2, 12, 10));
  CHECK(flight_set_native_window_pointer_rectangle(window, false, 0, 0, 0, 0));
  CHECK(flight_set_native_window_keyboard_grab(window, true));
  CHECK(flight_set_native_window_keyboard_grab(window, false));
  CHECK(!flight_stack_native_window(window, window, 1));
  return 0;
}
