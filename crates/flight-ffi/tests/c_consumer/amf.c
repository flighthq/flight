#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "flight_ffi.h"

static void check(bool passed, const char *message) {
    if (!passed) {
        fprintf(stderr, "%s\n", message);
        exit(EXIT_FAILURE);
    }
}

static bool text_equals(char *text, const char *expected) {
    bool equal = text != NULL && strcmp(text, expected) == 0;
    flight_free_string(text);
    return equal;
}

int main(void) {
    /* Build [{name: "flight", score: 7} as com.example.Item, <reference to the array itself>]. */
    void *name = flight_create_amf_value_from_string("flight");
    void *score = flight_create_amf_value_from_integer(7);
    void *object = flight_create_amf_object("com.example.Item", false);
    check(object != NULL, "create a typed object");
    check(flight_add_amf_object_sealed_member(object, "name", name), "add the name member");
    check(flight_add_amf_object_sealed_member(object, "score", score), "add the score member");
    check(!flight_add_amf_object_sealed_member(object, NULL, score), "a NULL name is refused");
    void *object_value = flight_create_amf_value_from_object(object);
    void *self = flight_create_amf_reference(0);
    void *self_value = flight_create_amf_value_from_reference(self);
    void *array = flight_create_amf_array();
    check(flight_add_amf_array_dense_value(array, object_value), "add the object");
    check(flight_add_amf_array_dense_value(array, self_value), "add the cycle");
    void *root = flight_create_amf_value_from_array(array);

    /* AMF3 round trip, read back through the lent accessors. */
    void *encoded = flight_encode_amf3_value(root);
    check(encoded != NULL, "encode AMF3");
    size_t length = flight_encode_amf3_value_result_len(encoded);
    const uint8_t *bytes = flight_encode_amf3_value_result_get(encoded, 0);
    void *result = flight_decode_amf3_value((void *)bytes, length, 0);
    check(result != NULL, "decode AMF3");
    check(flight_get_amf_decode_result_end(result) == length, "decode reads every byte");
    const void *decoded = flight_get_amf_decode_result_value(result);
    check(flight_get_amf_value_variant((void *)decoded) == 9, "the root is an array");
    void *decoded_array = flight_get_amf_value_array((void *)decoded);
    check(flight_get_amf_array_dense_len(decoded_array) == 2, "both dense values survive");
    void *item = flight_get_amf_value_object((void *)flight_get_amf_array_dense_at(decoded_array, 0));
    check(text_equals(flight_get_amf_object_type_name(item), "com.example.Item"), "the class name is data");
    check(flight_get_amf_object_sealed_members_len(item) == 2, "both sealed members survive");
    void *second = flight_get_amf_object_sealed_members_at(item, 1);
    check(text_equals(flight_get_amf_member_name(second), "score"), "members keep their order");
    int32_t score_out = 0;
    check(flight_get_amf_value_integer((void *)flight_get_amf_member_value(second), &score_out), "the score is an integer");
    check(score_out == 7, "the score round trips");
    void *cycle = flight_get_amf_value_reference((void *)flight_get_amf_array_dense_at(decoded_array, 1));
    check(cycle != NULL && flight_get_amf_reference_index(cycle) == 0, "the cycle decodes as a reference");
    check(flight_get_amf3_reference_target((void *)decoded, 0) == decoded, "the reference resolves to the root");
    check(flight_get_amf_array_dense_at(decoded_array, 2) == NULL, "reading past the end is NULL");

    /* AMF0 carries AMF3-only values only behind a switch. */
    check(flight_encode_amf0_value(score) == NULL, "AMF0 refuses a bare integer");
    void *refusal = flight_explain_amf0_value_encode(score);
    check(flight_get_amf_encode_explanation_reason(refusal) == flight_get_amf_encode_failure_reason_amf3_only_value(),
          "the refusal names the AMF3-only value");
    void *switched = flight_create_amf_switch(root);
    void *switched_value = flight_create_amf_value_from_switch(switched);
    void *amf0 = flight_encode_amf0_value(switched_value);
    check(amf0 != NULL, "encode AMF0 with a switch");
    const uint8_t *amf0_bytes = flight_encode_amf0_value_result_get(amf0, 0);
    check(amf0_bytes[0] == 0x11, "the switch marker leads");
    void *amf0_result = flight_decode_amf0_value((void *)amf0_bytes, flight_encode_amf0_value_result_len(amf0), 0);
    const void *amf0_value = flight_get_amf_decode_result_value(amf0_result);
    void *amf0_switch = flight_get_amf_value_switch((void *)amf0_value);
    check(flight_get_amf_value_variant((void *)flight_get_amf_switch_value(amf0_switch)) == 9, "the switch holds the array");

    /* A refused decode reports why and where. */
    uint8_t externalizable[] = {0x0a, 0x07, 0x07, 'F', 'o', 'o'};
    check(flight_decode_amf3_value(externalizable, sizeof externalizable, 0) == NULL, "externalizable is refused");
    void *explanation = flight_explain_amf3_value_decode(externalizable, sizeof externalizable, 0);
    check(flight_get_amf_decode_explanation_reason(explanation) == flight_get_amf_decode_failure_reason_externalizable(),
          "the explanation names externalizable");
    check(text_equals(flight_get_amf_decode_explanation_type_name(explanation), "Foo"), "and the class name");

    /* Builders for the remaining records. */
    int32_t ints[] = {-1, 2};
    void *ints_vector = flight_create_amf_int_vector(ints, 2, true);
    void *ints_value = flight_create_amf_value_from_int_vector(ints_vector);
    void *dictionary = flight_create_amf_dictionary(false);
    check(flight_add_amf_dictionary_entry(dictionary, name, ints_value), "add a dictionary entry");
    void *dictionary_value = flight_create_amf_value_from_dictionary(dictionary);
    void *dictionary_bytes = flight_encode_amf3_value(dictionary_value);
    void *dictionary_result = flight_decode_amf3_value(
        (void *)flight_encode_amf3_value_result_get(dictionary_bytes, 0), flight_encode_amf3_value_result_len(dictionary_bytes), 0);
    void *decoded_dictionary = flight_get_amf_value_dictionary((void *)flight_get_amf_decode_result_value(dictionary_result));
    void *entry = flight_get_amf_dictionary_entries_at(decoded_dictionary, 0);
    check(text_equals(flight_get_amf_value_string((void *)flight_get_amf_dictionary_entry_key(entry)), "flight"),
          "the dictionary key round trips");
    check(flight_get_amf_value_variant((void *)flight_get_amf_dictionary_entry_value(entry)) == 12, "the value is an int vector");
    uint8_t raw[] = {1, 2, 3};
    void *byte_array = flight_create_amf_byte_array(raw, sizeof raw);
    uint8_t copy[3] = {0};
    size_t copied = 0;
    check(flight_get_amf_byte_array_bytes(byte_array, copy, sizeof copy, &copied) && copied == 3 && copy[2] == 3,
          "the byte array copies its bytes");
    double doubles[] = {0.5};
    uint32_t uints[] = {4000000000u};
    void *double_vector = flight_create_amf_double_vector(doubles, 1, false);
    void *uint_vector = flight_create_amf_uint_vector(uints, 1, false);
    void *object_vector = flight_create_amf_object_vector("P", false);
    check(flight_add_amf_object_vector_value(object_vector, object_value), "add an object vector value");
    check(flight_get_amf_object_vector_values_len(object_vector) == 1, "the object vector holds it");
    check(flight_get_amf_value_variant((void *)flight_get_amf_object_vector_values_at(object_vector, 0)) == 10,
          "the object vector lends the object");

    flight_free_amf_object_vector(object_vector);
    flight_free_amf_uint_vector(uint_vector);
    flight_free_amf_double_vector(double_vector);
    flight_free_amf_byte_array(byte_array);
    flight_free_amf_dictionary(decoded_dictionary);
    flight_free_amf_decode_result(dictionary_result);
    flight_encode_amf3_value_result_free(dictionary_bytes);
    flight_free_amf_value(dictionary_value);
    flight_free_amf_dictionary(dictionary);
    flight_free_amf_value(ints_value);
    flight_free_amf_int_vector(ints_vector);
    flight_free_amf_decode_explanation(explanation);
    flight_free_amf_switch(amf0_switch);
    flight_free_amf_decode_result(amf0_result);
    flight_encode_amf0_value_result_free(amf0);
    flight_free_amf_value(switched_value);
    flight_free_amf_switch(switched);
    flight_free_amf_encode_explanation(refusal);
    flight_free_amf_reference(cycle);
    flight_free_amf_object(item);
    flight_free_amf_array(decoded_array);
    flight_free_amf_decode_result(result);
    flight_encode_amf3_value_result_free(encoded);
    flight_free_amf_value(root);
    flight_free_amf_array(array);
    flight_free_amf_value(self_value);
    flight_free_amf_reference(self);
    flight_free_amf_value(object_value);
    flight_free_amf_object(object);
    flight_free_amf_value(score);
    flight_free_amf_value(name);
    puts("flight-ffi amf: ok");
    return 0;
}
