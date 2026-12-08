/* Strict C authoring of an AudioStream before any host plays it. C creates the stream, reads its
 * format, sets gain, pan and mute, and sees that a stream without a host source queues nothing and
 * reads zero. Playing without the device and stream capabilities is refused and leaves the stream
 * stopped; capability-backed playback is proven through the SDL services host in Rust and in
 * sdl_services.c. */

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>

#include "flight_ffi.h"

#define CHECK(condition)                                                                        \
  do {                                                                                          \
    if (!(condition)) {                                                                         \
      fprintf(stderr, "check failed at line %d: %s\n", __LINE__, #condition);                    \
      return 1;                                                                                 \
    }                                                                                           \
  } while (0)

/* AudioChannelState discriminants: Complete, Paused, Playing, Stopped. */
static const uint32_t STOPPED = 3;

int main(void) {
  void *stream = flight_create_audio_stream(2, 48000.0f);
  CHECK(stream != NULL);
  CHECK(flight_get_audio_stream_channels(stream) == 2);
  CHECK(flight_get_audio_stream_sample_rate(stream) == 48000.0f);
  CHECK(flight_get_audio_stream_gain(stream) == 1.0f);
  CHECK(flight_get_audio_stream_pan(stream) == 0.0f);
  CHECK(!flight_get_audio_stream_muted(stream));
  CHECK(flight_get_audio_stream_state(stream) == STOPPED);
  CHECK(!flight_is_audio_stream_playing(stream));

  CHECK(flight_set_audio_stream_gain(stream, 0.5f) == 0.5f);
  CHECK(flight_set_audio_stream_pan(stream, 3.0f) == 1.0f);
  CHECK(flight_set_audio_stream_muted(stream, true));
  CHECK(flight_get_audio_stream_gain(stream) == 0.5f);
  CHECK(flight_get_audio_stream_pan(stream) == 1.0f);
  CHECK(flight_get_audio_stream_muted(stream));

  float samples[] = {0.25f, -0.25f, 0.5f, -0.5f};
  CHECK(!flight_queue_audio_stream_samples(stream, samples, 4));
  CHECK(flight_get_audio_stream_pending_length(stream) == 0);
  CHECK(flight_get_audio_stream_position(stream) == 0);

  CHECK(!flight_play_audio_stream(NULL, NULL, NULL, stream));
  CHECK(flight_get_audio_stream_state(stream) == STOPPED);
  flight_pause_audio_stream(stream);
  flight_resume_audio_stream(stream);
  CHECK(flight_get_audio_stream_state(stream) == STOPPED);

  void *source = flight_get_audio_stream_source_handle(stream);
  flight_free_audio_source_handle(source);
  flight_destroy_audio_stream(stream);
  flight_destroy_audio_stream(stream);
  CHECK(flight_get_audio_stream_state(stream) == STOPPED);

  CHECK(flight_get_audio_stream_pending_length(NULL) == 0);
  flight_destroy_audio_stream(NULL);
  flight_free_audio_stream_ref(stream);
  printf("flight-ffi audio stream: ok\n");
  return 0;
}
