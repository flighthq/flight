use crate::c_surface::{build_fixture_surface, get_described_group, parse_c_surface};

const SURFACE: &str = "flight-c-surface\t1\n\
function\tflight_connect_x\t-\tsize_t\tvalue\t-\n\
param\tflight_connect_x\t0\tsignal\tvoid *\thandle\tsignal\tgenerator\n\
param\tflight_connect_x\t1\tslot_fn\tvoid (*)(void *)\tretained-callback\tslot\tcarrier\n\
param\tflight_connect_x\t2\tslot_ctx\tvoid *\tretained-callback\tslot\tcarrier\n\
param\tflight_connect_x\t3\tslot_release\tvoid (*)(void *)\tretained-callback\tslot\tcarrier\n\
function\tflight_free_x\tFLIGHT_HOST_SDL\tvoid\tvoid\tflight_free_y\n\
function\tflight_pair_x\t-\tvoid\tvoid\t-\n\
param\tflight_pair_x\t0\tnode\tFlightNode *\tdirect\t-\tcarrier\n\
param\tflight_pair_x\t1\tvalue\tbool\tdirect\t-\tcarrier\n";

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
    fn reads_sections_and_frees() {
        let surface = parse_c_surface(SURFACE).unwrap();
        assert_eq!(
            surface["flight_free_x"].section.as_deref(),
            Some("FLIGHT_HOST_SDL")
        );
        assert_eq!(
            surface["flight_free_x"].free.as_deref(),
            Some("flight_free_y")
        );
        assert_eq!(surface["flight_connect_x"].section, None);
    }

    #[test]
    fn refuses_a_missing_header_an_orphan_parameter_and_a_repeat() {
        assert!(parse_c_surface("function\tflight_x\t-\tvoid\tvoid\t-\n").is_err());
        assert!(
            parse_c_surface(
                "flight-c-surface\t1\nparam\tflight_x\t0\ta\tint32_t\tvalue\ta\tgenerator\n"
            )
            .is_err()
        );
        assert!(
            parse_c_surface(
                "flight-c-surface\t1\nfunction\tflight_x\t-\tvoid\tvoid\t-\nfunction\tflight_x\t-\tvoid\tvoid\t-\n"
            )
            .is_err()
        );
    }
}
