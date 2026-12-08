use super::*;

fn array(dense: Vec<AmfValue>) -> AmfValue {
    return AmfValue::Array(AmfArray {
        associative: Vec::new(),
        dense,
    });
}

fn object(members: Vec<(&str, AmfValue)>) -> AmfValue {
    return AmfValue::Object(AmfObject {
        dynamic_members: members
            .into_iter()
            .map(|(name, value)| AmfMember {
                name: name.to_string(),
                value,
            })
            .collect(),
        is_dynamic: true,
        sealed_members: Vec::new(),
        type_name: String::new(),
    });
}

mod get_amf0_reference_target {
    use super::*;

    #[test]
    fn counts_objects_and_arrays_in_written_order() {
        let inner = array(vec![AmfValue::Null]);
        let root = array(vec![
            object(vec![("list", inner.clone()), ("when", AmfValue::Date(0.0))]),
            AmfValue::Reference(AmfReference { index: 2 }),
        ]);
        assert_eq!(get_amf0_reference_target(&root, 0), Some(&root));
        assert_eq!(get_amf0_reference_target(&root, 2), Some(&inner));
        assert_eq!(get_amf0_reference_target(&root, 3), None);
    }

    #[test]
    fn leaves_a_switched_value_to_its_own_scope() {
        let after = object(Vec::new());
        let root = array(vec![
            AmfValue::Switch(AmfSwitch {
                value: Box::new(array(Vec::new())),
            }),
            after.clone(),
        ]);
        assert_eq!(get_amf0_reference_target(&root, 1), Some(&after));
    }

    #[test]
    fn resolves_the_references_a_decode_returns() {
        let bytes = [0x0a, 0, 0, 0, 2, 0x03, 0x00, 0x00, 0x09, 0x07, 0x00, 0x01];
        let root = decode_amf0_value(&bytes, 0).unwrap().value;
        let AmfValue::Array(items) = &root else {
            panic!("array");
        };
        let AmfValue::Reference(reference) = &items.dense[1] else {
            panic!("reference");
        };
        assert_eq!(
            get_amf0_reference_target(&root, reference.index),
            Some(&items.dense[0])
        );
    }
}

mod get_amf3_reference_target {
    use super::*;

    #[test]
    fn counts_every_complex_value_in_written_order() {
        let xml = AmfValue::Xml("<a/>".to_string());
        let bytes = AmfValue::ByteArray(AmfByteArray {
            bytes: vec![1].into_boxed_slice(),
        });
        let root = array(vec![
            AmfValue::Date(0.0),
            AmfValue::String("not counted".to_string()),
            bytes.clone(),
            object(vec![("x", xml.clone())]),
        ]);
        assert_eq!(get_amf3_reference_target(&root, 2), Some(&bytes));
        assert_eq!(get_amf3_reference_target(&root, 4), Some(&xml));
        assert_eq!(get_amf3_reference_target(&root, 5), None);
        assert_eq!(get_amf0_reference_target(&root, 2), None);
    }

    #[test]
    fn resolves_the_references_a_decode_returns() {
        let bytes = [
            0x09, 0x07, 0x01, 0x08, 0x01, 0x40, 0x8f, 0x40, 0, 0, 0, 0, 0, 0x0a, 0x0b, 0x01, 0x03,
            b'd', 0x08, 0x02, 0x01, 0x09, 0x00,
        ];
        let root = decode_amf3_value(&bytes, 0).unwrap().value;
        let AmfValue::Array(items) = &root else {
            panic!("array");
        };
        assert_eq!(
            get_amf3_reference_target(&root, 1),
            Some(&AmfValue::Date(1000.0))
        );
        let AmfValue::Reference(cycle) = &items.dense[2] else {
            panic!("reference");
        };
        assert_eq!(get_amf3_reference_target(&root, cycle.index), Some(&root));
    }
}
