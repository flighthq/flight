use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;

use crate::ffi_surface::*;
use crate::raw_extern::*;

const HEADER: &str = "\
#include <stdint.h>
typedef struct FlightNode FlightNode;
typedef struct FlightTextHost FlightTextHost;
float flight_get_audio_bus_gain(void * arg0);
void flight_free_audio_bus(void * arg0);
int64_t flight_get_clip_frame__i64(void * arg0);
uint8_t flight_get_pixel_alpha(const uint8_t * arg0, size_t arg1);
char * flight_sampler_kind(void);
bool flight_for_each_path_segment(void * arg0, bool (*arg1)(void *, uint32_t, double), void * arg2);
FlightNode * flight_get_node_parent(const FlightNode * arg0);
void flight_append_node_rounded_rectangle(const FlightNode * arg0, double arg1, double arg2);
void * flight_create_capsule(double arg0, double arg1);
void flight_dispose_text_host(FlightTextHost * arg0);
void flight_set_foo_2d(void * arg0);
void flight_set_foo2d(void * arg0);
";

const HL_SHIM: &str = "\
DEFINE_PRIM(_F32, flight_get_audio_bus_gain, _BYTES);
DEFINE_PRIM(_VOID, flight_free_audio_bus, _BYTES);
DEFINE_PRIM(_I64, flight_get_clip_frame__i64, _BYTES);
DEFINE_PRIM(_I32, flight_get_pixel_alpha, _BYTES _I32);
DEFINE_PRIM(_BYTES, flight_sampler_kind, _NO_ARG);
DEFINE_PRIM(_BOOL, flight_for_each_path_segment, _BYTES _BYTES _BYTES);
DEFINE_PRIM(_BYTES, flight_get_node_parent, _BYTES);
DEFINE_PRIM(_VOID, flight_append_node_rounded_rectangle, _BYTES _ARR);
DEFINE_PRIM(_BYTES, flight_create_capsule, _ARR);
DEFINE_PRIM(_VOID, flight_dispose_text_host, _BYTES);
DEFINE_PRIM(_VOID, flight_set_foo_2d, _BYTES);
DEFINE_PRIM(_VOID, flight_set_foo2d, _BYTES);
";

const PACKED_NODE: &str = "flight_append_node_rounded_rectangle";

fn fixture_surface() -> FfiSurface {
    return FfiSurface {
        c: parse_ffi_header(HEADER),
        hl: parse_hl_primitives(HL_SHIM),
        ..FfiSurface::default()
    };
}

fn declared(symbols: &[&str]) -> BTreeSet<String> {
    return symbols.iter().map(|symbol| symbol.to_string()).collect();
}

fn find<'a>(plan: &'a RawExternPlan, symbol: &str) -> &'a RawExtern {
    return plan
        .externs
        .iter()
        .find(|ext| ext.symbol == symbol)
        .unwrap_or_else(|| panic!("no raw extern for {symbol}"));
}

fn temp_out(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "flight-bindgen-raw-extern-{name}-{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    return dir;
}

mod collect_cpp_struct_carriers {
    use super::*;

    #[test]
    fn reads_top_level_abstracts_keyed_by_their_native_struct() {
        let out = temp_out("carriers");
        let cpp = out.join("flight").join("_cpp");
        fs::create_dir_all(&cpp).unwrap();
        fs::write(
            cpp.join("TextHost.hx"),
            "package flight._cpp;\n\n@:unreflective\n@:native(\"FlightTextHost\")\nprivate extern class TextHostNative {}\n\nabstract TextHost(cpp.Star<TextHostNative>) {}\n",
        )
        .unwrap();
        let carriers = collect_cpp_struct_carriers(&cpp);
        assert_eq!(
            carriers.get("FlightTextHost"),
            Some(&CppStructCarrier {
                haxe_type: "flight._cpp.TextHost".to_string(),
                is_const: false,
            })
        );
        fs::remove_dir_all(&out).unwrap();
    }
}

mod cpp_raw_type {
    use super::*;

