/* SDK handler and runner functions cross as owned values of their callable alias. Each value is
 * registered under a caller-chosen kind, read back through the registry, and released exactly once:
 * registries clone what they are given, so every value is freed right after registration. */

#include <stdbool.h>
#include <stdio.h>
#include <string.h>

#include "flight_ffi.h"

static int failures = 0;

static void check(bool ok, const char *what) {
  if (!ok) {
    printf("flight-ffi function values: FAILED %s\n", what);
    failures += 1;
  }
}

static void check_lottie_layer_handler(void) {
  void *registry = flight_create_lottie_registry();
  void *handler = flight_lottie_shape_layer_handler();
  check(handler != NULL, "lottie shape layer handler value");
  flight_register_lottie_layer_handler(registry, 99, handler);
  flight_free_lottie_layer_handler(handler);
  void *registered = flight_get_lottie_layer_handler(registry, 99);
  check(registered != NULL, "lottie registry holds the registered value");
  flight_free_lottie_layer_handler(registered);
  check(flight_unregister_lottie_layer_handler(registry, 99), "lottie unregister removes it");
  check(!flight_unregister_lottie_layer_handler(registry, 99), "lottie unregister is exact");
  void *missing = flight_get_lottie_layer_handler(registry, 99);
  check(missing == NULL, "an unregistered kind reads NULL");
  flight_register_lottie_layer_handler(registry, 99, missing);
  check(!flight_unregister_lottie_layer_handler(registry, 99), "a NULL handler value is refused");
  flight_free_lottie_registry(registry);
}

static void check_spine_section_handler(void) {
  void *registry = flight_create_spine_binary_registry();
  size_t before = flight_get_spine_binary_registry_section_handlers_len(registry);
  void *handler = flight_skip_spine_binary_events_section();
  check(handler != NULL, "spine skip section handler value");
  flight_register_spine_binary_section_handler(registry, "x-flight-events", handler);
  flight_free_spine_binary_section_handler(handler);
  size_t after = flight_get_spine_binary_registry_section_handlers_len(registry);
  check(after == before + 1, "spine registry gains one section handler");
  bool found = false;
  for (size_t index = 0; index < after; index += 1) {
    void *entry = flight_get_spine_binary_registry_section_handlers_at(registry, index);
    char *kind = flight_get_spine_binary_section_handler_entry_kind(entry);
    if (kind != NULL && strcmp(kind, "x-flight-events") == 0) {
      found = true;
    }
    flight_free_string(kind);
  }
  check(found, "spine registry names the registered kind");
  flight_free_spine_binary_registry(registry);
}

static void check_dragon_bones_readers(void) {
  void *registry = flight_create_dragon_bones_registry();
  FlightDragonBonesSectionHandler *section = flight_get_dragon_bones_bones_section_reader();
  FlightDragonBonesTimelineHandler *timeline = flight_get_dragon_bones_bone_timeline_reader();
  check(registry != NULL && section != NULL && timeline != NULL, "DragonBones typed readers");
  flight_register_dragon_bones_section_handler(registry, "bone", section);
  flight_register_dragon_bones_timeline_handler(registry, "bone", timeline);
  flight_free_dragon_bones_section_handler(section);
  flight_free_dragon_bones_timeline_handler(timeline);
  flight_free_dragon_bones_registry(registry);
}

static void check_spine_json_readers(void) {
  void *registry = flight_create_spine_json_registry();
  FlightSpineJsonSectionHandler *section = flight_get_spine_json_bones_section_reader();
  FlightSpineJsonTimelineHandler *timeline = flight_get_spine_json_bone_timeline_reader();
  check(registry != NULL && section != NULL && timeline != NULL, "spine JSON typed readers");
  flight_register_spine_json_section_handler(registry, "bones", section);
  flight_register_spine_json_timeline_handler(registry, "bone", timeline);
  flight_free_spine_json_section_handler(section);
  flight_free_spine_json_timeline_handler(timeline);
  flight_free_spine_json_registry(registry);
}

static void check_shape_bounds_handler_field(void) {
  void *state = flight_create_shape_bounds_state();
  flight_register_default_shape_bounds_commands(state);
  void *default_circle = flight_get_shape_bounds_command(state, "drawCircle");
  void *default_fill = flight_get_shape_bounds_command_fill_bounds(default_circle);
  check(default_fill != NULL, "the default drawCircle command reads its fill handler");
  flight_free_shape_bounds_command_handler(default_fill);
  flight_free_shape_bounds_command(default_circle);
  check(flight_create_shape_bounds_command(NULL) == NULL, "a NULL key builds no command");
  void *command = flight_create_shape_bounds_command("x-flight-circle");
  check(command != NULL, "command constructor");
  check(!flight_has_shape_bounds_command_fill_bounds(command), "a new command has no fill handler");
  void *absent = flight_get_shape_bounds_command_fill_bounds(command);
  check(absent == NULL, "absent handler reads NULL");
  flight_free_shape_bounds_command_handler(absent);
  void *circle = flight_default_shape_bounds_draw_circle();
  check(flight_set_shape_bounds_command_fill_bounds(command, circle), "set fill handler");
  check(!flight_set_shape_bounds_command_stroke_bounds(command, NULL), "NULL handler is refused");
  flight_free_shape_bounds_command_handler(circle);
  flight_register_shape_bounds_command(state, command);
  void *registered = flight_get_shape_bounds_command(state, "x-flight-circle");
  check(registered != NULL, "registered command reads back");
  check(flight_has_shape_bounds_command_fill_bounds(registered), "registered fill handler");
  check(!flight_has_shape_bounds_command_stroke_bounds(registered), "no stroke handler");
  void *read = flight_get_shape_bounds_command_fill_bounds(registered);
  check(read != NULL, "fill handler reads as an owned value");
  flight_free_shape_bounds_command_handler(read);
  check(flight_clear_shape_bounds_command_fill_bounds(registered), "clear fill handler");
  check(!flight_has_shape_bounds_command_fill_bounds(registered), "cleared fill handler");
  flight_free_shape_bounds_command(registered);
  flight_free_shape_bounds_state_ref(state);
}

static void check_wgpu_function_values(void) {
  FlightWgpuEffectRunner *runner = flight_wgpu_blur_effect_runner();
  check(runner != NULL, "wgpu blur effect runner value");
  flight_free_wgpu_effect_runner(runner);
  flight_free_wgpu_effect_runner(NULL);
  FlightWgpuVelocityWriter *writer = flight_wgpu_node2d_velocity_writer();
  check(writer != NULL, "wgpu velocity writer value");
  flight_free_wgpu_velocity_writer(writer);
}

int main(void) {
  check_lottie_layer_handler();
  check_spine_section_handler();
  check_dragon_bones_readers();
  check_spine_json_readers();
  check_shape_bounds_handler_field();
  check_wgpu_function_values();
  if (failures != 0) {
    return 1;
  }
  printf("flight-ffi function values: ok\n");
  return 0;
}
