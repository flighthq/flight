use super::*;

use crate::flight_amf_amf3_value_test::every_amf3_kind;

fn array(dense: Vec<AmfValue>) -> AmfValue {
    return AmfValue::Array(AmfArray {
        associative: Vec::new(),
        dense,
    });
}

fn decode(bytes: &[u8]) -> AmfValue {
    return decode_amf0_value(bytes, 0).expect("decodes").value;
}

fn encode(value: &AmfValue) -> Vec<u8> {
    return encode_amf0_value(value).expect("encodes").into_vec();
}

fn encode_reason(value: &AmfValue) -> AmfEncodeFailureReason {
    assert_eq!(encode_amf0_value(value), None);
    return explain_amf0_value_encode(value).reason;
}

/// One AMF0 value of every form AMF0 writes, with a shared reference and a cycle.
fn every_amf0_kind() -> Vec<AmfValue> {
    return vec![
        AmfValue::Undefined,
        AmfValue::Null,
        AmfValue::Boolean(true),
        AmfValue::Number(-2.5),
        AmfValue::String("héllo".to_string()),
        AmfValue::String("x".repeat(0x1_0000)),
        AmfValue::Date(1_700_000_000_000.0),
        AmfValue::XmlDocument("<a/>".to_string()),
        AmfValue::Array(AmfArray {
            associative: vec![member("k", AmfValue::Null)],
            dense: Vec::new(),
        }),
        array(vec![
            typed_point(),
            anonymous(),
            AmfValue::Reference(AmfReference { index: 1 }),
        ]),
        array(vec![AmfValue::Reference(AmfReference { index: 0 })]),
    ];
}

fn anonymous() -> AmfValue {
    return AmfValue::Object(AmfObject {
        dynamic_members: vec![member("a", AmfValue::Number(2.0))],
        is_dynamic: true,
        sealed_members: Vec::new(),
        type_name: String::new(),
    });
}

fn member(name: &str, value: AmfValue) -> AmfMember {
    return AmfMember {
        name: name.to_string(),
        value,
    };
}

fn number(value: f64) -> Vec<u8> {
    let mut bytes = vec![0x00];
    bytes.extend_from_slice(&value.to_be_bytes());
    return bytes;
}

fn reason(bytes: &[u8]) -> AmfDecodeFailureReason {
    assert!(decode_amf0_value(bytes, 0).is_none());
    return explain_amf0_value_decode(bytes, 0).reason;
}

fn switch(value: AmfValue) -> AmfValue {
    return AmfValue::Switch(AmfSwitch {
        value: Box::new(value),
    });
}

fn typed_point() -> AmfValue {
    return AmfValue::Object(AmfObject {
        dynamic_members: Vec::new(),
        is_dynamic: false,
        sealed_members: vec![member("x", AmfValue::Null)],
        type_name: "Foo".to_string(),
    });
}

mod decode_amf0_value {
    use super::*;

    #[test]
    fn reads_scalars_and_reports_the_end_offset() {
        let mut bytes = number(1.5);
        bytes.extend_from_slice(&[0x01, 0x01, 0x02, 0x00, 0x02, b'h', b'i', 0x05, 0x06]);
        let mut offset = 0;
        let mut values = Vec::new();
        while offset < bytes.len() {
            let result = decode_amf0_value(&bytes, offset).unwrap();
            offset = result.end;
            values.push(result.value);
        }
        assert_eq!(
            values,
            vec![
                AmfValue::Number(1.5),
                AmfValue::Boolean(true),
                AmfValue::String("hi".to_string()),
                AmfValue::Null,
                AmfValue::Undefined,
            ]
        );
    }

    #[test]
    fn reads_anonymous_and_typed_objects() {
        let mut bytes = vec![0x03, 0x00, 0x01, b'a'];
        bytes.extend_from_slice(&number(2.0));
        bytes.extend_from_slice(&[0x00, 0x00, 0x09]);
        assert_eq!(decode(&bytes), anonymous());
        let typed = [
            0x10, 0x00, 0x03, b'F', b'o', b'o', 0x00, 0x01, b'x', 0x05, 0x00, 0x00, 0x09,
        ];
        assert_eq!(decode(&typed), typed_point());
    }

    #[test]
    fn reads_ecma_and_strict_arrays() {
        let ecma = [0x08, 0, 0, 0, 1, 0x00, 0x01, b'k', 0x06, 0x00, 0x00, 0x09];
        assert_eq!(
            decode(&ecma),
            AmfValue::Array(AmfArray {
                associative: vec![member("k", AmfValue::Undefined)],
                dense: Vec::new(),
            })
        );
        assert_eq!(
            decode(&[0x0a, 0, 0, 0, 2, 0x05, 0x06]),
            array(vec![AmfValue::Null, AmfValue::Undefined])
        );
    }

