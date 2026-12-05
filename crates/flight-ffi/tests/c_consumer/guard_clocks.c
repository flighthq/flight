// A C caller enables the net and physics3d guards with its own clock and sees each guard retain the
// clock until the guards are disabled or their state freed, which releases its context once.

#include <stdbool.h>
#include <stddef.h>
#include <stdio.h>

#include "flight_ffi.h"

struct clock_context {
  int releases;
};

static bool check(bool condition, const char *message) {
  if (!condition) {
    fprintf(stderr, "guard clocks: %s\n", message);
  }
  return condition;
}

static double clock_now(void *ctx) {
  (void)ctx;
  return 42.0;
}

static void release_clock(void *ctx) {
  struct clock_context *context = ctx;
  context->releases += 1;
}

int main(void) {
  bool ok = true;
  void *log_state = flight_create_log_state();

  struct clock_context net_clock = {0};
  void *net = flight_create_net_state();
  ok &= check(!flight_are_net_guards_enabled(net), "net guards start disabled");
  flight_enable_net_guards(net, log_state, clock_now, &net_clock, release_clock);
  ok &= check(flight_are_net_guards_enabled(net) && net_clock.releases == 0,
              "enabled net guards retain their clock");
  flight_disable_net_guards(net);
  ok &= check(!flight_are_net_guards_enabled(net) && net_clock.releases == 1,
              "disabling the net guards releases the clock once");
  flight_free_net_state(net);
  ok &= check(net_clock.releases == 1, "freeing the state releases nothing twice");

  struct clock_context physics_clock = {0};
  void *guards = flight_create_physics_3d_guard_state();
  flight_enable_physics_3d_guards(guards, log_state, clock_now, &physics_clock, release_clock);
  ok &= check(flight_are_physics_3d_guards_enabled(guards) && physics_clock.releases == 0,
              "enabled physics3d guards retain their clock");
  flight_free_physics3_dguard_state(guards);
  ok &= check(physics_clock.releases == 1, "freeing the guard state releases the clock once");

  flight_free_log_state_ref(log_state);
  if (!ok) {
    return 1;
  }
  printf("flight-ffi guard clocks: ok\n");
  return 0;
}