    #[test]
    fn maps_scalars_strings_pointers_and_node_carriers() {
        let none = BTreeMap::new();
        let param = |ty: &str| cpp_raw_type(ty, CPosition::Param, &none);
        assert_eq!(param("uint8_t").as_deref(), Some("Int"));
        assert_eq!(param("size_t").as_deref(), Some("Int"));
        assert_eq!(param("uint64_t").as_deref(), Some("haxe.Int64"));
        assert_eq!(param("float").as_deref(), Some("Single"));
        assert_eq!(param("double").as_deref(), Some("Float"));
        assert_eq!(param("const char *").as_deref(), Some("cpp.ConstCharStar"));
        assert_eq!(
            param("uint32_t *").as_deref(),
            Some("cpp.RawPointer<cpp.UInt32>")
        );
        assert_eq!(param("bool *").as_deref(), Some("cpp.RawPointer<Bool>"));
        assert_eq!(
            param("uint8_t *").as_deref(),
            Some("cpp.RawPointer<cpp.UInt8>")
        );
        assert_eq!(
            param("uint16_t *").as_deref(),
            Some("cpp.RawPointer<cpp.UInt16>")
        );
        assert_eq!(param("fn *").as_deref(), Some("cpp.Star<cpp.Void>"));
        assert_eq!(
            param("const char * const *").as_deref(),
            // hxcpp writes `RawConstPointer<X>` as `const X *`, so a const pointer to const pointers is
            // carried as `const char **`, which C++ passes for `const char * const *`.
            Some("cpp.RawPointer<cpp.RawConstPointer<cpp.Char>>")
        );
        assert_eq!(
            param("void * *").as_deref(),
            Some("cpp.RawPointer<cpp.RawPointer<cpp.Void>>")
        );
        assert_eq!(
            param("size_t *").as_deref(),
            Some("cpp.RawPointer<cpp.SizeT>")
        );
        assert_eq!(
            param("const FlightNode *").as_deref(),
            Some("flight._cpp.FlightNode")
        );
        assert_eq!(
            cpp_raw_type("char *", CPosition::Return, &none).as_deref(),
            Some("cpp.RawPointer<cpp.Char>")
        );
    }

    #[test]
    fn refuses_void_as_a_parameter_and_unknown_scalars() {
        let none = BTreeMap::new();
        assert_eq!(cpp_raw_type("void", CPosition::Param, &none), None);
        assert_eq!(cpp_raw_type("long double", CPosition::Param, &none), None);
    }

    #[test]
    fn uses_a_struct_carrier_only_with_compatible_constness() {
        let carriers = BTreeMap::from([(
            "FlightRenderer".to_string(),
            CppStructCarrier {
                haxe_type: "flight._cpp.Renderer".to_string(),
                is_const: true,
            },
        )]);
        let ty = |c_ty: &str, position| cpp_raw_type(c_ty, position, &carriers);
        assert_eq!(
            ty("const FlightRenderer *", CPosition::Return).as_deref(),
            Some("flight._cpp.Renderer")
        );
        assert_eq!(
            ty("FlightRenderer *", CPosition::Param).as_deref(),
            Some("cpp.Star<flight._cpp.raw.types.FlightRenderer>")
        );
    }
}

mod cpp_callback_carrier {
    use super::*;

    #[test]
    fn types_every_lane_and_the_return_of_a_c_function_pointer() {
        assert_eq!(
            cpp_callback_carrier("float (*)(void *, float)").as_deref(),
            Some("cpp.Function<cpp.RawPointer<cpp.Void>->cpp.Float32->cpp.Float32, cpp.abi.Abi>")
        );
        assert_eq!(
            cpp_callback_carrier("bool (*)(void *, const FlightNode *, size_t)").as_deref(),
            Some(
                "cpp.Function<cpp.RawPointer<cpp.Void>->cpp.RawConstPointer<flight._cpp.raw.types.FlightNode>->cpp.SizeT->Bool, cpp.abi.Abi>"
            )
        );
        assert_eq!(
            cpp_callback_carrier("void (*)(void)").as_deref(),
            Some("cpp.Function<Void->Void, cpp.abi.Abi>")
        );
        assert_eq!(cpp_callback_carrier("void *"), None);
    }
}

mod cpp_typed_param_carrier {
    use super::*;

