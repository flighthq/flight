/* Strict C coverage for the GStreamer, MediaCodec, VideoToolbox and AudioToolbox sections of the
 * header and the video owners' stream codec creators. Each provider reports whether it loads on
 * this platform; a provider that loads hands both video owners a registration, and one that does
 * not returns its failure values from every creator. The two AAC hosts' options records behave the
 * same everywhere. */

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

/* Each video owner takes a registration list; NULL entries are skipped, and an owner keeps the
 * decoders after the registration is freed. */
static int check_video_owners(const void *registration) {
  const void *entries[2] = {NULL, registration};
  FlightGlVideoHost *gl = flight_create_gl_video_host_with_stream_codecs(entries, 2);
  CHECK(gl != NULL);
  CHECK(flight_get_gl_video_host_capability(gl) != NULL);
  flight_destroy_gl_video_host(gl);
  FlightWgpuVideoHost *wgpu = flight_create_wgpu_video_host_with_stream_codecs(entries, 2);
  CHECK(wgpu != NULL);
  CHECK(flight_get_wgpu_video_host_capability(wgpu) != NULL);
  flight_destroy_wgpu_video_host(wgpu);
  return 0;
}

/* A registration provider: when it loads, its registration feeds both owners and is released;
 * otherwise the creator returns NULL. */
static int check_registration(uint32_t api, void *(*create)(void), void (*release)(void *)) {
  void *registration = create();
  if (api == 0) {
    CHECK(registration != NULL);
    CHECK(check_video_owners(registration) == 0);
    release(registration);
  } else {
    CHECK(registration == NULL);
    CHECK(check_video_owners(NULL) == 0);
  }
  release(NULL);
  return 0;
}

static int check_audiotoolbox(void) {
  void *options = flight_create_audiotoolbox_audio_host_options();
  CHECK(options != NULL);
  CHECK(flight_get_audiotoolbox_audio_host_options_max_channels(options) == 32);
  CHECK(flight_set_audiotoolbox_audio_host_options_max_channels(options, 0) == 0);
  void *explanation = flight_explain_audiotoolbox_audio_host_options(options);
  CHECK(explanation != NULL);
  CHECK(flight_get_audiotoolbox_audio_host_options_explanation_reason(explanation) == 1);
  flight_free_audiotoolbox_audio_host_options_explanation(explanation);
  CHECK(flight_create_audiotoolbox_audio_host(options) == NULL);
  flight_free_audiotoolbox_audio_host_options(options);
  uint32_t api = flight_explain_audiotoolbox_api();
#ifdef __APPLE__
  CHECK(api == 0);
#else
  CHECK(api == 1); /* FrameworkMissing */
#endif
  FlightAudioToolboxAudioHost *host = flight_create_audiotoolbox_audio_host(NULL);
  if (api == 0) {
    CHECK(host != NULL);
    CHECK(flight_get_audiotoolbox_audio_host_decode_capabilities(host) != NULL);
    void *decode = flight_explain_audiotoolbox_audio_host_decode(host, NULL, 0, "audio/aac");
    CHECK(decode != NULL);
    CHECK(flight_get_audiotoolbox_audio_host_decode_explanation_reason(decode) == 5); /* EmptyInput */
    flight_free_audiotoolbox_audio_host_decode_explanation(decode);
    flight_dispose_audiotoolbox_audio_host(host);
  } else {
    CHECK(host == NULL);
  }
  CHECK(flight_is_audiotoolbox_audio_host_disposed(NULL));
  flight_dispose_audiotoolbox_audio_host(NULL);
  return 0;
}

static int check_mediacodec(void) {
  void *options = flight_create_mediacodec_audio_host_options();
  CHECK(options != NULL);
  CHECK(flight_set_mediacodec_audio_host_options_max_encoded_bytes(options, 0) == 0);
  void *explanation = flight_explain_mediacodec_audio_host_options(options);
  CHECK(explanation != NULL);
  CHECK(flight_get_mediacodec_audio_host_options_explanation_reason(explanation) == 3);
  char *message = flight_get_mediacodec_audio_host_options_explanation_message(explanation);
  CHECK(message != NULL && strlen(message) > 0);
  flight_free_string(message);
  flight_free_mediacodec_audio_host_options_explanation(explanation);
  flight_free_mediacodec_audio_host_options(options);
  uint32_t api = flight_explain_mediacodec_api();
  uint32_t audio = flight_explain_mediacodec_audio_api();
#ifdef __ANDROID__
  CHECK(api == 0);
  CHECK(audio == 0 || audio == 2); /* 2 before Android 9 */
#else
  CHECK(api == 1 && audio == 1); /* LibraryMissing */
#endif
  CHECK(check_registration(api, flight_create_mediacodec_video_stream_codec_registration,
                           flight_free_mediacodec_video_stream_codec_registration) == 0);
  FlightMediaCodecAudioHost *host = flight_create_mediacodec_audio_host(NULL);
  if (audio == 0) {
    CHECK(host != NULL);
    flight_dispose_mediacodec_audio_host(host);
    CHECK(flight_is_mediacodec_audio_host_disposed(host));
  } else {
    CHECK(host == NULL);
  }
  return 0;
}

int main(void) {
  uint32_t gstreamer = flight_explain_gstreamer_api();
  CHECK(gstreamer <= 4);
  CHECK(check_registration(gstreamer, flight_create_gstreamer_video_stream_codec_registration,
                           flight_free_gstreamer_video_stream_codec_registration) == 0);

  uint32_t videotoolbox = flight_explain_videotoolbox_api();
#ifdef __APPLE__
  CHECK(videotoolbox == 0);
#else
  CHECK(videotoolbox == 1); /* FrameworkMissing */
#endif
  CHECK(check_registration(videotoolbox, flight_create_videotoolbox_video_stream_codec_registration,
                           flight_free_videotoolbox_video_stream_codec_registration) == 0);

  CHECK(check_audiotoolbox() == 0);
  CHECK(check_mediacodec() == 0);
  printf("flight-ffi platform codecs host: ok (gstreamer %u)\n", gstreamer);
  return 0;
}
