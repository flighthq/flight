mod binding_model;
mod byte_result;
mod c_layout;
mod c_surface;
mod cli;
mod csharp;
mod described_extern;
mod direct_f64_field;
mod direct_string_field;
mod dispatch;
mod ffi_surface;
mod go;
mod haxe_common;
mod haxe_cpp;
mod haxe_hl;
mod haxe_host;
mod haxe_js;
mod haxe_js_typed;
mod list_handle;
mod managed;
mod native_string;
mod node_types;
mod offsets;
mod option_field;
mod option_pointer_field;
mod option_string_field;
mod option_u32_field;
mod parse;
mod raw_extern;
mod record_list;

#[cfg(test)]
#[path = "../tests/binding_model_test.rs"]
mod flight_bindgen_binding_model_test;
#[cfg(test)]
#[path = "../tests/byte_result_test.rs"]
mod flight_bindgen_byte_result_test;
#[cfg(test)]
#[path = "../tests/c_surface_test.rs"]
mod flight_bindgen_c_surface_test;
#[cfg(test)]
#[path = "../tests/described_extern_test.rs"]
mod flight_bindgen_described_extern_test;
#[cfg(test)]
#[path = "../tests/ffi_surface_test.rs"]
mod flight_bindgen_ffi_surface_test;
#[cfg(test)]
#[path = "../tests/raw_extern_test.rs"]
mod flight_bindgen_raw_extern_test;

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let options = match cli::parse_bindgen_args(&args) {
        Ok(options) => options,
        Err(error) => {
            eprintln!("flight-bindgen: {error}");
            eprintln!("{}", cli::BINDGEN_USAGE);
            std::process::exit(2);
        }
    };
    if options.help {
        println!("{}", cli::BINDGEN_USAGE);
        return;
    }
    let target = options.target.as_str();
    let out_dir = options.out_dir.clone();
    let offsets_path = options.offsets.clone();
    let ffi_dir = options.ffi_dir.clone();

    if matches!(target, "model" | "csharp" | "go") {
        write_binding_model(&options);
        return;
    }

    let crates_dir = find_crates_dir();
    let field_offsets = offsets_path
        .as_ref()
        .map(|p| offsets::load_offsets(p))
        .unwrap_or_default();

    let mut ffi_surface = ffi_dir
        .as_ref()
        .map(|dir| ffi_surface::load_ffi_surface(dir));
    let glsl = ffi_surface
        .as_ref()
        .is_some_and(|surface| surface.c.contains_key("flight_translate_glsl_to_wgsl"));
    if let Some(dir) = ffi_dir.as_ref() {
        let path = dir.join(parse::SCAN_CRATES_FILE);
        let text = std::fs::read_to_string(&path)
            .unwrap_or_else(|error| panic!("could not read {}: {error}", path.display()));
        parse::set_published_scan_crates(
            parse::parse_published_scan_crates(&text)
                .unwrap_or_else(|error| panic!("{}: {error}", path.display())),
        );
    }
    if let Some(dir) = ffi_dir.as_ref() {
        let path = dir.join(parse::TYPE_ALIASES_FILE);
        let text = std::fs::read_to_string(&path)
            .unwrap_or_else(|error| panic!("could not read {}: {error}", path.display()));
        parse::set_published_type_aliases(
            parse::parse_published_type_aliases(&text)
                .unwrap_or_else(|error| panic!("{}: {error}", path.display())),
        );
    }
    let exports = parse::scan_binding_crates(&crates_dir, glsl);
    // Every native target reads the language-neutral model's classification; the header the C
    // compiler sees must say the same.
    let enums = load_enum_table(&options);
    let model = ffi_surface
        .as_ref()
        .map(|surface| binding_model::build_binding_model(surface, &enums));
    if let (Some(model), Some(dir)) = (model.as_ref(), ffi_dir.as_ref()) {
        let header = std::fs::read_to_string(dir.join("flight_ffi.h")).unwrap();
        let errors = binding_model::verify_binding_model_against_header(model, &header);
        if !errors.is_empty() {
            for error in &errors {
                eprintln!("binding model: {error}");
            }
            eprintln!(
                "{} binding model disagreement(s) with flight_ffi.h; generation refused",
                errors.len()
            );
            std::process::exit(1);
        }
    }
    let owned_return_frees = model
        .as_ref()
        .map(binding_model::get_owned_return_frees)
        .unwrap_or_default();
    // The optional-scalar and optional-string families have always covered the SDK crates; the
    // direct field families every scanned crate. Record provenance in the description keeps each
    // scope explicit; the model itself describes every record.
    let model_structs = |origins: Vec<&str>| -> Vec<parse::ParsedStruct> {
        return model
            .as_ref()
            .map(|model| option_field::collect_model_structs(model, &origins))
            .unwrap_or_default();
    };
    let sdk_structs = model_structs(parse::get_sdk_scan_crate_names());
    let all_structs = model_structs(parse::get_all_scan_crate_names());
    let bindgen_fields = ffi_dir
        .as_ref()
        .map(|dir| ffi_surface::load_bindgen_fields(dir))
        .unwrap_or_default();
    let mut emitted_rust_functions = ffi_dir
        .as_ref()
        .map(|dir| record_list::load_emitted_rust_functions(dir))
        .unwrap_or_default();
    if let Some(surface) = ffi_surface.as_mut() {
        let never_accessors = haxe_common::evaluate_native_binding_policy(&exports, surface);
        eprintln!(
            "native binding policy: {} functions without a native facade branch (their facade arguments do not cross as the described extern), {} field accessor directions bound as never",
            surface.native_skips.len(),
            never_accessors.len()
        );
        // Every such function still has a typed native extern; this lists the facades that omit it.
        std::fs::create_dir_all(&out_dir).unwrap();
        let omitted: String = surface
            .native_skips
            .iter()
            .map(|symbol| format!("{symbol}\n"))
            .collect();
        std::fs::write(
            out_dir.join(haxe_common::NATIVE_FACADE_OMISSIONS_FILE),
            omitted,
        )
        .unwrap();
        let never: String = never_accessors
            .iter()
            .map(|key| format!("{key}\n"))
            .collect();
        std::fs::write(
            out_dir.join(haxe_common::NATIVE_NEVER_ACCESSORS_FILE),
            never,
        )
        .unwrap();
    }
    let byte_results = match ffi_surface.as_ref() {
        None => Vec::new(),
        Some(surface) => {
            let triples = byte_result::enforce_byte_result_triples(&exports, surface);
            if !triples.errors.is_empty() {
                for error in &triples.errors {
                    eprintln!("byte results: {error}");
                }
                eprintln!(
                    "{} byte result violation(s); generation refused",
                    triples.errors.len()
                );
                std::process::exit(1);
            }
            triples.bound
        }
    };
    if ffi_surface.is_some() {
        eprintln!(
            "byte results: {} producers typed through their owned-byte triples",
            byte_results.len()
        );
    }
    let list_handles = match ffi_surface.as_ref() {
        None => Vec::new(),
        Some(surface) => {
            let families = list_handle::enforce_list_handle_families(
                &exports,
                surface,
                list_handle::NATIVE_LIST_HANDLE_ELEMENTS,
            );
            if !families.errors.is_empty() {
                for error in &families.errors {
                    eprintln!("list handles: {error}");
                }
                eprintln!(
                    "{} list handle violation(s); generation refused",
                    families.errors.len()
                );
                std::process::exit(1);
            }
            families.bound
        }
    };
    let record_list_fields = match ffi_surface.as_ref() {
        None => Vec::new(),
        Some(surface) => {
            let fields = record_list::enforce_record_list_fields(
                &all_structs,
                &exports,
                surface,
                &emitted_rust_functions,
                record_list::NATIVE_RECORD_LIST_ELEMENTS,
            );
            if !fields.errors.is_empty() {
                for error in &fields.errors {
                    eprintln!("record lists: {error}");
                }
                eprintln!(
                    "{} record-list violation(s); generation refused",
                    fields.errors.len()
                );
                std::process::exit(1);
            }
            fields.bound
        }
    };
    if ffi_surface.is_some() {
        eprintln!(
            "record lists: {} exact borrowed len/at pairs typed across {} reviewed element family",
            record_list_fields.len(),
            record_list::NATIVE_RECORD_LIST_ELEMENTS.len()
        );
    }
    // The records the field families bind, as the C surface description shows them.
    let optional_scalar_fields = match ffi_surface.as_ref() {
        None => Vec::new(),
        Some(surface) => {
            let fields = option_field::enforce_optional_scalar_fields(&sdk_structs, surface);
            if !fields.errors.is_empty() {
                for error in &fields.errors {
                    eprintln!("optional scalar fields: {error}");
                }
                eprintln!(
                    "{} optional scalar field violation(s); generation refused",
                    fields.errors.len()
                );
                std::process::exit(1);
            }
            fields.bound
        }
    };
    if ffi_surface.is_some() {
        eprintln!(
            "optional scalar fields: {} exact has/clear/get/set quartets typed on every native backend",
            optional_scalar_fields.len()
        );
    }
    // Fields with their declared types, enums with their compiled discriminants, and the published
    // aliases: the u32 field families' source, from flight-ffi's output rather than Rust source.
    let optional_u32_source = option_u32_field::collect_optional_u32_source_from_model(
        &model.as_ref().map_or_else(Default::default, |model| {
            binding_model::get_record_fields(model, Some(&parse::get_all_scan_crate_names()))
        }),
        &enums,
        &parse::get_published_type_aliases().named,
    );
    let optional_u32_fields = match ffi_surface.as_ref() {
        None => option_u32_field::OptionalU32Fields::default(),
        Some(surface) => {
            let fields =
                option_u32_field::enforce_optional_u32_fields(&optional_u32_source, surface);
            if !fields.errors.is_empty() {
                for error in &fields.errors {
                    eprintln!("optional u32 fields: {error}");
                }
                eprintln!(
                    "{} optional u32 field violation(s); generation refused",
                    fields.errors.len()
                );
                std::process::exit(1);
            }
            fields
        }
    };
    if ffi_surface.is_some() {
        eprintln!(
            "optional u32 fields: {} exact families classified as {} scalar + {} enum; {} newly typed",
            optional_u32_fields.scalar_families + optional_u32_fields.enum_families,
            optional_u32_fields.scalar_families,
            optional_u32_fields.enum_families,
            optional_u32_fields.bound.len()
        );
    }
    let direct_enum_fields = match ffi_surface.as_ref() {
        None => Vec::new(),
        Some(surface) => {
            let fields =
                option_u32_field::enforce_direct_enum_fields(&optional_u32_source, surface);
            if !fields.errors.is_empty() {
                for error in &fields.errors {
                    eprintln!("direct enum fields: {error}");
                }
                eprintln!(
                    "{} direct enum field violation(s); generation refused",
                    fields.errors.len()
                );
                std::process::exit(1);
            }
            fields.bound
        }
    };
    if ffi_surface.is_some() {
        eprintln!(
            "direct enum fields: {} exact getter/setter pairs typed on every native backend",
            direct_enum_fields.len()
        );
    }
    let direct_f64_fields = match ffi_surface.as_ref() {
        None => Vec::new(),
        Some(surface) => {
            let fields = direct_f64_field::enforce_direct_f64_fields(
                &all_structs,
                &exports,
                surface,
                &bindgen_fields,
            );
            if !fields.errors.is_empty() {
                for error in &fields.errors {
                    eprintln!("direct f64 fields: {error}");
                }
                eprintln!(
                    "{} direct f64 field violation(s); generation refused",
                    fields.errors.len()
                );
                std::process::exit(1);
            }
            fields.bound
        }
    };
    if ffi_surface.is_some() {
        eprintln!(
            "direct f64 fields: {} exact getter/setter pairs typed on every native backend",
            direct_f64_fields.len()
        );
    }
    let direct_string_fields = match ffi_surface.as_ref() {
        None => Vec::new(),
        Some(surface) => {
            let fields = direct_string_field::enforce_direct_string_fields(
                &all_structs,
                surface,
                &owned_return_frees,
            );
            if !fields.errors.is_empty() {
                for error in &fields.errors {
                    eprintln!("direct string fields: {error}");
                }
                eprintln!(
                    "{} direct string field violation(s); generation refused",
                    fields.errors.len()
                );
                std::process::exit(1);
            }
            fields.bound
        }
    };
    if ffi_surface.is_some() {
        eprintln!(
            "direct string fields: {} exact owned-get/borrowed-set pairs typed on every native backend",
            direct_string_fields.len()
        );
    }
    let optional_string_fields = match ffi_surface.as_ref() {
        None => Vec::new(),
        Some(surface) => {
            let fields = option_string_field::enforce_optional_string_fields(&sdk_structs, surface);
            if !fields.errors.is_empty() {
                for error in &fields.errors {
                    eprintln!("optional string fields: {error}");
                }
                eprintln!(
                    "{} optional string field violation(s); generation refused",
                    fields.errors.len()
                );
                std::process::exit(1);
            }
            fields.bound
        }
    };
    if ffi_surface.is_some() {
        eprintln!(
            "optional string fields: {} exact owned-get/borrowed-set quartets typed on every native backend",
            optional_string_fields.len()
        );
    }
    let optional_pointer_fields = match ffi_surface.as_ref() {
        None => Vec::new(),
        Some(surface) => {
            let fields = option_pointer_field::enforce_optional_pointer_fields(
                &all_structs,
                surface,
                &owned_return_frees,
            );
            if !fields.errors.is_empty() {
                for error in &fields.errors {
                    eprintln!("optional pointer fields: {error}");
                }
                eprintln!(
                    "{} optional pointer field violation(s); generation refused",
                    fields.errors.len()
                );
                std::process::exit(1);
            }
            fields.bound
        }
    };
    if ffi_surface.is_some() {
        eprintln!(
            "optional pointer fields: {} exact owned-get/borrowed-set quartets typed on every native backend",
            optional_pointer_fields.len()
        );
    }
    let native_option_owners: BTreeSet<String> = optional_scalar_fields
        .iter()
        .map(|field| field.owner.clone())
        .chain(
            optional_u32_fields
                .bound
                .iter()
                .map(|field| field.owner.clone()),
        )
        .chain(direct_enum_fields.iter().map(|field| field.owner.clone()))
        .chain(direct_f64_fields.iter().map(|field| field.owner.clone()))
        .chain(direct_string_fields.iter().map(|field| field.owner.clone()))
        .chain(
            optional_string_fields
                .iter()
                .map(|field| field.owner.clone()),
        )
        .chain(option_pointer_field::owner_and_pointee_types(
            &optional_pointer_fields,
        ))
        .chain(record_list::owner_types(&record_list_fields))
        .collect();
    let record_list_facades = record_list::facade_types(&record_list_fields);

    let total_fns: usize = exports.iter().map(|e| e.fns.len()).sum();
    let total_crates = exports.len();

    let sdk_exports = if matches!(target, "haxe" | "haxe-js") {
        let root = crates_dir.parent().expect("Flight workspace root");
        let generator = crates_dir.join("flight-bindgen/esm/generate.mjs");
        let status = std::process::Command::new("node")
            .arg(generator)
            .arg(root)
            .arg(&out_dir)
            .status()
            .expect("could not run the Flight TypeScript ESM generator");
        if !status.success() {
            std::process::exit(status.code().unwrap_or(1));
        }
        haxe_js::read_sdk_exports(&out_dir)
    } else {
        haxe_js::SdkExports::new()
    };

    match target {
        "haxe-hl" => {
            haxe_hl::generate(&exports, &out_dir, &field_offsets, ffi_surface.as_ref());
            option_field::prepare_native_option_owners(
                &out_dir,
                &native_option_owners,
                option_field::NativeOptionTarget::Hl,
            );
            option_field::generate_optional_scalar_fields(
                &out_dir,
                &optional_scalar_fields,
                option_field::NativeOptionTarget::Hl,
            );
            option_u32_field::generate_optional_u32_fields(
                &out_dir,
                &optional_u32_fields.bound,
                option_field::NativeOptionTarget::Hl,
            );
            option_u32_field::generate_direct_enum_fields(
                &out_dir,
                &direct_enum_fields,
                option_field::NativeOptionTarget::Hl,
            );
            direct_f64_field::generate_direct_f64_fields(
                &out_dir,
                &direct_f64_fields,
                option_field::NativeOptionTarget::Hl,
            );
            direct_string_field::generate_direct_string_fields(
                &out_dir,
                &direct_string_fields,
                option_field::NativeOptionTarget::Hl,
            );
            option_string_field::generate_optional_string_fields(
                &out_dir,
                &optional_string_fields,
                option_field::NativeOptionTarget::Hl,
            );
            option_pointer_field::generate_optional_pointer_fields(
                &out_dir,
                &optional_pointer_fields,
                option_field::NativeOptionTarget::Hl,
            );
            record_list::generate_record_list_fields(
                &out_dir,
                &record_list_fields,
                option_field::NativeOptionTarget::Hl,
            );
            haxe_host::generate(&out_dir, ffi_surface.as_ref(), true, false);
            dispatch::generate(&exports, &out_dir, ffi_surface.as_ref(), None);
        }
        "haxe-cpp" => {
            haxe_cpp::generate(&exports, &out_dir, ffi_surface.as_ref());
            option_field::prepare_native_option_owners(
                &out_dir,
                &native_option_owners,
                option_field::NativeOptionTarget::Cpp,
            );
            option_field::generate_optional_scalar_fields(
                &out_dir,
                &optional_scalar_fields,
                option_field::NativeOptionTarget::Cpp,
            );
            option_u32_field::generate_optional_u32_fields(
                &out_dir,
                &optional_u32_fields.bound,
                option_field::NativeOptionTarget::Cpp,
            );
            option_u32_field::generate_direct_enum_fields(
                &out_dir,
                &direct_enum_fields,
                option_field::NativeOptionTarget::Cpp,
            );
            direct_f64_field::generate_direct_f64_fields(
                &out_dir,
                &direct_f64_fields,
                option_field::NativeOptionTarget::Cpp,
            );
            direct_string_field::generate_direct_string_fields(
                &out_dir,
                &direct_string_fields,
                option_field::NativeOptionTarget::Cpp,
            );
            option_string_field::generate_optional_string_fields(
                &out_dir,
                &optional_string_fields,
                option_field::NativeOptionTarget::Cpp,
            );
            option_pointer_field::generate_optional_pointer_fields(
                &out_dir,
                &optional_pointer_fields,
                option_field::NativeOptionTarget::Cpp,
            );
            record_list::generate_record_list_fields(
                &out_dir,
                &record_list_fields,
                option_field::NativeOptionTarget::Cpp,
            );
            haxe_host::generate(&out_dir, ffi_surface.as_ref(), false, true);
            dispatch::generate(&exports, &out_dir, ffi_surface.as_ref(), None);
        }
        "haxe-js" => {
            let rust_js = haxe_js::generate(
                &exports,
                &out_dir,
                ffi_surface.as_ref(),
                &node_types::collect_node_types(&crates_dir, &parse::get_sdk_scan_crate_names()),
                Some(&sdk_exports),
            );
            let facades = dispatch::generate(
                &exports,
                &out_dir,
                ffi_surface.as_ref(),
                Some(&rust_js.functions),
            );
            generate_typed_js(&crates_dir, &out_dir, &rust_js, &facades, &sdk_exports);
        }
        "haxe" => {
            haxe_hl::generate(&exports, &out_dir, &field_offsets, ffi_surface.as_ref());
            haxe_cpp::generate(&exports, &out_dir, ffi_surface.as_ref());
            option_field::prepare_native_option_owners(
                &out_dir,
                &native_option_owners,
                option_field::NativeOptionTarget::Hl,
            );
            option_field::prepare_native_option_owners(
                &out_dir,
                &native_option_owners,
                option_field::NativeOptionTarget::Cpp,
            );
            option_field::generate_optional_scalar_fields(
                &out_dir,
                &optional_scalar_fields,
                option_field::NativeOptionTarget::Hl,
            );
            option_field::generate_optional_scalar_fields(
                &out_dir,
                &optional_scalar_fields,
                option_field::NativeOptionTarget::Cpp,
            );
            option_u32_field::generate_optional_u32_fields(
                &out_dir,
                &optional_u32_fields.bound,
                option_field::NativeOptionTarget::Hl,
            );
            option_u32_field::generate_optional_u32_fields(
                &out_dir,
                &optional_u32_fields.bound,
                option_field::NativeOptionTarget::Cpp,
            );
            option_u32_field::generate_direct_enum_fields(
                &out_dir,
                &direct_enum_fields,
                option_field::NativeOptionTarget::Hl,
            );
            option_u32_field::generate_direct_enum_fields(
                &out_dir,
                &direct_enum_fields,
                option_field::NativeOptionTarget::Cpp,
            );
            direct_f64_field::generate_direct_f64_fields(
                &out_dir,
                &direct_f64_fields,
                option_field::NativeOptionTarget::Hl,
            );
            direct_f64_field::generate_direct_f64_fields(
                &out_dir,
                &direct_f64_fields,
                option_field::NativeOptionTarget::Cpp,
            );
            direct_string_field::generate_direct_string_fields(
                &out_dir,
                &direct_string_fields,
                option_field::NativeOptionTarget::Hl,
            );
            direct_string_field::generate_direct_string_fields(
                &out_dir,
                &direct_string_fields,
                option_field::NativeOptionTarget::Cpp,
            );
            option_string_field::generate_optional_string_fields(
                &out_dir,
                &optional_string_fields,
                option_field::NativeOptionTarget::Hl,
            );
            option_string_field::generate_optional_string_fields(
                &out_dir,
                &optional_string_fields,
                option_field::NativeOptionTarget::Cpp,
            );
            option_pointer_field::generate_optional_pointer_fields(
                &out_dir,
                &optional_pointer_fields,
                option_field::NativeOptionTarget::Hl,
            );
            option_pointer_field::generate_optional_pointer_fields(
                &out_dir,
                &optional_pointer_fields,
                option_field::NativeOptionTarget::Cpp,
            );
            record_list::generate_record_list_fields(
                &out_dir,
                &record_list_fields,
                option_field::NativeOptionTarget::Hl,
            );
            record_list::generate_record_list_fields(
                &out_dir,
                &record_list_fields,
                option_field::NativeOptionTarget::Cpp,
            );
            let rust_js = haxe_js::generate(
                &exports,
                &out_dir,
                ffi_surface.as_ref(),
                &node_types::collect_node_types(&crates_dir, &parse::get_sdk_scan_crate_names()),
                Some(&sdk_exports),
            );
            let host_facades = haxe_host::generate(&out_dir, ffi_surface.as_ref(), true, true);
            let mut facades = dispatch::generate(
                &exports,
                &out_dir,
                ffi_surface.as_ref(),
                Some(&rust_js.functions),
            );
            facades.extend(host_facades);
            facades.extend(native_option_owners.iter().cloned());
            facades.extend(record_list_facades.iter().cloned());
            generate_typed_js(&crates_dir, &out_dir, &rust_js, &facades, &sdk_exports);
        }
        other => unreachable!("cli accepted unknown target {other}"),
    }

    if target != "haxe-js" {
        option_u32_field::generate_u32_enum_facades(
            &out_dir,
            &optional_u32_fields.bound,
            &direct_enum_fields,
        );
    }

    if target != "haxe-js" {
        eprintln!(
            "listed {} native-only facades in {}",
            haxe_host::write_native_only_facades(&out_dir),
            haxe_host::NATIVE_ONLY_FACADES_FILE
        );
    }

    if let Some(surface) = ffi_surface.as_ref() {
        let backends: &[&str] = match target {
            "haxe-hl" => &["_hl"],
            "haxe-cpp" => &["_cpp"],
            "haxe" => &["_hl", "_cpp"],
            _ => &[],
        };
        let callbacks = binding_model::get_callback_signatures(model.as_ref().unwrap());
        for backend in backends {
            generate_raw_externs(&out_dir, surface, backend, &callbacks);
        }
        if target == "haxe" {
            let path = ffi_dir.as_ref().unwrap().join("ffi_erased_parameters.tsv");
            if path.exists() {
                let parameters = std::fs::read_to_string(path).unwrap();
                managed::resolve_erased_handles(&mut emitted_rust_functions, &parameters);
            }
            managed::generate(&out_dir, surface, &emitted_rust_functions, &callbacks);
        }
    }

    eprintln!(
        "{total_fns} functions from {total_crates} crates → {}",
        out_dir.display()
    );

    if let Some(surface) = &ffi_surface {
        let coverage = ffi_surface::whole_header_extern_coverage(&out_dir, surface);
        for (backend, backend_coverage) in &coverage.backends {
            let name = match backend.as_str() {
                "_hl" => "HashLink",
                "_cpp" => "hxcpp",
                other => other,
            };
            eprintln!(
                "whole-header Haxe coverage {name}: {} unique C symbols = {} typed + {} raw fallback + {} missing",
                coverage.c_symbols,
                backend_coverage.typed,
                backend_coverage.raw_fallback,
                backend_coverage.missing.len()
            );
        }
        if !coverage.missing_unique.is_empty() {
            for symbol in &coverage.missing_unique {
                let missing_on: Vec<&str> = coverage
                    .backends
                    .iter()
                    .filter(|(_, backend)| backend.missing.binary_search(symbol).is_ok())
                    .map(|(backend, _)| match backend.as_str() {
                        "_hl" => "HashLink",
                        "_cpp" => "hxcpp",
                        other => other,
                    })
                    .collect();
                eprintln!(
                    "whole-header Haxe coverage missing {symbol} on {}",
                    missing_on.join(", ")
                );
            }
            eprintln!(
                "{} unique C symbol(s) are missing on at least one generated native Haxe backend",
                coverage.missing_unique.len()
            );
            std::process::exit(1);
        }
        if !coverage.backends.is_empty() {
            eprintln!(
                "whole-header Haxe coverage: {} unique C symbols, 0 missing on every generated native backend",
                coverage.c_symbols
            );
        }
        let verification = ffi_surface::verify_generated_externs(&out_dir, surface);
        if !verification.mismatches.is_empty() {
            for mismatch in &verification.mismatches {
                eprintln!("extern mismatch: {mismatch}");
            }
            eprintln!(
                "{} of {} native externs disagree with the flight-ffi surface",
                verification.mismatches.len(),
                verification.checked
            );
            std::process::exit(1);
        }
        eprintln!(
            "verified {} native externs against the flight-ffi surface",
            verification.checked
        );
        let (facade_checked, facade_mismatches) = ffi_surface::verify_facade_cpp_carriers(&out_dir);
        if !facade_mismatches.is_empty() {
            for mismatch in &facade_mismatches {
                eprintln!("hxcpp wrapper carrier: {mismatch}");
            }
            eprintln!(
                "{} of {facade_checked} typed hxcpp pointer arguments reach their extern untyped",
                facade_mismatches.len()
            );
            std::process::exit(1);
        }
        eprintln!(
            "verified {facade_checked} typed hxcpp pointer arguments keep their extern carrier"
        );
        let node_verification = ffi_surface::verify_generated_node_externs(&out_dir, surface);
        if !node_verification.mismatches.is_empty() {
            for mismatch in &node_verification.mismatches {
                eprintln!("node carrier: {mismatch}");
            }
            eprintln!(
                "{} of {} native node externs use an untyped or wrong carrier",
                node_verification.mismatches.len(),
                node_verification.checked
            );
            std::process::exit(1);
        }
        eprintln!(
            "verified {} native node externs use exact typed carriers",
            node_verification.checked
        );
        let byte_errors = byte_result::verify_byte_result_modules(&out_dir, &byte_results);
        if !byte_errors.is_empty() {
            for error in &byte_errors {
                eprintln!("byte result: {error}");
            }
            eprintln!("{} generated byte result error(s)", byte_errors.len());
            std::process::exit(1);
        }
        eprintln!(
            "verified {} byte results: triple, subclass and module placement on every native backend",
            byte_results.len()
        );
        let list_errors = list_handle::verify_list_handle_modules(&out_dir, &list_handles);
        if !list_errors.is_empty() {
            for error in &list_errors {
                eprintln!("list handle: {error}");
            }
            eprintln!("{} generated list handle error(s)", list_errors.len());
            std::process::exit(1);
        }
        eprintln!(
            "verified {} list handles: owned list, borrowed view and owned element on every native backend",
            list_handles.len()
        );
        let option_targets: &[option_field::NativeOptionTarget] = match target {
            "haxe-hl" => &[option_field::NativeOptionTarget::Hl],
            "haxe-cpp" => &[option_field::NativeOptionTarget::Cpp],
            "haxe" => &[
                option_field::NativeOptionTarget::Hl,
                option_field::NativeOptionTarget::Cpp,
            ],
            _ => &[],
        };
        let record_list_errors = record_list::verify_record_list_fields(
            &out_dir,
            surface,
            &record_list_fields,
            option_targets,
        );
        if !record_list_errors.is_empty() {
            for error in &record_list_errors {
                eprintln!("record list: {error}");
            }
            eprintln!(
                "{} generated record-list error(s)",
                record_list_errors.len()
            );
            std::process::exit(1);
        }
        eprintln!(
            "verified {} record-list fields expose borrowed typed views and keep mutable access raw",
            record_list_fields.len()
        );
        let option_errors = option_field::verify_optional_scalar_fields(
            &out_dir,
            &optional_scalar_fields,
            option_targets,
        );
        if !option_errors.is_empty() {
            for error in &option_errors {
                eprintln!("optional scalar field: {error}");
            }
            eprintln!(
                "{} generated optional scalar field error(s)",
                option_errors.len()
            );
            std::process::exit(1);
        }
        eprintln!(
            "verified {} optional scalar field quartets are typed and absent from raw externs",
            optional_scalar_fields.len()
        );
        let option_u32_errors = option_u32_field::verify_optional_u32_fields(
            &out_dir,
            &optional_u32_fields.bound,
            option_targets,
        );
        if !option_u32_errors.is_empty() {
            for error in &option_u32_errors {
                eprintln!("optional u32 field: {error}");
            }
            eprintln!(
                "{} generated optional u32 field error(s)",
                option_u32_errors.len()
            );
            std::process::exit(1);
        }
        eprintln!(
            "verified {} optional enum/scalar-alias u32 quartets are typed and absent from raw externs",
            optional_u32_fields.bound.len()
        );
        let direct_enum_errors = option_u32_field::verify_direct_enum_fields(
            &out_dir,
            &direct_enum_fields,
            option_targets,
        );
        if !direct_enum_errors.is_empty() {
            for error in &direct_enum_errors {
                eprintln!("direct enum field: {error}");
            }
            eprintln!(
                "{} generated direct enum field error(s)",
                direct_enum_errors.len()
            );
            std::process::exit(1);
        }
        eprintln!(
            "verified {} direct enum getter/setter pairs are typed and absent from raw externs",
            direct_enum_fields.len()
        );
        let direct_f64_errors = direct_f64_field::verify_direct_f64_fields(
            &out_dir,
            &direct_f64_fields,
            option_targets,
        );
        if !direct_f64_errors.is_empty() {
            for error in &direct_f64_errors {
                eprintln!("direct f64 field: {error}");
            }
            eprintln!(
                "{} generated direct f64 field error(s)",
                direct_f64_errors.len()
            );
            std::process::exit(1);
        }
        eprintln!(
            "verified {} direct f64 getter/setter pairs are typed and absent from raw externs",
            direct_f64_fields.len()
        );
        let direct_string_errors = direct_string_field::verify_direct_string_fields(
            &out_dir,
            &direct_string_fields,
            option_targets,
        );
        if !direct_string_errors.is_empty() {
            for error in &direct_string_errors {
                eprintln!("direct string field: {error}");
            }
            eprintln!(
                "{} generated direct string field error(s)",
                direct_string_errors.len()
            );
            std::process::exit(1);
        }
        eprintln!(
            "verified {} direct string getter/setter pairs own getters, borrow setters and stay absent from raw externs",
            direct_string_fields.len()
        );
        let option_string_errors = option_string_field::verify_optional_string_fields(
            &out_dir,
            &optional_string_fields,
            option_targets,
        );
        if !option_string_errors.is_empty() {
            for error in &option_string_errors {
                eprintln!("optional string field: {error}");
            }
            eprintln!(
                "{} generated optional string field error(s)",
                option_string_errors.len()
            );
            std::process::exit(1);
        }
        eprintln!(
            "verified {} optional string field quartets own getters, borrow setters and stay absent from raw externs",
            optional_string_fields.len()
        );
        let option_pointer_errors = option_pointer_field::verify_optional_pointer_fields(
            &out_dir,
            &optional_pointer_fields,
            option_targets,
        );
        if !option_pointer_errors.is_empty() {
            for error in &option_pointer_errors {
                eprintln!("optional pointer field: {error}");
            }
            eprintln!(
                "{} generated optional pointer field error(s)",
                option_pointer_errors.len()
            );
            std::process::exit(1);
        }
        eprintln!(
            "verified {} optional pointer field quartets expose owned typed getters, borrowed setters and explicit frees",
            optional_pointer_fields.len()
        );
    }
}

