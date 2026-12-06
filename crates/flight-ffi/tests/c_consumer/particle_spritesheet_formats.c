/* Format registries driven from C. A particle registry lists its built-in kinds in registration
 * order, appends a kind registered from C with a codec cloned from another registry, parses a
 * Starling PEX config through that vendor kind, and drops it again when unregistered. A particle
 * registry also accepts a codec borrowed from itself, under a new kind or its own. A spritesheet
 * registry dispatches TexturePacker JSON to a cloned built-in entry registered under a vendor kind,
 * reports that kind among its formats, and stops once it is unregistered. */

#include <stdbool.h>
#include <stddef.h>
#include <stdio.h>
#include <string.h>

#include "flight_ffi.h"

static int failures = 0;

static void check(bool ok, const char *what) {
  if (!ok) {
    printf("flight-ffi particle spritesheet formats: FAILED %s\n", what);
    failures += 1;
  }
}

static bool kinds_are(void *kinds, const char *const *expected, size_t count) {
  bool ok = flight_vec_string_len(kinds) == count;
  for (size_t index = 0; index < flight_vec_string_len(kinds); index += 1) {
    char *kind = flight_vec_string_get(kinds, index);
    if (index >= count || kind == NULL || strcmp(kind, expected[index]) != 0) {
      printf("kind %zu: %s\n", index, kind == NULL ? "(null)" : kind);
      ok = false;
    }
    flight_free_string(kind);
  }
  return ok;
}

static bool contains_kind(void *kinds, const char *wanted) {
  bool found = false;
  for (size_t index = 0; index < flight_vec_string_len(kinds); index += 1) {
    char *kind = flight_vec_string_get(kinds, index);
    found = found || (kind != NULL && strcmp(kind, wanted) == 0);
    flight_free_string(kind);
  }
  return found;
}

static const char PEX[] =
    "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<particleEmitterConfig>\n"
    "<attribute name=\"maxParticles\" value=\"250\"/>\n"
    "<attribute name=\"emitterType\" value=\"0\"/>\n"
    "<attribute name=\"duration\" value=\"-1\"/>\n"
    "<attribute name=\"particleLifespan\" value=\"1.5\"/>\n"
    "<attribute name=\"speed\" value=\"80\"/>\n"
    "</particleEmitterConfig>";

static void check_particles(void) {
  void *built_ins = flight_create_particle_format_registry();
  flight_register_built_in_particle_formats(built_ins);
  void *kinds = flight_vec_string_create();
  flight_get_registered_particle_formats(kinds, built_ins);
  const char *const built_in_kinds[] = {"Libgdx", "StarlingPex", "ParticleDesigner",
                                        "Unity",  "Pixi",        "Spine"};
  check(kinds_are(kinds, built_in_kinds, 6), "the built-in particle kinds are listed in order");

  /* A vendor kind in a separate registry, with a codec cloned from the built-ins. */
  void *registry = flight_create_particle_format_registry();
  flight_get_registered_particle_formats(kinds, registry);
  check(flight_vec_string_len(kinds) == 0, "a new registry lists no kinds and clears the list");
  void *refused = flight_parse_registered_particle_format(registry, PEX, "VendorPex", NULL);
  check(refused != NULL && flight_get_particle_config_parse_result_diagnostics_len(refused) == 1,
        "an unregistered kind is refused with one diagnostic");
  flight_free_particle_config_parse_result(refused);
  void *codec = (void *)flight_get_particle_format_codec(built_ins, "StarlingPex");
  check(codec != NULL, "the built-in Starling PEX codec is found");
  flight_register_particle_format(registry, "VendorPex", codec);
  flight_register_particle_format(registry, NULL, codec);
  flight_register_particle_format(registry, "Refused", NULL);
  flight_get_registered_particle_formats(kinds, registry);
  const char *const vendor_kinds[] = {"VendorPex"};
  check(kinds_are(kinds, vendor_kinds, 1), "only the vendor kind is registered");

  void *parsed = flight_parse_registered_particle_format(registry, PEX, "VendorPex", NULL);
  char *format = flight_get_particle_config_parse_result_format(parsed);
  check(format != NULL && strcmp(format, "VendorPex") == 0 &&
            flight_get_particle_config_parse_result_diagnostics_len(parsed) == 0,
        "the vendor kind parses cleanly under its own name");
  flight_free_string(format);
  void *config = (void *)flight_get_particle_config_parse_result_config(parsed);
  check(config != NULL && flight_get_particle_emitter_config_max_particles(config) == 250.0f &&
            flight_get_particle_emitter_config_lifetime_min(config) == 1.5f,
        "the vendor kind dispatches to the Starling PEX codec");
  check(flight_get_particle_config_parse_result_config(NULL) == NULL, "a NULL result has no config");
  flight_free_particle_config_parse_result(parsed);

  check(flight_unregister_particle_format(registry, "VendorPex") &&
            !flight_unregister_particle_format(registry, "VendorPex"),
        "the vendor kind is unregistered once");
  flight_get_registered_particle_formats(kinds, registry);
  void *gone = flight_parse_registered_particle_format(registry, PEX, "VendorPex", NULL);
  check(flight_vec_string_len(kinds) == 0 && gone != NULL &&
            flight_get_particle_config_parse_result_diagnostics_len(gone) == 1,
        "an unregistered vendor kind is gone and its parse is refused");
  flight_free_particle_config_parse_result(gone);
  flight_get_registered_particle_formats(NULL, registry);
  flight_get_registered_particle_formats(kinds, NULL);

  /* A codec borrowed from a registry may be registered back into that same registry: it is copied
   * out before the registry is borrowed for writing. A borrowed codec is valid only until the next
   * registration, which may move the registry's storage, so it is fetched again each time. */
  const void *own_codec = flight_get_particle_format_codec(built_ins, "StarlingPex");
  flight_register_particle_format(built_ins, "SameRegistryPex", (void *)own_codec);
  flight_get_registered_particle_formats(kinds, built_ins);
  const char *const extended_kinds[] = {"Libgdx", "StarlingPex", "ParticleDesigner", "Unity",
                                        "Pixi",   "Spine",       "SameRegistryPex"};
  check(kinds_are(kinds, extended_kinds, 7),
        "a codec from the same registry registers under a new kind at the end");
  void *same = flight_parse_registered_particle_format(built_ins, PEX, "SameRegistryPex", NULL);
  void *same_config = (void *)flight_get_particle_config_parse_result_config(same);
  check(flight_get_particle_config_parse_result_diagnostics_len(same) == 0 &&
            flight_get_particle_emitter_config_max_particles(same_config) == 250.0f,
        "the same-registry kind parses through the copied codec");
  flight_free_particle_config_parse_result(same);

  own_codec = flight_get_particle_format_codec(built_ins, "StarlingPex");
  flight_register_particle_format(built_ins, "StarlingPex", (void *)own_codec);
  flight_get_registered_particle_formats(kinds, built_ins);
  check(kinds_are(kinds, extended_kinds, 7),
        "re-registering a kind with its own codec replaces it in place");
  void *replaced = flight_parse_registered_particle_format(built_ins, PEX, "StarlingPex", NULL);
  void *replaced_config = (void *)flight_get_particle_config_parse_result_config(replaced);
  check(flight_get_particle_config_parse_result_diagnostics_len(replaced) == 0 &&
            flight_get_particle_emitter_config_lifetime_min(replaced_config) == 1.5f,
        "the kind still parses after replacing its codec with its own copy");
  flight_free_particle_config_parse_result(replaced);

  flight_vec_string_free(kinds);
  flight_free_particle_format_registry(registry);
  flight_free_particle_format_registry(built_ins);
}