    #[test]
    fn reads_shared_and_cyclic_references_as_reference_values() {
        let shared = [0x0a, 0, 0, 0, 2, 0x03, 0x00, 0x00, 0x09, 0x07, 0x00, 0x01];
        let empty = AmfValue::Object(AmfObject {
            dynamic_members: Vec::new(),
            is_dynamic: true,
            sealed_members: Vec::new(),
            type_name: String::new(),
        });
        assert_eq!(
            decode(&shared),
            array(vec![empty, AmfValue::Reference(AmfReference { index: 1 })])
        );
        assert_eq!(
            decode(&[0x0a, 0, 0, 0, 1, 0x07, 0x00, 0x00]),
            array(vec![AmfValue::Reference(AmfReference { index: 0 })])
        );
    }

    #[test]
    fn reads_dates_long_strings_and_xml_documents() {
        let mut date = vec![0x0b];
        date.extend_from_slice(&1000f64.to_be_bytes());
        date.extend_from_slice(&[0x01, 0x2c]);
        assert_eq!(decode(&date), AmfValue::Date(1000.0));
        assert_eq!(
            decode(&[0x0c, 0, 0, 0, 2, b'h', b'i']),
            AmfValue::String("hi".to_string())
        );
        assert_eq!(
            decode(&[0x0f, 0, 0, 0, 4, b'<', b'a', b'/', b'>']),
            AmfValue::XmlDocument("<a/>".to_string())
        );
    }

    #[test]
    fn reads_each_switched_value_in_its_own_amf3_scope() {
        assert_eq!(decode(&[0x11, 0x04, 0x05]), switch(AmfValue::Integer(5)));
        let twice = [
            0x0a, 0, 0, 0, 2, 0x11, 0x06, 0x03, b'a', 0x11, 0x06, 0x03, b'a',
        ];
        let switched = switch(AmfValue::String("a".to_string()));
        assert_eq!(decode(&twice), array(vec![switched.clone(), switched]));
        let cyclic = [0x0a, 0, 0, 0, 1, 0x11, 0x09, 0x03, 0x01, 0x09, 0x00];
        assert_eq!(
            decode(&cyclic),
            array(vec![switch(array(vec![AmfValue::Reference(
                AmfReference { index: 0 }
            )]))])
        );
    }

    #[test]
    fn refuses_malformed_input() {
        assert!(decode_amf0_value(&[], 0).is_none());
        assert!(decode_amf0_value(&[0x0d], 0).is_none());
        assert!(decode_amf0_value(&[0x05], 3).is_none());
    }
}

mod encode_amf0_value {
    use super::*;

    #[test]
    fn writes_each_amf0_form() {
        assert_eq!(encode(&AmfValue::Number(1.5)), number(1.5));
        assert_eq!(encode(&AmfValue::Boolean(true)), vec![0x01, 0x01]);
        assert_eq!(
            encode(&AmfValue::String("hi".to_string())),
            vec![0x02, 0x00, 0x02, b'h', b'i']
        );
        let mut date = vec![0x0b];
        date.extend_from_slice(&1000f64.to_be_bytes());
        date.extend_from_slice(&[0x00, 0x00]);
        assert_eq!(encode(&AmfValue::Date(1000.0)), date);
        assert_eq!(
            encode(&typed_point()),
            vec![
                0x10, 0x00, 0x03, b'F', b'o', b'o', 0x00, 0x01, b'x', 0x05, 0x00, 0x00, 0x09
            ]
        );
        assert_eq!(
            encode(&array(vec![AmfValue::Null])),
            vec![0x0a, 0, 0, 0, 1, 0x05]
        );
        let ecma = AmfValue::Array(AmfArray {
            associative: vec![member("k", AmfValue::Undefined)],
            dense: Vec::new(),
        });
        assert_eq!(
            encode(&ecma),
            vec![0x08, 0, 0, 0, 1, 0x00, 0x01, b'k', 0x06, 0x00, 0x00, 0x09]
        );
    }

    #[test]
    fn writes_a_long_string_past_the_short_length() {
        let bytes = encode(&AmfValue::String("x".repeat(0x1_0000)));
        assert_eq!(&bytes[..5], &[0x0c, 0x00, 0x01, 0x00, 0x00]);
    }

    #[test]
    fn writes_references_and_switched_values() {
        assert_eq!(
            encode(&array(vec![AmfValue::Reference(AmfReference { index: 0 })])),
            vec![0x0a, 0, 0, 0, 1, 0x07, 0x00, 0x00]
        );
        assert_eq!(
            encode(&switch(AmfValue::Integer(5))),
            vec![0x11, 0x04, 0x05]
        );
        let switched = switch(AmfValue::String("a".to_string()));
        assert_eq!(
            encode(&array(vec![switched.clone(), switched])),
            vec![
                0x0a, 0, 0, 0, 2, 0x11, 0x06, 0x03, b'a', 0x11, 0x06, 0x03, b'a'
            ]
        );
    }

