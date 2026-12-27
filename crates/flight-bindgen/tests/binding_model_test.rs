use std::collections::{BTreeMap, BTreeSet};

use crate::binding_model::*;
use crate::c_surface::parse_c_surface;
use crate::ffi_surface::FfiSurface;

// One function per shape, as flight-ffi describes them (format 2: the last column is the Rust type a
// carrier stands for).
const SURFACE: &str = "flight-c-surface\t2\n\
function\tflight_create_node\t-\tvoid *\towned-handle\tflight_free_node\towned-return\t-\n\
param\tflight_create_node\t0\tname\tconst char *\ttext\tname\tgenerator\tstd::ffi::c_char\n\
param\tflight_create_node\t1\tmode\tuint32_t\tenum\tmode\tgenerator\tBlendMode\n\
param\tflight_create_node\t2\tweights_ptr\tconst float *\tpointer-length\tweights\tgenerator\tf32\n\
param\tflight_create_node\t3\tweights_len\tsize_t\tpointer-length\tweights\tgenerator\t-\n\
param\tflight_create_node\t4\tdepth\tint32_t\tsentinel\tdepth\tgenerator\t-\n\
function\tflight_free_node\t-\tvoid\tvoid\t-\t-\t-\n\
param\tflight_free_node\t0\tptr\tvoid *\tdirect\t-\tcarrier\tflight_sdk::Ref<flight_sdk::Node>\n\
function\tflight_watch_node\t-\tsize_t\tvalue\t-\t-\t-\n\
param\tflight_watch_node\t0\tnode\tvoid *\thandle\tnode\tgenerator\tflight_sdk::Ref<flight_sdk::Node>\n\
param\tflight_watch_node\t1\tslot_fn\tvoid (*)(void *, double)\tretained-callback\tslot\tcarrier\t-\n\
param\tflight_watch_node\t2\tslot_ctx\tvoid *\tretained-callback\tslot\tcarrier\t-\n\
param\tflight_watch_node\t3\tslot_release\tvoid (*)(void *)\tretained-callback\tslot\tcarrier\t-\n\
function\tflight_measure_node\t-\tbool\tout-values\tflight_free_node\towned-output\t-\n\
param\tflight_measure_node\t0\tnode\tconst FlightNode *\tdirect\t-\tcarrier\t-\n\
param\tflight_measure_node\t1\tout_0\tdouble *\tout-values\treturn\tgenerator\tf64\n\
param\tflight_measure_node\t2\tout_1\tdouble *\tout-values\treturn\tgenerator\tf64\n\
function\tflight_get_node_name\t-\tchar *\towned-text\tflight_free_string\towned-return\tstd::ffi::c_char\n\
param\tflight_get_node_name\t0\tptr\tvoid *\tdirect\t-\tcarrier\tflight_sdk::Ref<flight_sdk::Node>\n\
function\tflight_read_node_pixels\t-\tvoid\tvoid\t-\t-\t-\n\
param\tflight_read_node_pixels\t0\tptr\tvoid *\tdirect\t-\tcarrier\t-\n\
param\tflight_read_node_pixels\t1\tpixels\tconst uint8_t *\tdirect\t-\tcarrier\tu8\n\
param\tflight_read_node_pixels\t2\tlen\tsize_t\tdirect\t-\tcarrier\t-\n\
param\tflight_read_node_pixels\t3\tnames\tconst char * const *\tdirect\t-\tcarrier\t-\n\
function\tflight_set_node_layers\t-\tbool\tdirect\t-\t-\t-\n\
param\tflight_set_node_layers\t0\tptr\tvoid *\tdirect\t-\tcarrier\tflight_sdk::Node\n\
param\tflight_set_node_layers\t1\tname\tconst char * const *\tdirect\t-\tcarrier\t-\n\
param\tflight_set_node_layers\t2\topacity\tconst float *\tdirect\t-\tcarrier\tf32\n\
param\tflight_set_node_layers\t3\tlen\tsize_t\tdirect\t-\tcarrier\t-\n\
param\tflight_set_node_layers\t4\tout\tdouble *\tdirect\t-\tcarrier\tf64\n\
param\tflight_set_node_layers\t5\tids\tvoid *\tdirect\t-\tcarrier\ti64\n\
param\tflight_set_node_layers\t6\tcapacity\tsize_t\tdirect\t-\tcarrier\t-\n\
param\tflight_set_node_layers\t7\tmatrix\tvoid *\tdirect\t-\tcarrier\tf32\n\
function\tflight_has_node_depth\t-\tbool\tdirect\t-\t-\t-\n\
param\tflight_has_node_depth\t0\tptr\tvoid *\tdirect\t-\tcarrier\tflight_sdk::Ref<flight_sdk::Node>\n\
field\tflight_has_node_depth\tdepth\thas\tOption<i32>\tflight-node\n\
function\tflight_clear_node_depth\t-\tbool\tdirect\t-\t-\t-\n\
param\tflight_clear_node_depth\t0\tptr\tvoid *\tdirect\t-\tcarrier\tflight_sdk::Ref<flight_sdk::Node>\n\
field\tflight_clear_node_depth\tdepth\tclear\tOption<i32>\tflight-node\n\
function\tflight_get_node_blend\t-\tbool\tdirect\t-\t-\t-\n\
param\tflight_get_node_blend\t0\tptr\tvoid *\tdirect\t-\tcarrier\tflight_sdk::Ref<flight_sdk::Node>\n\
param\tflight_get_node_blend\t1\tout\tuint32_t *\tdirect\t-\tcarrier\tBlendMode\n\
field\tflight_get_node_blend\tblend\tget\tBlendMode\tflight-node\n\
function\tflight_set_node_blend\t-\tbool\tdirect\t-\t-\t-\n\
param\tflight_set_node_blend\t0\tptr\tvoid *\tdirect\t-\tcarrier\tflight_sdk::Ref<flight_sdk::Node>\n\
param\tflight_set_node_blend\t1\tpresent\tuint32_t\tdirect\t-\tcarrier\tBlendMode\n\
field\tflight_set_node_blend\tblend\tset\tBlendMode\tflight-node\n\
function\tflight_set_node_face\t-\tbool\tvalue\t-\t-\t-\n\
param\tflight_set_node_face\t0\tface\tint32_t\thandle\tface\tgenerator\tStencilFace\n\
param\tflight_set_node_face\t1\tcompare\tint32_t\thandle\tcompare\tgenerator\t-\n\
function\tflight_split_node\t-\tvoid\tout-array\tflight_free_node\towned-output\t-\n\
param\tflight_split_node\t0\tsource\tvoid *\thandle\tsource\tgenerator\tflight_sdk::Ref<flight_sdk::Node>\n\
param\tflight_split_node\t1\tout_values\tvoid * *\tout-array\treturn\tgenerator\t[flight_sdk::Ref<flight_sdk::Node>; 4]\n\
function\tflight_get_node_child\t-\tvoid *\tdirect\t-\tborrowed(list)\tflight_sdk::Ref<flight_sdk::Node>\n\
param\tflight_get_node_child\t0\tlist\tvoid *\tdirect\t-\tcarrier\t-\n\
param\tflight_get_node_child\t1\tindex\tsize_t\tdirect\t-\tcarrier\t-\n\
function\tflight_get_node_context\t-\tvoid *\tdirect\t-\tborrowed(binding)\tstd::ffi::c_void\n\
param\tflight_get_node_context\t0\tbinding\tvoid *\tdirect\t-\tcarrier\t-\n\
function\tflight_open_node\t-\tbool\tdirect\t-\t-\t-\n\
param\tflight_open_node\t0\tout_error\tchar * *\tdirect\t-\tcarrier\t-\n\
release\tflight_open_node\tout_error\tflight_free_string\n\
function\tflight_create_mapper\t-\tvoid *\towned-value\t-\t-\t-\n\
param\tflight_create_mapper\t0\tmap_x_fn\tdouble (*)(void *, double)\tretained-callback\tmapper\tgenerator\t-\n\
param\tflight_create_mapper\t1\tmap_y_fn\tdouble (*)(void *, double)\tretained-callback\tmapper\tgenerator\t-\n\
param\tflight_create_mapper\t2\tctx\tvoid *\tretained-callback\tmapper\tgenerator\t-\n\
param\tflight_create_mapper\t3\trelease_fn\tvoid (*)(void *)\tretained-callback\tmapper\tgenerator\t-\n\
context\tflight_create_mapper\tmap_x_fn\t0\n\
context\tflight_create_mapper\tmap_y_fn\t0\n\
function\tflight_load_procs\t-\tbool\tdirect\t-\t-\t-\n\
param\tflight_load_procs\t0\tget_proc\tvoid * (*)(const char *, void *)\tborrowed-callback\tget_proc\tcarrier\t-\n\
param\tflight_load_procs\t1\tuser_data\tvoid *\tborrowed-callback\tget_proc\tcarrier\t-\n\
context\tflight_load_procs\tget_proc\t1\n\
function\tflight_visit_node\t-\tvoid\tvoid\t-\t-\t-\n\
param\tflight_visit_node\t0\tvisit_fn\tvoid (*)(void *, void *, size_t)\tborrowed-callback\tvisit\tgenerator\t-\n\
param\tflight_visit_node\t1\tvisit_ctx\tvoid *\tborrowed-callback\tvisit\tgenerator\t-\n\
param\tflight_visit_node\t2\tcontext_ptr\tvoid *\tvtable\tcontext\tgenerator\t-\n\
param\tflight_visit_node\t3\tcontext_vtable\tconst FlightNodeVTable *\tvtable\tcontext\tgenerator\tFfiNodeVTable\n\
context\tflight_visit_node\tvisit_fn\t0\n\
payload\tflight_visit_node\tvisit_fn\t1\tf64\n\
member\tflight_visit_node\tcontext_vtable\tclose\tbool (*)(void *)\t0\n\
member\tflight_visit_node\tcontext_vtable\tmove_to\tbool (*)(void *, double, double)\t0\n\
function\tflight_get_node_mode\t-\tuint32_t\tenum\t-\t-\tBlendMode\n\
param\tflight_get_node_mode\t0\tnode\tvoid *\thandle\tnode\tgenerator\tflight_sdk::Ref<flight_sdk::Node>\n";

