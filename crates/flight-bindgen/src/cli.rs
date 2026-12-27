use std::path::PathBuf;

#[derive(Debug, PartialEq)]
pub struct BindgenOptions {
    pub target: String,
    pub out_dir: PathBuf,
    pub offsets: Option<PathBuf>,
    pub ffi_dir: Option<PathBuf>,
    pub enums: Option<PathBuf>,
    pub namespace: String,
    pub module_path: String,
    pub help: bool,
}

// Parses the arguments after the program name. Every flag must be known and appear at most once
// (`-h` and `--help` are one flag), and every value flag must carry a value that is not itself an
// option token: a stale or misspelled flag (the retired `--ffi-names`) or a swallowed flag
// (`--out -h`) is an error instead of silently producing unfiltered or misplaced output.
pub fn parse_bindgen_args(args: &[String]) -> Result<BindgenOptions, String> {
    let mut target: Option<String> = None;
    let mut out_dir: Option<PathBuf> = None;
    let mut offsets: Option<PathBuf> = None;
    let mut ffi_dir: Option<PathBuf> = None;
    let mut enums: Option<PathBuf> = None;
    let mut namespace = None;
    let mut module_path = None;
    let mut help = false;
    let mut index = 0;
    while index < args.len() {
        let flag = args[index].as_str();
        if flag == "--help" || flag == "-h" {
            if help {
                return Err(format!(
                    "`{flag}` given more than once (`-h` and `--help` are one flag)"
                ));
            }
            help = true;
            index += 1;
            continue;
        }
        let slot_is_set = match flag {
            "--namespace" => namespace.is_some(),
            "--target" => target.is_some(),
            "--out" => out_dir.is_some(),
            "--offsets" => offsets.is_some(),
            "--ffi-dir" => ffi_dir.is_some(),
            "--enums" => enums.is_some(),
            "--module-path" => module_path.is_some(),
            _ => return Err(format!("unknown argument `{flag}`")),
        };
        if slot_is_set {
            return Err(format!("`{flag}` given more than once"));
        }
        let Some(value) = args.get(index + 1) else {
            return Err(format!("`{flag}` requires a value"));
        };
        if value.starts_with('-') {
            return Err(format!("`{flag}` requires a value, got option `{value}`"));
        }
        match flag {
            "--namespace" => namespace = Some(value.clone()),
            "--target" => target = Some(value.clone()),
            "--out" => out_dir = Some(PathBuf::from(value)),
            "--offsets" => offsets = Some(PathBuf::from(value)),
            "--enums" => enums = Some(PathBuf::from(value)),
            "--module-path" => module_path = Some(value.clone()),
            _ => ffi_dir = Some(PathBuf::from(value)),
        }
        index += 2;
    }
    let target = target.unwrap_or_else(|| "haxe-hl".to_string());
    if !BINDGEN_TARGETS.contains(&target.as_str()) {
        return Err(format!(
            "unknown target `{target}`; available targets: {}",
            BINDGEN_TARGETS.join(", ")
        ));
    }
    if module_path.is_some() && target != "go" {
        return Err("--module-path is only valid with --target go".into());
    }
    let module_path = module_path.unwrap_or_else(|| "example.org/flight".into());
    if module_path.split('/').any(|part| {
        part.is_empty()
            || part.ends_with('.')
            || !part
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"._-~".contains(&b))
    }) {
        return Err("invalid --module-path: expected a Go module import path".into());
    }
    if namespace.is_some() && target != "csharp" {
        return Err("--namespace is only valid with --target csharp".into());
    }
    let namespace = namespace.unwrap_or_else(|| "Flight".into());
    if !namespace.split('.').all(|s| {
        !s.is_empty()
            && s.bytes()
                .enumerate()
                .all(|(i, b)| b == b'_' || b.is_ascii_alphabetic() || (i > 0 && b.is_ascii_digit()))
    }) {
        return Err("invalid --namespace: expected dotted C# identifiers".into());
    }
    let out_dir = out_dir.unwrap_or_else(|| PathBuf::from("generated").join(&target));
    return Ok(BindgenOptions {
        target,
        out_dir,
        offsets,
        ffi_dir,
        enums,
        namespace,
        module_path,
        help,
    });
}

pub const BINDGEN_TARGETS: &[&str] = &[
    "haxe-hl", "haxe-cpp", "haxe-js", "haxe", "model", "csharp", "go",
];

pub const BINDGEN_USAGE: &str = "\
usage: flight-bindgen [--target <target>] [--out <dir>] [--offsets <offsets.json>] [--ffi-dir <dir>]
                      [--enums <enums.tsv>] [--namespace <name>] [--module-path <go-module>]

  --target   haxe-hl (default), haxe-cpp, haxe-js, haxe (all three), csharp, go, or model (the
             language-neutral binding model every target reads, as flight_binding_model.tsv;
             needs --ffi-dir)
             Go needs --ffi-dir, --enums and --offsets from the compiled model flight_layout.c probe.
  --module-path  Go module path (default example.org/flight)
  --out      output directory (default: generated/<target>)
  --offsets  struct layout JSON emitted by flight-offsets
  --ffi-dir  flight-ffi build output holding flight_ffi.h and flight_hl.c; native externs are
             filtered by, policy-checked against, and verified against that surface
  --enums    enum table printed by `flight-offsets --enums`: each enum's compiled discriminants
  --namespace C# namespace (default Flight). For csharp pass --ffi-dir, --enums and
             --offsets with the JSON printed by the compiled model flight_layout.c probe.
  --help     print this message (also -h)

Each flag may appear once, and a value may not start with `-` (write `./-name` for such a path).";