// Completes native coverage after the typed externs: every C function without one gets a raw extern
// derived from its native carriers, unless a reviewed exclusion lists it. A residual refuses
// generation.
fn generate_raw_externs(
    out_dir: &Path,
    surface: &ffi_surface::FfiSurface,
    backend: &str,
    callbacks: &ffi_surface::CallbackSignatures,
) {
    let plan = raw_extern::generate_raw_externs(
        out_dir,
        surface,
        backend,
        raw_extern::RAW_EXTERN_EXCLUSIONS,
        callbacks,
    );
    if !plan.errors.is_empty() {
        for error in &plan.errors {
            eprintln!("raw externs {backend}: {error}");
        }
        eprintln!(
            "{} raw extern error(s) on {backend}; generation refused",
            plan.errors.len()
        );
        std::process::exit(1);
    }
    for (symbol, reason) in &plan.excluded {
        eprintln!("raw externs {backend}: excluded {symbol}: {reason}");
    }
    eprintln!(
        "raw externs {backend}: {} C functions = {} typed + {} raw + {} excluded; 0 residual",
        plan.c_functions,
        plan.typed,
        plan.externs.len(),
        plan.excluded.len()
    );
}

// The JavaScript externs of the packages no crate describes, from the typed public API beside this
// crate. Runs after the Rust-derived JavaScript and dispatch output so it can refuse to overwrite them.
fn generate_typed_js(
    crates_dir: &Path,
    out_dir: &Path,
    rust_js: &haxe_js::RustJsNames,
    rust_facades: &BTreeSet<String>,
    sdk_exports: &haxe_js::SdkExports,
) {
    let path = crates_dir
        .join("flight-bindgen")
        .join(haxe_js_typed::TYPED_API_FILE);
    let mut api = haxe_js_typed::load_typed_api(&path).unwrap_or_else(|error| {
        eprintln!("typed JavaScript externs: {error}");
        std::process::exit(1);
    });
    for package in &mut api.packages {
        package.values.retain(|value| {
            sdk_exports
                .get(&package.name)
                .is_some_and(|names| names.contains(value.name()))
        });
    }
    // These compatibility abstracts invalidate the SDK's appearance cache on property writes.
    // The public TypeScript shapes are still available through flight.esm.
    for package in api.packages.iter_mut().chain(&mut api.supporting) {
        package
            .types
            .retain(|ty| !rust_js.node_types.contains(ty.name()));
    }
    let rust = haxe_js_typed::RustNames {
        facades: rust_facades,
        modules: &rust_js.modules,
        types: &rust_js.types,
    };
    match haxe_js_typed::generate(&api, out_dir, &rust) {
        Ok(output) => eprintln!(
            "wrote JavaScript externs from the typed TypeScript API for {} packages and {} types ({} JavaScript-only facades listed in {}, {} shared with the Rust-derived externs, {} Rust-derived replaced by their TypeScript shape, {} facades withheld; generic shapes kept as Rust-derived: {})",
            output.modules.len(),
            output.types.len(),
            output.js_only_facades.len(),
            haxe_js_typed::JS_ONLY_FACADES_FILE,
            output.shared_types.len(),
            output.refined.len(),
            output.withheld_facades.len(),
            output.generic_kept.join(", ")
        ),
        Err(errors) => {
            for error in &errors {
                eprintln!("typed JavaScript externs: {error}");
            }
            std::process::exit(1);
        }
    }
}