const ENUMS: &str = "flight-enums\t1\n\
variant\tBlendMode\tNormal\t0\n\
variant\tBlendMode\tAdd\t1\n\
variant\tUnused\tOnly\t7\n";

fn get_model() -> BindingModel {
    let surface = FfiSurface {
        c: BTreeMap::new(),
        hl: BTreeMap::new(),
        native_skips: BTreeSet::new(),
        host_sections: BTreeMap::new(),
        described: parse_c_surface(SURFACE).unwrap(),
        omitted_field_accessors: BTreeSet::new(),
    };
    return build_binding_model(&surface, &parse_enum_table(ENUMS).unwrap());
}

fn get_shapes(model: &BindingModel, symbol: &str) -> Vec<(String, ValueShape)> {
    return model.functions[symbol]
        .values
        .iter()
        .map(|value| (value.name.clone(), value.shape.clone()))
        .collect();
}

mod build_binding_model {
    use super::*;

    #[test]
    fn classifies_generated_parameters_from_their_recorded_lowering() {
        let model = get_model();
        assert_eq!(
            get_shapes(&model, "flight_create_node"),
            [
                ("name".to_string(), ValueShape::Text),
                (
                    "mode".to_string(),
                    ValueShape::Enum {
                        name: "BlendMode".to_string(),
                        scalar: Scalar::U32,
                    },
                ),
                (
                    "weights".to_string(),
                    ValueShape::Slice {
                        element: Element::Scalar(Scalar::F32),
                        mutable: false,
                    },
                ),
                (
                    "depth".to_string(),
                    ValueShape::Sentinel {
                        scalar: Scalar::I32,
                        enum_name: None,
                    },
                ),
            ]
        );
        assert_eq!(model.functions["flight_create_node"].values[2].first, 2);
        assert_eq!(
            model.functions["flight_create_node"].values[2]
                .c_params
                .len(),
            2
        );
    }

