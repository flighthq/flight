/* Strict C coverage for the Media Foundation section of the header and the video owners' stream
 * codec creators. Off Windows Media Foundation never loads: the API explanation names the platform,
 * the codec query and every creator return their failure values, and the video owners still accept
 * an empty or all-NULL registration list. On Windows, where Media Foundation loads, the registration
 * feeds both video owners and the AAC host lends its decode group and codec capability. */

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

/* The options record and its explanation behave the same on every platform. */
static int check_options(void) {
  void *options = flight_create_media_foundation_audio_host_options();
  CHECK(options != NULL);
  CHECK(flight_get_media_foundation_audio_host_options_max_channels(options) == 32);
  CHECK(flight_set_media_foundation_audio_host_options_max_channels(options, 0) == 0);
  void *explanation = flight_explain_media_foundation_audio_host_options(options);
  CHECK(explanation != NULL);
  CHECK(flight_get_media_foundation_audio_host_options_explanation_reason(explanation) == 1);
  char *message = flight_get_media_foundation_audio_host_options_explanation_message(explanation);
  CHECK(message != NULL && strlen(message) > 0);
  flight_free_string(message);
  flight_free_media_foundation_audio_host_options_explanation(explanation);
  /* Out-of-range options refuse a host whether or not Media Foundation loads. */
  CHECK(flight_create_media_foundation_audio_host(options) == NULL);
  flight_free_media_foundation_audio_host_options(options);
  CHECK(flight_explain_media_foundation_audio_host_options(NULL) == NULL);
  CHECK(flight_get_media_foundation_audio_host_options_explanation_reason(NULL) == UINT32_MAX);
  return 0;
}

/* Each video owner takes a registration list; NULL entries are skipped and a NULL list is accepted
 * only when empty. */
static int check_video_owners(const void *registration) {
  const void *entries[2] = {NULL, registration};
  FlightGlVideoHost *gl = flight_create_gl_video_host_with_stream_codecs(NULL, 0);
  CHECK(gl != NULL);
  CHECK(!flight_is_gl_video_host_destroyed(gl));
  flight_destroy_gl_video_host(gl);
  CHECK(flight_create_gl_video_host_with_stream_codecs(NULL, 1) == NULL);
  gl = flight_create_gl_video_host_with_stream_codecs(entries, 2);
  CHECK(gl != NULL);
  CHECK(flight_get_gl_video_host_capability(gl) != NULL);
  flight_destroy_gl_video_host(gl);

  FlightWgpuVideoHost *wgpu = flight_create_wgpu_video_host_with_stream_codecs(entries, 2);
  CHECK(wgpu != NULL);
  CHECK(flight_get_wgpu_video_host_capability(wgpu) != NULL);
  flight_destroy_wgpu_video_host(wgpu);
  CHECK(flight_create_wgpu_video_host_with_stream_codecs(NULL, 1) == NULL);
  return 0;
}

int main(void) {
  CHECK(check_options() == 0);
  CHECK(flight_explain_media_foundation_codec(NULL) == UINT32_MAX);
  uint32_t api = flight_explain_media_foundation_api();
#ifdef _WIN32
  /* 0 Ready on a stock edition; an N edition without the Media Feature Pack reports 2. */
  CHECK(api == 0 || api == 2);
#else
  CHECK(api == 1); /* UnsupportedPlatform */
#endif
  if (api != 0) {
    CHECK(flight_explain_media_foundation_codec("avc1") == UINT32_MAX);
    CHECK(flight_create_media_foundation_video_stream_codec_registration() == NULL);
    CHECK(flight_create_media_foundation_audio_host(NULL) == NULL);
    CHECK(check_video_owners(NULL) == 0);
  } else {
    CHECK(flight_explain_media_foundation_codec("vp09") == 1); /* UnknownCodec */
    uint32_t avc = flight_explain_media_foundation_codec("avc1");
    CHECK(avc == 0 || avc == 2);
    void *registration = flight_create_media_foundation_video_stream_codec_registration();
    CHECK(registration != NULL);
    CHECK(check_video_owners(registration) == 0);
    flight_free_media_foundation_video_stream_codec_registration(registration);

    FlightMediaFoundationAudioHost *host = flight_create_media_foundation_audio_host(NULL);
    CHECK(host != NULL);
    CHECK(!flight_is_media_foundation_audio_host_disposed(host));
    CHECK(flight_get_media_foundation_audio_host_decode_capabilities(host) != NULL);
    CHECK(flight_get_media_foundation_audio_host_codec_capability(host) != NULL);
    void *explanation = flight_explain_media_foundation_audio_host_decode(host, NULL, 0, "audio/aac");
    CHECK(explanation != NULL);
    /* Empty input, or a machine without an AAC decoder. */
    uint32_t reason = flight_get_media_foundation_audio_host_decode_explanation_reason(explanation);
    CHECK(reason == 5 || reason == 4);
    flight_free_media_foundation_audio_host_decode_explanation(explanation);
    flight_dispose_media_foundation_audio_host(host);
    flight_dispose_media_foundation_audio_host(host);
    CHECK(flight_is_media_foundation_audio_host_disposed(host));
    CHECK(flight_get_media_foundation_audio_host_decode_capabilities(host) == NULL);
  }
  /* Releases and queries on NULL fail closed. */
  flight_free_media_foundation_video_stream_codec_registration(NULL);
  flight_dispose_media_foundation_audio_host(NULL);
  CHECK(flight_is_media_foundation_audio_host_disposed(NULL));
  puts("flight-ffi media foundation host: ok");
  return 0;
}
