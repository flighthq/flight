#include "flight_ffi.h"

/* Attach the graph left by scenario 1 to the same SVG as the checked C consumer.
 * The SVG children stay at their original indices for its clip and visibility tests. */
static FlightNode *with_graph(FlightNode *scene) {
  FlightNode *group = flight_create_display_object();
  FlightNode *text = flight_create_native_text();
  FlightNode *sprite = flight_create_sprite();
  FlightNode *image = flight_create_sprite();
  FlightNode *shape = flight_create_shape();
  flight_append_shape_begin_fill(shape, 0x0000ffff);
  flight_append_shape_circle(shape, 43, 26, 3);
  flight_append_shape_end_fill(shape);
  void *bitmap = flight_create_bitmap(4, 4, 0xff00ffff);
  void *source = flight_bitmap_as_texture_source(bitmap);
  void *texture = flight_create_texture(NULL);
  flight_set_texture_source__texture(texture, source);
  flight_set_sprite_texture(image, texture);
  flight_set_node2d_x(image, 42);
  flight_set_node_name(text, "label");
  flight_set_node2d_x(sprite, 12.5);
  flight_set_node2d_alpha(sprite, 0.5f);
  flight_set_node2d_visible(sprite, false);
  flight_set_node2d_blend_mode(sprite, 3, true);
  flight_free_node(flight_add_node_child(group, text));
  flight_free_node(flight_add_node_child(group, sprite));
  flight_free_node(flight_add_node_child(group, image));
  flight_free_node(flight_add_node_child(group, shape));
  flight_free_node(shape);
  flight_free_node(flight_add_node_child(scene, group));
  flight_free_node(group);
  flight_free_node(text);
  flight_free_node(sprite);
  flight_free_node(image);
  flight_free_texture_ref(texture);
  flight_free_texture_source_ref(source);
  flight_free_bitmap_ref(bitmap);
  return scene;
}

#define flight_create_scene2d_from_svg_document(...) \
  with_graph(flight_create_scene2d_from_svg_document(__VA_ARGS__))
/* Run the same checked C consumer and save its final clipped frame for full RGBA comparison. */
#define main flight_reference
#include "../../../flight-ffi/tests/c_consumer/native_canvas_scene.c"
#undef main
#undef flight_create_scene2d_from_svg_document

int main(int argc, char **argv) {
  if (argc != 2 || flight_reference() != 0) return 1;
  CHECK(get_pixel(43, 26) == UINT32_C(0x0000ffff));
  FILE *file = fopen(argv[1], "wb");
  if (!file) return 1;
  size_t written = fwrite(pixels, 1, sizeof pixels, file);
  return fclose(file) != 0 || written != sizeof pixels;
}
