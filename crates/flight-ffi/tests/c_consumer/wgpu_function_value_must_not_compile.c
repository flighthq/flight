#include "flight_ffi.h"

/* Each WGPU callable value is its own opaque C type: none is accepted where another is expected. */

void runner_slot_refuses_a_velocity_writer(void *state, FlightWgpuVelocityWriter *writer) {
  flight_register_wgpu_effect(state, "x-flight-writer", writer, NULL);
}

void resolver_slot_refuses_a_runner(void *state, FlightWgpuEffectRunner *runner) {
  flight_register_wgpu_effect(state, "x-flight-runner", runner, runner);
}

void runner_free_refuses_a_velocity_writer(FlightWgpuVelocityWriter *writer) {
  flight_free_wgpu_effect_runner(writer);
}

void shape_rasterizer_slot_refuses_a_velocity_writer(void *state, FlightWgpuVelocityWriter *writer) {
  flight_register_wgpu_shape_rasterizer(state, writer);
}

void shape_rasterizer_free_refuses_a_runner(FlightWgpuEffectRunner *runner) {
  flight_free_wgpu_shape_rasterizer(runner);
}