    #[test]
    fn keeps_the_constness_and_pointee_of_every_scalar_pointer() {
        for (scalar, carrier) in [
            ("bool", "Bool"),
            ("int8_t", "cpp.Int8"),
            ("uint8_t", "cpp.UInt8"),
            ("int16_t", "cpp.Int16"),
            ("uint16_t", "cpp.UInt16"),
            ("int32_t", "cpp.Int32"),
            ("uint32_t", "cpp.UInt32"),
            ("size_t", "cpp.SizeT"),
            ("float", "cpp.Float32"),
            ("double", "cpp.Float64"),
        ] {
            assert_eq!(
                cpp_typed_param_carrier(&format!("{scalar} *")),
                Some(format!("cpp.RawPointer<{carrier}>")),
                "{scalar} *"
            );
            assert_eq!(
                cpp_typed_param_carrier(&format!("const {scalar} *")),
                Some(format!("cpp.RawConstPointer<{carrier}>")),
                "const {scalar} *"
            );
        }
    }

    #[test]
    fn keeps_records_pointer_arrays_and_callbacks_typed() {
        assert_eq!(
            cpp_typed_param_carrier("const FlightNodeInteractionState *").as_deref(),
            Some("cpp.ConstStar<flight._cpp.raw.types.FlightNodeInteractionState>")
        );
        assert_eq!(
            cpp_typed_param_carrier("FlightWgpuEffectRunner *").as_deref(),
            Some("cpp.Star<flight._cpp.raw.types.FlightWgpuEffectRunner>")
        );
        // hxcpp writes `RawConstPointer<X>` as `const X *`, so these are carried as `T **`, which C++
        // passes for the declared `T * const *`.
        assert_eq!(
            cpp_typed_param_carrier("const char * const *").as_deref(),
            Some("cpp.RawPointer<cpp.RawConstPointer<cpp.Char>>")
        );
        assert_eq!(
            cpp_typed_param_carrier("const void * const *").as_deref(),
            Some("cpp.RawPointer<cpp.RawConstPointer<cpp.Void>>")
        );
        assert_eq!(
            cpp_typed_param_carrier("void (*)(void *, float)").as_deref(),
            Some("cpp.Function<cpp.RawPointer<cpp.Void>->cpp.Float32->Void, cpp.abi.Abi>")
        );
    }

    #[test]
    fn leaves_only_a_true_void_pointer_and_non_pointers_untyped() {
        for c_type in ["void *", "const void *", "float", "size_t"] {
            assert_eq!(cpp_typed_param_carrier(c_type), None, "{c_type}");
        }
    }
}

mod declared_native_symbols {
    use super::*;

    #[test]
    fn reads_every_backend_extern_recursively() {
        let out = temp_out("declared");
        let fn_dir = out.join("flight").join("_hl").join("_fn");
        fs::create_dir_all(&fn_dir).unwrap();
        fs::write(
            fn_dir.join("Audio.hx"),
            "package flight._hl._fn;\n\nextern class Audio {\n\t@:hlNative(\"flight\", \"flight_get_audio_bus_gain\")\n\tpublic static function getAudioBusGain(bus:hl.Bytes):Single;\n}\n",
        )
        .unwrap();
        assert_eq!(
            declared_native_symbols(&out.join("flight").join("_hl"), "_hl"),
            declared(&["flight_get_audio_bus_gain"])
        );
        fs::remove_dir_all(&out).unwrap();
    }
}

mod generate_raw_externs {
    use super::*;

    #[test]
    fn writes_raw_externs_the_surface_verification_accepts() {
        let surface = fixture_surface();
        let out = temp_out("generate");
        for backend in ["_hl", "_cpp"] {
            fs::create_dir_all(out.join("flight").join(backend)).unwrap();
            let plan =
                generate_raw_externs(&out, &surface, backend, &[], &callback_signatures(HEADER));
            assert!(plan.errors.is_empty(), "{backend}: {:?}", plan.errors);
            assert!(raw_extern_dir(&out, backend).join("RawG.hx").is_file());
        }
        let native = raw_extern_dir(&out, "_cpp").join("types/FlightTextHost.hx");
        assert!(
            fs::read_to_string(native)
                .unwrap()
                .contains("@:native(\"FlightTextHost\")")
        );
        let dispose = fs::read_to_string(raw_extern_dir(&out, "_cpp").join("RawD.hx")).unwrap();
        assert!(dispose.contains("arg0:cpp.Star<flight._cpp.raw.types.FlightTextHost>"));
        let verification = verify_generated_externs(&out, &surface);
        assert!(
            verification.mismatches.is_empty(),
            "{:?}",
            verification.mismatches
        );
        assert_eq!(verification.checked, 2 * surface.c.len());
        let coverage = whole_header_extern_coverage(&out, &surface);
        assert_eq!(coverage.c_symbols, surface.c.len());
        assert!(coverage.missing_unique.is_empty(), "{coverage:?}");
        assert!(
            coverage
                .backends
                .values()
                .all(|backend| backend.missing.is_empty())
        );
        let nodes = verify_generated_node_externs(&out, &surface);
        assert!(nodes.mismatches.is_empty(), "{:?}", nodes.mismatches);
        fs::remove_dir_all(&out).unwrap();
    }
}