    #[test]
    fn keeps_a_callback_its_context_and_release_together() {
        let model = get_model();
        let shapes = get_shapes(&model, "flight_watch_node");
        assert_eq!(
            shapes[0].1,
            ValueShape::Handle {
                pointee: Some("Ref<Node>".to_string()),
                mutable: true,
            }
        );
        assert_eq!(
            shapes[1],
            (
                "slot".to_string(),
                ValueShape::Callback {
                    kind: CallbackKind::Retained,
                    signature: CallbackSignature {
                        ret: "void".to_string(),
                        params: vec!["void *".to_string(), "double".to_string()],
                    },
                },
            )
        );
        assert_eq!(shapes.len(), 2);
    }

    #[test]
    fn types_an_owned_return_through_its_free_and_names_the_free() {
        let model = get_model();
        assert_eq!(
            model.functions["flight_create_node"].ret,
            ReturnShape::Handle {
                pointee: Some("Ref<Node>".to_string()),
                free: Some("flight_free_node".to_string()),
            }
        );
        assert_eq!(
            model.functions["flight_get_node_name"].ret,
            ReturnShape::Text {
                free: Some("flight_free_string".to_string()),
            }
        );
        assert!(
            model.handles["Ref<Node>"]
                .frees
                .contains("flight_free_node")
        );
    }

