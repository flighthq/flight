use super::*;

fn array(dense: Vec<AmfValue>) -> AmfValue {
    return AmfValue::Array(AmfArray {
        associative: Vec::new(),
        dense,
    });
}

fn decode(bytes: &[u8]) -> AmfValue {
    return decode_amf3_value(bytes, 0).expect("decodes").value;
}

fn encode(value: &AmfValue) -> Vec<u8> {
    return encode_amf3_value(value).expect("encodes").into_vec();
}

fn encode_reason(value: &AmfValue) -> AmfEncodeFailureReason {
    assert_eq!(encode_amf3_value(value), None);
    return explain_amf3_value_encode(value).reason;
}

fn member(name: &str, value: AmfValue) -> AmfMember {
    return AmfMember {
        name: name.to_string(),
        value,
    };
}

fn reason(bytes: &[u8]) -> AmfDecodeFailureReason {
    assert!(decode_amf3_value(bytes, 0).is_none());
    return explain_amf3_value_decode(bytes, 0).reason;
}

fn reference(index: usize) -> AmfValue {
    return AmfValue::Reference(AmfReference { index });
}

fn sealed_point() -> AmfValue {
    return AmfValue::Object(AmfObject {
        dynamic_members: Vec::new(),
        is_dynamic: false,
        sealed_members: vec![member("x", AmfValue::Integer(1))],
        type_name: "P".to_string(),
    });
}

/// One AMF3 value of every kind, with nested members, a shared reference and a cycle.
pub(crate) fn every_amf3_kind() -> Vec<AmfValue> {
    return vec![
        AmfValue::Undefined,
        AmfValue::Null,
        AmfValue::Boolean(false),
        AmfValue::Boolean(true),
        AmfValue::Integer(-0x1000_0000),
        AmfValue::Integer(0x0fff_ffff),
        AmfValue::Number(-2.5),
        AmfValue::String("héllo".to_string()),
        AmfValue::Date(1_700_000_000_000.0),
        AmfValue::XmlDocument("<a/>".to_string()),
        AmfValue::Xml("<b/>".to_string()),
        AmfValue::Array(AmfArray {
            associative: vec![member("k", AmfValue::String("v".to_string()))],
            dense: vec![AmfValue::String("v".to_string()), AmfValue::Null],
        }),
        AmfValue::Object(AmfObject {
            dynamic_members: vec![member("extra", sealed_point())],
            is_dynamic: true,
            sealed_members: vec![member("id", AmfValue::Integer(7))],
            type_name: "com.example.Item".to_string(),
        }),
        AmfValue::ByteArray(AmfByteArray {
            bytes: vec![0, 1, 254, 255].into_boxed_slice(),
        }),
        AmfValue::IntVector(AmfIntVector {
            is_fixed: true,
            values: vec![i32::MIN, -1, 0, i32::MAX],
        }),
        AmfValue::UintVector(AmfUintVector {
            is_fixed: false,
            values: vec![0, u32::MAX],
        }),
        AmfValue::DoubleVector(AmfDoubleVector {
            is_fixed: false,
            values: vec![0.5, f64::INFINITY],
        }),
        AmfValue::ObjectVector(AmfObjectVector {
            is_fixed: false,
            type_name: "P".to_string(),
            values: vec![sealed_point(), sealed_point()],
        }),
        AmfValue::Dictionary(AmfDictionary {
            entries: vec![AmfDictionaryEntry {
                key: sealed_point(),
                value: AmfValue::Boolean(true),
            }],
            has_weak_keys: true,
        }),
        array(vec![sealed_point(), reference(1), reference(0)]),
    ];
}

mod decode_amf3_value {
    use super::*;

    #[test]
    fn reads_scalars_and_reports_the_end_offset() {
        let bytes = [0x00, 0x01, 0x02, 0x03, 0x04, 0x05];
        let mut offset = 0;
        let mut values = Vec::new();
        while offset < bytes.len() {
            let result = decode_amf3_value(&bytes, offset).unwrap();
            offset = result.end;
            values.push(result.value);
        }
        assert_eq!(
            values,
            vec![
                AmfValue::Undefined,
                AmfValue::Null,
                AmfValue::Boolean(false),
                AmfValue::Boolean(true),
                AmfValue::Integer(5),
            ]
        );
        assert_eq!(
            decode(&[0x05, 0xc0, 0x04, 0, 0, 0, 0, 0, 0]),
            AmfValue::Number(-2.5)
        );
    }