static const char TEXTURE_PACKER[] =
    "{\"frames\":{"
    "\"hero/idle_0.png\":{\"frame\":{\"x\":0,\"y\":0,\"w\":60,\"h\":56},\"rotated\":false,"
    "\"trimmed\":false,\"spriteSourceSize\":{\"x\":0,\"y\":0,\"w\":60,\"h\":56},"
    "\"sourceSize\":{\"w\":60,\"h\":56}},"
    "\"fx/spark.png\":{\"frame\":{\"x\":0,\"y\":56,\"w\":16,\"h\":16},\"rotated\":false,"
    "\"trimmed\":false,\"spriteSourceSize\":{\"x\":0,\"y\":0,\"w\":16,\"h\":16},"
    "\"sourceSize\":{\"w\":16,\"h\":16}}},"
    "\"meta\":{\"app\":\"https://www.codeandweb.com/texturepacker\",\"version\":\"1.0\","
    "\"image\":\"atlas.png\",\"format\":\"RGBA8888\",\"size\":{\"w\":256,\"h\":128},\"scale\":\"1\"}}";

static void check_spritesheets(void) {
  void *sheets = flight_create_spritesheet_format_registry();
  check(flight_parse_spritesheet(sheets, TEXTURE_PACKER, "VendorSheet", NULL) == NULL,
        "an unregistered spritesheet kind parses nothing");
  void *entry = flight_clone_texture_packer_spritesheet_format_entry();
  flight_register_spritesheet_format(sheets, "VendorSheet", entry);
  flight_free_spritesheet_format_entry_arc(entry);

  void *kinds = flight_vec_string_create();
  flight_get_spritesheet_format_kinds(kinds, sheets);
  check(contains_kind(kinds, "VendorSheet"), "the vendor kind is among the registered formats");

  void *data = flight_parse_spritesheet(sheets, TEXTURE_PACKER, "VendorSheet", NULL);
  check(data != NULL, "the vendor kind dispatches after its entry handle is freed");
  if (data != NULL) {
    check(flight_get_spritesheet_data_frames_len(data) == 2, "both frames are parsed");
    char *image = flight_get_spritesheet_data_image_file(data);
    check(image != NULL && strcmp(image, "atlas.png") == 0 &&
              flight_get_spritesheet_data_image_width(data) == 256.0f &&
              flight_get_spritesheet_data_image_height(data) == 128.0f,
          "the atlas image and size are parsed");
    flight_free_string(image);
    bool found_spark = false;
    for (size_t index = 0; index < flight_get_spritesheet_data_frames_len(data); index += 1) {
      void *frame = (void *)flight_get_spritesheet_data_frames_at(data, index);
      char *name = flight_get_spritesheet_frame_data_name(frame);
      if (name != NULL && strcmp(name, "fx/spark.png") == 0) {
        found_spark = flight_get_spritesheet_frame_data_height(frame) == 16.0f;
      }
      flight_free_string(name);
    }
    check(found_spark, "a named frame keeps its size");
    flight_free_spritesheet_data(data);
  }

  flight_unregister_spritesheet_format(sheets, "VendorSheet");
  flight_get_spritesheet_format_kinds(kinds, sheets);
  check(!contains_kind(kinds, "VendorSheet") &&
            flight_parse_spritesheet(sheets, TEXTURE_PACKER, "VendorSheet", NULL) == NULL,
        "an unregistered vendor kind no longer dispatches");
  flight_vec_string_free(kinds);
  flight_free_spritesheet_format_registry(sheets);
}

int main(void) {
  check_particles();
  check_spritesheets();
  if (failures != 0) {
    return 1;
  }
  puts("flight-ffi particle spritesheet formats: ok");
  return 0;
}