    #[test]
    fn reads_appended_out_values_a_written_flag_and_their_free() {
        let model = get_model();
        assert_eq!(
            model.functions["flight_measure_node"].ret,
            ReturnShape::Written(Some(Scalar::Bool))
        );
        // The free releases each output, not the return.
        assert_eq!(
            model.functions["flight_measure_node"].ownership,
            Some(Ownership {
                kind: OwnershipKind::Output,
                free: Some("flight_free_node".to_string()),
                lender: None,
            })
        );
        let shapes = get_shapes(&model, "flight_measure_node");
        assert_eq!(
            shapes[0].1,
            ValueShape::Handle {
                pointee: Some("FlightNode".to_string()),
                mutable: false,
            }
        );
        assert_eq!(
            shapes[1],
            (
                "return".to_string(),
                ValueShape::OutValues {
                    elements: vec![Element::Scalar(Scalar::F64), Element::Scalar(Scalar::F64)],
                },
            )
        );
    }

    #[test]
    fn reads_unclaimed_carriers_from_their_c_shape() {
        let model = get_model();
        assert_eq!(
            get_shapes(&model, "flight_read_node_pixels"),
            [
                ("ptr".to_string(), ValueShape::Untyped),
                (
                    "pixels".to_string(),
                    ValueShape::Slice {
                        element: Element::Scalar(Scalar::U8),
                        mutable: false,
                    },
                ),
                (
                    "names".to_string(),
                    ValueShape::Buffer {
                        element: Element::Text,
                        mutable: false,
                    },
                ),
            ]
        );
    }

    #[test]
    fn reads_parallel_arrays_out_values_and_untyped_scalar_buffers() {
        let model = get_model();
        assert_eq!(
            get_shapes(&model, "flight_set_node_layers"),
            [
                (
                    "ptr".to_string(),
                    ValueShape::Handle {
                        pointee: Some("Node".to_string()),
                        mutable: true,
                    },
                ),
                (
                    "name".to_string(),
                    ValueShape::ParallelSlices {
                        elements: vec![Element::Text, Element::Scalar(Scalar::F32)],
                        mutable: false,
                    },
                ),
                (
                    "out".to_string(),
                    ValueShape::OutValues {
                        elements: vec![Element::Scalar(Scalar::F64)],
                    },
                ),
                (
                    "ids".to_string(),
                    ValueShape::Slice {
                        element: Element::Scalar(Scalar::I64),
                        mutable: true,
                    },
                ),
                (
                    "matrix".to_string(),
                    ValueShape::Buffer {
                        element: Element::Scalar(Scalar::F32),
                        mutable: true,
                    },
                ),
            ]
        );
    }

