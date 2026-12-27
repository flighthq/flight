/* A wait collects work for either window, but only a subsequent pump delivers it. */
#define _POSIX_C_SOURCE 200809L
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <threads.h>
#include <time.h>
#include "flight_ffi.h"

#define CHECK(expr) do { if (!(expr)) { fprintf(stderr, "failed: %s\n", #expr); return 1; } } while (0)

static double now(void) {
  struct timespec t;
  clock_gettime(CLOCK_MONOTONIC, &t);
  return (double)t.tv_sec + (double)t.tv_nsec / 1e9;
}

struct observation {
  FlightNativeEventLoop *loop;
  unsigned order;
  bool refused;
};

static void down(void *data, void *event) {
  struct observation *o = data;
  (void)event;
  o->order = o->order * 10 + 1;
  o->refused = flight_wait_native_event_loop(o->loop, 0) == 2;
}

static void up(void *data, void *event) {
  struct observation *o = data;
  (void)event;
  o->order = o->order * 10 + 2;
}

static int trigger(void *wake) {
  const struct timespec delay = {0, 60000000};
  thrd_sleep(&delay, NULL);
  if (wake) return flight_wake_native_event_loop(wake) ? 0 : 1;
  return system("xdotool mousedown 1 mouseup 1");
}

static int exercise(FlightNativeEventLoop *loop, FlightNativeWindow *first, FlightNativeWindow *second) {
  CHECK(loop && first && second);
  FlightNativeWindowDescriptor desc = {.struct_size = sizeof(desc)};
  CHECK(flight_get_native_window_descriptor(second, &desc));
  char cmd[200];
  snprintf(cmd, sizeof cmd, "xdotool windowraise %lu windowfocus %lu mousemove --window %lu 31 20",
           (unsigned long)desc.window, (unsigned long)desc.window, (unsigned long)desc.window);
  CHECK(system(cmd) == 0);
  void *manager = flight_create_input_manager();
  void *source = flight_get_native_window_input_source(second);
  void *ingress = flight_get_native_window_input_ingress_capability(second);
  CHECK(manager && source && ingress);
  struct observation o = {loop, 0, false};
  void *pressed = flight_connect_input_manager_on_pointer_down(manager, down, &o, NULL, 0, false, NULL);
  void *released = flight_connect_input_manager_on_pointer_up(manager, up, &o, NULL, 0, false, NULL);
  CHECK(pressed && released);
  flight_attach_pointer_input(ingress, manager, source, NULL);
  FlightNativeWake *wake = flight_create_native_window_wake(first);
  CHECK(wake);
  /* Drain initial map, focus and expose traffic, then require a full quiet interval. */
  double start;
  for (int i = 0; ; ++i) {
    CHECK(i < 64 && flight_pump_native_event_loop(loop, NULL) == 0);
    start = now();
    uint32_t status = flight_wait_native_event_loop(loop, 100);
    if (status == 0) break;
    CHECK(status == 1);
  }
  CHECK(now() - start >= 0.09 && flight_wait_native_event_loop(loop, 0) == 0);
  CHECK(flight_wake_native_event_loop(wake));
  CHECK(flight_wait_native_event_loop(loop, 2000) == 1);
  CHECK(flight_wait_native_event_loop(loop, 0) == 0);
  thrd_t thread;
  int result;
  for (int i = 0; i < 2; ++i) {
    CHECK(thrd_create(&thread, trigger, i == 0 ? wake : NULL) == thrd_success);
    start = now();
    CHECK(flight_wait_native_event_loop(loop, 3000) == 1);
    double elapsed = now() - start;
    CHECK(thrd_join(thread, &result) == thrd_success && result == 0);
    CHECK(elapsed >= 0.04 && elapsed < 1.5);
    printf("%s returned after %.3f s\n", i == 0 ? "worker wake" : "second window", elapsed);
  }
  CHECK(o.order == 0);
  CHECK(flight_wait_native_event_loop(loop, 0) == 1 && o.order == 0);
  CHECK(flight_pump_native_event_loop(loop, NULL) == 0);
  CHECK(o.order == 12 && o.refused);
  flight_detach_pointer_input(manager, source);
  flight_free_signal_connection(pressed);
  flight_free_signal_connection(released);
  flight_free_input_manager_ref(manager);
  CHECK(flight_destroy_native_window(second));
  CHECK(flight_destroy_native_window(first));
  CHECK(flight_destroy_native_event_loop(loop));
  CHECK(!flight_wake_native_event_loop(wake));
  flight_free_native_wake(wake);
  return 0;
}

int main(void) {
  CHECK(flight_wait_native_event_loop(NULL, 0) == 2);
#ifdef FLIGHT_HOST_SDL
  FlightNativeEventLoop *s = flight_create_sdl_native_event_loop();
  void *so = flight_create_sdl_host_options("SDL wait", 120, 90, true);
  CHECK(s && so && flight_set_sdl_host_options_render_backend(so, 2));
  FlightNativeWindow *sa = flight_create_sdl_native_window_from_options(s, so, NULL);
  FlightNativeWindow *sb = flight_create_sdl_native_window_from_options(s, so, NULL);
  flight_free_sdl_host_options(so);
  CHECK(exercise(s, sa, sb) == 0);
#endif
#ifdef FLIGHT_HOST_WINIT
  FlightNativeEventLoop *w = flight_create_winit_native_event_loop();
  void *wo = flight_create_winit_host_options("winit wait", 120, 90, true);
  CHECK(w && wo && flight_set_winit_host_options_render_backend(wo, 2));
  FlightNativeWindow *wa = flight_create_winit_native_window_from_options(w, wo, NULL);
  FlightNativeWindow *wb = flight_create_winit_native_window_from_options(w, wo, NULL);
  flight_free_winit_host_options(wo);
  CHECK(exercise(w, wa, wb) == 0);
#endif
  puts("flight-ffi native wait: ok");
  return 0;
}
