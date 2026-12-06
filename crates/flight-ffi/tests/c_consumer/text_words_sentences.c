/* Word and sentence boundaries from C through the bundled segmenter, at UTF-16 offsets. Words follow
 * Unicode word bounds: accented letters and an inner apostrophe stay in one word-like segment, while
 * punctuation, spaces and an emoji (a surrogate pair, two UTF-16 units) are their own segments that
 * are not word-like. Sentences end after terminal punctuation and its trailing spaces; a decimal
 * point inside a number does not end one, an unterminated tail is its own sentence, and sentence
 * segments carry no word-like flag. One caller-owned vector is cleared and refilled by each call. */

#include <stdbool.h>
#include <stddef.h>
#include <stdio.h>
#include <string.h>

#include "flight_ffi.h"

static int failures = 0;

static void check(bool ok, const char *what) {
  if (!ok) {
    printf("flight-ffi text words sentences: FAILED %s\n", what);
    failures += 1;
  }
}

struct Expected {
  const char *text;
  size_t start;
  size_t end;
  int word_like; /* 1 or 0, or -1 when the segment carries no flag */
};

static bool segments_are(void *segments, const struct Expected *expected, size_t count) {
  bool ok = flight_vec_text_segment_len(segments) == count;
  if (!ok) {
    printf("got %zu segments, expected %zu\n", flight_vec_text_segment_len(segments), count);
  }
  for (size_t index = 0; index < flight_vec_text_segment_len(segments); index += 1) {
    void *segment = flight_vec_text_segment_get(segments, index);
    char *text = flight_get_text_segment_text(segment);
    bool word_like = false;
    bool has_flag = flight_get_text_segment_is_word_like(segment, &word_like);
    int flag = has_flag ? (word_like ? 1 : 0) : -1;
    bool matches = index < count && text != NULL && strcmp(text, expected[index].text) == 0 &&
                   flight_get_text_segment_start(segment) == expected[index].start &&
                   flight_get_text_segment_end(segment) == expected[index].end &&
                   flag == expected[index].word_like;
    if (!matches) {
      printf("segment %zu: \"%s\" %zu..%zu word_like=%d\n", index, text == NULL ? "(null)" : text,
             flight_get_text_segment_start(segment), flight_get_text_segment_end(segment), flag);
      ok = false;
    }
    flight_free_string(text);
  }
  return ok;
}

int main(void) {
  void *segmenter = flight_get_web_text_segmenter_backend();
  void *segments = flight_vec_text_segment_create();

  /* "Héllo, can't 🙂 wörld." */
  flight_segment_words(segments, segmenter,
                       "H\xc3\xa9llo, can't \xf0\x9f\x99\x82 w\xc3\xb6rld.", NULL);
  const struct Expected words[] = {
      {"H\xc3\xa9llo", 0, 5, 1}, {",", 5, 6, 0},  {" ", 6, 7, 0},
      {"can't", 7, 12, 1},       {" ", 12, 13, 0}, {"\xf0\x9f\x99\x82", 13, 15, 0},
      {" ", 15, 16, 0},          {"w\xc3\xb6rld", 16, 21, 1}, {".", 21, 22, 0},
  };
  check(segments_are(segments, words, sizeof words / sizeof words[0]),
        "word bounds keep accented and apostrophe words whole at UTF-16 offsets");

  /* "Hi there! Ça va? 🙂 Yes." */
  flight_segment_sentences(segments, segmenter,
                           "Hi there! \xc3\x87" "a va? \xf0\x9f\x99\x82 Yes.", NULL);
  const struct Expected sentences[] = {
      {"Hi there! ", 0, 10, -1},
      {"\xc3\x87" "a va? ", 10, 17, -1},
      {"\xf0\x9f\x99\x82 Yes.", 17, 24, -1},
  };
  check(segments_are(segments, sentences, sizeof sentences / sizeof sentences[0]),
        "sentences end after terminal punctuation and its spaces, at UTF-16 offsets");

  flight_segment_sentences(segments, segmenter, "Pi is 3.14 today. And then", NULL);
  const struct Expected numbered[] = {
      {"Pi is 3.14 today. ", 0, 18, -1},
      {"And then", 18, 26, -1},
  };
  check(segments_are(segments, numbered, sizeof numbered / sizeof numbered[0]),
        "a decimal point does not end a sentence and an unterminated tail is its own");

  flight_segment_words(segments, segmenter, "", NULL);
  check(flight_vec_text_segment_len(segments) == 0, "empty text clears the vector");
  flight_segment_sentences(segments, NULL, "One. Two.", NULL);
  flight_segment_words(segments, segmenter, NULL, NULL);
  check(flight_vec_text_segment_len(segments) == 0, "NULL segmenter or text leaves the vector untouched");
  flight_segment_words(NULL, segmenter, "x", NULL);

  flight_vec_text_segment_free(segments);
  if (failures != 0) {
    return 1;
  }
  puts("flight-ffi text words sentences: ok");
  return 0;
}
