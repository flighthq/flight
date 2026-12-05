// A C caller registers its own skeleton format, a detector and a parser that delegates to the Spine
// parser, and builds the shared slot nodes and order list a draw-order clip reorders when applied.

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "flight_ffi.h"

#define VENDOR_PREFIX "VENDOR:"

struct format_context {
  int detects;
  int parses;
  int parses_with_diagnostics;
  int detector_releases;
  int parser_releases;
};

static bool check(bool condition, const char *message) {
  if (!condition) {
    fprintf(stderr, "skeleton2d formats: %s\n", message);
  }
  return condition;
}

static bool detect_vendor(void *ctx, const char *text, size_t len) {
  struct format_context *context = ctx;
  context->detects += 1;
  return len == strlen(text) && strncmp(text, VENDOR_PREFIX, strlen(VENDOR_PREFIX)) == 0;
}

static void *parse_vendor(void *ctx, const char *text, size_t len, void *diagnostics) {
  struct format_context *context = ctx;
  context->parses += 1;
  if (diagnostics != NULL) {
    context->parses_with_diagnostics += 1;
  }
  if (len < strlen(VENDOR_PREFIX)) {
    return NULL;
  }
  return flight_parse_spine_skeleton(text + strlen(VENDOR_PREFIX), diagnostics);
}

static void release_detector(void *ctx) {
  struct format_context *context = ctx;
  context->detector_releases += 1;
}

static void release_parser(void *ctx) {
  struct format_context *context = ctx;
  context->parser_releases += 1;
}

static bool check_formats(void) {
  bool ok = true;
  struct format_context context = {0};
  ok &= check(flight_create_skeleton_2d_format_detector(NULL, &context, release_detector) == NULL &&
                  flight_create_skeleton_2d_format_parser(NULL, &context, release_parser) == NULL &&
                  context.detector_releases == 0 && context.parser_releases == 0,
              "NULL callbacks wrap nothing and release nothing");

  void *detector = flight_create_skeleton_2d_format_detector(detect_vendor, &context, release_detector);
  void *parser = flight_create_skeleton_2d_format_parser(parse_vendor, &context, release_parser);
  ok &= check(detector != NULL && parser != NULL, "C format callbacks wrap into handles");
  flight_register_skeleton_2d_format("vendor:test", detector, parser);
  flight_free_skeleton_2d_format_detector(detector);
  flight_free_skeleton_2d_format_parser(parser);
  ok &= check(context.detector_releases == 0 && context.parser_releases == 0,
              "the registration keeps both contexts alive");

  const char *document = VENDOR_PREFIX "{\"skeleton\":{},\"bones\":[{\"name\":\"root\"}]}";
  void *diagnostics = flight_create_import_diagnostic_list();
  void *imported = flight_parse_skeleton_2d(document, diagnostics);
  ok &= check(imported != NULL && context.detects >= 1 && context.parses == 1 &&
                  context.parses_with_diagnostics == 1,
              "the C format claims and parses its document with the caller's diagnostics");
  flight_free_skeleton2_dimport(imported);
  imported = flight_parse_skeleton_2d(document, NULL);
  ok &= check(imported != NULL && context.parses == 2 && context.parses_with_diagnostics == 1,
              "a parse without diagnostics hands the C parser NULL");
  flight_free_skeleton2_dimport(imported);
  flight_destroy_import_diagnostic_list(diagnostics);

  flight_unregister_skeleton_2d_format("vendor:test");
  ok &= check(context.detector_releases == 1 && context.parser_releases == 1,
              "unregistering releases each context once");
  ok &= check(flight_parse_skeleton_2d(document, NULL) == NULL && context.parses == 2,
              "an unregistered format no longer claims its documents");
  return ok;
}

