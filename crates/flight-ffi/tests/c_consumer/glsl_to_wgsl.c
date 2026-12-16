#include "flight_ffi.h"
#include <stdio.h>
#include <string.h>

int main(void) {
  const char *source = "#version 450\nlayout(location=0) out vec4 color;\n"
                       "void main() { color = vec4(1.0); }";
  const uint32_t fragment = 1;
  char *wgsl = flight_translate_glsl_to_wgsl(source, fragment);
  if (!wgsl || !strstr(wgsl, "@fragment")) return 1;
  flight_free_string(wgsl);
  if (flight_explain_glsl_to_wgsl(source, fragment)) return 2;
  const char *invalid = "#version 450\nvoid main(";
  if (flight_translate_glsl_to_wgsl(invalid, fragment)) return 3;
  char *reason = flight_explain_glsl_to_wgsl(invalid, fragment);
  if (!reason || !*reason) return 4;
  flight_free_string(reason);
  puts("glsl translation ok");
  return 0;
}