    #[test]
    fn reads_every_u29_width_and_sign_extends_integers() {
        let cases: [(&[u8], i32); 10] = [
            (&[0x00], 0),
            (&[0x7f], 127),
            (&[0x81, 0x00], 128),
            (&[0xff, 0x7f], 0x3fff),
            (&[0x81, 0x80, 0x00], 0x4000),
            (&[0xff, 0xff, 0x7f], 0x1f_ffff),
            (&[0x80, 0xc0, 0x80, 0x00], 0x20_0000),
            (&[0xbf, 0xff, 0xff, 0xff], 0x0fff_ffff),
            (&[0xff, 0xff, 0xff, 0xff], -1),
            (&[0xc0, 0x80, 0x80, 0x00], -0x1000_0000),
        ];
        for (bytes, expected) in cases {
            let mut input = vec![0x04];
            input.extend_from_slice(bytes);
            assert_eq!(decode(&input), AmfValue::Integer(expected), "{bytes:?}");
        }
    }

    #[test]
    fn resolves_string_references_and_keeps_the_empty_string_out_of_the_table() {
        let bytes = [
            0x09, 0x09, 0x01, 0x06, 0x05, b'a', b'b', 0x06, 0x01, 0x06, 0x00, 0x06, 0x01,
        ];
        let strings = ["ab", "", "ab", ""]
            .iter()
            .map(|text| AmfValue::String(text.to_string()))
            .collect();
        assert_eq!(decode(&bytes), array(strings));
    }

    #[test]
    fn reads_objects_with_inline_and_referenced_traits() {
        let bytes = [
            0x09, 0x05, 0x01, 0x0a, 0x13, 0x03, b'P', 0x03, b'x', 0x04, 0x01, 0x0a, 0x01, 0x04,
            0x01,
        ];
        assert_eq!(decode(&bytes), array(vec![sealed_point(), sealed_point()]));
        let dynamic = [0x0a, 0x0b, 0x01, 0x03, b'a', 0x04, 0x01, 0x01];
        assert_eq!(
            decode(&dynamic),
            AmfValue::Object(AmfObject {
                dynamic_members: vec![member("a", AmfValue::Integer(1))],
                is_dynamic: true,
                sealed_members: Vec::new(),
                type_name: String::new(),
            })
        );
    }

    #[test]
    fn reads_shared_and_cyclic_references_as_reference_values() {
        let shared = [0x09, 0x05, 0x01, 0x0a, 0x0b, 0x01, 0x01, 0x0a, 0x02];
        let empty = AmfValue::Object(AmfObject {
            dynamic_members: Vec::new(),
            is_dynamic: true,
            sealed_members: Vec::new(),
            type_name: String::new(),
        });
        assert_eq!(decode(&shared), array(vec![empty, reference(1)]));
        assert_eq!(
            decode(&[0x09, 0x03, 0x01, 0x09, 0x00]),
            array(vec![reference(0)])
        );
    }

    #[test]
    fn counts_dates_xml_and_byte_arrays_in_the_object_table() {
        let bytes = [
            0x09, 0x0d, 0x01, 0x08, 0x01, 0x40, 0x8f, 0x40, 0, 0, 0, 0, 0, 0x07, 0x03, b'd', 0x0b,
            0x03, b'x', 0x0c, 0x05, 0x01, 0x02, 0x08, 0x02, 0x0c, 0x08,
        ];
        assert_eq!(
            decode(&bytes),
            array(vec![
                AmfValue::Date(1000.0),
                AmfValue::XmlDocument("d".to_string()),
                AmfValue::Xml("x".to_string()),
                AmfValue::ByteArray(AmfByteArray {
                    bytes: vec![1, 2].into_boxed_slice()
                }),
                reference(1),
                reference(4),
            ])
        );
    }