mod hl_raw_type {
    use super::*;

    #[test]
    fn maps_every_define_prim_carrier() {
        let param = |code: &str| hl_raw_type(code, CPosition::Param, None);
        assert_eq!(param("_I32").as_deref(), Some("Int"));
        assert_eq!(param("_I64").as_deref(), Some("haxe.Int64"));
        assert_eq!(param("_F32").as_deref(), Some("Single"));
        assert_eq!(param("_F64").as_deref(), Some("Float"));
        assert_eq!(param("_BOOL").as_deref(), Some("Bool"));
        assert_eq!(param("_BYTES").as_deref(), Some("hl.Bytes"));
        assert_eq!(param("_ARR").as_deref(), Some("hl.NativeArray<Float>"));
        assert_eq!(param("_REF(_I32)").as_deref(), Some("hl.Ref<Int>"));
        assert_eq!(param("_REF(_BOOL)").as_deref(), Some("hl.Ref<Bool>"));
        assert_eq!(param("_REF(_I8)").as_deref(), Some("hl.Ref<hl.UI8>"));
        assert_eq!(param("_REF(_I16)").as_deref(), Some("hl.Ref<hl.UI16>"));
        assert_eq!(
            param("_ABSTRACT(FlightGlEffectRunner)").as_deref(),
            Some("hl.Abstract<\"FlightGlEffectRunner\">")
        );
        assert_eq!(
            hl_raw_type("_VOID", CPosition::Return, None).as_deref(),
            Some("Void")
        );
        assert_eq!(
            hl_raw_type("_BYTES", CPosition::Param, Some(NativeNodeCarrier::Node)).as_deref(),
            Some("flight._hl.FlightNode")
        );
    }

    #[test]
    fn refuses_unknown_carriers() {
        assert_eq!(hl_raw_type("_DYN", CPosition::Param, None), None);
        assert_eq!(hl_raw_type("_VOID", CPosition::Param, None), None);
    }
}

mod plan_raw_externs {
    use super::*;

    #[test]
    fn binds_every_symbol_without_a_typed_extern_exactly_once() {
        let surface = fixture_surface();
        let typed = declared(&["flight_get_audio_bus_gain"]);
        let plan = plan_raw_externs(&surface, "_cpp", &typed, &[], &BTreeMap::new());
        assert!(plan.errors.is_empty(), "{:?}", plan.errors);
        assert_eq!(plan.c_functions, surface.c.len());
        assert_eq!(plan.typed, 1);
        assert_eq!(plan.externs.len(), surface.c.len() - 1);
        assert!(plan.excluded.is_empty());
        assert!(
            plan.externs
                .iter()
                .all(|ext| ext.symbol != "flight_get_audio_bus_gain")
        );
        let pixel = find(&plan, "flight_get_pixel_alpha");
        assert_eq!(pixel.params, ["cpp.RawConstPointer<cpp.UInt8>", "Int"]);
        assert_eq!(pixel.ret, "Int");
        let packed = find(&plan, PACKED_NODE);
        assert_eq!(packed.params, ["flight._cpp.FlightNode", "Float", "Float"]);
    }

    #[test]
    fn derives_hashlink_externs_from_define_prim_carriers() {
        let surface = fixture_surface();
        let plan = plan_raw_externs(&surface, "_hl", &BTreeSet::new(), &[], &BTreeMap::new());
        assert!(plan.errors.is_empty(), "{:?}", plan.errors);
        let capsule = find(&plan, "flight_create_capsule");
        assert_eq!(capsule.params, ["hl.NativeArray<Float>"]);
        assert_eq!(capsule.ret, "hl.Bytes");
        let parent = find(&plan, "flight_get_node_parent");
        assert_eq!(parent.params, ["flight._hl.FlightNode"]);
        assert_eq!(parent.ret, "flight._hl.FlightNode");
        assert!(find(&plan, "flight_sampler_kind").params.is_empty());
        let packed = find(&plan, PACKED_NODE);
        assert_eq!(
            packed.params,
            ["flight._hl.FlightNode", "hl.NativeArray<Float>"]
        );
        assert!(plan.excluded.is_empty());
    }

