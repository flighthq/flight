/* Run the same checked C consumer and save its final clipped frame for full RGBA comparison. */
#define main flight_reference
#include "../../../flight-ffi/tests/c_consumer/native_canvas_scene.c"
#undef main

int main(int argc, char **argv) {
  if (argc != 2 || flight_reference() != 0) return 1;
  FILE *file = fopen(argv[1], "wb");
  if (!file) return 1;
  size_t written = fwrite(pixels, 1, sizeof pixels, file);
  return fclose(file) != 0 || written != sizeof pixels;
}