    #[test]
    fn reads_vectors_and_dictionaries() {
        assert_eq!(
            decode(&[0x0d, 0x05, 0x00, 0xff, 0xff, 0xff, 0xff, 0, 0, 0, 1]),
            AmfValue::IntVector(AmfIntVector {
                is_fixed: false,
                values: vec![-1, 1],
            })
        );
        assert_eq!(
            decode(&[0x0e, 0x03, 0x01, 0xff, 0xff, 0xff, 0xff]),
            AmfValue::UintVector(AmfUintVector {
                is_fixed: true,
                values: vec![u32::MAX],
            })
        );
        assert_eq!(
            decode(&[0x0f, 0x03, 0x00, 0x3f, 0xf0, 0, 0, 0, 0, 0, 0]),
            AmfValue::DoubleVector(AmfDoubleVector {
                is_fixed: false,
                values: vec![1.0],
            })
        );
        assert_eq!(
            decode(&[0x10, 0x03, 0x01, 0x01, 0x01]),
            AmfValue::ObjectVector(AmfObjectVector {
                is_fixed: true,
                type_name: String::new(),
                values: vec![AmfValue::Null],
            })
        );
        assert_eq!(
            decode(&[0x11, 0x03, 0x00, 0x06, 0x03, b'k', 0x04, 0x02]),
            AmfValue::Dictionary(AmfDictionary {
                entries: vec![AmfDictionaryEntry {
                    key: AmfValue::String("k".to_string()),
                    value: AmfValue::Integer(2),
                }],
                has_weak_keys: false,
            })
        );
    }

    #[test]
    fn refuses_malformed_input() {
        assert!(decode_amf3_value(&[], 0).is_none());
        assert!(decode_amf3_value(&[0x12], 0).is_none());
        assert!(decode_amf3_value(&[0x01], 2).is_none());
    }
}

mod encode_amf3_value {
    use super::*;

    #[test]
    fn writes_every_u29_width() {
        let cases: [(i32, &[u8]); 10] = [
            (0, &[0x00]),
            (127, &[0x7f]),
            (128, &[0x81, 0x00]),
            (0x3fff, &[0xff, 0x7f]),
            (0x4000, &[0x81, 0x80, 0x00]),
            (0x1f_ffff, &[0xff, 0xff, 0x7f]),
            (0x20_0000, &[0x80, 0xc0, 0x80, 0x00]),
            (0x0fff_ffff, &[0xbf, 0xff, 0xff, 0xff]),
            (-1, &[0xff, 0xff, 0xff, 0xff]),
            (-0x1000_0000, &[0xc0, 0x80, 0x80, 0x00]),
        ];
        for (value, bytes) in cases {
            let mut expected = vec![0x04];
            expected.extend_from_slice(bytes);
            assert_eq!(encode(&AmfValue::Integer(value)), expected, "{value}");
        }
    }

    #[test]
    fn writes_an_integer_outside_29_bits_as_a_double() {
        let mut expected = vec![0x05];
        expected.extend_from_slice(&268_435_456f64.to_be_bytes());
        assert_eq!(encode(&AmfValue::Integer(0x1000_0000)), expected);
        assert_eq!(decode(&expected), AmfValue::Number(268_435_456.0));
    }

    #[test]
    fn writes_repeated_strings_and_traits_as_references() {
        let strings = array(
            ["ab", "", "ab"]
                .iter()
                .map(|text| AmfValue::String(text.to_string()))
                .collect(),
        );
        assert_eq!(
            encode(&strings),
            vec![
                0x09, 0x07, 0x01, 0x06, 0x05, b'a', b'b', 0x06, 0x01, 0x06, 0x00
            ]
        );
        assert_eq!(
            encode(&array(vec![sealed_point(), sealed_point()])),
            vec![
                0x09, 0x05, 0x01, 0x0a, 0x13, 0x03, b'P', 0x03, b'x', 0x04, 0x01, 0x0a, 0x01, 0x04,
                0x01,
            ]
        );
    }

    #[test]
    fn writes_a_reference_with_its_target_marker() {
        let mut expected = vec![0x09, 0x05, 0x01, 0x08, 0x01];
        expected.extend_from_slice(&1000f64.to_be_bytes());
        expected.extend_from_slice(&[0x08, 0x02]);
        assert_eq!(
            encode(&array(vec![AmfValue::Date(1000.0), reference(1)])),
            expected
        );
        assert_eq!(
            encode(&array(vec![reference(0)])),
            vec![0x09, 0x03, 0x01, 0x09, 0x00]
        );
    }

