/* Strict-C proof for MIDI's shared port carriers. Unbound ports carry metadata and signal payloads,
 * while provider-dependent operations fail closed. MidiPort variants clone their shared input or
 * output handle, so the variants remain valid after the original handles are released. */

#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "flight_ffi.h"

struct CallbackProbe {
  int calls;
  int releases;
};

static int failures = 0;

static void check(bool ok, const char *what) {
  if (!ok) {
    printf("flight-ffi MIDI port carriers: FAILED %s\n", what);
    failures += 1;
  }
}

static void on_port(void *ctx, void *payload) {
  struct CallbackProbe *probe = ctx;
  check(payload != NULL, "callback receives a borrowed MidiPort");
  void *outcome = flight_get_midi_port_connection(payload);
  check(outcome != NULL, "borrowed MidiPort reaches a provider-dependent consumer");
  check(flight_get_midi_port_connection_outcome_reason(outcome) == 2,
        "unbound port reports operation-failed");
  flight_free_midi_port_connection_outcome(outcome);
  probe->calls += 1;
}

static void release_callback(void *ctx) {
  struct CallbackProbe *probe = ctx;
  probe->releases += 1;
}

int main(void) {
  void *access = flight_create_midi_access();
  check(access != NULL, "create unbound MIDI access carrier");
  void *input_ports = flight_get_midi_access_input_ports(access);
  void *output_ports = flight_get_midi_access_output_ports(access);
  check(input_ports != NULL && output_ports != NULL,
        "unbound access returns inspectable outcomes");
  check(flight_get_midi_access_input_ports_result_reason(input_ports) == 2 &&
            flight_get_midi_access_output_ports_result_reason(output_ports) == 2,
        "unbound access reports operation-failed");
  check(!flight_get_midi_access_input_ports_result_has_ports(input_ports) &&
            !flight_get_midi_access_output_ports_result_has_ports(output_ports),
        "unbound access publishes no live ports");
  flight_get_midi_access_input_ports_result_free(input_ports);
  flight_get_midi_access_output_ports_result_free(output_ports);
  flight_free_midi_access_ref(access);

  void *input = flight_create_midi_input_port();
  void *output = flight_create_midi_output_port();
  check(input != NULL && output != NULL, "create shared metadata carriers");
  check(flight_get_midi_input_port_type_(input) == 0,
        "input carrier has the input discriminant");
  check(flight_get_midi_output_port_type_(output) == 1,
        "output carrier has the output discriminant");
  check(flight_set_midi_input_port_id(input, "keyboard") &&
            flight_set_midi_output_port_id(output, "synth"),
        "write port metadata through shared handles");
  char *input_id = flight_get_midi_input_port_id(input);
  char *output_id = flight_get_midi_output_port_id(output);
  check(input_id != NULL && strcmp(input_id, "keyboard") == 0,
        "read input metadata");
  check(output_id != NULL && strcmp(output_id, "synth") == 0,
        "read output metadata");
  flight_free_string(input_id);
  flight_free_string(output_id);

  void *input_port = flight_create_midi_port_from_input(input);
  void *output_port = flight_create_midi_port_from_output(output);
  check(input_port != NULL && output_port != NULL,
        "clone shared handles into MidiPort variants");
  flight_free_midi_input_port_ref(input);
  flight_free_midi_output_port_ref(output);

  void *owner = flight_create_midi_port_state_subscription();
  void *signal = flight_retain_midi_port_state_subscription_on_midi_port_state_change(owner);
  struct CallbackProbe probe = {0};
  void *connection = flight_connect_midi_port_signal(
      signal, on_port, &probe, release_callback, 0, false, NULL);
  check(owner != NULL && signal != NULL && connection != NULL,
        "connect the MIDI port signal");
  flight_emit_midi_port_signal(signal, input_port);
  flight_emit_midi_port_signal(signal, output_port);
  check(probe.calls == 2, "both variants remain live after original handle release");

  flight_disconnect_signal_connection(connection);
  check(probe.releases == 1, "disconnect releases callback context once");
  flight_free_signal_connection(connection);
  flight_free_midi_port_signal(signal);
  flight_free_midi_port_state_subscription_ref(owner);
  flight_free_midi_port(input_port);
  flight_free_midi_port(output_port);

  check(flight_get_midi_access_request_outcome_access(NULL) == NULL,
        "NULL request outcome has no access handle");
  check(flight_create_midi_port_from_input(NULL) == NULL &&
            flight_create_midi_port_from_output(NULL) == NULL,
        "NULL port handles produce no variants");

  if (failures != 0) {
    return 1;
  }
  puts("flight-ffi MIDI port carriers: ok");
  return 0;
}
