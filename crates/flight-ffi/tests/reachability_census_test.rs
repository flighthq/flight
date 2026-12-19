use std::collections::{BTreeMap, BTreeSet};

// A native host supplies the wgpu carriers. Winit's additional carriers change the hosted
// baseline by the committed delta below.
#[cfg(not(any(
    feature = "host-audio-codecs",
    feature = "host-headless",
    feature = "host-image-codecs",
    feature = "host-net",
    feature = "host-sdl",
    feature = "host-text",
    feature = "host-winit"
)))]
const COMMITTED_BASELINE: &str = include_str!("ffi_reachability_baseline.tsv");
// The native text host supplies the shaper and font loading capabilities the text consumers take
// and adds its own carriers.
#[cfg(all(
    feature = "host-text",
    not(any(
        feature = "host-audio-codecs",
        feature = "host-headless",
        feature = "host-image-codecs",
        feature = "host-net",
        feature = "host-sdl",
        feature = "host-winit"
    ))
))]
const COMMITTED_BASELINE: &str = include_str!("ffi_reachability_baseline_host_text.tsv");
// The native audio codec host supplies the decode capabilities the audio loaders take and adds its
// own carriers.
#[cfg(all(
    feature = "host-audio-codecs",
    not(any(
        feature = "host-headless",
        feature = "host-image-codecs",
        feature = "host-net",
        feature = "host-sdl",
        feature = "host-winit"
    ))
))]
const COMMITTED_BASELINE: &str = include_str!("ffi_reachability_baseline_host_audio_codecs.tsv");
// The native image codec host supplies the decode and encode capabilities the image consumers take
// and adds its own carriers.
#[cfg(all(
    feature = "host-image-codecs",
    not(any(
        feature = "host-headless",
        feature = "host-net",
        feature = "host-sdl",
        feature = "host-winit"
    ))
))]
const COMMITTED_BASELINE: &str = include_str!("ffi_reachability_baseline_host_image_codecs.tsv");
// The native HTTP host supplies the net capability the URL loaders consume and adds its own
// response carriers.
#[cfg(all(
    feature = "host-net",
    not(any(feature = "host-headless", feature = "host-winit", feature = "native"))
))]
const COMMITTED_BASELINE: &str = include_str!("ffi_reachability_baseline_host_net.tsv");
// The bundled native library: the SDL host with its native services and the net, image codec, audio
// codec and text hosts in one build.
#[cfg(feature = "native")]
const COMMITTED_BASELINE: &str = include_str!("ffi_reachability_baseline_native.tsv");
// The SDL host's GL backend scan adds its own carriers and reachable wrappers.
#[cfg(all(
    feature = "host-sdl",
    not(any(
        feature = "host-headless",
        feature = "host-net",
        feature = "host-winit"
    ))
))]
const COMMITTED_BASELINE: &str = include_str!("ffi_reachability_baseline_host_sdl.tsv");
#[cfg(any(feature = "host-headless", feature = "host-winit"))]
const HEADLESS_BASELINE: &str = include_str!("ffi_reachability_baseline_host_headless.tsv");
#[cfg(all(
    any(feature = "host-headless", feature = "host-winit"),
    not(feature = "native")
))]
const COMMITTED_BASELINE: &str = HEADLESS_BASELINE;
// The SDL ceiling is also the existing committed source of GL scan rows. A standalone `gl` build
// composes only those GL-named rows and carriers over its otherwise selected ceiling; it does not
// inherit the SDL host's unrelated allowances.
const GL_SCAN_BASELINE: &str = include_str!("ffi_reachability_baseline_host_sdl.tsv");
// A host whose capabilities only change rows of its committed baseline carries the change as a
// delta: the hosted summary line, then the rows it removes. Winit's carriers change the headless
// baseline; the SDL native services host supplies the file system, preferences, clipboard, audio
// and dialog capabilities, so their consumers stop being policy-exempt in the default baseline.
#[cfg(all(feature = "host-winit", not(feature = "native")))]
const HOST_BASELINE_DELTA: Option<&str> =
    Some(include_str!("ffi_reachability_baseline_host_winit.delta"));
#[cfg(all(
    feature = "host-sdl-services",
    not(any(
        feature = "host-audio-codecs",
        feature = "host-headless",
        feature = "host-image-codecs",
        feature = "host-net",
        feature = "host-sdl",
        feature = "host-text",
        feature = "host-winit"
    ))
))]
const HOST_BASELINE_DELTA: Option<&str> = Some(include_str!(
    "ffi_reachability_baseline_host_sdl_services.delta"
));
#[cfg(not(any(
    all(feature = "host-winit", not(feature = "native")),
    all(
        feature = "host-sdl-services",
        not(any(
            feature = "host-audio-codecs",
            feature = "host-headless",
            feature = "host-image-codecs",
            feature = "host-net",
            feature = "host-sdl",
            feature = "host-text",
            feature = "host-winit"
        ))
    )
)))]
const HOST_BASELINE_DELTA: Option<&str> = None;
// The canvas renderer `host-canvas` scans brings rows no base baseline lists: they add to whichever
// baseline the build selects, `native` included, and raise its counts by as many rows.
#[cfg(feature = "host-canvas")]
const HOST_BASELINE_ADDITIONS: Option<&str> = Some(include_str!(
    "ffi_reachability_baseline_host_canvas.additions"
));
#[cfg(not(feature = "host-canvas"))]
const HOST_BASELINE_ADDITIONS: Option<&str> = None;
#[cfg(feature = "host-headless")]
const DEFAULT_BASELINE: &str = include_str!("ffi_reachability_baseline.tsv");
fn generated_baseline() -> &'static str {
    crate::generated("ffi_reachability_baseline.tsv")
}

fn generated_graph() -> &'static str {
    crate::generated("ffi_reachability_graph.tsv")
}
const REACHABLE_FLOOR: &str = include_str!("ffi_reachable_floor.txt");

// The committed baseline is a ceiling, not a snapshot. A build may only shed rows or move a
// function from unreachable to policy-exempt; a function the baseline does not list, or one it
// lists as exempt that becomes unreachable, is a regression. Shedding rows leaves the committed
// file untouched, so an API improvement lands without a baseline diff.
fn gate_rows(report: &str) -> BTreeMap<String, &'static str> {
    report
        .lines()
        .filter_map(|line| {
            let (class, rest) = if let Some(rest) = line.strip_prefix("unreachable|") {
                ("unreachable", rest)
            } else if let Some(rest) = line.strip_prefix("exempt|") {
                ("exempt", rest)
            } else {
                return None;
            };
            return Some((rest.split('|').next().unwrap().to_string(), class));
        })
        .collect()
}

fn carrier_rows(report: &str) -> BTreeSet<String> {
    report
        .lines()
        .filter_map(|line| line.strip_prefix("carrier|")?.split_once('|'))
        .map(|(_, carrier)| carrier.to_string())
        .collect()
}

fn summary_counts(report: &str) -> [usize; 3] {
    let summary = report
        .lines()
        .find_map(|line| line.strip_prefix("summary|"))
        .expect("reachability summary line");
    let fields: Vec<_> = summary.split('|').collect();
    assert_eq!(
        fields[..],
        [
            "policy-exempt",
            fields[1],
            "unreachable",
            fields[3],
            "blocking-carriers",
            fields[5]
        ],
        "malformed summary: {summary}"
    );
    return [1, 3, 5].map(|index| fields[index].parse().unwrap());
}

// The strict-C WGPU image proof constructs this context from a host image-resolver state and SDL
// service loans. Reachability needs only the service loans because the portable image-state
// constructor already produces the other input. The JSON preference calls have a strict-C test
// with the SDL service loan. Record the exact transitions so the ceiling still flags other added
// exemptions.
const PROVEN_HOST_DEPENDENT_EXEMPTION: &str =
    "exempt|flight_create_scene3d_resource_resolver_context|host_capability|transitive";
const PROVEN_SCENE3D_RESOURCE_FAILURE_GUARD_EXEMPTION: &str =
    "exempt|flight_enable_scene3d_resource_failure_guards|host_capability|transitive";
const PROVEN_GL_SURFACE_EXEMPTIONS: &[(&str, &str)] = &[
    (
        "flight_attach_window_render_context",
        "exempt|flight_attach_window_render_context|provisional_wgpu_host|*const flight_sdk::SurfaceRef",
    ),
    (
        "flight_create_gl_surface",
        "exempt|flight_create_gl_surface|host_capability|*const flight_sdk::HostGlCapability",
    ),
    (
        "flight_create_gl_surface_from_native_handle",
        "exempt|flight_create_gl_surface_from_native_handle|provisional_wgpu_host|*const flight_sdk::SurfaceRef",
    ),
    (
        "flight_destroy_gl_surface",
        "exempt|flight_destroy_gl_surface|host_capability|*const flight_sdk::HostGlCapability",
    ),
];

const JSON_PREFERENCES_FUNCTIONS: &[&str] = &[
    "flight_get_storage_json",
    "flight_get_storage_json_or",
    "flight_set_storage_json",
];

// The strict-C WGPU video proof obtains the real HostVideoCapability loan from the native host
// section and exercises this complete operation set. Without that host section the same wrappers
// remain policy-exempt on the capability instead of disappearing from the generated surface.
const VIDEO_TEXTURE_FUNCTIONS: &[&str] = &[
    "flight_advance_video_texture__texture",
    "flight_create_video_texture",
    "flight_get_video_texture_height__texture",
    "flight_get_video_texture_width__texture",
    "flight_is_video_texture_frame_ready__texture",
    "flight_set_video_texture_source__texture2_d",
];

// The strict-C net host test supplies both capabilities, opens real loopback endpoints, and
// exercises these operations. The default build can accept a capability from a native host but
// has no provider of its own. Admit only the factories and that exact transitive surface.
const SOCKET_ENDPOINT_FACTORIES: &[(&str, &str, &str)] = &[
    (
        "flight_bind_udp_socket",
        "HostSocketDatagramCapability",
        "UdpSocket",
    ),
    (
        "flight_listen_tcp_socket",
        "HostSocketListenerCapability",
        "TcpSocketListener",
    ),
];

