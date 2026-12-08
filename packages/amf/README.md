# AMF

Reads and writes AMF0 and AMF3 as plain data. Every value is an `AmfValue`, a tagged record whose `kind` names its form. No class is looked up or instantiated: an object keeps the class name the bytes carry in `typeName`, with its sealed and dynamic members as name and value pairs.

`decodeAmf0Value` and `decodeAmf3Value` read one value at a byte offset and return it with the offset where the next value starts. A reference to an earlier object decodes as a `Reference` holding its index in the scope's reference table, so shared and cyclic object graphs survive a round trip. `getAmf0ReferenceTarget` and `getAmf3ReferenceTarget` resolve an index against the scope's root. An AMF3 value inside AMF0 data decodes as a `Switch`, which starts its own AMF3 scope.

`encodeAmf0Value` and `encodeAmf3Value` write one value with fresh reference tables. AMF3 writes repeated strings and class traits as references. AMF0 writes only the forms AMF0 has; wrap anything else in a `Switch`. A `Reference` must name a value already written in its scope.

Decoding refuses an externalizable AMF3 object, because its payload is defined by its class rather than by the format; `explainAmf3ValueDecode` reports the class name. Every refusal has an `explain*` query that reports why, and for a decode, the offset where it stopped. Values nest at most 128 deep.

The Rust crate `flight-amf` has the same API with snake_case names.
