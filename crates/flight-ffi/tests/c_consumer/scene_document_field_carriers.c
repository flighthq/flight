/* Strict-C proof for owned Flight document fields and retained validator schemas. */

#include <stdbool.h>
#include <stddef.h>
#include <stdio.h>
#include <string.h>

#include "flight_ffi.h"

typedef struct ValidatorContext {
  int calls;
  int releases;
  bool accepts;
} ValidatorContext;

static bool validate_present_string(void *opaque, void *value) {
  ValidatorContext *context = (ValidatorContext *)opaque;
  context->calls += 1;
  return context->accepts && value != NULL;
}

static void release_validator(void *opaque) {
  ValidatorContext *context = (ValidatorContext *)opaque;
  context->releases += 1;
}

static int check(int ok, const char *what) {
  if (!ok) {
    printf("flight-ffi scene document field carriers: FAILED %s\n", what);
  }
  return ok;
}

int main(void) {
  int ok = 1;
  ValidatorContext context = {0, 0, true};
  void *fields = flight_create_flight_document_fields();
  void *schema = flight_create_flight_document_field_schema(
      "title", true, validate_present_string, &context, release_validator);
  ok &= check(fields != NULL && schema != NULL, "create carriers");
  ok &= check(flight_set_flight_document_fields_string(fields, "title", "Flight"),
              "insert string field");
  ok &= check(flight_get_flight_document_field_schema_required(schema),
              "read required schema flag");
  ok &= check(!flight_has_flight_document_field_schema_default_value(schema),
              "schema starts without default");

  void *refusal = flight_check_flight_document_fields(fields, schema, 1, 0, "fields");
  ok &= check(refusal == NULL && context.calls == 1,
              "validator accepts present field");

  context.accepts = false;
  refusal = flight_check_flight_document_fields(fields, schema, 1, 7, "fields");
  char *refusal_path = flight_get_flight_document_refusal_explanation_path(refusal);
  ok &= check(refusal != NULL && context.calls == 2 &&
                  flight_get_flight_document_refusal_explanation_reason(refusal) ==
                      flight_get_flight_document_refusal_reason_field_invalid() &&
                  refusal_path != NULL &&
                  strcmp(refusal_path, "scenes[7].fields.title") == 0,
              "validator rejection reports the authored field path");
  flight_free_string(refusal_path);
  flight_free_flight_document_refusal_explanation(refusal);
  context.accepts = true;

  ok &= check(flight_set_flight_document_field_schema_name(schema, "missing"),
              "rename schema");
  refusal = flight_check_flight_document_fields(fields, schema, 1, 0, "fields");
  refusal_path = flight_get_flight_document_refusal_explanation_path(refusal);
  ok &= check(refusal != NULL && context.calls == 2 &&
                  flight_get_flight_document_refusal_explanation_reason(refusal) ==
                      flight_get_flight_document_refusal_reason_field_invalid() &&
                  refusal_path != NULL &&
                  strcmp(refusal_path, "scenes[0].fields.missing") == 0,
              "required missing field refuses before callback");
  flight_free_string(refusal_path);
  flight_free_flight_document_refusal_explanation(refusal);

  flight_free_flight_document_fields(fields);
  ok &= check(context.releases == 0, "fields do not own validator context");
  flight_free_flight_document_field_schema(schema);
  ok &= check(context.releases == 1, "schema releases validator context once");

  if (!ok) {
    return 1;
  }
  printf("flight-ffi scene document field carriers: ok\n");
  return 0;
}
