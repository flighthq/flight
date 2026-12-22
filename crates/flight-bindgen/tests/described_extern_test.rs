use crate::c_surface::build_fixture_surface;
use crate::described_extern::{DescribedExtern, NativeBackend, get_described_extern};
use crate::parse::{Param, ParamKind, ParsedFn, ReturnKind};

// A HashLink view whose Rust-suggested types are a typed `Bitmap` handle, `Int` for an i32, and
// `Single` for every other scalar.
fn hl_backend_param(kind: &ParamKind) -> String {
    return match kind {
        ParamKind::RefConst(ty) | ParamKind::RefMut(ty) => format!("flight._hl.{ty}"),
        ParamKind::Scalar(ty) if ty == "i32" => "Int".to_string(),
        _ => "Single".to_string(),
    };
}

fn hl_backend_return(kind: &ReturnKind) -> String {
    return match kind {
        ReturnKind::Void => "Void".to_string(),
        _ => "Single".to_string(),
    };
}

fn function(name: &str, params: &[(&str, &str)], ret: Option<&str>) -> ParsedFn {
    return ParsedFn {
        name: name.to_string(),
        source_name: Some(name.to_string()),
        params: params
            .iter()
            .map(|(name, ty)| Param {
                name: name.to_string(),
                ty: ty.to_string(),
            })
            .collect(),
        ret: ret.map(str::to_string),
    };
}

mod get_described_extern {
    use super::*;

    fn backend() -> NativeBackend<'static> {
        return NativeBackend {
            name: "_hl",
            package: "flight._hl",
            param_type: &hl_backend_param,
            return_type: &hl_backend_return,
        };
    }

    #[test]
    fn takes_every_c_parameter_and_names_the_carriers_of_a_group() {
        let surface = build_fixture_surface(&[(
            "flight_draw_bitmap",
            "void",
            "_VOID",
            "void",
            &[
                ("bitmap", "void *", "_BYTES", "handle", "bitmap"),
                (
                    "points_ptr",
                    "float *",
                    "_BYTES",
                    "pointer-length",
                    "points",
                ),
                ("points_len", "size_t", "_I32", "pointer-length", "points"),
                (
                    "visit_fn",
                    "void (*)(void *)",
                    "_BYTES",
                    "retained-callback",
                    "visit",
                ),
                (
                    "visit_ctx",
                    "void *",
                    "_BYTES",
                    "retained-callback",
                    "visit",
                ),
                (
                    "visit_release",
                    "void (*)(void *)",
                    "_BYTES",
                    "retained-callback",
                    "visit",
                ),
            ],
        )]);
        let func = function(
            "draw_bitmap",
            &[
                ("bitmap", "&Bitmap"),
                ("points", "&[f32]"),
                ("visit", "Arc<dyn Fn() + Send + Sync>"),
            ],
            None,
        );
        assert_eq!(
            get_described_extern(&backend(), &func, &surface),
            Some(DescribedExtern {
                params: vec![
                    "bitmap:flight._hl.Bitmap".to_string(),
                    "points:hl.Bytes".to_string(),
                    "pointsLen:Int".to_string(),
                    "visitFn:hl.Bytes".to_string(),
                    "visitCtx:hl.Bytes".to_string(),
                    "visitRelease:hl.Bytes".to_string(),
                ],
                ret: "Void".to_string(),
            })
        );
    }

    #[test]
    fn keeps_the_carrier_type_when_the_suggested_type_crosses_differently() {
        // The Rust signature suggests `Single`, but the C layer lowered the value to an i32 lane.
        let surface = build_fixture_surface(&[(
            "flight_set_level",
            "void",
            "_VOID",
            "void",
            &[("level", "int32_t", "_I32", "sentinel", "level")],
        )]);
        let func = function("set_level", &[("level", "Option<f32>")], None);
        assert_eq!(
            get_described_extern(&backend(), &func, &surface)
                .unwrap()
                .params,
            ["level:Int"]
        );
    }

    #[test]
    fn types_a_node_carrier_without_a_source_parameter() {
        let surface = build_fixture_surface(&[(
            "flight_set_node_enabled",
            "bool",
            "_BOOL",
            "direct",
            &[
                ("node", "FlightNode *", "_BYTES", "direct", "-"),
                ("value", "bool", "_BOOL", "direct", "-"),
            ],
        )]);
        let func = function("set_node_enabled", &[], Some("bool"));
        let described = get_described_extern(&backend(), &func, &surface).unwrap();
        assert_eq!(
            described.params,
            ["node:flight._hl.FlightNode", "value:Bool"]
        );
        // The suggested `Single` return does not cross as the C `bool`.
        assert_eq!(described.ret, "Bool");
    }

    #[test]
    fn gives_appended_out_values_their_carrier_types() {
        let surface = build_fixture_surface(&[(
            "flight_get_size",
            "void",
            "_VOID",
            "out-values",
            &[
                ("out_0", "float *", "_REF(_F32)", "out-values", "return"),
                ("out_1", "float *", "_REF(_F32)", "out-values", "return"),
            ],
        )]);
        let func = function("get_size", &[], Some("(f32, f32)"));
        assert_eq!(
            get_described_extern(&backend(), &func, &surface),
            Some(DescribedExtern {
                params: vec![
                    "out0:hl.Ref<Single>".to_string(),
                    "out1:hl.Ref<Single>".to_string()
                ],
                ret: "Void".to_string(),
            })
        );
    }

    #[test]
    fn has_no_extern_for_an_undescribed_function() {
        let surface = build_fixture_surface(&[]);
        let func = function("draw_bitmap", &[], None);
        assert_eq!(get_described_extern(&backend(), &func, &surface), None);
    }
}