const SOCKET_ENDPOINT_OPERATIONS: &[(&str, &str)] = &[
    ("flight_close_tcp_socket_listener", "TcpSocketListener"),
    ("flight_close_udp_socket", "UdpSocket"),
    (
        "flight_get_tcp_socket_listener_local_host",
        "TcpSocketListener",
    ),
    (
        "flight_get_tcp_socket_listener_local_port",
        "TcpSocketListener",
    ),
    ("flight_get_udp_socket_local_host", "UdpSocket"),
    ("flight_get_udp_socket_local_port", "UdpSocket"),
    ("flight_send_udp_datagram", "UdpSocket"),
];

const BYTE_ASSET_OPERATIONS: &[(&str, &str)] = &[
    ("acquireAsset", "flight_acquire_asset_bytes"),
    ("getAsset", "flight_get_asset_bytes"),
    ("registerAssetLoader", "flight_register_asset_byte_loader"),
];

const WGPU_BLEND_FUNCTIONS: &[&str] = &[
    "flight_explain_wgpu_blend_mode",
    "flight_is_wgpu_blend_mode_supported",
    "flight_register_default_wgpu_blend_modes",
    "flight_register_wgpu_blend_mode",
];

const WGPU_CUSTOM_EFFECT_HOST_FUNCTIONS: &[&str] = &[
    "flight_register_wgpu_custom_shader_effect",
    "flight_register_wgpu_custom_shader_source",
];
const WGPU_GLSL_EFFECT_HOST_FUNCTIONS: &[&str] = &[
    "flight_register_wgpu_custom_shader_gl_source",
    "flight_register_wgpu_custom_shader_glsl_source",
];

// The SDL renderer host and the optional SDL service host do not supply app-update, global-
// shortcut or shell capabilities. These outcome readers therefore stop at the same documented
// host boundary in default, host-sdl-services and native builds. The host-sdl ceiling predates
// that exact boundary, so admit only these named rows instead of raising its committed ceiling.
const UNSUPPLIED_SDL_SERVICE_OUTCOME_FUNCTIONS: &[&str] = &[
    "flight_get_app_update_check_outcome_check_in_progress",
    "flight_get_app_update_check_outcome_downloaded",
    "flight_get_app_update_check_outcome_not_available",
    "flight_get_app_update_check_outcome_operation_failed",
    "flight_get_app_update_check_outcome_variant",
    "flight_get_global_shortcut_query_outcome_not_registered",
    "flight_get_global_shortcut_query_outcome_query_provider_failed",
    "flight_get_global_shortcut_query_outcome_registered",
    "flight_get_global_shortcut_query_outcome_unparseable",
    "flight_get_global_shortcut_query_outcome_variant",
    "flight_get_shell_path_open_outcome_ok",
    "flight_get_shell_path_open_outcome_operation_failed",
    "flight_get_shell_path_open_outcome_variant",
    "flight_get_shell_shortcut_link_read_outcome_ok",
    "flight_get_shell_shortcut_link_read_outcome_operation_failed",
    "flight_get_shell_shortcut_link_read_outcome_variant",
];

fn is_proven_host_dependent_exemption(function: &str, class: &str, generated: &str) -> bool {
    if class != "exempt" {
        return false;
    }
    if function == "flight_create_scene3d_resource_resolver_context" {
        return generated
            .lines()
            .any(|line| line == PROVEN_HOST_DEPENDENT_EXEMPTION);
    }
    if function == "flight_enable_scene3d_resource_failure_guards" {
        return generated
            .lines()
            .any(|line| line == PROVEN_SCENE3D_RESOURCE_FAILURE_GUARD_EXEMPTION);
    }
    if cfg!(feature = "gl")
        && let Some((_, row)) = PROVEN_GL_SURFACE_EXEMPTIONS
            .iter()
            .find(|(name, _)| *name == function)
    {
        return generated.lines().any(|line| line == *row);
    }
    if (WGPU_BLEND_FUNCTIONS.contains(&function)
        || WGPU_CUSTOM_EFFECT_HOST_FUNCTIONS.contains(&function)
        || WGPU_GLSL_EFFECT_HOST_FUNCTIONS.contains(&function))
        && !cfg!(any(feature = "host-headless", feature = "host-winit"))
    {
        let row = format!("exempt|{function}|provisional_wgpu_host|transitive");
        return generated.lines().any(|line| line == row);
    }
    if JSON_PREFERENCES_FUNCTIONS.contains(&function) {
        let row = format!(
            "exempt|{function}|host_capability|*const flight_sdk::HostPreferencesCapability"
        );
        return generated.lines().any(|line| line == row);
    }
    if VIDEO_TEXTURE_FUNCTIONS.contains(&function) {
        let row =
            format!("exempt|{function}|host_capability|*const flight_sdk::HostVideoCapability");
        return generated.lines().any(|line| line == row);
    }
    if let Some((_, capability, _)) = SOCKET_ENDPOINT_FACTORIES
        .iter()
        .find(|(name, _, _)| *name == function)
    {
        let row = format!("exempt|{function}|host_capability|*const flight_sdk::{capability}");
        return generated.lines().any(|line| line == row);
    }
    if SOCKET_ENDPOINT_OPERATIONS
        .iter()
        .any(|(name, _)| *name == function)
    {
        let row = format!("exempt|{function}|host_capability|transitive");
        return generated.lines().any(|line| line == row);
    }
    if function == "flight_queue_i32_resource_load"
        || BYTE_ASSET_OPERATIONS
            .iter()
            .any(|(_, symbol)| *symbol == function)
    {
        let row = format!("exempt|{function}|host_capability|transitive");
        return generated.lines().any(|line| line == row);
    }
    if UNSUPPLIED_SDL_SERVICE_OUTCOME_FUNCTIONS.contains(&function) {
        let row = format!("exempt|{function}|host_capability|transitive");
        return generated.lines().any(|line| line == row);
    }
    return false;
}

fn baseline_regressions(committed: &str, generated: &str) -> Vec<String> {
    let ceiling = gate_rows(committed);
    let mut regressions = Vec::new();
    let mut proven_exemptions = 0;
    for (function, class) in gate_rows(generated) {
        match ceiling.get(&function) {
            None if is_proven_host_dependent_exemption(&function, class, generated) => {
                proven_exemptions += 1;
            }
            None => regressions.push(format!("new {class}: {function}")),
            Some(&"exempt") if class == "unreachable" => {
                regressions.push(format!("exempt became unreachable: {function}"));
            }
            Some(_) => {}
        }
    }
    let carriers = carrier_rows(committed);
    for carrier in carrier_rows(generated).difference(&carriers) {
        regressions.push(format!("new blocking carrier: {carrier}"));
    }
    let [exempt, unreachable, blocking] = summary_counts(committed);
    let [now_exempt, now_unreachable, now_blocking] = summary_counts(generated);
    if now_unreachable > unreachable {
        regressions.push(format!(
            "unreachable count {unreachable} -> {now_unreachable}"
        ));
    }
    if now_exempt + now_unreachable > exempt + unreachable + proven_exemptions {
        regressions.push(format!(
            "unreachable or exempt count {} -> {}",
            exempt + unreachable,
            now_exempt + now_unreachable
        ));
    }
    if now_blocking > blocking {
        regressions.push(format!(
            "blocking carrier count {blocking} -> {now_blocking}"
        ));
    }
    return regressions;
}

fn with_ceiling_additions(ceiling: String, additions: &str) -> String {
    if additions.is_empty() {
        return ceiling;
    }
    let added_exempt = additions
        .lines()
        .filter(|line| line.starts_with("exempt|"))
        .count();
    let added_unreachable = additions
        .lines()
        .filter(|line| line.starts_with("unreachable|"))
        .count();
    let added_carriers = additions
        .lines()
        .filter(|line| line.starts_with("carrier|"))
        .count();
    let [exempt, unreachable, blocking] = summary_counts(&ceiling);
    let mut out = String::with_capacity(ceiling.len() + additions.len());
    for line in ceiling.lines() {
        if line.starts_with("summary|") {
            out.push_str(&format!(
                "summary|policy-exempt|{}|unreachable|{}|blocking-carriers|{}",
                exempt + added_exempt,
                unreachable + added_unreachable,
                blocking + added_carriers
            ));
        } else {
            out.push_str(line);
        }
        out.push('\n');
    }
    out.push_str(additions);
    return out;
}

// GL-only has no native host, so it keeps the default host assumptions while adding the rows from
// the already committed GL scan. Selecting only missing `_gl_` wrappers and `Gl*` carriers avoids
// importing the SDL host's unrelated ceiling.
fn gl_scan_ceiling_additions(ceiling: &str) -> String {
    if !cfg!(all(feature = "gl", not(feature = "host-sdl"))) {
        return String::new();
    }
    let functions = gate_rows(ceiling);
    let carriers = carrier_rows(ceiling);
    return GL_SCAN_BASELINE
        .lines()
        .filter(|line| {
            if let Some(rest) = line
                .strip_prefix("unreachable|")
                .or_else(|| line.strip_prefix("exempt|"))
            {
                let function = rest.split('|').next().unwrap();
                return function.contains("_gl_") && !functions.contains_key(function);
            }
            if let Some((_, carrier)) = line
                .strip_prefix("carrier|")
                .and_then(|row| row.split_once('|'))
            {
                return carrier.contains("flight_sdk::Gl") && !carriers.contains(carrier);
            }
            false
        })
        .fold(String::new(), |mut additions, line| {
            additions.push_str(line);
            additions.push('\n');
            additions
        });
}

fn committed_ceiling() -> String {
    let mut ceiling = get_delta_ceiling();
    let gl_additions = gl_scan_ceiling_additions(&ceiling);
    ceiling = with_ceiling_additions(ceiling, &gl_additions);
    if let Some(additions) = HOST_BASELINE_ADDITIONS {
        ceiling = with_ceiling_additions(ceiling, additions);
    }
    return ceiling;
}