    #[test]
    fn indexes_field_accessors_by_record_field_and_role() {
        let model = get_model();
        let depth = &model.records["Node"]["depth"];
        assert_eq!(depth["has"], "flight_has_node_depth");
        assert_eq!(depth["clear"], "flight_clear_node_depth");
        assert_eq!(
            model.functions["flight_has_node_depth"].field,
            Some(FieldAccess {
                record: Some("Ref<Node>".to_string()),
                field: "depth".to_string(),
                role: "has".to_string(),
                ty: Some("Option<i32>".to_string()),
                origin: Some("flight-node".to_string()),
            })
        );
    }

    #[test]
    fn reads_an_enum_field_carrier_the_description_names() {
        let model = get_model();
        assert_eq!(
            get_shapes(&model, "flight_get_node_blend")[1].1,
            ValueShape::OutValues {
                elements: vec![Element::Enum("BlendMode".to_string())],
            }
        );
        assert_eq!(
            get_shapes(&model, "flight_set_node_blend")[1].1,
            ValueShape::Enum {
                name: "BlendMode".to_string(),
                scalar: Scalar::U32,
            }
        );
    }

    #[test]
    fn never_reads_a_scalar_as_a_handle() {
        let model = get_model();
        assert_eq!(
            get_shapes(&model, "flight_set_node_face"),
            [
                (
                    "face".to_string(),
                    ValueShape::Enum {
                        name: "StencilFace".to_string(),
                        scalar: Scalar::I32,
                    },
                ),
                ("compare".to_string(), ValueShape::Scalar(Scalar::I32)),
            ]
        );
    }

    #[test]
    fn sizes_a_fixed_length_out_array_from_its_described_type() {
        let model = get_model();
        assert_eq!(
            get_shapes(&model, "flight_split_node")[1],
            (
                "return".to_string(),
                ValueShape::OutArray {
                    element: Element::Pointer(Some("Ref<Node>".to_string())),
                    len: 4,
                },
            )
        );
    }

    #[test]
    fn types_a_borrowed_return_and_names_the_parameter_it_borrows_from() {
        let model = get_model();
        let child = &model.functions["flight_get_node_child"];
        assert_eq!(
            child.ret,
            ReturnShape::Handle {
                pointee: Some("Ref<Node>".to_string()),
                free: None,
            }
        );
        assert_eq!(
            child.ownership,
            Some(Ownership {
                kind: OwnershipKind::Borrowed,
                free: None,
                lender: Some("list".to_string()),
            })
        );
        // A caller's own context is untyped by design, and still borrowed from its binding.
        let context = &model.functions["flight_get_node_context"];
        assert_eq!(
            context.ret,
            ReturnShape::Handle {
                pointee: None,
                free: None,
            }
        );
        assert_eq!(
            context.ownership.as_ref().unwrap().lender.as_deref(),
            Some("binding")
        );
    }

    #[test]
    fn names_the_release_of_an_owned_text_output() {
        let model = get_model();
        let open = &model.functions["flight_open_node"];
        assert_eq!(open.releases["out_error"], "flight_free_string");
        assert_eq!(
            open.values[0].shape,
            ValueShape::OutValues {
                elements: vec![Element::Text],
            }
        );
    }

