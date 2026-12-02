/* Strict C authoring of a statechart. Each record is built by its constructor and copied into its
 * parent through a typed list handle, so every record and list is freed by the caller right after
 * use. The chart is one shared handle: an instance runs it, and lookups lock it. */

#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>

#include "flight_ffi.h"

static int check(int ok, const char *what) {
  if (!ok) {
    printf("flight-ffi statechart authoring: FAILED %s\n", what);
  }
  return ok;
}

int main(void) {
  int ok = 1;
  uint32_t greater_than = (uint32_t)flight_statechart_comparison("GreaterThan");
  uint32_t number = (uint32_t)flight_statechart_input_kind("Number");

  void *speed = flight_create_statechart_input(number, 0.0);
  ok &= check(flight_set_statechart_input_name(speed, "speed"), "the input is named");
  void *inputs = flight_vec_statechart_input_create();
  flight_vec_statechart_input_push(inputs, speed);
  flight_free_statechart_input(speed);

  void *fast = flight_create_statechart_condition(0, greater_than, 0.5);
  void *conditions = flight_vec_statechart_condition_create();
  flight_vec_statechart_condition_push(conditions, fast);
  flight_free_statechart_condition(fast);
  void *to_run = flight_create_statechart_transition(1, 0.0, -1.0, conditions);
  flight_vec_statechart_condition_free(conditions);
  ok &= check(flight_get_statechart_transition_target_state_index(to_run) == 1, "transition");

  void *transitions = flight_vec_statechart_transition_create();
  flight_vec_statechart_transition_push(transitions, to_run);
  flight_free_statechart_transition(to_run);
  void *empty = flight_vec_statechart_transition_create();
  void *idle = flight_create_statechart_state("Statechart.Atomic", transitions);
  void *run = flight_create_statechart_state("Statechart.Atomic", empty);
  flight_vec_statechart_transition_free(transitions);
  flight_vec_statechart_transition_free(empty);
  ok &= check(flight_create_statechart_state(NULL, empty) == NULL, "a NULL state kind is refused");

  void *states = flight_vec_statechart_state_create();
  flight_vec_statechart_state_push(states, idle);
  flight_vec_statechart_state_push(states, run);
  flight_free_statechart_state(idle);
  flight_free_statechart_state(run);
  void *region = flight_create_statechart_region(0, states);
  flight_vec_statechart_state_free(states);
  void *regions = flight_vec_statechart_region_create();
  flight_vec_statechart_region_push(regions, region);
  flight_free_statechart_region(region);

  void *chart = flight_create_statechart(inputs, regions);
  flight_vec_statechart_input_free(inputs);
  flight_vec_statechart_region_free(regions);
  ok &= check(chart != NULL, "chart");
  ok &= check(flight_get_statechart_input_index(chart, "speed") == 0 &&
                  flight_get_statechart_input_index(chart, "missing") == -1,
              "inputs are found by name on the shared chart");

  void *instance = flight_create_statechart_instance(chart);
  flight_free_statechart_raw_ref(chart);
  ok &= check(flight_get_statechart_region_state(instance, 0) == 0, "starts in the initial state");
  flight_advance_statechart_instance(instance, 16.0);
  ok &= check(flight_get_statechart_region_state(instance, 0) == 0, "the condition is unmet");
  flight_set_statechart_number_input(instance, 0, 1.0);
  flight_advance_statechart_instance(instance, 16.0);
  ok &= check(flight_get_statechart_region_state(instance, 0) == 1,
              "the instance runs the chart after the caller released its handle");
  flight_free_statechart_instance_raw_ref(instance);

  if (ok) {
    printf("flight-ffi statechart authoring: ok\n");
  }
  return ok ? 0 : 1;
}