    #[test]
    fn reports_an_unmappable_symbol_without_exclusion_as_a_residual() {
        let mut surface = fixture_surface();
        surface.hl.get_mut("flight_free_audio_bus").unwrap().ret = "_DYN".to_string();
        let plan = plan_raw_externs(&surface, "_hl", &BTreeSet::new(), &[], &BTreeMap::new());
        assert_eq!(plan.errors.len(), 1);
        assert!(plan.errors[0].starts_with("residual flight_free_audio_bus"));
    }

    #[test]
    fn reports_a_symbol_missing_from_the_hashlink_shim_as_a_residual() {
        let mut surface = fixture_surface();
        surface.hl.remove("flight_free_audio_bus");
        let plan = plan_raw_externs(&surface, "_hl", &BTreeSet::new(), &[], &BTreeMap::new());
        assert_eq!(plan.errors.len(), 1);
        assert!(plan.errors[0].contains("flight_free_audio_bus"));
        assert!(plan.errors[0].contains("no DEFINE_PRIM"));
    }

    #[test]
    fn rejects_stale_exclusions() {
        let surface = fixture_surface();
        let exclusions = [
            RawExternExclusion {
                backend: "*",
                symbol: "flight_gone",
                reason: "removed",
            },
            RawExternExclusion {
                backend: "_cpp",
                symbol: "flight_get_audio_bus_gain",
                reason: "typed now",
            },
        ];
        let plan = plan_raw_externs(
            &surface,
            "_cpp",
            &declared(&["flight_get_audio_bus_gain"]),
            &exclusions,
            &BTreeMap::new(),
        );
        assert_eq!(plan.errors.len(), 2, "{:?}", plan.errors);
        assert!(
            plan.errors
                .iter()
                .all(|error| error.starts_with("stale exclusion"))
        );
    }

    #[test]
    fn falls_back_to_the_snake_case_name_when_camel_case_collides() {
        let surface = fixture_surface();
        let plan = plan_raw_externs(&surface, "_cpp", &BTreeSet::new(), &[], &BTreeMap::new());
        assert_eq!(find(&plan, "flight_set_foo_2d").name, "set_foo_2d");
        assert_eq!(find(&plan, "flight_set_foo2d").name, "set_foo2d");
        assert_eq!(find(&plan, "flight_free_audio_bus").name, "freeAudioBus");
    }
}

mod raw_extern_name {
    use super::*;

    #[test]
    fn camel_cases_each_mono_segment_and_avoids_keywords() {
        assert_eq!(
            raw_extern_name("flight_get_clip_frame__i64"),
            "getClipFrame_i64"
        );
        assert_eq!(raw_extern_name("flight_new"), "new_");
        assert_eq!(raw_extern_name("flight_2d_scale"), "_2dScale");
    }
}

mod render_raw_extern_classes {
    use super::*;

    #[test]
    fn groups_by_letter_and_splits_past_the_class_limit() {
        let externs: Vec<RawExtern> = (0..RAW_EXTERN_CLASS_LIMIT + 1)
            .map(|index| RawExtern {
                symbol: format!("flight_get_x{index}"),
                name: format!("getX{index}"),
                params: vec!["hl.Bytes".to_string()],
                ret: "Int".to_string(),
            })
            .chain(std::iter::once(RawExtern {
                symbol: "flight_free_y".to_string(),
                name: "freeY".to_string(),
                params: Vec::new(),
                ret: "Void".to_string(),
            }))
            .collect();
        let classes = render_raw_extern_classes(&externs, "_hl");
        let names: Vec<&str> = classes.iter().map(|(name, _)| name.as_str()).collect();
        assert_eq!(names, ["RawF", "RawG0", "RawG1"]);
        let (_, free) = &classes[0];
        assert!(free.starts_with("package flight._hl.raw;"));
        assert!(free.contains("extern class RawF {"));
        assert!(free.contains(
            "\t@:hlNative(\"flight\", \"flight_free_y\")\n\tpublic static function freeY():Void;\n"
        ));
        let cpp = render_raw_extern_classes(&externs[..1], "_cpp");
        assert!(cpp[0].1.contains(
            "\t@:native(\"flight_get_x0\")\n\tpublic static function getX0(arg0:hl.Bytes):Int;\n"
        ));
    }
}