    #[test]
    fn locates_each_callbacks_context_and_release_including_joined_callbacks() {
        let model = get_model();
        let mapper = &model.functions["flight_create_mapper"].callbacks;
        // Two functions joined in one retained value share its context and release.
        assert_eq!(mapper.keys().copied().collect::<Vec<_>>(), [0, 1]);
        for callback in mapper.values() {
            assert_eq!(callback.kind, Some(CallbackKind::Retained));
            assert_eq!(callback.context_argument, Some(0));
            assert_eq!(callback.context, Some(2));
            assert_eq!(callback.release, Some(3));
        }
        // A callback may take its context last.
        let procs = &model.functions["flight_load_procs"].callbacks[&0];
        assert_eq!(procs.context_argument, Some(1));
        assert_eq!(procs.context, Some(1));
        assert_eq!(procs.release, None);
        assert_eq!(procs.signature.params, ["const char *", "void *"]);
    }

    #[test]
    fn types_erased_callback_payloads_and_describes_vtable_members() {
        let model = get_model();
        let visit = &model.functions["flight_visit_node"];
        assert_eq!(visit.callbacks[&0].payloads[&1], "f64");
        // The size_t argument needs no payload type; the context argument is not a payload.
        assert_eq!(visit.callbacks[&0].payloads.len(), 1);
        let table = &visit.vtables[&3];
        assert_eq!(table.keys().collect::<Vec<_>>(), ["close", "move_to"]);
        assert_eq!(table["move_to"].context_argument, Some(0));
        assert_eq!(table["move_to"].context, Some(2));
        assert_eq!(
            table["move_to"].signature.params,
            ["void *", "double", "double"]
        );
    }

    #[test]
    fn keeps_only_the_enums_the_surface_names() {
        let model = get_model();
        assert_eq!(
            model.enums,
            BTreeMap::from([(
                "BlendMode".to_string(),
                vec![("Normal".to_string(), 0), ("Add".to_string(), 1)],
            )])
        );
        assert_eq!(
            model.functions["flight_get_node_mode"].ret,
            ReturnShape::Enum {
                name: "BlendMode".to_string(),
                scalar: Scalar::U32,
            }
        );
    }
}

mod get_callback_signatures {
    use super::*;

    #[test]
    fn keys_every_function_pointer_by_symbol_and_c_position() {
        let signatures = get_callback_signatures(&get_model());
        let slot = &signatures[&("flight_watch_node".to_string(), 1)];
        assert_eq!(slot.ret, "void");
        assert_eq!(slot.params, ["void *", "double"]);
        let release = &signatures[&("flight_watch_node".to_string(), 3)];
        assert_eq!(release.params, ["void *"]);
        assert_eq!(signatures.len(), 7);
    }
}

mod get_owned_return_frees {
    use super::*;

    #[test]
    fn lists_only_frees_that_release_the_return() {
        let frees = get_owned_return_frees(&get_model());
        assert_eq!(frees["flight_create_node"], ["flight_free_node"]);
        assert_eq!(frees["flight_get_node_name"], ["flight_free_string"]);
        // flight_measure_node's free releases its outputs.
        assert!(!frees.contains_key("flight_measure_node"));
        assert_eq!(frees.len(), 2);
    }
}

mod get_record_fields {
    use super::*;

    #[test]
    fn gives_each_described_field_its_declared_type() {
        let records = get_record_fields(&get_model(), None);
        assert_eq!(records["Node"]["depth"], "Option<i32>");
        assert_eq!(records["Node"]["blend"], "BlendMode");
        // A field whose type the description does not state is left out.
        assert_eq!(records["Node"].len(), 2);
        // Only records the named crates declare.
        let model = get_model();
        assert_eq!(get_record_fields(&model, Some(&["flight-node"])).len(), 1);
        assert!(get_record_fields(&model, Some(&["flight-other"])).is_empty());
    }
}

mod get_scalar {
    use super::*;

    #[test]
    fn maps_each_c_scalar_and_nothing_else() {
        assert_eq!(get_scalar("size_t"), Some(Scalar::Usize));
        assert_eq!(get_scalar("double"), Some(Scalar::F64));
        assert_eq!(get_scalar("uint8_t"), Some(Scalar::U8));
        assert_eq!(get_scalar("double *"), None);
        assert_eq!(get_scalar("void"), None);
    }
}