    #[test]
    fn round_trips_every_kind() {
        for value in every_amf3_kind() {
            assert_eq!(decode(&encode(&value)), value);
        }
    }

    #[test]
    fn returns_none_for_a_value_it_cannot_encode() {
        assert_eq!(
            encode_amf3_value(&AmfValue::Null),
            Some(vec![0x01].into_boxed_slice())
        );
        assert_eq!(encode_amf3_value(&reference(0)), None);
    }
}

mod explain_amf3_value_decode {
    use super::*;

    #[test]
    fn reports_none_for_a_value_that_decodes() {
        let explanation = explain_amf3_value_decode(&[0x01], 0);
        assert_eq!(explanation.reason, AmfDecodeFailureReason::None);
    }

    #[test]
    fn names_each_refusal_and_its_offset() {
        assert_eq!(reason(&[0x05, 0x00]), AmfDecodeFailureReason::Truncated);
        assert_eq!(reason(&[0x12]), AmfDecodeFailureReason::UnknownMarker);
        assert_eq!(
            reason(&[0x06, 0x02]),
            AmfDecodeFailureReason::ReferenceOutOfRange
        );
        assert_eq!(
            reason(&[0x0a, 0x05]),
            AmfDecodeFailureReason::ReferenceOutOfRange
        );
        assert_eq!(
            reason(&[0x0a, 0x02]),
            AmfDecodeFailureReason::ReferenceOutOfRange
        );
        assert_eq!(
            reason(&[0x09, 0x00]),
            AmfDecodeFailureReason::ReferenceOutOfRange
        );
        assert_eq!(
            reason(&[0x06, 0x03, 0xff]),
            AmfDecodeFailureReason::InvalidUtf8
        );
        assert_eq!(
            reason(&[0x0d, 0x09, 0x00, 0, 0, 0, 1]),
            AmfDecodeFailureReason::Truncated
        );
        let explanation = explain_amf3_value_decode(&[0x01], 2);
        assert_eq!(explanation.reason, AmfDecodeFailureReason::OffsetOutOfRange);
        assert_eq!(explanation.offset, 2);
        let nested = explain_amf3_value_decode(&[0x09, 0x05, 0x01, 0x01, 0x12], 0);
        assert_eq!(nested.reason, AmfDecodeFailureReason::UnknownMarker);
        assert_eq!(nested.offset, 4);
    }

    #[test]
    fn names_an_externalizable_class() {
        let explanation = explain_amf3_value_decode(&[0x0a, 0x07, 0x07, b'F', b'o', b'o'], 0);
        assert_eq!(explanation.reason, AmfDecodeFailureReason::Externalizable);
        assert_eq!(explanation.type_name, "Foo");
        assert_eq!(explanation.offset, 0);
    }

    #[test]
    fn refuses_nesting_past_the_limit() {
        let mut bytes = Vec::new();
        for _ in 0..200 {
            bytes.extend_from_slice(&[0x09, 0x03, 0x01]);
        }
        bytes.push(0x01);
        assert_eq!(reason(&bytes), AmfDecodeFailureReason::NestingTooDeep);
    }
}

mod explain_amf3_value_encode {
    use super::*;

    #[test]
    fn reports_none_for_a_value_that_encodes() {
        for value in every_amf3_kind() {
            assert_eq!(
                explain_amf3_value_encode(&value).reason,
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
        assert_eq!(
            encode_reason(&array(vec![reference(1)])),
            AmfEncodeFailureReason::ReferenceOutOfRange
        );
        let switch = AmfValue::Switch(AmfSwitch {
            value: Box::new(AmfValue::Null),
        });
        assert_eq!(
            encode_reason(&switch),
            AmfEncodeFailureReason::SwitchOutsideAmf0
        );
        let mut deep = AmfValue::Null;
        for _ in 0..200 {
            deep = array(vec![deep]);
        }
        assert_eq!(encode_reason(&deep), AmfEncodeFailureReason::NestingTooDeep);
    }
}