// Builds a clip from the channel, applies it through the registered draw-order binder, and reads
// the shared order list back: slot 0 (front) keys 2, the empty slot 1 adds nothing, slot 2 keys 1.
static bool apply_draw_order_clip(void *channel, void *order, FlightNode *front, FlightNode *back) {
  void *channels = flight_create_animation_channel_list();
  bool ok = flight_push_animation_channel_list(channels, channel);
  void *events = flight_vec_animation_clip_event_create();
  void *clip = flight_create_animation_clip(channels, 1.0, events);
  flight_vec_animation_clip_event_free(events);
  void *binders = flight_create_skeleton_2d_animation_target_registry();
  flight_register_skeleton_2d_draw_order_animation_binder(binders);
  void *guards = flight_create_skeleton_2d_guard_state();
  void *setup = flight_create_empty_skeleton_2d();
  void *pose = flight_clone_skeleton_2d(setup);
  flight_apply_animation_clip_to_skeleton_2d(clip, setup, pose, 0.0, binders, guards);

  void *snapshot = flight_clone_shared_node_order_list(order);
  ok = ok && clip != NULL && snapshot != NULL && flight_get_node_order_list_entry_count(snapshot) == 2 &&
       flight_get_node_order_list_entry_sort_key(snapshot, front) == 2.0 &&
       flight_get_node_order_list_entry_sort_key(snapshot, back) == 1.0;
  flight_free_node_order_list(snapshot);
  flight_free_skeleton_2d(pose);
  flight_free_skeleton_2d(setup);
  flight_free_skeleton2_dguard_state(guards);
  flight_free_skeleton_2d_animation_target_registry(binders);
  flight_free_animation_clip_ref(clip);
  return ok;
}

static bool check_draw_order(void) {
  bool ok = true;
  FlightNode *front = flight_create_node2d(NULL);
  FlightNode *back = flight_create_node2d(NULL);
  const FlightNode *slot_nodes[] = {front, NULL, back};
  void *nodes = flight_create_skeleton_2d_slot_nodes(slot_nodes, 3);
  ok &= check(nodes != NULL, "slot nodes share the caller's nodes, with an empty slot");
  ok &= check(flight_create_skeleton_2d_slot_nodes(NULL, 2) == NULL, "a NULL array with a length fails");
  void *empty_nodes = flight_create_skeleton_2d_slot_nodes(NULL, 0);
  ok &= check(empty_nodes != NULL, "an empty slot list is valid");
  flight_free_skeleton_2d_slot_nodes(empty_nodes);

  void *order = flight_share_node_order_list(flight_create_node_order_list());
  ok &= check(order != NULL && flight_share_node_order_list(NULL) == NULL,
              "a built order list moves into a shared handle");

  void *target = flight_create_skeleton_2d_draw_order_animation_target(nodes, order);
  ok &= check(target != NULL, "a draw-order target retains the shared lists");
  flight_free_skeleton2_ddraw_order_animation_target(target);

  void *timeline = flight_create_skeleton_2d_draw_order_timeline();
  float times[] = {0.0f};
  float orderings[] = {2.0f, 0.0f, 1.0f};
  flight_set_skeleton2_ddraw_order_timeline_times(timeline, times, 1);
  flight_set_skeleton2_ddraw_order_timeline_orderings(timeline, orderings, 3);
  void *channel = flight_create_skeleton_2d_draw_order_channel(timeline, nodes, order);
  ok &= check(channel != NULL, "a whole timeline becomes a draw-order channel");
  ok &= check(apply_draw_order_clip(channel, order, front, back),
              "a clip of the channel reorders the shared list through the draw-order binder");
  flight_free_animation_channel(channel);
  float two_times[] = {0.0f, 1.0f};
  flight_set_skeleton2_ddraw_order_timeline_times(timeline, two_times, 2);
  ok &= check(flight_create_skeleton_2d_draw_order_channel(timeline, nodes, order) == NULL,
              "orderings that do not split per keyframe make no channel");
  flight_free_skeleton2_ddraw_order_timeline(timeline);

  void *snapshot = flight_clone_shared_node_order_list(order);
  ok &= check(snapshot != NULL && flight_get_node_order_list_entry_count(snapshot) == 2 &&
                  flight_clone_shared_node_order_list(NULL) == NULL,
              "a snapshot reads the order the clip applied");
  flight_free_node_order_list(snapshot);
  flight_free_shared_node_order_list(order);
  flight_free_skeleton_2d_slot_nodes(nodes);
  flight_free_node(front);
  flight_free_node(back);
  return ok;
}

int main(void) {
  bool ok = check_formats();
  ok &= check_draw_order();
  if (!ok) {
    return 1;
  }
  printf("flight-ffi skeleton2d formats: ok\n");
  return 0;
}
