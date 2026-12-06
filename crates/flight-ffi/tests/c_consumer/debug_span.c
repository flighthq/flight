/* measureDebugSpan from C over its one C instantiation, T = i32 (flight_measure_debug_span). The
 * span samples the caller's clock once when it opens and once when it closes, runs the work once
 * between them, and writes the work's result. While a debug session is active it reports one Debug
 * entry on its channel, timestamped at the close, whose elapsedMs the JSON console sink prints to
 * stdout for the harness to check. With debug disabled the work still runs and nothing is
 * reported. Invalid inputs are refused before the clock or the work runs. */

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "flight_ffi.h"

static int failures = 0;

static void check(bool ok, const char *what) {
  if (!ok) {
    printf("flight-ffi debug span: FAILED %s\n", what);
    failures += 1;
  }
}

enum { LOG_LEVEL_DEBUG = 4 };

struct work {
  int clock_reads;
  int runs;
  int reads_when_run;
  const double *times;
};

static double read_clock(void *context) {
  struct work *work = context;
  double now = work->times[work->clock_reads];
  work->clock_reads += 1;
  return now;
}

static int32_t run_work(void *context) {
  struct work *work = context;
  work->runs += 1;
  work->reads_when_run = work->clock_reads;
  return 42 + work->runs;
}

static size_t count_entries(void *memory) {
  void *entries = flight_vec_log_entry_create();
  flight_get_memory_log_sink_entries(entries, memory);
  size_t count = flight_vec_log_entry_len(entries);
  flight_vec_log_entry_free(entries);
  return count;
}

int main(void) {
  void *state = flight_create_debug_state();
  void *log_state = flight_create_log_state();
  void *memory = flight_create_memory_log_sink(8);
  void *memory_sink = flight_get_memory_log_sink_sink(memory);
  flight_add_log_sink(log_state, memory_sink);
  flight_free_log_sink(memory_sink);

  /* Disabled: the work runs once and its result is written, the clock opens once, nothing logs. */
  const double disabled_times[] = {1.0};
  struct work disabled = {0, 0, 0, disabled_times};
  int32_t result = -1;
  check(flight_measure_debug_span(state, log_state, "compute", "test", read_clock, run_work,
                                  &disabled, &result),
        "a span runs with debug disabled");
  check(result == 43 && disabled.runs == 1, "a disabled span still runs the work once");
  check(disabled.clock_reads == 1, "a disabled span samples the clock once");
  check(count_entries(memory) == 0, "a disabled span reports nothing");

  /* Enabled with a JSON console sink: one Debug entry with the measured elapsed time. */
  void *formatter = flight_create_json_log_formatter(log_state);
  void *console_options = flight_create_console_log_sink_options();
  check(flight_set_console_log_sink_options_formatter(console_options, formatter),
        "the console sink takes the JSON formatter");
  void *console = flight_create_console_log_sink(log_state, console_options);
  void *options = flight_create_debug_options();
  check(flight_set_debug_options_sink(options, console), "the debug session takes the sink");
  flight_enable_debug(state, log_state, options);
  check(flight_is_debug_enabled(state), "the debug session is enabled");

  const double enabled_times[] = {10.0, 17.25};
  struct work enabled = {0, 0, 0, enabled_times};
  result = -1;
  check(flight_measure_debug_span(state, log_state, "compute", "test", read_clock, run_work,
                                  &enabled, &result),
        "a span runs with debug enabled");
  check(result == 43 && enabled.runs == 1, "an enabled span returns the work's result");
  check(enabled.clock_reads == 2 && enabled.reads_when_run == 1,
        "the clock opens before the work and closes after it");

  void *entries = flight_vec_log_entry_create();
  flight_get_memory_log_sink_entries(entries, memory);
  check(flight_vec_log_entry_len(entries) == 1, "an enabled span reports one entry");
  void *entry = flight_vec_log_entry_get(entries, 0);
  char *channel = flight_get_log_entry_channel(entry);
  check(channel != NULL && strcmp(channel, "test") == 0, "the entry is on the span's channel");
  flight_free_string(channel);
  check(flight_get_log_entry_level(entry) == LOG_LEVEL_DEBUG, "the entry is a Debug entry");
  check(flight_get_log_entry_timestamp_ms(entry) == 17.25, "the entry is stamped at the close");
  flight_vec_log_entry_free(entries);

  /* Refusals: nothing is sampled or run, and the result is left alone. */
  const double unused_times[] = {0.0};
  struct work refused = {0, 0, 0, unused_times};
  result = -7;
  check(!flight_measure_debug_span(NULL, log_state, "compute", NULL, read_clock, run_work,
                                   &refused, &result),
        "a NULL debug state is refused");
  check(!flight_measure_debug_span(state, NULL, "compute", NULL, read_clock, run_work, &refused,
                                   &result),
        "a NULL log state is refused");
  check(!flight_measure_debug_span(state, log_state, NULL, NULL, read_clock, run_work, &refused,
                                   &result),
        "a NULL name is refused");
  check(!flight_measure_debug_span(state, log_state, "\xff", NULL, read_clock, run_work,
                                   &refused, &result),
        "an invalid UTF-8 name is refused");
  check(!flight_measure_debug_span(state, log_state, "compute", "\xff", read_clock, run_work,
                                   &refused, &result),
        "an invalid UTF-8 channel is refused");
  check(!flight_measure_debug_span(state, log_state, "compute", NULL, NULL, run_work, &refused,
                                   &result),
        "a NULL clock is refused");
  check(!flight_measure_debug_span(state, log_state, "compute", NULL, read_clock, NULL, &refused,
                                   &result),
        "a NULL work callback is refused");
  check(!flight_measure_debug_span(state, log_state, "compute", NULL, read_clock, run_work,
                                   &refused, NULL),
        "a NULL result is refused");
  check(refused.clock_reads == 0 && refused.runs == 0 && result == -7,
        "a refused span samples nothing, runs nothing and writes nothing");
  check(count_entries(memory) == 1, "a refused span reports nothing");

  /* After the session ends, spans run unreported again. */
  flight_disable_debug(state, log_state);
  check(!flight_is_debug_enabled(state), "the debug session is disabled");
  const double after_times[] = {30.0};
  struct work after = {0, 0, 0, after_times};
  check(flight_measure_debug_span(state, log_state, "compute", NULL, read_clock, run_work, &after,
                                  &result),
        "a span runs after the session ends");
  check(result == 43 && after.clock_reads == 1, "the ended session only samples the open");
  check(count_entries(memory) == 1, "a span after the session reports nothing");

  flight_free_debug_options(options);
  flight_free_log_sink(console);
  flight_free_console_log_sink_options(console_options);
  flight_free_log_formatter(formatter);
  flight_free_memory_log_sink(memory);
  flight_free_log_state_ref(log_state);
  flight_free_debug_state_ref(state);
  if (failures != 0) {
    return 1;
  }
  printf("flight-ffi debug span: ok\n");
  return 0;
}