    #[test]
    fn round_trips_every_amf0_form_and_every_switched_amf3_kind() {
        for value in every_amf0_kind() {
            assert_eq!(decode(&encode(&value)), value);
        }
        for value in every_amf3_kind() {
            let switched = switch(value);
            assert_eq!(decode(&encode(&switched)), switched);
        }
    }

    #[test]
    fn returns_none_for_a_value_it_cannot_encode() {
        assert_eq!(encode_amf0_value(&AmfValue::Integer(5)), None);
    }
}

mod explain_amf0_value_decode {
    use super::*;

    #[test]
    fn reports_none_for_a_value_that_decodes() {
        assert_eq!(
            explain_amf0_value_decode(&[0x05], 0).reason,
            AmfDecodeFailureReason::None
        );
    }

    #[test]
    fn names_each_refusal_and_its_offset() {
        assert_eq!(reason(&[0x00, 0x00]), AmfDecodeFailureReason::Truncated);
        assert_eq!(reason(&[0x12]), AmfDecodeFailureReason::UnknownMarker);
        assert_eq!(reason(&[0x09]), AmfDecodeFailureReason::UnknownMarker);
        assert_eq!(reason(&[0x04]), AmfDecodeFailureReason::UnsupportedMarker);
        assert_eq!(reason(&[0x0d]), AmfDecodeFailureReason::UnsupportedMarker);
        assert_eq!(reason(&[0x0e]), AmfDecodeFailureReason::UnsupportedMarker);
        assert_eq!(
            reason(&[0x07, 0x00, 0x00]),
            AmfDecodeFailureReason::ReferenceOutOfRange
        );
        assert_eq!(
            reason(&[0x02, 0x00, 0x01, 0xff]),
            AmfDecodeFailureReason::InvalidUtf8
        );
        assert_eq!(
            reason(&[0x03, 0x00, 0x00, 0x05]),
            AmfDecodeFailureReason::UnknownMarker
        );
        assert_eq!(
            reason(&[0x11, 0x0a, 0x07, 0x07, b'F', b'o', b'o']),
            AmfDecodeFailureReason::Externalizable
        );
        let explanation = explain_amf0_value_decode(&[0x05], 3);
        assert_eq!(explanation.reason, AmfDecodeFailureReason::OffsetOutOfRange);
        assert_eq!(explanation.offset, 3);
        let nested = explain_amf0_value_decode(&[0x0a, 0, 0, 0, 2, 0x05, 0x12], 0);
        assert_eq!(nested.reason, AmfDecodeFailureReason::UnknownMarker);
        assert_eq!(nested.offset, 6);
    }

    #[test]
    fn refuses_nesting_past_the_limit() {
        let mut bytes = Vec::new();
        for _ in 0..200 {
            bytes.extend_from_slice(&[0x0a, 0, 0, 0, 1]);
        }
        bytes.push(0x05);
        assert_eq!(reason(&bytes), AmfDecodeFailureReason::NestingTooDeep);
    }
}

mod explain_amf0_value_encode {
    use super::*;

    #[test]
    fn reports_none_for_a_value_that_encodes() {
        for value in every_amf0_kind() {
            assert_eq!(
                explain_amf0_value_encode(&value).reason,
                AmfEncodeFailureReason::None
            );
        }
    }

    #[test]
    fn names_each_refusal() {
        let empty_name = AmfValue::Array(AmfArray {
            associative: vec![member("", AmfValue::Null)],
            dense: Vec::new(),
        });
        assert_eq!(
            encode_reason(&empty_name),
            AmfEncodeFailureReason::EmptyMemberName
        );
        let long_name = AmfValue::Object(AmfObject {
            dynamic_members: vec![member(&"n".repeat(0x1_0000), AmfValue::Null)],
            is_dynamic: true,
            sealed_members: Vec::new(),
            type_name: String::new(),
        });
        assert_eq!(
            encode_reason(&long_name),
            AmfEncodeFailureReason::LengthOverflow
        );
        let sealed_with_dynamic = AmfValue::Object(AmfObject {
            dynamic_members: vec![member("a", AmfValue::Null)],
            is_dynamic: false,
            sealed_members: Vec::new(),
            type_name: "T".to_string(),
        });
        assert_eq!(
            encode_reason(&sealed_with_dynamic),
            AmfEncodeFailureReason::DynamicMembersOnSealedObject
        );
        let mixed = AmfValue::Array(AmfArray {
            associative: vec![member("k", AmfValue::Null)],
            dense: vec![AmfValue::Null],
        });
        for amf3_only in [AmfValue::Integer(5), AmfValue::Xml(String::new()), mixed] {
            assert_eq!(
                encode_reason(&amf3_only),
                AmfEncodeFailureReason::Amf3OnlyValue
            );
        }
        assert_eq!(
            encode_reason(&AmfValue::Reference(AmfReference { index: 0 })),
            AmfEncodeFailureReason::ReferenceOutOfRange
        );
        assert_eq!(
            encode_reason(&switch(switch(AmfValue::Null))),
            AmfEncodeFailureReason::SwitchOutsideAmf0
        );
    }
}