#[test]
fn managed_facades_share_one_signature_and_box_handles_on_both_targets() {
    let surface = fixture_surface();
    let out = temp_out("managed");
    let rust = crate::record_list::parse_emitted_rust_functions(
        r#"pub unsafe extern "C" fn flight_get_audio_bus_gain(bus: *const flight_sdk::Ref<flight_sdk::AudioBus>) -> f32 {
pub unsafe extern "C" fn flight_create_capsule(a: f64, b: f64) -> *mut flight_sdk::Capsule {
pub unsafe extern "C" fn flight_free_audio_bus(
    bus: *mut flight_sdk::AudioBus,
) {"#,
    );
    crate::managed::generate(&out, &surface, &rust, &callback_signatures(HEADER));
    let dir = out.join("flight/nativeapi");
    let create = fs::read_to_string(dir.join("NativeCreate.hx")).unwrap();
    assert!(
        create.contains("createCapsule(a0:Float, a1:Float):flight.nativeapi.Handles.HandleCapsule")
    );
    assert!(create.contains("lanes[1] = a1;"));
    assert!(create.contains("Bindings.createCapsule(lanes)"));
    assert!(create.contains("Bindings.createCapsule(a0, a1)"));
    let free = fs::read_to_string(dir.join("NativeFree.hx")).unwrap();
    assert!(free.contains("freeAudioBus(a0:flight.nativeapi.Handles.HandleAudioBus)"));
    let types = fs::read_to_string(dir.join("Handles.hx")).unwrap();
    assert!(types.contains("class HandleCapsule {"));
    assert!(types.contains("class HandleRefOfAudioBus {"));
    assert!(types.contains("class HandleAudioBus {"));
    assert!(types.contains("function readUtf8():String"));
    assert!(types.contains("raw(default, null):hl.Bytes"));
    assert!(types.contains("raw(default, null):cpp.Star<cpp.Void>"));
    fs::remove_dir_all(out).unwrap();
}

#[test]
fn raw_callbacks_keep_the_native_text_measure_and_release_prototypes() {
    let header = "void * flight_create_text_measure_function(float (*arg0)(void *, const char *, size_t, void *), void * arg1, void (*arg2)(void *));";
    let surface = FfiSurface {
        c: parse_ffi_header(header),
        ..FfiSurface::default()
    };
    let mut plan = plan_raw_externs(&surface, "_cpp", &BTreeSet::new(), &[], &BTreeMap::new());
    bind_cpp_callbacks(&mut plan, &callback_signatures(header));
    assert!(plan.errors.is_empty());
    assert_eq!(
        plan.externs[0].params,
        [
            "cpp.Function<cpp.RawPointer<cpp.Void>->cpp.RawConstPointer<cpp.Char>->cpp.SizeT->cpp.RawPointer<cpp.Void>->cpp.Float32, cpp.abi.Abi>",
            "cpp.Star<cpp.Void>",
            "cpp.Function<cpp.RawPointer<cpp.Void>->Void, cpp.abi.Abi>",
        ]
    );
}

#[test]
fn erased_handles_follow_the_owned_return_and_the_exact_cast_argument() {
    let mut rust = crate::record_list::parse_emitted_rust_functions(
        r#"#[doc = "flight-ffi ownership|owned-return|flight_free_layout_ref|flight_sdk::Ref<flight_sdk::Layout>"]
pub unsafe extern "C" fn flight_create_layout() -> *mut std::ffi::c_void {
pub unsafe extern "C" fn flight_use_layout(ctx: *mut std::ffi::c_void, layout: *const std::ffi::c_void) {"#,
    );
    crate::managed::resolve_erased_handles(
        &mut rust,
        "flight_use_layout\t1\tflight_sdk::Ref<flight_sdk::Layout>\n",
    );
    assert_eq!(
        rust["flight_create_layout"][0].ret,
        "*mut flight_sdk::Ref<flight_sdk::Layout>"
    );
    assert_eq!(
        rust["flight_use_layout"][0].params,
        [
            "*mut std::ffi::c_void",
            "*const flight_sdk::Ref<flight_sdk::Layout>"
        ]
    );
}