fn find_crates_dir() -> PathBuf {
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| std::env::current_dir().unwrap());

    if manifest_dir.join("crates").exists() {
        return manifest_dir.join("crates");
    }
    if manifest_dir.ends_with("crates/flight-bindgen") {
        return manifest_dir.parent().unwrap().to_path_buf();
    }
    let mut dir = manifest_dir.as_path();
    while let Some(parent) = dir.parent() {
        if parent.join("crates").exists() {
            return parent.join("crates");
        }
        dir = parent;
    }
    panic!("could not find crates/ directory");
}

// The binding model alone, from the flight-ffi build output and nothing else: no Rust source is read.
fn write_binding_model(options: &cli::BindgenOptions) {
    let Some(ffi_dir) = options.ffi_dir.as_ref() else {
        eprintln!(
            "flight-bindgen: --target {} needs --ffi-dir",
            options.target
        );
        std::process::exit(2);
    };
    let surface = ffi_surface::load_ffi_surface(ffi_dir);
    let enums = options
        .enums
        .as_ref()
        .map_or_else(Default::default, |path| {
            let text = std::fs::read_to_string(path)
                .unwrap_or_else(|error| panic!("could not read {}: {error}", path.display()));
            binding_model::parse_enum_table(&text)
                .unwrap_or_else(|error| panic!("{}: {error}", path.display()))
        });
    let model = binding_model::build_binding_model(&surface, &enums);
    std::fs::create_dir_all(&options.out_dir).unwrap();
    let header = std::fs::read_to_string(ffi_dir.join("flight_ffi.h")).unwrap();
    if options.target == "go" {
        go::generate(options, &model, &header);
        return;
    }
    if options.target == "csharp" {
        if let Err(error) = csharp::generate(options, &surface, &model, &header, &enums) {
            eprintln!("flight-bindgen: {error}");
            std::process::exit(2);
        }
        return;
    }
    std::fs::write(
        options.out_dir.join("flight_layout.c"),
        c_layout::probe(&c_layout::parse(&header)),
    )
    .unwrap();
    let path = options.out_dir.join(binding_model::BINDING_MODEL_FILE);
    std::fs::write(&path, binding_model::render_binding_model(&model)).unwrap();
    let values: usize = model.functions.values().map(|f| f.values.len()).sum();
    eprintln!(
        "binding model: {} functions, {values} values, {} handle types, {} enums -> {}",
        model.functions.len(),
        model.handles.len(),
        model.enums.len(),
        path.display()
    );
}

// The enum table `flight-offsets --enums` printed, which a native target needs beside --ffi-dir.
fn load_enum_table(options: &cli::BindgenOptions) -> BTreeMap<String, Vec<(String, u32)>> {
    let Some(path) = options.enums.as_ref() else {
        if options.ffi_dir.is_some() && options.target != "haxe-js" {
            eprintln!(
                "flight-bindgen: --ffi-dir needs --enums (the output of `flight-offsets --enums`)"
            );
            std::process::exit(2);
        }
        return BTreeMap::new();
    };
    let text = std::fs::read_to_string(path)
        .unwrap_or_else(|error| panic!("could not read {}: {error}", path.display()));
    return binding_model::parse_enum_table(&text)
        .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
}
