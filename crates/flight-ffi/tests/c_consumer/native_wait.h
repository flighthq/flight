/* Shared by the strict SDL and winit consumers on private X11 displays. */
#include <stdlib.h>

static double pump_clock(void) {
  struct timespec now;
  timespec_get(&now, TIME_UTC);
  return (double)now.tv_sec + (double)now.tv_nsec / 1e9;
}

static int wake_worker(void *value) {
  const struct timespec delay = {0, 50000000};
  thrd_sleep(&delay, NULL);
  return flight_wake_native_event_loop(value) ? 0 : 1;
}

static int input_worker(void *command) {
  const struct timespec delay = {0, 50000000};
  thrd_sleep(&delay, NULL);
  return system(command);
}

static int check_wait(void *host, FlightNativeWake *wake, int (*pump)(void *, uint32_t),
                      uintptr_t window) {
  CHECK(wake != NULL);
  CHECK(pump(host, 0) == 0);
  /* Drain map/expose traffic before measuring an idle turn. */
  for (int i = 0; i < 32; ++i) {
    double start = pump_clock();
    CHECK(pump(host, 50) == 0);
    if (pump_clock() - start >= 0.04) break;
  }
  CHECK(flight_wake_native_event_loop(wake));
  double start = pump_clock();
  CHECK(pump(host, 1000) == 0);
  CHECK(pump_clock() - start < 0.5);
  start = pump_clock();
  int turns = 0;
  while (pump_clock() - start < 0.9) {
    CHECK(++turns <= 5);
    CHECK(pump(host, 1000) == 0);
  }
  CHECK(pump_clock() - start < 2.1);
  thrd_t thread;
  CHECK(thrd_create(&thread, wake_worker, wake) == thrd_success);
  start = pump_clock();
  CHECK(pump(host, 1000) == 0);
  double elapsed = pump_clock() - start;
  int result;
  CHECK(thrd_join(thread, &result) == thrd_success && result == 0);
  CHECK(elapsed >= 0.025 && elapsed < 0.5);
  char command[128];
  snprintf(command, sizeof(command), "xdotool mousemove --window %lu 7 11", (unsigned long)window);
  CHECK(thrd_create(&thread, input_worker, command) == thrd_success);
  start = pump_clock();
  CHECK(pump(host, 1000) == 0);
  double input = pump_clock() - start;
  CHECK(thrd_join(thread, &result) == thrd_success && result == 0);
  CHECK(input >= 0.025 && input < 0.5);
  fprintf(stderr, "idle turns %d, worker wake %.3f s, input %.3f s\n", turns, elapsed, input);
  return 0;
}