mod get_type_name {
    use super::*;

    #[test]
    fn drops_module_paths_inside_generic_and_trait_types() {
        assert_eq!(
            get_type_name("flight_sdk::Ref<flight_sdk::RigidBody3D>"),
            "Ref<RigidBody3D>"
        );
        assert_eq!(
            get_type_name("dyn flight_sdk::MaterialData"),
            "dyn MaterialData"
        );
        assert_eq!(
            get_type_name("FfiVecHandle<flight_sdk::AnimationClipEvent>"),
            "FfiVecHandle<AnimationClipEvent>"
        );
        assert_eq!(get_type_name("f32"), "f32");
    }
}

mod parse_enum_table {
    use super::*;

    #[test]
    fn reads_variants_in_declaration_order() {
        let enums = parse_enum_table(ENUMS).unwrap();
        assert_eq!(enums["BlendMode"][1], ("Add".to_string(), 1));
        assert_eq!(enums.len(), 2);
    }

    #[test]
    fn refuses_a_missing_header_and_a_bad_discriminant() {
        assert!(parse_enum_table("variant\tA\tB\t0\n").is_err());
        assert!(parse_enum_table("flight-enums\t1\nvariant\tA\tB\t-1\n").is_err());
    }
}

mod render_binding_model {
    use super::*;

    #[test]
    fn writes_one_row_per_enum_variant_handle_function_and_value() {
        let text = render_binding_model(&get_model());
        assert!(text.starts_with("flight-binding-model\t1\nenum\tBlendMode\tNormal\t0\n"));
        assert!(text.contains("handle\tRef<Node>\tflight_free_node\tvoid *\n"));
        assert!(text.contains(
            "record\tNode\tdepth\tclear=flight_clear_node_depth,has=flight_has_node_depth\n"
        ));
        assert!(text.contains(
            "function\tflight_create_node\t-\tvoid *\thandle Ref<Node> free=flight_free_node\towned-return flight_free_node\n"
        ));
        assert!(text.contains(
            "value\tflight_watch_node\t1\tslot\tcallback retained void(void *, double)\tslot_fn:void (*)(void *, double);slot_ctx:void *;slot_release:void (*)(void *)\n"
        ));
    }
}

mod verify_binding_model_against_header {
    use super::*;

    const HEADER: &str = "\
/* Caller owns the return value; call flight_free_node when done. */
void * flight_create_node(const char * arg0, uint32_t arg1, const float * arg2, size_t arg3, int32_t arg4);
size_t flight_watch_node(void * arg0, void (*arg1)(void *, double), void * arg2, void (*arg3)(void *));
/* Caller owns the return value; call flight_free_string when done. */
char * flight_get_node_name(void * arg0);
void * flight_create_mapper(double (*arg0)(void *, double), double (*arg1)(void *, double), void * arg2, void (*arg3)(void *));
bool flight_load_procs(void * (*arg0)(const char *, void *), void * arg1);
void flight_visit_node(void (*arg0)(void *, void *, size_t), void * arg1, void * arg2, const FlightNodeVTable * arg3);
";

    #[test]
    fn accepts_a_header_that_states_the_same_callbacks_and_owned_returns() {
        assert_eq!(
            verify_binding_model_against_header(&get_model(), HEADER),
            Vec::<String>::new()
        );
    }

    #[test]
    fn names_a_callback_or_owned_return_the_header_states_differently() {
        let header = HEADER
            .replace(
                "void (*arg1)(void *, double)",
                "void (*arg1)(void *, float)",
            )
            .replace("flight_free_string", "flight_free_text");
        let errors = verify_binding_model_against_header(&get_model(), &header);
        assert_eq!(errors.len(), 2, "{errors:?}");
        assert!(errors[0].starts_with("flight_watch_node argument 1: header callback"));
        assert!(errors[1].starts_with("flight_get_node_name: header frees its return"));
    }
}
