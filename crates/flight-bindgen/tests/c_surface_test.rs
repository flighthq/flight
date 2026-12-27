use crate::c_surface::{build_fixture_surface, get_described_group, parse_c_surface};

const SURFACE: &str = "flight-c-surface\t2\n\
function\tflight_connect_x\t-\tsize_t\tvalue\t-\t-\t-\n\
param\tflight_connect_x\t0\tsignal\tvoid *\thandle\tsignal\tgenerator\tflight_sdk::Signal\n\
param\tflight_connect_x\t1\tslot_fn\tvoid (*)(void *)\tretained-callback\tslot\tcarrier\t-\n\
param\tflight_connect_x\t2\tslot_ctx\tvoid *\tretained-callback\tslot\tcarrier\t-\n\
param\tflight_connect_x\t3\tslot_release\tvoid (*)(void *)\tretained-callback\tslot\tcarrier\t-\n\
function\tflight_free_x\tFLIGHT_HOST_SDL\tvoid *\towned-handle\tflight_free_y\towned-return\tflight_sdk::Ref<flight_sdk::X>\n\
function\tflight_pair_x\t-\tvoid\tvoid\t-\t-\t-\n\
param\tflight_pair_x\t0\tnode\tFlightNode *\tdirect\t-\tcarrier\t-\n\
param\tflight_pair_x\t1\tvalue\tbool\tdirect\t-\tcarrier\t-\n\
field\tflight_pair_x\tvalue\tset\tbool\tflight-node\n\
function\tflight_open_x\t-\tvoid *\tdirect\tflight_free_x\towned-return\t-\n\
param\tflight_open_x\t0\tout_error\tchar * *\tdirect\t-\tcarrier\t-\n\
release\tflight_open_x\tout_error\tflight_free_string\n\
context\tflight_connect_x\tslot_fn\t0\n\
payload\tflight_connect_x\tslot_fn\t1\tflight_sdk::Ref<flight_sdk::X>\n\
member\tflight_pair_x\tnode\tclose\tbool (*)(void *)\t0\n";

mod build_fixture_surface {
    use super::*;

    #[test]
    fn writes_one_header_primitive_and_description_and_packs_more_than_six_floats() {
        let floats: Vec<(String, &str, &str, &str, String)> = (0..7)
            .map(|index| {
                let name = format!("value_{index}");
                (name.clone(), "double", "_F64", "value", name)
            })
            .collect();
        let rows: Vec<(&str, &str, &str, &str, &str)> = floats
            .iter()
            .map(|(name, c_type, code, lowering, rust)| {
                (name.as_str(), *c_type, *code, *lowering, rust.as_str())
            })
            .collect();
        let surface = build_fixture_surface(&[
            (
                "flight_watch",
                "void",
                "_VOID",
                "void",
                &[(
                    "slot_fn",
                    "void (*)(void *)",
                    "_BYTES",
                    "borrowed-callback",
                    "slot",
                )],
            ),
            ("flight_mix", "void", "_VOID", "void", &rows),
        ]);
        assert_eq!(surface.c["flight_watch"].params, ["fn *"]);
        assert_eq!(surface.hl["flight_mix"].params, ["_ARR"]);
        assert_eq!(surface.described["flight_mix"].params.len(), 7);
        assert_eq!(
            surface.described["flight_watch"].params[0].rust.as_deref(),
            Some("slot")
        );
    }
}

mod get_described_group {
    use super::*;

    #[test]
    fn groups_the_c_parameters_one_source_parameter_lowers_to() {
        let surface = parse_c_surface(SURFACE).unwrap();
        let connect = &surface["flight_connect_x"];
        assert_eq!(get_described_group(connect, 0).len(), 1);
        let slot = get_described_group(connect, 1);
        assert_eq!(slot.len(), 3);
        assert!(
            slot.iter()
                .all(|param| param.lowering == "retained-callback")
        );
    }

    #[test]
    fn keeps_each_unclaimed_parameter_alone() {
        let surface = parse_c_surface(SURFACE).unwrap();
        assert_eq!(get_described_group(&surface["flight_pair_x"], 0).len(), 1);
    }
}

