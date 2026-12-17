/* Compile with all guards from the packaged header enabled together. */
#include "flight_ffi.h"

int main(void) {
  (void)&flight_create_sdl_native_event_loop;
  (void)&flight_create_winit_native_event_loop;
  (void)&flight_pump_native_event_loop;
  (void)&flight_create_caller_wgpu_context;
  (void)&flight_create_caller_wgpu_render_target;
  (void)&flight_translate_glsl_to_wgsl;
  (void)&flight_create_headless_host;
#ifdef FLIGHT_HOST_MEDIA_FOUNDATION
  (void)&flight_explain_media_foundation_api;
#endif
#ifdef FLIGHT_HOST_AUDIOTOOLBOX
  (void)&flight_explain_audiotoolbox_api;
  (void)&flight_explain_videotoolbox_api;
#endif
#ifdef FLIGHT_HOST_MEDIACODEC
  (void)&flight_explain_mediacodec_api;
#endif
  return 0;
}