// The committed baseline less the rows the build's host delta removes, under its hosted summary.
fn get_delta_ceiling() -> String {
    let Some(delta) = HOST_BASELINE_DELTA else {
        return COMMITTED_BASELINE.to_string();
    };
    // A delta row the host no longer removes is an improvement the default baseline already
    // bounds, so an unused removal is not an error.
    let (summary, removals) = delta.split_once('\n').unwrap();
    let removals: BTreeSet<_> = removals.lines().collect();
    let mut ceiling = String::with_capacity(COMMITTED_BASELINE.len());
    for line in COMMITTED_BASELINE.lines() {
        let line = if line.starts_with("summary|") {
            summary
        } else if removals.contains(line) {
            continue;
        } else {
            line
        };
        ceiling.push_str(line);
        ceiling.push('\n');
    }
    return ceiling;
}

#[test]
fn generated_reachability_stays_within_the_committed_ceiling() {
    let regressions = baseline_regressions(&committed_ceiling(), generated_baseline());
    assert!(
        regressions.is_empty(),
        "FFI reachability regressed against the committed ceiling ({} findings):\n{}",
        regressions.len(),
        regressions
            .iter()
            .take(24)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
}

#[test]
fn scene3d_resolver_context_follows_the_loader_service_provenance() {
    let functions = function_rows();
    let image_state = &functions["flight_create_image_resolver_state"];
    let loader = &functions["flight_create_resource_loader_context"];
    let context = &functions["flight_create_scene3d_resource_resolver_context"];
    let failure_guard = &functions["flight_enable_scene3d_resource_failure_guards"];
    assert_eq!(
        (image_state.classification, image_state.blocker),
        ("reachable", "-")
    );
    assert_eq!(
        edge_rows("consume", "flight_create_scene3d_resource_resolver_context"),
        [
            "Box<flight_sdk::ImageResolverState>",
            "Box<flight_sdk::ResourceLoaderContext>",
        ]
        .into_iter()
        .collect()
    );
    let hosted = cfg!(feature = "host-sdl-services");
    if hosted {
        assert_eq!((loader.classification, loader.blocker), ("reachable", "-"));
        assert_eq!(
            (context.classification, context.blocker),
            ("reachable", "-")
        );
        assert!(!generated_baseline().contains(PROVEN_HOST_DEPENDENT_EXEMPTION));
    } else {
        assert_eq!(
            (loader.classification, loader.blocker),
            ("policy-exempt", "host_capability")
        );
        assert_eq!(
            (context.classification, context.blocker),
            ("policy-exempt", "host_capability")
        );
        assert!(generated_baseline().contains(PROVEN_HOST_DEPENDENT_EXEMPTION));
    }
    assert_eq!(
        edge_rows("consume", "flight_enable_scene3d_resource_failure_guards"),
        [
            "Box<flight_sdk::Ref<flight_sdk::LogState>>",
            "Box<flight_sdk::Ref<flight_sdk::Scene3DResourceResolver>>",
        ]
        .into_iter()
        .collect()
    );
    let guard_hosted = cfg!(feature = "host-image-wgpu") && hosted;
    if guard_hosted {
        assert_eq!(
            (failure_guard.classification, failure_guard.blocker),
            ("reachable", "-")
        );
        assert!(!generated_baseline().contains(PROVEN_SCENE3D_RESOURCE_FAILURE_GUARD_EXEMPTION));
    } else {
        assert_eq!(
            (failure_guard.classification, failure_guard.blocker),
            ("policy-exempt", "host_capability")
        );
        assert!(generated_baseline().contains(PROVEN_SCENE3D_RESOURCE_FAILURE_GUARD_EXEMPTION));
    }
}

#[test]
fn json_preferences_reach_the_sdl_service_capability() {
    let functions = function_rows();
    let hosted = cfg!(feature = "host-sdl-services");
    for name in JSON_PREFERENCES_FUNCTIONS {
        let row = &functions[*name];
        if hosted {
            assert_eq!(
                (row.classification, row.blocker),
                ("reachable", "-"),
                "{name}"
            );
        } else {
            assert_eq!(
                (row.classification, row.blocker),
                ("policy-exempt", "host_capability"),
                "{name}"
            );
        }
    }
}

#[test]
fn host_providers_guard_every_loan_only_borrow_before_reading_the_handle() {
    if !cfg!(any(
        feature = "host-headless",
        feature = "host-sdl",
        feature = "host-winit",
        feature = "caller-wgpu"
    )) {
        return;
    }
    let generated = crate::generated("ffi_generated.rs");
    let mut consumers = 0;
    for wrapper in generated.split("pub unsafe extern \"C\" fn ").skip(1) {
        let signature = wrapper.lines().next().unwrap();
        let Some((_, params)) = signature.split_once('(') else {
            continue;
        };
        let params = params.split(')').next().unwrap();
        for input in params.split(", ") {
            let Some((name, ty)) = input.split_once(": ") else {
                continue;
            };
            let body = wrapper.split("\n}").next().unwrap();
            let host_loan = ty.starts_with("*const flight_sdk::Host")
                && ty != "*const flight_sdk::HostCanvasCapability"
                && body.contains(&format!("ffi_is_registry_token_shaped({name}.addr())"));
            if !host_loan
                && !matches!(
                    ty,
                    "*const flight_sdk::WgpuDevice" | "*const flight_sdk::HostWgpuCapability"
                )
            {
                continue;
            }
            assert!(
                body.contains(&format!("ffi_is_registry_token_shaped({name}.addr())")),
                "{signature}"
            );
            assert!(!body.contains(&format!("&*{name} ")), "{signature}");
            assert!(body.contains("ffi_resolve_"), "{signature}");
            consumers += 1;
        }
    }
    assert!(consumers >= 6);
}

#[test]
fn wgpu_device_snapshots_are_read_only_and_reachable_with_a_device_provider() {
    let functions = function_rows();
    let hosted = cfg!(any(
        feature = "host-headless",
        feature = "host-sdl",
        feature = "host-winit",
        feature = "caller-wgpu"
    ));
    for record in ["wgpu_device_limits", "wgpu_device_downlevel_flags"] {
        let query = format!("flight_get_{record}");
        let setter = format!("flight_set_{record}_");
        assert!(!functions.keys().any(|name| name.starts_with(&setter)));
        assert_eq!(functions.contains_key(query.as_str()), hosted, "{record}");
        let readers = functions
            .iter()
            .filter(|(name, _)| name.starts_with(&query));
        let mut count = 0;
        for (name, row) in readers {
            assert_eq!(row.classification, "reachable", "{name}");
            count += 1;
        }
        assert_eq!(count > 1, hosted, "{record} readers");
    }
}

#[test]
fn native_window_hosts_lend_app_locale_and_path_capabilities() {
    let functions = function_rows();
    let hosted = cfg!(any(feature = "host-sdl", feature = "host-winit"));
    for name in [
        "flight_get_app_directory_path",
        "flight_get_app_executable_path",
        "flight_get_app_path",
        "flight_get_app_locale",
        "flight_get_app_preferred_system_languages",
        "flight_get_app_system_locale",
    ] {
        let row = &functions[name];
        if hosted {
            assert_eq!(
                (row.classification, row.blocker),
                ("reachable", "-"),
                "{name}"
            );
            assert!(
                !generated_baseline().contains(&format!("exempt|{name}|host_capability|")),
                "{name} remained in the host-capability residual"
            );
        } else {
            assert_eq!(
                (row.classification, row.blocker),
                ("policy-exempt", "host_capability"),
                "{name}"
            );
        }
    }
}

#[cfg(feature = "host-sdl")]
#[test]
fn sdl_window_host_lends_input_notification_capabilities() {
    let functions = function_rows();
    for name in [
        "flight_attach_window_drop_file",
        "flight_attach_window_focus",
        "flight_set_input_text_candidate_rectangle",
    ] {
        let row = &functions[name];
        assert_eq!(
            (row.classification, row.blocker),
            ("reachable", "-"),
            "{name}"
        );
        assert!(
            !generated_baseline().contains(&format!("exempt|{name}|host_capability|")),
            "{name} remained in the host-capability residual"
        );
    }
}

#[test]
fn candidate_rectangle_reachability_matches_the_selected_host() {
    let functions = function_rows();
    let row = &functions["flight_set_input_text_candidate_rectangle"];
    // SDL and winit each lend a text-input capability for their own source.
    if cfg!(any(feature = "host-sdl", feature = "host-winit")) {
        assert_eq!((row.classification, row.blocker), ("reachable", "-"));
        assert!(
            !generated_baseline()
                .contains("exempt|flight_set_input_text_candidate_rectangle|host_capability|",),
            "candidate rectangle setter remained in the host-capability residual",
        );
    } else {
        assert_eq!(
            (row.classification, row.blocker),
            ("policy-exempt", "host_capability"),
        );
        assert!(
            generated_baseline()
                .contains("exempt|flight_set_input_text_candidate_rectangle|host_capability|",)
        );
    }
}

#[test]
fn video_texture_operations_reach_a_native_video_host_capability() {
    let functions = function_rows();
    let hosted = cfg!(any(feature = "host-video-gl", feature = "host-video-wgpu"));
    for name in VIDEO_TEXTURE_FUNCTIONS {
        let row = &functions[*name];
        if hosted {
            assert_eq!(
                (row.classification, row.blocker),
                ("reachable", "-"),
                "{name}"
            );
        } else {
            assert_eq!(
                (row.classification, row.blocker),
                ("policy-exempt", "host_capability"),
                "{name}"
            );
            let baseline_row =
                format!("exempt|{name}|host_capability|*const flight_sdk::HostVideoCapability");
            assert!(
                generated_baseline()
                    .lines()
                    .any(|line| line == baseline_row)
            );
        }
    }
}

#[test]
fn socket_endpoints_follow_the_supplied_host_capabilities() {
    let functions = function_rows();
    let hosted = cfg!(feature = "host-net");
    let expected = if hosted {
        ("reachable", "-")
    } else {
        ("policy-exempt", "host_capability")
    };
    for &(name, capability, endpoint) in SOCKET_ENDPOINT_FACTORIES {
        let row = &functions[name];
        assert_eq!((row.classification, row.blocker), expected, "{name}");
        let input = if hosted {
            format!("Box<flight_sdk::{capability}>")
        } else {
            format!("*const flight_sdk::{capability}")
        };
        assert!(
            edge_rows("consume", name).contains(input.as_str()),
            "{name}"
        );
        let output = format!("Box<flight_sdk::{endpoint}>");
        assert!(
            edge_rows("produce", name).contains(output.as_str()),
            "{name}"
        );
    }
    for &(name, endpoint) in SOCKET_ENDPOINT_OPERATIONS {
        let row = &functions[name];
        assert_eq!((row.classification, row.blocker), expected, "{name}");
        let carrier = format!("Box<flight_sdk::{endpoint}>");
        assert!(
            edge_rows("consume", name).contains(carrier.as_str()),
            "{name}"
        );
    }
}

#[test]
fn socket_signals_lend_read_only_payloads() {
    let functions = function_rows();
    for (stem, payload, reader, writers) in [
        (
            "tcp_socket_accepted",
            "TcpSocketAccepted",
            "flight_get_tcp_socket_accepted_host",
            [
                "flight_set_tcp_socket_accepted_host",
                "flight_set_tcp_socket_accepted_port",
            ],
        ),
        (
            "udp_datagram",
            "UdpDatagram",
            "flight_get_udp_datagram_host",
            [
                "flight_set_udp_datagram_host",
                "flight_set_udp_datagram_port",
            ],
        ),
    ] {
        let connect = format!("flight_connect_{stem}_signal");
        let borrow = format!("*const flight_sdk::{payload}");
        assert!(edge_rows("produce", &connect).contains(borrow.as_str()));
        assert!(edge_rows("consume", reader).contains(borrow.as_str()));
        for writer in writers {
            assert!(!functions.contains_key(writer), "{writer}");
        }
    }
}

#[test]
fn unsupplied_sdl_service_outcomes_stop_at_the_exact_host_boundary() {
    let functions = function_rows();
    for name in UNSUPPLIED_SDL_SERVICE_OUTCOME_FUNCTIONS {
        let row = &functions[*name];
        assert_eq!(
            (row.classification, row.blocker),
            ("policy-exempt", "host_capability"),
            "{name}"
        );
        assert!(
            generated_baseline()
                .lines()
                .any(|row| row == format!("exempt|{name}|host_capability|transitive")),
            "{name}"
        );
    }
}

// Every function reachable in the default build stays emitted and reachable in every build:
// the floor lists them by name, and host features only add carriers. A function that leaves the
// floor is a lost symbol or handle unless the floor is edited to justify it; functions that
// become reachable pass without touching it.
#[test]
fn reachable_floor_functions_stay_reachable() {
    let lost = floor_losses(REACHABLE_FLOOR, &function_rows());
    assert!(
        lost.is_empty(),
        "{} floor functions are no longer reachable:\n{}",
        lost.len(),
        lost.iter().take(24).cloned().collect::<Vec<_>>().join("\n")
    );
}

#[test]
fn floor_rejects_lost_functions_and_accepts_gained_ones() {
    let row = |classification, blocker| FunctionRow {
        kind: "accessor",
        classification,
        blocker,
    };
    let floor = "# fixture\nflight_kept\nflight_lost\nflight_blocked\n";
    let mut functions = BTreeMap::from([
        ("flight_kept", row("reachable", "-")),
        ("flight_lost", row("reachable", "-")),
        ("flight_blocked", row("reachable", "-")),
        ("flight_gained", row("reachable", "-")),
    ]);
    assert!(floor_losses(floor, &functions).is_empty());

    functions.remove("flight_lost");
    functions.insert(
        "flight_blocked",
        row("unreachable", "*const RemovedCarrier"),
    );
    assert_eq!(
        floor_losses(floor, &functions),
        [
            "flight_lost: no longer emitted",
            "flight_blocked: unreachable (*const RemovedCarrier)",
        ]
    );
}

fn floor_losses(floor: &str, functions: &BTreeMap<&str, FunctionRow<'_>>) -> Vec<String> {
    floor
        .lines()
        .filter(|name| !name.is_empty() && !name.starts_with('#'))
        .filter(|name| {
            functions
                .get(name)
                .is_none_or(|row| row.classification != "reachable")
        })
        .map(|name| match functions.get(name) {
            None => format!("{name}: no longer emitted"),
            Some(row) => format!("{name}: {} ({})", row.classification, row.blocker),
        })
        .collect()
}

#[test]
fn gate_rejects_regressions_and_accepts_improvements() {
    let generated = generated_baseline();
    let ceiling = committed_ceiling();
    if cfg!(all(feature = "gl", not(feature = "host-sdl"))) {
        assert!(ceiling.contains("unreachable|flight_clear_gl_texture_descriptor_anisotropy|"));
        assert!(ceiling.contains("carrier|1|Box<flight_sdk::GlEffectRunner>"));
        assert!(!ceiling.contains("|flight_attach_window_render_context|"));
    }
    let summary = generated
        .lines()
        .find(|line| line.starts_with("summary|"))
        .unwrap();
    let [exempt, unreachable, blocking] = summary_counts(generated);
    let first_unreachable = generated
        .lines()
        .find(|line| line.starts_with("unreachable|"))
        .expect("unreachable baseline row");
    let first_exempt = generated
        .lines()
        .find(|line| line.starts_with("exempt|"))
        .expect("exempt baseline row");

    // An improvement: one function leaves the unreachable rows and the counts fall with it.
    let improved = generated
        .lines()
        .filter(|line| *line != first_unreachable)
        .map(|line| {
            if line == summary {
                format!(
                    "summary|policy-exempt|{exempt}|unreachable|{}|blocking-carriers|{blocking}",
                    unreachable - 1
                )
            } else {
                line.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    assert!(baseline_regressions(&ceiling, &improved).is_empty());

    // A new unreachable function the ceiling does not list.
    let added = format!("{generated}unreachable|flight_regressed_fixture|*const RemovedCarrier\n");
    assert_eq!(
        baseline_regressions(generated, &added),
        ["new unreachable: flight_regressed_fixture"]
    );

    // An exempt function falling back to unreachable, with the count rising.
    let exempt_name = first_exempt.split('|').nth(1).unwrap();
    let worse = generated
        .lines()
        .map(|line| {
            if line == first_exempt {
                format!("unreachable|{exempt_name}|*const RemovedCarrier")
            } else if line == summary {
                format!(
                    "summary|policy-exempt|{}|unreachable|{}|blocking-carriers|{blocking}",
                    exempt - 1,
                    unreachable + 1
                )
            } else {
                line.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    assert_eq!(
        baseline_regressions(generated, &worse),
        [
            format!("exempt became unreachable: {exempt_name}"),
            format!("unreachable count {unreachable} -> {}", unreachable + 1),
        ]
    );

    // A new blocking carrier.
    let carried = format!("{generated}carrier|1|*const RemovedCarrier\n");
    assert_eq!(
        baseline_regressions(generated, &carried),
        ["new blocking carrier: *const RemovedCarrier"]
    );
}

#[test]
fn proof_backed_exemption_accepts_only_exact_scene3d_rows() {
    let ceiling = "summary|policy-exempt|0|unreachable|0|blocking-carriers|0\n";
    for (function, row) in [
        (
            "flight_create_scene3d_resource_resolver_context",
            PROVEN_HOST_DEPENDENT_EXEMPTION,
        ),
        (
            "flight_enable_scene3d_resource_failure_guards",
            PROVEN_SCENE3D_RESOURCE_FAILURE_GUARD_EXEMPTION,
        ),
    ] {
        let exact = format!("summary|policy-exempt|1|unreachable|0|blocking-carriers|0\n{row}\n");
        assert!(baseline_regressions(ceiling, &exact).is_empty());

        let wrong_blocker = exact.replace("|transitive", "|*const RemovedCarrier");
        assert_eq!(
            baseline_regressions(ceiling, &wrong_blocker),
            [
                format!("new exempt: {function}"),
                "unreachable or exempt count 0 -> 1".to_string(),
            ]
        );
        let unrelated = exact.replace(function, "flight_unrelated_fixture");
        assert_eq!(
            baseline_regressions(ceiling, &unrelated),
            [
                "new exempt: flight_unrelated_fixture".to_string(),
                "unreachable or exempt count 0 -> 1".to_string(),
            ]
        );
    }

    for function in UNSUPPLIED_SDL_SERVICE_OUTCOME_FUNCTIONS {
        let exact = format!(
            "summary|policy-exempt|1|unreachable|0|blocking-carriers|0\nexempt|{function}|host_capability|transitive\n"
        );
        assert!(
            baseline_regressions(ceiling, &exact).is_empty(),
            "{function}"
        );
        let wrong_blocker = exact.replace("|transitive", "|*const RemovedCarrier");
        assert_eq!(
            baseline_regressions(ceiling, &wrong_blocker),
            [
                format!("new exempt: {function}"),
                "unreachable or exempt count 0 -> 1".to_string(),
            ],
            "{function}"
        );
    }
    if cfg!(feature = "gl") {
        for (function, row) in PROVEN_GL_SURFACE_EXEMPTIONS {
            let exact =
                format!("summary|policy-exempt|1|unreachable|0|blocking-carriers|0\n{row}\n");
            assert!(
                baseline_regressions(ceiling, &exact).is_empty(),
                "{function}"
            );
            let wrong_blocker = exact.replace("*const flight_sdk::", "*const flight_sdk::Removed");
            assert_eq!(
                baseline_regressions(ceiling, &wrong_blocker),
                [
                    format!("new exempt: {function}"),
                    "unreachable or exempt count 0 -> 1".to_string(),
                ],
                "{function}"
            );
        }
    }
}

#[derive(Debug)]
struct FunctionRow<'a> {
    kind: &'a str,
    classification: &'a str,
    blocker: &'a str,
}

fn function_rows() -> BTreeMap<&'static str, FunctionRow<'static>> {
    generated_graph()
        .lines()
        .filter_map(|line| {
            let mut fields = line.split('|');
            if fields.next()? != "function" {
                return None;
            }
            let name = fields.next()?;
            let kind = fields.next()?;
            let classification = fields.next()?;
            let blocker = fields.next()?;
            assert!(fields.next().is_none(), "malformed function row: {line}");
            Some((
                name,
                FunctionRow {
                    kind,
                    classification,
                    blocker,
                },
            ))
        })
        .collect()
}

fn edge_rows(edge: &str, function: &str) -> BTreeSet<&'static str> {
    generated_graph()
        .lines()
        .filter_map(|line| {
            let mut fields = line.split('|');
            (fields.next()? == edge && fields.next()? == function).then(|| fields.next().unwrap())
        })
        .collect()
}

fn assert_wgpu_carrier_reaches_host_boundary(
    functions: &BTreeMap<&str, FunctionRow<'_>>,
    function: &str,
) {
    let row = &functions[function];
    match (row.classification, row.blocker) {
        ("reachable", "-") => {
            assert!(
                !generated_baseline().contains(&format!("unreachable|{function}|")),
                "{function} remained unreachable after its carrier was produced"
            );
        }
        ("policy-exempt", "provisional_wgpu_host") => {
            let expected = format!("exempt|{function}|provisional_wgpu_host|transitive");
            assert!(
                generated_baseline().lines().any(|line| line == expected),
                "{function} did not stop at the documented WGPU host boundary"
            );
        }
        actual => panic!("WGPU carrier producer left {function} in unexpected state {actual:?}"),
    }
}

#[test]
fn wgpu_blend_registry_reaches_the_native_host_and_projects_blend_components() {
    let functions = function_rows();
    for &function in WGPU_BLEND_FUNCTIONS {
        assert_wgpu_carrier_reaches_host_boundary(&functions, function);
        if cfg!(any(feature = "host-headless", feature = "host-winit")) {
            assert_eq!(
                functions[function].classification, "reachable",
                "{function}"
            );
        }
    }

    for function in [
        "flight_create_wgpu_blend_component_realization",
        "flight_get_wgpu_blend_component_realization_dst_factor",
        "flight_get_wgpu_blend_component_realization_operation",
        "flight_get_wgpu_blend_component_realization_src_factor",
        "flight_set_wgpu_blend_component_realization_dst_factor",
        "flight_set_wgpu_blend_component_realization_operation",
        "flight_set_wgpu_blend_component_realization_src_factor",
    ] {
        assert_eq!(
            functions[function].classification, "reachable",
            "{function}"
        );
    }
}

#[test]
fn wgpu_custom_effect_registration_reaches_the_native_host() {
    let functions = function_rows();
    let glsl = WGPU_GLSL_EFFECT_HOST_FUNCTIONS
        .iter()
        .copied()
        .filter(|function| functions.contains_key(function));
    for function in WGPU_CUSTOM_EFFECT_HOST_FUNCTIONS
        .iter()
        .copied()
        .chain(glsl)
    {
        assert_wgpu_carrier_reaches_host_boundary(&functions, function);
        if cfg!(any(feature = "host-headless", feature = "host-winit")) {
            assert_eq!(
                functions[function].classification, "reachable",
                "{function}"
            );
        }
    }
}

#[test]
fn flow_state_producer_unlocks_its_fields_and_stack_transitions() {
    let functions = function_rows();
    assert_eq!(
        edge_rows("produce", "flight_create_empty_flow_state_ref"),
        ["Box<flight_sdk::Ref<flight_sdk::FlowState>>"]
            .into_iter()
            .collect()
    );
    let mut unlocked = vec![
        "flight_create_empty_flow_state_ref",
        "flight_free_flow_state_ref",
        "flight_push_flow_state",
        "flight_replace_flow_state",
    ];
    let fields: Vec<String> = ["name", "render_below", "update_below"]
        .iter()
        .flat_map(|field| {
            ["clear", "get", "has", "set"].map(|verb| format!("flight_{verb}_flow_state_{field}"))
        })
        .collect();
    unlocked.extend(fields.iter().map(String::as_str));
    for function in unlocked {
        assert_eq!(
            (
                functions[function].classification,
                functions[function].blocker
            ),
            ("reachable", "-"),
            "{function}"
        );
    }
}

// A LayoutTree is built from copied LayoutNodes; taking ContainerStyle and ItemStyle by pointer
// gives C their generated variant constructors.
#[test]
fn layout_tree_producers_unlock_resolution_and_explanation() {
    let functions = function_rows();
    assert_eq!(
        edge_rows("produce", "flight_create_layout_tree"),
        ["Box<flight_sdk::LayoutTree>"].into_iter().collect()
    );
    assert_eq!(
        edge_rows("produce", "flight_create_layout_node"),
        ["Box<flight_sdk::LayoutNode>"].into_iter().collect()
    );
    for function in [
        "flight_add_layout_tree_node",
        "flight_create_container_style_from_flex",
        "flight_create_container_style_from_grid",
        "flight_create_item_style_from_anchor",
        "flight_create_item_style_from_flex",
        "flight_create_item_style_from_grid",
        "flight_create_layout_node",
        "flight_create_layout_tree",
        "flight_explain_layout_resolution",
        "flight_free_layout_node",
        "flight_free_layout_tree",
        "flight_get_layout_node_kind",
        "flight_get_layout_node_parent_index",
        "flight_resolve_layout_tree",
    ] {
        let row = &functions[function];
        assert_eq!(
            (row.classification, row.blocker),
            ("reachable", "-"),
            "{function}"
        );
    }
    // explain_layout_resolution returns a nullable Option, but its generated ABI proves the
    // non-null result is a fresh owned box released by flight_free_layout_resolution_explanation,
    // so it produces the explanation and unlocks its accessors.
    assert_eq!(
        edge_rows("produce", "flight_explain_layout_resolution"),
        ["Box<flight_sdk::LayoutResolutionExplanation>"]
            .into_iter()
            .collect()
    );
    for function in [
        "flight_free_layout_resolution_explanation",
        "flight_get_layout_resolution_explanation_actual_length",
        "flight_get_layout_resolution_explanation_node_index",
        "flight_get_layout_resolution_explanation_required_length",
        "flight_get_layout_resolution_explanation_resolver_kind",
        "flight_get_layout_resolution_explanation_kind",
        "flight_set_layout_resolution_explanation_kind",
        "flight_get_flex_layout_container_style_align",
        "flight_has_flex_layout_container_style_align",
        "flight_set_flex_layout_container_style_align",
    ] {
        assert_eq!(
            functions[function].classification, "reachable",
            "{function}"
        );
    }
    // `repr(u8)` field enums are read by value, never by reinterpreting `u32` storage, and written
    // only through the validated discriminant conversion.
    let wrappers = crate::generated("ffi_generated.rs");
    let getter = wrappers
        .split_once("fn flight_get_layout_resolution_explanation_kind(")
        .unwrap()
        .1
        .split("#[unsafe(no_mangle)]")
        .next()
        .unwrap();
    assert!(getter.contains("value.kind as u32"), "{getter}");
    assert!(!getter.contains("cast::<u32>()"), "{getter}");
    let setter = wrappers
        .split_once("fn flight_set_flex_layout_container_style_align(")
        .unwrap()
        .1
        .split("#[unsafe(no_mangle)]")
        .next()
        .unwrap();
    assert!(
        setter.contains("ffi_enum_from_u32!(present, [flight_sdk::FlexLayoutAlign::Center"),
        "{setter}"
    );
}

#[test]
fn particle_collider_producers_and_lists_unlock_collision_resolution() {
    let functions = function_rows();
    for variant in ["circle", "plane", "rectangle", "sphere"] {
        let producer = format!("flight_create_particle_collider_from_{variant}_collider");
        assert_eq!(
            edge_rows("produce", &producer),
            ["Box<flight_sdk::ParticleCollider>"].into_iter().collect(),
            "{producer}"
        );
    }
    for function in [
        "flight_apply_particle_collisions",
        "flight_apply_particle_object_collisions",
        "flight_free_particle_collider",
        "flight_vec_particle_collider_create",
        "flight_vec_particle_collider_free",
        "flight_vec_particle_collider_get",
        "flight_vec_particle_collider_len",
        "flight_vec_particle_collider_push",
    ] {
        let row = &functions[function];
        assert_eq!(
            (row.classification, row.blocker),
            ("reachable", "-"),
            "{function}"
        );
    }
}

// Only the all-scalar force variants have producers; AttractorForce and VortexForce carry an
// optional falloff and radius and stay unlowered.
#[test]
fn particle_force_producers_and_lists_unlock_force_application() {
    let functions = function_rows();
    for variant in ["drag", "turbulence", "wind"] {
        let producer = format!("flight_create_particle_force_from_{variant}_force");
        assert_eq!(
            edge_rows("produce", &producer),
            ["Box<flight_sdk::ParticleForce>"].into_iter().collect(),
            "{producer}"
        );
    }
    for absent in [
        "flight_create_particle_force_from_attractor_force",
        "flight_create_particle_force_from_vortex_force",
    ] {
        assert!(!functions.contains_key(absent), "{absent}");
    }
    for function in [
        "flight_apply_particle_forces",
        "flight_apply_particle_object_forces",
        "flight_free_particle_force",
        "flight_vec_particle_force_create",
        "flight_vec_particle_force_free",
        "flight_vec_particle_force_get",
        "flight_vec_particle_force_len",
        "flight_vec_particle_force_push",
    ] {
        let row = &functions[function];
        assert_eq!(
            (row.classification, row.blocker),
            ("reachable", "-"),
            "{function}"
        );
    }
}

#[test]
fn particle_object_producer_and_pool_unlock_objects_and_their_simulation() {
    let functions = function_rows();
    assert_eq!(
        edge_rows("produce", "flight_create_particle_object"),
        ["Box<flight_sdk::ParticleObject>"].into_iter().collect()
    );
    assert_eq!(
        edge_rows("produce", "flight_vec_particle_object_create"),
        ["Box<FfiVecHandle<flight_sdk::ParticleObject>>"]
            .into_iter()
            .collect()
    );
    let mut unlocked: Vec<String> = [
        "flight_create_particle_object",
        "flight_free_particle_object",
        "flight_is_particle_objects_complete",
        "flight_step_particle_objects",
        "flight_update_particle_objects",
        "flight_vec_particle_object_create",
        "flight_vec_particle_object_free",
        "flight_vec_particle_object_get",
        "flight_vec_particle_object_len",
        "flight_vec_particle_object_push",
    ]
    .map(String::from)
    .to_vec();
    for field in [
        "alpha",
        "blend_mode",
        "color_scale_bias",
        "rotation",
        "scale_x",
        "scale_y",
        "visible",
        "x",
        "y",
    ] {
        unlocked.push(format!("flight_get_particle_object_{field}"));
        unlocked.push(format!("flight_set_particle_object_{field}"));
    }
    for field in ["blend_mode", "color_scale_bias"] {
        unlocked.push(format!("flight_clear_particle_object_{field}"));
        unlocked.push(format!("flight_has_particle_object_{field}"));
    }
    for function in &unlocked {
        let row = &functions[function.as_str()];
        assert_eq!(
            (row.classification, row.blocker),
            ("reachable", "-"),
            "{function}"
        );
    }
}

#[test]
fn input_signals_owner_unlocks_all_field_getters_and_retainers() {
    let functions = function_rows();
    for function in ["flight_create_input_signals", "flight_free_input_signals"] {
        assert_eq!(functions[function].kind, "support");
        assert_eq!(functions[function].classification, "reachable");
        assert_eq!(functions[function].blocker, "-");
    }
    assert_eq!(
        edge_rows("produce", "flight_create_input_signals"),
        ["Box<flight_sdk::InputSignals>"].into_iter().collect()
    );
    assert_eq!(
        edge_rows("consume", "flight_free_input_signals"),
        ["Box<flight_sdk::InputSignals>"].into_iter().collect()
    );

    for field in [
        "on_gamepad_axis_move",
        "on_gamepad_button_down",
        "on_gamepad_button_up",
        "on_gamepad_connect",
        "on_gamepad_disconnect",
        "on_key_down",
        "on_key_up",
        "on_pointer_cancel",
        "on_pointer_down",
        "on_pointer_move",
        "on_pointer_move_relative",
        "on_pointer_up",
        "on_text_edit",
        "on_text_input",
        "on_wheel",
    ] {
        for prefix in ["flight_get_input_signals_", "flight_retain_input_signals_"] {
            let function = format!("{prefix}{field}");
            let row = functions
                .get(function.as_str())
                .unwrap_or_else(|| panic!("missing InputSignals support function {function}"));
            assert_eq!(row.kind, "support", "wrong kind for {function}");
            assert_eq!(
                row.classification, "reachable",
                "InputSignals owner did not unlock {function}"
            );
            assert_eq!(row.blocker, "-", "unexpected blocker for {function}");
        }
    }
}

#[test]
fn midi_resource_outcomes_and_metadata_carriers_reach_every_port_form() {
    let functions = function_rows();
    for (function, carrier) in [
        (
            "flight_create_midi_access",
            "Box<flight_sdk::Ref<flight_sdk::MidiAccess>>",
        ),
        (
            "flight_create_midi_input_port",
            "Box<flight_sdk::Ref<flight_sdk::MidiInputPort>>",
        ),
        (
            "flight_create_midi_output_port",
            "Box<flight_sdk::Ref<flight_sdk::MidiOutputPort>>",
        ),
        (
            "flight_create_midi_port_from_input",
            "Box<flight_sdk::MidiPort>",
        ),
        (
            "flight_create_midi_port_from_output",
            "Box<flight_sdk::MidiPort>",
        ),
    ] {
        assert_eq!(functions[function].classification, "reachable");
        assert_eq!(functions[function].blocker, "-");
        assert_eq!(
            edge_rows("produce", function),
            [carrier].into_iter().collect(),
            "{function} must seed its exact owned carrier"
        );
    }

    for function in [
        "flight_get_midi_access_input_ports",
        "flight_get_midi_access_output_ports",
        "flight_get_midi_access_input_ports_result_get",
        "flight_get_midi_access_output_ports_result_get",
        "flight_get_midi_input_port_id",
        "flight_get_midi_output_port_id",
        "flight_attach_midi_input_message_subscription",
        "flight_send_midi_message",
        "flight_close_midi_port",
        "flight_get_midi_port_connection",
        "flight_emit_midi_port_signal",
        "flight_free_midi_input_port_ref",
        "flight_free_midi_output_port_ref",
        "flight_free_midi_port",
    ] {
        assert_eq!(
            functions[function].classification, "reachable",
            "MIDI carrier did not unlock {function}"
        );
        assert_eq!(functions[function].blocker, "-");
    }

    let request_access = &functions["flight_get_midi_access_request_outcome_access"];
    assert_eq!(request_access.classification, "policy-exempt");
    assert_eq!(request_access.blocker, "host_capability");
    assert!(
        edge_rows("produce", "flight_get_midi_access_request_outcome_access").is_empty(),
        "a nullable accepted outcome is not a guaranteed carrier root"
    );
    for function in [
        "flight_get_midi_access_input_ports_result_get",
        "flight_get_midi_access_output_ports_result_get",
    ] {
        assert!(
            edge_rows("produce", function).is_empty(),
            "a nullable port-list element is not a guaranteed carrier root"
        );
    }
}

#[test]
fn text_measure_callback_value_reaches_the_real_layout_consumer() {
    let functions = function_rows();
    assert_eq!(
        edge_rows("produce", "flight_create_text_measure_function"),
        ["Box<flight_sdk::TextMeasureFunction>"]
            .into_iter()
            .collect()
    );
    for function in [
        "flight_create_text_measure_function",
        "flight_build_rich_text_layout_params",
        "flight_free_text_measure_function",
    ] {
        assert_eq!(
            functions[function].classification, "reachable",
            "TextMeasureFunction root did not unlock {function}"
        );
        assert_eq!(functions[function].blocker, "-");
    }
    assert_eq!(
        edge_rows("consume", "flight_build_rich_text_layout_params"),
        ["Box<FlightNode>", "Box<flight_sdk::TextMeasureFunction>",]
            .into_iter()
            .collect()
    );
}

#[test]
fn tree_view_item_nullable_child_seeds_the_shared_item_carrier() {
    let functions = function_rows();
    assert_eq!(
        edge_rows("optional", "flight_create_tree_view_controller_item"),
        ["Box<flight_sdk::Ref<flight_sdk::TreeViewControllerItem>>"]
            .into_iter()
            .collect()
    );
    assert_eq!(
        edge_rows("consume", "flight_create_tree_view_controller_item"),
        ["Box<FlightNode>"].into_iter().collect()
    );
    assert_eq!(
        edge_rows("produce", "flight_create_tree_view_controller_item"),
        ["Box<flight_sdk::Ref<flight_sdk::TreeViewControllerItem>>"]
            .into_iter()
            .collect()
    );
    for function in [
        "flight_append_tree_view_controller_options_item",
        "flight_clear_tree_view_controller_item_expanded",
        "flight_create_tree_view_controller_item",
        "flight_emit_tree_view_controller_item_signal",
        "flight_free_tree_view_controller_item_ref",
        "flight_get_tree_view_controller_item_expanded",
        "flight_has_tree_view_controller_item_expanded",
        "flight_is_tree_view_controller_item_expanded",
        "flight_set_tree_view_controller_item_expanded",
        "flight_toggle_tree_view_controller_item",
    ] {
        assert_eq!(
            functions[function].classification, "reachable",
            "TreeView item root did not unlock {function}"
        );
        assert_eq!(functions[function].blocker, "-");
    }
}

#[test]
fn carrier_graph_preserves_thin_fat_raw_and_policy_distinctions() {
    let functions = function_rows();
    assert!(
        functions.len() > 7_000,
        "every emitted C function is classified"
    );

    assert_eq!(
        edge_rows("produce", "flight_create_sprite"),
        ["Box<FlightNode>"].into_iter().collect()
    );
    assert_eq!(
        edge_rows("consume", "flight_add_node_child"),
        ["Box<FlightNode>"].into_iter().collect()
    );
    assert_eq!(
        edge_rows("produce", "flight_add_node_child"),
        ["Box<FlightNode>"].into_iter().collect()
    );
    assert_eq!(
        functions["flight_add_node_child"].classification,
        "reachable"
    );
    assert_eq!(functions["flight_add_node_child"].blocker, "-");
    assert_eq!(
        edge_rows("consume", "flight_add_node_children"),
        ["Box<FlightNode>", "Box<FlightNodeArray>"]
            .into_iter()
            .collect(),
        "a node slice consumes only the shared node and node-array carriers"
    );
    // The slice is an `Option`, so its carrier is optional coverage rather than a blocker.
    assert_eq!(
        edge_rows("optional", "flight_resolve_color_adjustments_color_matrix"),
        ["Box<flight_sdk::Ref<dyn flight_sdk::Adjustment>>"]
            .into_iter()
            .collect(),
        "a c_void handle slice retains the exact dynamic trait carrier"
    );

    let node2d_accessors: Vec<_> = functions
        .iter()
        .filter(|(name, _)| {
            (name.starts_with("flight_get_node2d_")
                || name.starts_with("flight_set_node2d_")
                || **name == "flight_has_node2d_blend_mode")
                && **name != "flight_get_node2d_overlap_rectangle"
        })
        .collect();
    assert!(node2d_accessors.len() >= 31, "node2d accessors were lost");
    // The material setters wait on a Material producer; once one lands they join the rest.
    assert!(node2d_accessors.iter().all(|(name, row)| {
        if matches!(
            **name,
            "flight_set_node2d_material" | "flight_set_node2d_material_data"
        ) && row.classification == "unreachable"
        {
            row.kind == "surface"
                && row
                    .blocker
                    .starts_with("Box<flight_sdk::Ref<dyn flight_sdk::Material")
        } else {
            row.kind == "surface" && row.classification == "reachable" && row.blocker == "-"
        }
    }));

    // Item C: the per-payload connect wrappers produce an owned SignalConnection, so its
    // operations left the unreachable census.
    let node3d_accessors: Vec<_> = functions
        .iter()
        .filter(|(name, _)| {
            name.starts_with("flight_get_node3d_") || name.starts_with("flight_set_node3d_")
        })
        .collect();
    // Root-census discovery adds the SDK's get_node3d_signals, get_node3d_world_alpha,
    // get_node3d_world_bounds and set_node3d_look_at beside the 25 field accessors, and the
    // NODE3D_KIND constant projects to flight_get_node3d_kind.
    assert!(
        node3d_accessors.len() >= 30,
        "the canonical invalidating alpha setter and raw alpha field setter are distinct surfaces"
    );
    // The default appearance-state support constructor makes world-alpha evaluation a real
    // caller-owned operation, so every Node3D accessor is reachable.
    assert!(node3d_accessors.iter().all(|(_, row)| {
        row.kind == "surface" && row.classification == "reachable" && row.blocker == "-"
    }));

    assert_eq!(
        edge_rows("consume", "flight_get_clock_elapsed"),
        ["Box<flight_sdk::Ref<flight_sdk::Clock>>"]
            .into_iter()
            .collect()
    );
    assert_eq!(
        functions["flight_get_clock_elapsed"].classification,
        "reachable"
    );

    for function in [
        "flight_disconnect_signal_connection",
        "flight_pause_signal_connection",
        "flight_resume_signal_connection",
    ] {
        assert_eq!(functions[function].classification, "reachable");
        assert_eq!(functions[function].blocker, "-");
    }
    assert!(
        edge_rows("produce", "flight_connect_unit_signal")
            .contains("Box<flight_sdk::SignalConnection>")
    );

    // A nullable parameter never blocks: `set_interaction_connect_guard(NULL)` clears the guard,
    // so the call is reachable while the guard carrier is reported as optional coverage.
    assert_eq!(
        functions["flight_set_interaction_connect_guard"].classification,
        "reachable"
    );
    assert!(generated_graph().lines().any(|line| line
        == "optional|flight_set_interaction_connect_guard|*const flight_sdk::InteractionConnectGuard"));

    assert!(generated_baseline().contains(
        "policy|host_capability|feature-gated native host crates supply borrowed Host*Capability carriers"
    ));
}

#[test]
fn bitmap_view_produces_the_texture_source_handle_that_texture_assignment_requires() {
    let functions = function_rows();
    assert_eq!(
        edge_rows("consume", "flight_bitmap_as_texture_source"),
        ["Box<flight_sdk::Ref<flight_sdk::Bitmap>>"]
            .into_iter()
            .collect()
    );
    assert_eq!(
        edge_rows("produce", "flight_bitmap_as_texture_source"),
        ["Box<flight_sdk::TextureSourceRef>"].into_iter().collect()
    );
    for function in [
        "flight_bitmap_as_texture_source",
        "flight_set_texture_source__texture",
        "flight_free_texture_source_ref",
    ] {
        assert_eq!(functions[function].classification, "reachable");
        assert_eq!(functions[function].blocker, "-");
    }
    assert_eq!(
        edge_rows("consume", "flight_set_texture_source__texture"),
        [
            "Box<flight_sdk::Ref<flight_sdk::Texture>>",
            "Box<flight_sdk::TextureSourceRef>",
        ]
        .into_iter()
        .collect()
    );
    for function in [
        "flight_bitmap_as_texture_source",
        "flight_set_texture_source__texture",
        "flight_free_texture_source_ref",
    ] {
        assert!(
            !generated_baseline().contains(&format!("unreachable|{function}|")),
            "{function} remained unreachable"
        );
    }
}

#[test]
fn modifier_upcasts_reach_the_open_family_stack_consumers() {
    let functions = function_rows();
    assert_eq!(
        edge_rows("produce", "flight_create_animated_normal_modifier"),
        ["Box<flight_sdk::Ref<flight_sdk::AnimatedNormalModifier>>"]
            .into_iter()
            .collect()
    );
    assert_eq!(
        edge_rows("consume", "flight_upcast_animated_normal_modifier"),
        ["Box<flight_sdk::Ref<flight_sdk::AnimatedNormalModifier>>"]
            .into_iter()
            .collect()
    );
    assert_eq!(
        edge_rows("produce", "flight_upcast_animated_normal_modifier"),
        ["Box<flight_sdk::ModifierRef>"].into_iter().collect()
    );
    for function in [
        "flight_get_modifier_define_key",
        "flight_get_unregistered_modifier_kinds",
        "flight_is_modifier_stack_valid",
        "flight_order_modifier_stack",
    ] {
        assert_eq!(
            functions[function].classification, "reachable",
            "ModifierRef producer did not unlock {function}"
        );
        assert_eq!(functions[function].blocker, "-");
        assert!(
            !generated_baseline().contains(&format!("unreachable|{function}|")),
            "{function} remained in the residual reachability baseline"
        );
    }
}

#[test]
fn effect_output_and_input_carriers_reach_render_consumers() {
    let functions = function_rows();
    for (producer, carrier) in [
        (
            "flight_create_effect_capture_geometry",
            "Box<flight_sdk::EffectCaptureGeometry>",
        ),
        (
            "flight_create_effect_defaults",
            "Box<flight_sdk::EffectDefaults>",
        ),
        (
            "flight_create_effect_input_list",
            "Box<Vec<flight_sdk::EffectInput>>",
        ),
        (
            "flight_create_effect_padding_explanation",
            "Box<flight_sdk::EffectPaddingExplanation>",
        ),
    ] {
        assert_eq!(
            edge_rows("produce", producer),
            [carrier].into_iter().collect(),
            "{producer} did not produce {carrier}"
        );
    }
    assert_eq!(
        edge_rows("consume", "flight_get_effect_input_list_data"),
        ["Box<Vec<flight_sdk::EffectInput>>"].into_iter().collect()
    );
    assert_eq!(
        edge_rows("produce", "flight_get_effect_input_list_data"),
        ["*const flight_sdk::EffectInput"].into_iter().collect()
    );
    #[cfg(feature = "host-sdl")]
    for function in [
        "flight_compute_gl_effect_capture_geometry",
        "flight_explain_gl_effect_padding",
    ] {
        assert_eq!(
            (
                functions[function].classification,
                functions[function].blocker
            ),
            ("reachable", "-"),
            "effect carrier producer did not unlock {function}"
        );
        assert!(
            !generated_baseline().contains(&format!("unreachable|{function}|")),
            "{function} remained in the residual reachability baseline"
        );
    }
    for function in [
        "flight_compute_wgpu_effect_capture_geometry",
        "flight_explain_wgpu_effect_padding",
    ] {
        assert_wgpu_carrier_reaches_host_boundary(&functions, function);
    }
    for function in ["flight_get_effect_defaults", "flight_validate_effect_list"] {
        assert_eq!(
            functions[function].classification, "reachable",
            "effect carrier producer did not unlock {function}"
        );
        assert_eq!(functions[function].blocker, "-");
        assert!(
            !generated_baseline().contains(&format!("unreachable|{function}|")),
            "{function} remained in the residual reachability baseline"
        );
    }
}

#[test]
fn wgpu_effect_carriers_join_the_real_fixed_point() {
    let functions = function_rows();
    assert_eq!(
        edge_rows("consume", "flight_wgpu_texture_render_target_into_ref"),
        ["Box<flight_sdk::WgpuTextureRenderTarget>"]
            .into_iter()
            .collect()
    );
    assert_eq!(
        edge_rows("produce", "flight_wgpu_texture_render_target_into_ref"),
        ["Box<flight_sdk::Ref<flight_sdk::WgpuTextureRenderTarget>>"]
            .into_iter()
            .collect()
    );
    assert_eq!(
        edge_rows("consume", "flight_register_wgpu_blend_effect_backdrop"),
        [
            "Box<flight_sdk::Ref<flight_sdk::WgpuTextureRenderTarget>>",
            "Box<flight_sdk::WgpuRenderState>",
        ]
        .into_iter()
        .collect()
    );
    assert!(
        edge_rows("consume", "flight_explain_wgpu_effect_application")
            .contains("Box<flight_sdk::Ref<flight_sdk::Texture2D>>")
    );
    assert!(!edge_rows("consume", "flight_explain_wgpu_effect_application").contains("*const ()"));
    for function in [
        "flight_explain_wgpu_effect_application",
        "flight_register_wgpu_blend_effect_backdrop",
    ] {
        assert_wgpu_carrier_reaches_host_boundary(&functions, function);
    }
}

#[test]
fn provisional_wgpu_host_carriers_reach_the_declared_render_sequence() {
    let expected_seeds = [
        "*const flight_sdk::SurfaceRef",
        "*const flight_sdk::WgpuDevice",
        "*const flight_sdk::WgpuRenderTarget",
    ]
    .into_iter()
    .collect::<BTreeSet<_>>();
    for report in [generated_graph(), generated_baseline()] {
        let seeds = report
            .lines()
            .filter_map(|line| line.strip_prefix("seed|provisional_wgpu_host|"))
            .collect::<BTreeSet<_>>();
        assert_eq!(seeds, expected_seeds);
        assert!(report.contains(
            "policy|provisional_wgpu_host|native hosts must supply the borrowed WGPU device, abstract render target and surface carriers"
        ));
    }

    let functions = function_rows();
    if cfg!(feature = "caller-wgpu") {
        assert!(
            edge_rows("consume", "flight_create_caller_wgpu_context").is_empty(),
            "the public scalar descriptor and options are caller-producible values"
        );
        assert_eq!(
            edge_rows("produce", "flight_create_caller_wgpu_context"),
            ["Box<FfiCallerWgpuContextHandle>"].into_iter().collect()
        );
        for function in [
            "flight_create_caller_wgpu_context",
            "flight_destroy_caller_wgpu_context",
            "flight_free_caller_wgpu_context",
            "flight_poll_caller_wgpu_context",
            "flight_rebind_caller_wgpu_surface",
            "flight_suspend_caller_wgpu_surface",
            "flight_get_caller_wgpu_capability",
            "flight_get_caller_wgpu_device",
            "flight_get_caller_wgpu_surface",
            "flight_get_caller_wgpu_surface_resize_capability",
        ] {
            assert_eq!(
                (
                    functions[function].classification,
                    functions[function].blocker
                ),
                ("reachable", "-"),
                "the caller-WGPU constructor must unlock {function}"
            );
        }
    }
    assert_eq!(
        functions["flight_create_wgpu_scene_2d_render_proxies"].classification,
        "reachable"
    );
    for function in [
        "flight_create_wgpu_render_state",
        "flight_register_wgpu_standard_material",
        "flight_register_standard_wgpu_texture_resolvers",
        "flight_register_wgpu_scene2d_render_preset",
        "flight_prepare_wgpu_scene_2d_render",
        "flight_begin_wgpu_render_pass",
        "flight_render_wgpu_scene2d",
        "flight_end_wgpu_render_pass",
        "flight_submit_wgpu_frame",
        "flight_create_wgpu_screen_render_target",
        "flight_end_wgpu_screen_render_target_frame",
        "flight_sync_wgpu_screen_render_target_extent",
        "flight_destroy_wgpu_render_state",
        "flight_create_wgpu_offscreen_render_state",
    ] {
        // A host feature produces the provisional carriers, so the sequence is reachable outright.
        // Without one the sequence is at worst exempt under the provisional policy alone.
        let row = &functions[function];
        let hosted = cfg!(any(feature = "host-headless", feature = "host-winit"));
        assert!(
            (row.classification, row.blocker) == ("reachable", "-")
                || (!hosted
                    && (row.classification, row.blocker)
                        == ("policy-exempt", "provisional_wgpu_host")),
            "{function} must join the provisional host fixed point: {row:?}"
        );
    }

    assert!(
        edge_rows("consume", "flight_create_wgpu_render_state")
            .contains("*const flight_sdk::WgpuDevice")
    );
    assert!(
        edge_rows("consume", "flight_begin_wgpu_render_pass")
            .contains("*const flight_sdk::WgpuRenderTarget")
    );
    assert!(
        edge_rows("consume", "flight_create_wgpu_screen_render_target")
            .contains("*const flight_sdk::SurfaceRef")
    );
    assert!(
        edge_rows("produce", "flight_create_wgpu_screen_render_target")
            .contains("Box<flight_sdk::WgpuScreenRenderTarget>")
    );
}

#[test]
fn nested_alias_carriers_join_the_real_fixed_point() {
    let functions = function_rows();
    assert_eq!(
        edge_rows("produce", "flight_get_effect_kinds"),
        ["Box<Vec<String>>"].into_iter().collect()
    );
    assert_eq!(
        edge_rows(
            "consume",
            "flight_get_skeleton_2d_animation_target_binder_kinds"
        ),
        [
            // The registry now has a caller-owned producer, so its borrowed parameter joins the
            // fixed point through that owned Box carrier rather than remaining a raw blocker. The
            // kind list is the caller's tagged text list, produced by flight_vec_string_create.
            "Box<flight_sdk::Skeleton2DAnimationTargetBinderRegistry>",
            "Box<FfiVecHandle<String>>",
        ]
        .into_iter()
        .collect()
    );
    assert_eq!(
        functions["flight_get_skeleton_2d_animation_target_binder_kinds"].blocker,
        "-"
    );
    assert!(!generated_graph().contains("Box<Vec<flight_sdk::Kind>>"));
}

#[test]
fn graph_and_baseline_have_one_stable_classification_per_surface_wrapper() {
    let functions = function_rows();
    let surface: BTreeSet<_> = functions
        .iter()
        .filter(|(_, row)| row.kind == "surface")
        .map(|(name, _)| *name)
        .collect();
    let unreachable: BTreeSet<_> = generated_baseline()
        .lines()
        .filter_map(|line| line.strip_prefix("unreachable|")?.split('|').next())
        .collect();
    let exempt: BTreeSet<_> = generated_baseline()
        .lines()
        .filter_map(|line| line.strip_prefix("exempt|")?.split('|').next())
        .collect();
    assert!(unreachable.is_subset(&surface));
    assert!(exempt.is_subset(&surface));
    assert!(unreachable.is_disjoint(&exempt));
    assert!(surface.iter().all(|name| {
        matches!(
            functions[name].classification,
            "reachable" | "policy-exempt" | "unreachable"
        )
    }));
}

// The headless host lends the device, surface and render target that the default library can
// only assume a native host supplies. With it, every function the default baseline exempts under
// that provisional policy is reachable outright, the full render sequence among them, and no
// function becomes unreachable that was not before.
#[cfg(feature = "host-headless")]
#[test]
fn headless_host_feature_produces_the_provisional_wgpu_host_carriers() {
    let rows = |report: &str, kind: &str| -> BTreeSet<String> {
        return report
            .lines()
            .filter_map(|line| line.strip_prefix(kind))
            .map(|row| row.split('|').next().unwrap().to_string())
            .collect();
    };
    let provisional = |report: &str| -> BTreeSet<String> {
        return report
            .lines()
            .filter_map(|line| line.strip_prefix("exempt|"))
            .filter(|row| row.contains("|provisional_wgpu_host|"))
            .map(|row| row.split('|').next().unwrap().to_string())
            .collect();
    };
    let default_unreachable = rows(DEFAULT_BASELINE, "unreachable|");
    let hosted_unreachable = rows(HEADLESS_BASELINE, "unreachable|");
    let added: Vec<_> = hosted_unreachable
        .difference(&default_unreachable)
        .collect();
    assert!(
        added.is_empty(),
        "newly unreachable with the host: {added:?}"
    );
    let assumed = provisional(DEFAULT_BASELINE);
    assert!(
        provisional(HEADLESS_BASELINE).is_empty(),
        "a function still relies on the provisional host policy"
    );
    let reachable: BTreeSet<String> = generated_graph()
        .lines()
        .filter_map(|line| line.strip_prefix("function|"))
        .filter(|row| row.contains("|reachable|"))
        .map(|row| row.split('|').next().unwrap().to_string())
        .collect();
    // The surface verbs also take the resize and display capabilities, which only a windowed host
    // fills; with the surface produced they stay exempt under that policy alone.
    let host_capability: BTreeSet<String> = HEADLESS_BASELINE
        .lines()
        .filter_map(|line| line.strip_prefix("exempt|"))
        .filter(|row| row.contains("|host_capability|"))
        .map(|row| row.split('|').next().unwrap().to_string())
        .collect();
    let unresolved: Vec<_> = assumed
        .iter()
        .filter(|name| !reachable.contains(*name) && !host_capability.contains(*name))
        .collect();
    assert!(
        unresolved.is_empty(),
        "provisionally exempt and still unreachable: {unresolved:?}"
    );
    for function in [
        "flight_attach_window_render_state",
        "flight_resize_surface",
        "flight_set_surface_display_size",
    ] {
        assert!(host_capability.contains(function), "{function}");
    }
    for function in [
        "flight_create_wgpu_render_state",
        "flight_register_wgpu_scene2d_render_preset",
        "flight_prepare_wgpu_scene_2d_render",
        "flight_begin_wgpu_render_pass",
        "flight_render_wgpu_scene2d",
        "flight_end_wgpu_render_pass",
        "flight_submit_wgpu_frame",
        "flight_create_wgpu_screen_render_target",
        "flight_create_bitmap_from_headless_screen_render_target",
    ] {
        assert!(
            reachable.contains(function),
            "{function} is not reachable with the host"
        );
    }
    let produced: BTreeSet<(String, String)> = generated_graph()
        .lines()
        .filter_map(|line| line.strip_prefix("produce|"))
        .filter_map(|row| row.split_once('|'))
        .map(|(name, carrier)| (name.to_string(), carrier.to_string()))
        .collect();
    for (producer, carrier) in [
        ("flight_create_headless_host", "Box<FfiHeadlessHostHandle>"),
        (
            "flight_create_headless_host_surface",
            "*const flight_sdk::SurfaceRef",
        ),
        (
            "flight_create_headless_host_render_target",
            "*const flight_sdk::WgpuRenderTarget",
        ),
        (
            "flight_get_headless_host_wgpu_device",
            "*const flight_sdk::WgpuDevice",
        ),
        (
            "flight_get_headless_host_wgpu_capability",
            "*const flight_sdk::HostWgpuCapability",
        ),
    ] {
        assert!(
            produced.contains(&(producer.to_string(), carrier.to_string())),
            "{producer} does not produce {carrier}"
        );
    }
}

#[test]
fn byte_asset_operations_cover_their_generic_roots() {
    let census = crate::generated("ffi_root_census.tsv");
    let functions = function_rows();
    let context = &functions["flight_create_resource_loader_context"];
    for &(root, symbol) in BYTE_ASSET_OPERATIONS {
        let row = format!("assets\t{root}\tgenerated\t");
        assert!(census.lines().any(|actual| actual == row), "missing {row}");
        let generated = &functions[symbol];
        assert_eq!(generated.kind, "surface", "{symbol}");
        assert_eq!(
            (generated.classification, generated.blocker),
            (context.classification, context.blocker),
            "{symbol}"
        );
    }
}

#[test]
fn resource_loader_queues_an_owned_integer_thunk() {
    let census = crate::generated("ffi_root_census.tsv");
    assert!(
        census
            .lines()
            .any(|row| row == "loader\tqueueResourceLoad\tgenerated\t")
    );
    let functions = function_rows();
    let context = &functions["flight_create_resource_loader_context"];
    let queued = &functions["flight_queue_i32_resource_load"];
    assert_eq!(queued.kind, "surface");
    assert_eq!(
        (queued.classification, queued.blocker),
        (context.classification, context.blocker)
    );
}
