# flight-amf

Reads and writes AMF0 and AMF3 as plain data `AmfValue` records, with the same API as `@flighthq/amf`.

A decode reads one value at a byte offset and returns it with the offset where the next value starts. References to earlier complex values decode as `AmfValue::Reference` with the index the format's reference table gives them, so shared and cyclic object graphs round-trip; `get_amf0_reference_target` and `get_amf3_reference_target` resolve an index. An AMF3 value inside AMF0 is an `AmfValue::Switch`, with its own AMF3 scope. Objects keep their class name as data; no class is looked up. Externalizable AMF3 objects are refused because the format does not define their payload. Every `None` has an `explain_*` query.

## Precision

- `AmfValue::Number`, `AmfValue::Date` and `AmfDoubleVector::values` use `f64` because AMF stores them as IEEE-754 binary64 values.
- `AmfSwitch::value` is a `Box<AmfValue>`: the one owned child of a recursive value.
