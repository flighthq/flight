/* Strict C coverage for the text host section of the header: options, the opaque host, the shaper
 * and font-loading capabilities it lends, loading a font from bytes through the host, production
 * shaping through the SDK's flight_shape_text_run on the lent shaper, font resources loaded from
 * bytes, a name, a URL and a URL list, font readiness, the operation explanations, and disposal. argv[1] is a generated font whose 'A' glyph has a fixed advance; argv[2] and
 * argv[3] are the glyph count and advance width the Rust API shapes "AAA" to at 20 px. Every call
 * on a disposed, repeated, unknown or foreign handle must fail closed. */

#define _POSIX_C_SOURCE 200809L

#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "flight_ffi.h"

#define CHECK(condition)                                                                          \
  do {                                                                                            \
    if (!(condition)) {                                                                           \
      fprintf(stderr, "check failed at line %d: %s\n", __LINE__, #condition);                    \
      return 1;                                                                                   \
    }                                                                                             \
  } while (0)

static uint8_t *read_file(const char *path, size_t *length) {
  FILE *file = fopen(path, "rb");
  if (file == NULL) {
    return NULL;
  }
  uint8_t *bytes = NULL;
  size_t used = 0;
  size_t capacity = 0;
  for (;;) {
    if (used == capacity) {
      capacity = capacity == 0 ? 4096u : capacity * 2u;
      uint8_t *grown = realloc(bytes, capacity);
      if (grown == NULL) {
        free(bytes);
        fclose(file);
        return NULL;
      }
      bytes = grown;
    }
    size_t read = fread(bytes + used, 1, capacity - used, file);
    used += read;
    if (read == 0) {
      break;
    }
  }
  fclose(file);
  *length = used;
  return bytes;
}

/* Returns the explanation's reason and releases it. */
struct ReadyProbe {
  int calls;
  bool value;
  bool rejected;
};

/* A unit completion: true with no error when the host's fonts are ready, false with an owned
 * error string otherwise. */
static void fonts_ready(void *ctx, bool value, char *error) {
  struct ReadyProbe *probe = ctx;
  probe->calls += 1;
  probe->value = value;
  probe->rejected = error != NULL;
  flight_free_string(error);
}

struct ResourceProbe {
  int calls;
  void *value;
  bool rejected;
};

/* An out round-trip: the FontResource the call took comes back as the value, with an owned error
 * string only when the load rejected. */
static void font_resource_loaded(void *ctx, void *value, char *error) {
  struct ResourceProbe *probe = ctx;
  probe->calls += 1;
  probe->value = value;
  probe->rejected = error != NULL;
  flight_free_string(error);
}

static uint32_t take_reason(void *explanation) {
  uint32_t reason = flight_get_text_host_operation_explanation_reason(explanation);
  flight_free_text_host_operation_explanation(explanation);
  return reason;
}

static void *create_format(const char *family) {
  void *format = flight_create_text_format();
  if (format != NULL &&
      (!flight_set_text_format_font(format, family) || !flight_set_text_format_size(format, 20.0f))) {
    flight_free_text_format_ref(format);
    return NULL;
  }
  return format;
}

static int check_options(void) {
  void *options = flight_create_text_host_options();
  CHECK(options != NULL);
  CHECK(flight_get_text_host_options_max_faces(options) == 64u);
  CHECK(flight_get_text_host_options_max_font_size(options) == 512.0f);
  CHECK(flight_get_text_host_options_max_font_bytes(options) == 32u * 1024u * 1024u);
  CHECK(flight_set_text_host_options_max_faces(options, 2) == 2);
  CHECK(flight_set_text_host_options_max_font_size(options, 64.0f) == 64.0f);
  CHECK(flight_get_text_host_options_max_faces(NULL) == 0);
  CHECK(flight_set_text_host_options_max_faces(NULL, 9) == 0);
  void *face_options = flight_create_text_host_face_options();
  CHECK(face_options != NULL);
  CHECK(flight_get_text_host_face_options_face_index(face_options) == 0);
  CHECK(flight_set_text_host_face_options_face_index(face_options, 1) == 1);
  CHECK(flight_get_text_host_face_options_face_index(NULL) == 0);
  FlightTextHost *host = flight_create_text_host(options);
  flight_free_text_host_options(options);
  flight_free_text_host_options(NULL);
  CHECK(host != NULL);
  CHECK(!flight_is_text_host_disposed(host));
  /* Empty input is refused before any face is parsed, whatever face the options select. */
  uint8_t empty = 0;
  CHECK(!flight_load_font_bytes_with_text_host(host, "Empty", &empty, 0, face_options));
  CHECK(take_reason(flight_explain_text_host_load(host, "Empty", &empty, 0, face_options)) == 2);
  flight_free_text_host_face_options(face_options);
  flight_free_text_host_face_options(NULL);
  flight_dispose_text_host(host);
  CHECK(flight_is_text_host_disposed(host));
  return 0;
}

/* Loads font resources from bytes, a URL and a URL list through the lent loader. The bytes load
 * registers the face with the host, so the family shapes; a too-short byte view rejects with the
 * resource handed back and nothing registered. The text host reads only byte sources, so a URL or
 * URL-list source rejects the same way. Each refused call (a NULL loader or byte view) completes
 * with a NULL value. */
static int check_resource_sources(void *loader, void *shaper, const uint8_t *font, size_t font_length,
                                  size_t expected_glyphs) {
  void *view = flight_create_array_buffer_view_from_bytes((void *)font, font_length);
  void *resource = flight_create_font_resource();
  CHECK(view != NULL && resource != NULL);
  CHECK(flight_set_font_resource_family(resource, "FromBytes"));
  CHECK(!flight_is_font_loaded(loader, "FromBytes", NULL));
  struct ResourceProbe loaded = {0, NULL, true};
  flight_load_font_resource_from_bytes(loader, resource, view, font_resource_loaded, &loaded);
  CHECK(loaded.calls == 1 && loaded.value == resource && !loaded.rejected);
  CHECK(flight_is_font_loaded(loader, "FromBytes", NULL));
  void *format = create_format("FromBytes");
  CHECK(format != NULL);
  void *run = flight_shape_text_run(shaper, "AAA", format, NULL);
  CHECK(run != NULL && flight_get_shaped_run_glyph_count(run) == expected_glyphs);
  flight_free_shaped_run_ref(run);
  flight_free_text_format_ref(format);
  struct ResourceProbe refused = {0, resource, false};
  flight_load_font_resource_from_bytes(loader, resource, NULL, font_resource_loaded, &refused);
  CHECK(refused.calls == 1 && refused.value == NULL && refused.rejected);
  refused = (struct ResourceProbe){0, resource, false};
  flight_load_font_resource_from_bytes(NULL, resource, view, font_resource_loaded, &refused);
  CHECK(refused.calls == 1 && refused.value == NULL && refused.rejected);
  flight_free_array_buffer_view(view);

  void *short_view = flight_create_array_buffer_view_from_bytes((void *)font, 16);
  CHECK(short_view != NULL);
  CHECK(flight_set_font_resource_family(resource, "ShortBytes"));
  struct ResourceProbe rejected = {0, NULL, false};
  flight_load_font_resource_from_bytes(loader, resource, short_view, font_resource_loaded, &rejected);
  CHECK(rejected.calls == 1 && rejected.value == resource && rejected.rejected);
  CHECK(!flight_is_font_loaded(loader, "ShortBytes", NULL));
  flight_free_array_buffer_view(short_view);

  CHECK(flight_set_font_resource_family(resource, "FromUrl"));
  rejected = (struct ResourceProbe){0, NULL, false};
  flight_load_font_resource_from_url(loader, resource, "file:///synthetic.ttf", font_resource_loaded,
                                     &rejected);
  CHECK(rejected.calls == 1 && rejected.value == resource && rejected.rejected);
  CHECK(!flight_is_font_loaded(loader, "FromUrl", NULL));
  refused = (struct ResourceProbe){0, resource, false};
  flight_load_font_resource_from_url(NULL, resource, "file:///synthetic.ttf", font_resource_loaded,
                                     &refused);
  CHECK(refused.calls == 1 && refused.value == NULL && refused.rejected);

  /* A one-entry source list: the boxed FontUrl is the list's only element. */
  void *source = flight_create_font_url();
  CHECK(source != NULL);
  CHECK(flight_set_font_url_url(source, "file:///synthetic.ttf"));
  CHECK(flight_set_font_url_format(source, "truetype"));
  CHECK(flight_set_font_resource_family(resource, "FromUrls"));
  rejected = (struct ResourceProbe){0, NULL, false};
  flight_load_font_resource_from_urls(loader, resource, source, 1, font_resource_loaded, &rejected);
  CHECK(rejected.calls == 1 && rejected.value == resource && rejected.rejected);
  CHECK(!flight_is_font_loaded(loader, "FromUrls", NULL));
  refused = (struct ResourceProbe){0, resource, false};
  flight_load_font_resource_from_urls(NULL, resource, source, 1, font_resource_loaded, &refused);
  CHECK(refused.calls == 1 && refused.value == NULL && refused.rejected);

  /* Two independently built sources cross as one FontUrl list's data and length. */
  void *fallback = flight_create_font_url();
  CHECK(fallback != NULL);
  CHECK(flight_set_font_url_url(fallback, "file:///synthetic.woff2"));
  void *sources = flight_create_font_url_list();
  CHECK(sources != NULL && flight_get_font_url_list_data(sources) == NULL);
  CHECK(flight_push_font_url_list(sources, source) && flight_push_font_url_list(sources, fallback));
  CHECK(!flight_push_font_url_list(sources, NULL) && !flight_push_font_url_list(NULL, source));
  flight_free_font_url(fallback);
  flight_free_font_url(source);
  CHECK(flight_get_font_url_list_length(sources) == 2);
  rejected = (struct ResourceProbe){0, NULL, false};
  flight_load_font_resource_from_urls(loader, resource, flight_get_font_url_list_data(sources),
                                      flight_get_font_url_list_length(sources),
                                      font_resource_loaded, &rejected);
  CHECK(rejected.calls == 1 && rejected.value == resource && rejected.rejected);
  CHECK(!flight_is_font_loaded(loader, "FromUrls", NULL));
  flight_free_font_url_list(sources);

  char *family = flight_get_font_resource_family(resource);
  CHECK(family != NULL && strcmp(family, "FromUrls") == 0);
  flight_free_string(family);
  flight_free_font_resource(resource);
  return 0;
}

static int check_shaping(const char *font_path, size_t expected_glyphs, float expected_advance) {
  size_t font_length = 0;
  uint8_t *font = read_file(font_path, &font_length);
  CHECK(font != NULL && font_length > 0);

  FlightTextHost *host = flight_create_text_host(NULL);
  CHECK(host != NULL);
  void *shaper = (void *)flight_get_text_host_shaper_capabilities(host);
  void *loader = (void *)flight_get_text_host_font_capabilities(host);
  CHECK(shaper != NULL && loader != NULL);
  CHECK(flight_get_text_host_shaper_capabilities(host) == shaper);
  CHECK(flight_get_text_host_font_capabilities(host) == loader);

  struct ReadyProbe ready = {0, false, false};
  flight_when_fonts_ready(loader, fonts_ready, &ready);
  CHECK(ready.calls == 1 && ready.value && !ready.rejected);
  struct ReadyProbe refused = {0, true, false};
  flight_when_fonts_ready(NULL, fonts_ready, &refused);
  CHECK(refused.calls == 1 && !refused.value && refused.rejected);

  /* Load the font from bytes through the host, then shape through the lent shaper. */
  CHECK(take_reason(flight_explain_text_host_load(host, "Synthetic", font, font_length, NULL)) == 0);
  CHECK(flight_load_font_bytes_with_text_host(host, "Synthetic", font, font_length, NULL));
  CHECK(flight_is_font_loaded(loader, "Synthetic", NULL));
  CHECK(!flight_is_font_loaded(loader, "Missing", NULL));

  void *resource = flight_create_font_resource();
  CHECK(flight_set_font_resource_family(resource, "Synthetic"));
  struct ResourceProbe loaded = {0, NULL, true};
  flight_load_font_resource_from_name(loader, resource, font_resource_loaded, &loaded);
  CHECK(loaded.calls == 1 && loaded.value == resource && !loaded.rejected);
  struct ResourceProbe refused_load = {0, resource, false};
  flight_load_font_resource_from_name(NULL, resource, font_resource_loaded, &refused_load);
  CHECK(refused_load.calls == 1 && refused_load.value == NULL && refused_load.rejected);
  char *family = flight_get_font_resource_family(resource);
  CHECK(family != NULL && strcmp(family, "Synthetic") == 0);
  flight_free_string(family);
  flight_free_font_resource(resource);
  if (check_resource_sources(loader, shaper, font, font_length, expected_glyphs) != 0) {
    return 1;
  }
  CHECK(!flight_load_font_bytes_with_text_host(host, "Broken", font, 16, NULL));
  CHECK(take_reason(flight_explain_text_host_load(host, "Broken", font, 16, NULL)) != 0);
  CHECK(!flight_load_font_bytes_with_text_host(host, NULL, font, font_length, NULL));
  CHECK(!flight_load_font_bytes_with_text_host(host, "Synthetic", NULL, 4, NULL));

  void *format = create_format("Synthetic");
  CHECK(format != NULL);
  void *run = flight_shape_text_run(shaper, "AAA", format, NULL);
  CHECK(run != NULL);
  CHECK(flight_get_shaped_run_glyph_count(run) == expected_glyphs);
  CHECK(flight_get_shaped_run_advance_width(run) == expected_advance);

  /* Read a snapshot, reposition the middle glyph, then read back through the same record. */
  void *snapshot = flight_create_shaped_glyph();
  CHECK(snapshot != NULL && expected_glyphs == 3);
  CHECK(flight_get_shaped_run_glyph_into(snapshot, run, 1));
  CHECK(flight_get_shaped_glyph_glyph_id(snapshot) == 1 && flight_get_shaped_glyph_cluster(snapshot) == 1);
  float advance = flight_get_shaped_glyph_x_advance(snapshot);
  CHECK(flight_set_shaped_run_glyph_position(run, 1, advance + 2, -1, -3, 0.5f));
  CHECK(flight_get_shaped_glyph_x_advance(snapshot) == advance);
  CHECK(!flight_get_shaped_run_glyph_into(snapshot, run, expected_glyphs));
  CHECK(flight_get_shaped_glyph_x_advance(snapshot) == advance);
  CHECK(!flight_set_shaped_run_glyph_position(run, expected_glyphs, 0, 0, 0, 0));
  CHECK(flight_get_shaped_run_advance_width(run) == expected_advance + 2);
  CHECK(flight_get_shaped_run_glyph_into(snapshot, run, 1));
  CHECK(flight_get_shaped_glyph_glyph_id(snapshot) == 1 && flight_get_shaped_glyph_cluster(snapshot) == 1);
  CHECK(flight_get_shaped_glyph_x_advance(snapshot) == advance + 2);
  CHECK(flight_get_shaped_glyph_y_advance(snapshot) == -1);
  CHECK(flight_get_shaped_glyph_x_offset(snapshot) == -3);
  CHECK(flight_get_shaped_glyph_y_offset(snapshot) == 0.5f);
  CHECK(!flight_get_shaped_run_glyph_into(NULL, run, 0));
  CHECK(!flight_get_shaped_run_glyph_into(snapshot, NULL, 0));
  CHECK(!flight_set_shaped_run_glyph_position(NULL, 0, 0, 0, 0, 0));
  flight_free_shaped_glyph(snapshot);
  flight_free_shaped_run_ref(run);

  /* Glyph extents for the generated font's .notdef and 'A' glyphs fill a tagged caller-owned list
   * through the lent shaper: every requested glyph gets an entry, and the batch counts the glyphs
   * the face resolved, here only the outlined 'A'. */
  int32_t glyph_ids[] = {0, 1};
  void *extents = flight_vec_glyph_extents_create();
  CHECK(flight_get_glyph_extents_batch(extents, shaper, glyph_ids, 2, format) == 1);
  CHECK(flight_vec_glyph_extents_len(extents) == 2);
  CHECK(flight_get_glyph_extents_batch(extents, shaper, glyph_ids, 2, NULL) == 0);
  flight_vec_glyph_extents_free(extents);
  CHECK(take_reason(flight_explain_text_host_shape(host, "AAA", format, NULL)) == 0);
  CHECK(take_reason(flight_explain_text_host_metrics(host, format)) == 0);

  void *missing = create_format("Missing");
  CHECK(missing != NULL);
  CHECK(take_reason(flight_explain_text_host_shape(host, "AAA", missing, NULL)) == 8);
  flight_free_text_format_ref(missing);
  CHECK(flight_explain_text_host_shape(host, NULL, format, NULL) == NULL);
  CHECK(flight_explain_text_host_metrics(host, NULL) == NULL);
  CHECK(flight_get_text_host_operation_explanation_reason(NULL) == 4294967295u);
  CHECK(flight_get_text_host_operation_explanation_message(NULL) == NULL);
  flight_free_text_host_operation_explanation(NULL);

  /* Glyph outlines reach C as plain values: the outlined 'A' maps to glyph 1, its advance in font
   * units scales by size over units per em to the shaped advance, and its outline fills a Path. */
  int32_t glyph = flight_get_glyph_index_for_code_point_with_text_host(host, format, 'A');
  CHECK(glyph == 1);
  CHECK(flight_get_glyph_index_for_code_point_with_text_host(host, NULL, 'A') == -1);
  void *metrics = flight_get_font_metrics(shaper, format);
  CHECK(metrics != NULL);
  float units_per_em = flight_get_font_metrics_units_per_em(metrics);
  flight_free_font_metrics(metrics);
  float glyph_advance = flight_get_glyph_outline_advance_with_text_host(host, format, glyph);
  CHECK(units_per_em > 0.0f && glyph_advance * 3.0f * 20.0f / units_per_em == expected_advance);
  CHECK(flight_get_glyph_outline_advance_with_text_host(host, format, 60000) == -1.0f);
  void *outline = flight_create_path(-1);
  CHECK(outline != NULL);
  CHECK(flight_get_glyph_outline_with_text_host(host, outline, format, glyph));
  size_t outline_commands = 0;
  size_t outline_data = 0;
  CHECK(flight_get_path_commands(outline, NULL, 0, &outline_commands) && outline_commands > 0);
  CHECK(flight_get_path_data(outline, NULL, 0, &outline_data) && outline_data > 0);
  CHECK(!flight_get_glyph_outline_with_text_host(host, outline, format, 60000));
  CHECK(!flight_get_glyph_outline_with_text_host(host, NULL, format, glyph));
  size_t kept_commands = 0;
  CHECK(flight_get_path_commands(outline, NULL, 0, &kept_commands) && kept_commands == outline_commands);

  /* A disposed host's lent shaper, and a forged one, are refused before anything is shaped. */
  flight_dispose_text_host(host);
  flight_dispose_text_host(host);
  CHECK(flight_is_text_host_disposed(host));
  CHECK(flight_get_text_host_shaper_capabilities(host) == NULL);
  CHECK(flight_get_text_host_font_capabilities(host) == NULL);
  CHECK(!flight_load_font_bytes_with_text_host(host, "Synthetic", font, font_length, NULL));
  CHECK(flight_get_glyph_index_for_code_point_with_text_host(host, format, 'A') == -1);
  CHECK(!flight_get_glyph_outline_with_text_host(host, outline, format, glyph));
  flight_free_path_ref(outline);
  CHECK(flight_explain_text_host_shape(host, "AAA", format, NULL) == NULL);
  CHECK(flight_shape_text_run(shaper, "AAA", format, NULL) == NULL);
  CHECK(flight_shape_text_run((void *)(uintptr_t)0x1004du, "AAA", format, NULL) == NULL);
  CHECK(!flight_is_font_loaded(loader, "Synthetic", NULL));
  struct ReadyProbe stale = {0, true, false};
  flight_when_fonts_ready(loader, fonts_ready, &stale);
  CHECK(stale.calls == 1 && !stale.value && stale.rejected);
  CHECK(flight_get_text_host_shaper_capabilities(NULL) == NULL);
  CHECK(flight_is_text_host_disposed(NULL));
  flight_dispose_text_host(NULL);

  flight_free_text_format_ref(format);
  free(font);
  return 0;
}

int main(int argc, char **argv) {
  if (argc != 4) {
    fprintf(stderr, "usage: text_host <font> <glyph count> <advance width>\n");
    return 2;
  }
  size_t expected_glyphs = (size_t)strtoul(argv[2], NULL, 10);
  float expected_advance = strtof(argv[3], NULL);
  if (check_options() != 0 || check_shaping(argv[1], expected_glyphs, expected_advance) != 0) {
    return 1;
  }
  printf("flight-ffi text host: ok\n");
  return 0;
}
