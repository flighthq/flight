/* C builds log payloads from their generated variant constructors (a message, or a record filled one
 * LogValue at a time), and every flight_log* function takes ownership of the payload it is given.
 * A memory sink's own sink is read back as an owned LogSink, wrapped in a filter sink whose predicate
 * is a C callback, and installed with flight_set_log_sink; the entries it kept read back through a
 * caller-owned Vec<LogEntry> handle. A call refused for another argument still frees the payload it
 * was given, and the predicate's release may log to the state that dropped the sink. */

#include <stdbool.h>
#include <stddef.h>
#include <stdio.h>
#include <string.h>

#include "flight_ffi.h"

struct PredicateProbe {
  int calls;
  int releases;
  void *state;
};

static int failures = 0;

static void check(bool ok, const char *what) {
  if (!ok) {
    printf("flight-ffi log values: FAILED %s\n", what);
    failures += 1;
  }
}

static bool keep_entry(void *ctx, void *entry) {
  struct PredicateProbe *probe = ctx;
  probe->calls += 1;
  char *channel = flight_get_log_entry_channel(entry);
  bool keep = channel == NULL || strcmp(channel, "drop") != 0;
  flight_free_string(channel);
  return keep;
}

static void *message(const char *text);

static void release_predicate(void *ctx) {
  struct PredicateProbe *probe = ctx;
  probe->releases += 1;
  /* The state dropped this sink with its lock released, so logging to it here cannot deadlock. */
  if (probe->state != NULL) {
    flight_log_info(probe->state, 11.0, message("released"), NULL);
  }
}

static void *message(const char *text) {
  void *data = flight_create_log_data_from_message(text);
  void *payload = flight_create_log_data_or_provider_from_data(data);
  flight_free_log_data(data);
  return payload;
}

static void *record(void) {
  void *data = flight_create_log_data_from_record();
  void *count = flight_create_log_value_from_number(3.0);
  void *name = flight_create_log_value_from_str("atlas");
  check(flight_insert_log_data_record_value(data, "count", count), "insert a number field");
  check(flight_insert_log_data_record_value(data, "name", name), "insert a text field");
  check(!flight_insert_log_data_record_value(data, NULL, name), "a NULL key is refused");
  check(!flight_insert_log_data_record_value(data, "name", NULL), "a NULL value is refused");
  flight_free_log_value(count);
  flight_free_log_value(name);
  void *payload = flight_create_log_data_or_provider_from_data(data);
  flight_free_log_data(data);
  return payload;
}

int main(void) {
  void *state = flight_create_log_state();
  struct PredicateProbe probe = {0, 0, state};
  void *memory = flight_create_memory_log_sink(8);
  void *memory_sink = flight_get_memory_log_sink_sink(memory);
  check(memory_sink != NULL, "read the memory sink's own sink");
  check(flight_get_memory_log_sink_sink(NULL) == NULL, "a NULL record has no sink");
  void *filter = flight_create_filter_log_sink(memory_sink, keep_entry, &probe, release_predicate);
  check(filter != NULL, "wrap the memory sink in a C predicate");
  flight_free_log_sink(memory_sink);
  flight_set_log_sink(state, filter);
  flight_free_log_sink(filter);

  void *text_message = flight_create_log_data_from_message("not a record");
  void *value = flight_create_log_value_from_null();
  check(!flight_insert_log_data_record_value(text_message, "key", value),
        "a message LogData takes no record field");
  check(flight_create_log_data_from_message(NULL) == NULL, "NULL text builds no message");
  check(flight_create_log_data_or_provider_from_data(NULL) == NULL, "NULL data builds no payload");
  flight_free_log_value(value);
  flight_free_log_data(text_message);

  flight_log_info(state, 5.0, message("loaded"), NULL);
  flight_log_warn(state, 6.0, record(), "asset");
  flight_log_error(state, 7.0, message("filtered"), "drop");
  void *info = flight_parse_log_level("info");
  check(info != NULL, "parse a level name");
  check(flight_log_once(state, 8.0, "once", info, message("first"), NULL), "log once emits");
  check(!flight_log_once(state, 9.0, "once", info, message("again"), NULL),
        "log once suppresses a repeated key");
  flight_free_log_level(info);
  check(probe.calls == 4, "the predicate sees every emitted entry");

  /* Refused calls consume their payload too; LeakSanitizer fails the run if one is kept. */
  void *context = flight_create_log_context();
  void *level = flight_parse_log_level("warn");
  flight_log_with(state, 7.5, NULL, level, message("no context"));
  flight_log_with(state, 7.5, context, NULL, message("no level"));
  flight_log_warn(state, 7.5, message("bad channel"), "\xff");
  flight_free_log_level(level);
  flight_free_log_context(context);
  check(probe.calls == 4, "a refused call emits nothing");

  void *entries = flight_vec_log_entry_create();
  flight_get_memory_log_sink_entries(entries, memory);
  check(flight_vec_log_entry_len(entries) == 3, "the memory sink keeps the entries the filter passes");
  if (flight_vec_log_entry_len(entries) == 3) {
    void *warn = flight_vec_log_entry_get(entries, 1);
    char *channel = flight_get_log_entry_channel(warn);
    check(channel != NULL && strcmp(channel, "asset") == 0, "the record entry keeps its channel");
    flight_free_string(channel);
    check(flight_get_log_entry_timestamp_ms(warn) == 6.0, "the record entry keeps its timestamp");
    check(flight_get_log_entry_level(warn) == 2, "the record entry is Warn");
    check(flight_get_log_entry_timestamp_ms(flight_vec_log_entry_get(entries, 2)) == 8.0,
          "log once wrote the first entry only");
  }

  flight_set_log_sink(state, NULL);
  check(probe.releases == 1, "clearing the sink releases the predicate context once");
  flight_log_info(state, 10.0, message("unrouted"), NULL);
  flight_get_memory_log_sink_entries(entries, memory);
  check(flight_vec_log_entry_len(entries) == 3, "a cleared sink routes nothing");
  check(probe.calls == 4, "a cleared sink calls no predicate");

  flight_vec_log_entry_free(entries);
  flight_free_memory_log_sink(memory);
  flight_free_log_state_ref(state);
  check(probe.releases == 1, "the predicate context is released exactly once");
  if (failures != 0) {
    return 1;
  }
  printf("flight-ffi log values: ok\n");
  return 0;
}