mod parse_c_surface {
    use super::*;

    #[test]
    fn reads_sections_frees_and_ownership() {
        let surface = parse_c_surface(SURFACE).unwrap();
        assert_eq!(
            surface["flight_free_x"].section.as_deref(),
            Some("FLIGHT_HOST_SDL")
        );
        assert_eq!(
            surface["flight_free_x"].free.as_deref(),
            Some("flight_free_y")
        );
        assert_eq!(
            surface["flight_free_x"].ownership.as_deref(),
            Some("owned-return")
        );
        assert_eq!(surface["flight_connect_x"].section, None);
    }

    #[test]
    fn reads_the_type_each_carrier_stands_for() {
        let surface = parse_c_surface(SURFACE).unwrap();
        let connect = &surface["flight_connect_x"];
        assert_eq!(
            connect.params[0].source_type.as_deref(),
            Some("flight_sdk::Signal")
        );
        assert_eq!(connect.params[2].source_type, None);
        assert_eq!(connect.source_type, None);
        assert_eq!(
            surface["flight_free_x"].source_type.as_deref(),
            Some("flight_sdk::Ref<flight_sdk::X>")
        );
    }

    #[test]
    fn reads_the_field_an_accessor_reaches_and_its_role() {
        let surface = parse_c_surface(SURFACE).unwrap();
        let field = surface["flight_pair_x"].field.as_ref().unwrap();
        assert_eq!(
            (field.field.as_str(), field.role.as_str()),
            ("value", "set")
        );
        assert_eq!(surface["flight_connect_x"].field, None);
        let twice = format!("{SURFACE}field\tflight_pair_x\tvalue\tget\t-\t-\n");
        assert!(parse_c_surface(&twice).is_err());
    }

    #[test]
    fn reads_the_release_of_an_owned_output() {
        let surface = parse_c_surface(SURFACE).unwrap();
        assert_eq!(
            surface["flight_open_x"].releases["out_error"],
            "flight_free_string"
        );
        assert!(surface["flight_pair_x"].releases.is_empty());
        let unknown = format!("{SURFACE}release\tflight_open_x\tout_value\tflight_free_x\n");
        assert!(parse_c_surface(&unknown).is_err());
    }

    #[test]
    fn reads_which_callback_argument_receives_the_context() {
        let surface = parse_c_surface(SURFACE).unwrap();
        assert_eq!(surface["flight_connect_x"].contexts["slot_fn"], 0);
        let not_a_callback = format!("{SURFACE}context\tflight_pair_x\tvalue\t0\n");
        assert!(parse_c_surface(&not_a_callback).is_err());
    }

    #[test]
    fn reads_callback_payload_types_and_vtable_members() {
        let surface = parse_c_surface(SURFACE).unwrap();
        assert_eq!(
            surface["flight_connect_x"].payloads["slot_fn"][&1],
            "flight_sdk::Ref<flight_sdk::X>"
        );
        assert_eq!(
            surface["flight_pair_x"].members["node"],
            [("close".to_string(), "bool (*)(void *)".to_string(), 0)]
        );
    }

    #[test]
    fn refuses_a_missing_header_an_orphan_parameter_and_a_repeat() {
        assert!(parse_c_surface("function\tflight_x\t-\tvoid\tvoid\t-\t-\t-\n").is_err());
        assert!(
            parse_c_surface(
                "flight-c-surface\t2\nparam\tflight_x\t0\ta\tint32_t\tvalue\ta\tgenerator\t-\n"
            )
            .is_err()
        );
        assert!(
            parse_c_surface(
                "flight-c-surface\t2\nfunction\tflight_x\t-\tvoid\tvoid\t-\t-\t-\nfunction\tflight_x\t-\tvoid\tvoid\t-\t-\t-\n"
            )
            .is_err()
        );
        // A version 1 description has no source_type column.
        assert!(
            parse_c_surface("flight-c-surface\t1\nfunction\tflight_x\t-\tvoid\tvoid\t-\n").is_err()
        );
        assert!(
            parse_c_surface("flight-c-surface\t2\nfunction\tflight_x\t-\tvoid\tvoid\t-\n").is_err()
        );
    }
}
