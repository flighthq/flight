// Registry tokens: the one encoding every non-dereferenced C handle flight-ffi issues. A token is a
// sequence number drawn once from one process-wide counter, shifted above an odd tag naming its
// family. Sequence numbers are never reissued, whatever the family, so no two live or past handles
// share a value; the tag lets every consumer refuse a handle of another family before it looks the
// token up. When the sequence is exhausted no token is minted and the producer fails closed.

/// One family of registry tokens: the handles a registry issues and accepts.
pub struct TokenFamily {
    /// What the tokens name, for messages and the audit.
    pub name: &'static str,
    /// The generated constant holding the family's tag.
    pub tag_const: &'static str,
    /// The family's tag: odd, so a token is never an aligned address, and below 2^TAG_BITS.
    pub tag: usize,
}

/// The bits below the sequence number that hold the family tag.
pub const TAG_BITS: u32 = 8;

/// Every token family flight-ffi issues. A new registry adds its family here, and the build and the
/// pairwise audit keep every tag distinct.
pub const TOKEN_FAMILIES: &[TokenFamily] = &[
    TokenFamily {
        name: "render pass handle",
        tag_const: "FFI_RENDER_PASS_TOKEN_TAG",
        tag: 1,
    },
    TokenFamily {
        name: "headless host handle",
        tag_const: "FFI_HEADLESS_HOST_TOKEN_TAG",
        tag: 3,
    },
    TokenFamily {
        name: "headless host lent device",
        tag_const: "FFI_HEADLESS_DEVICE_TOKEN_TAG",
        tag: 5,
    },
    TokenFamily {
        name: "headless host lent wgpu capability",
        tag_const: "FFI_HEADLESS_CAPABILITY_TOKEN_TAG",
        tag: 7,
    },
    TokenFamily {
        name: "headless host lent surface",
        tag_const: "FFI_HEADLESS_SURFACE_TOKEN_TAG",
        tag: 9,
    },
    TokenFamily {
        name: "headless host lent render target",
        tag_const: "FFI_HEADLESS_RENDER_TARGET_TOKEN_TAG",
        tag: 11,
    },
    TokenFamily {
        name: "text format handle",
        tag_const: "FFI_TEXT_FORMAT_TOKEN_TAG",
        tag: 13,
    },
    TokenFamily {
        name: "SDL GL host handle",
        tag_const: "FFI_SDL_GL_HOST_TOKEN_TAG",
        tag: 15,
    },
    TokenFamily {
        name: "SDL GL host GL render state",
        tag_const: "FFI_SDL_GL_RENDER_STATE_TOKEN_TAG",
        tag: 17,
    },
    TokenFamily {
        name: "SDL GL host GL texture render target",
        tag_const: "FFI_SDL_GL_TEXTURE_RENDER_TARGET_TOKEN_TAG",
        tag: 19,
    },
    TokenFamily {
        name: "SDL GL host GL screen render target",
        tag_const: "FFI_SDL_GL_SCREEN_RENDER_TARGET_TOKEN_TAG",
        tag: 21,
    },
    TokenFamily {
        name: "SDL GL host GL cube render target",
        tag_const: "FFI_SDL_GL_CUBE_RENDER_TARGET_TOKEN_TAG",
        tag: 23,
    },
    TokenFamily {
        name: "SDL GL host GL render pass",
        tag_const: "FFI_SDL_GL_RENDER_PASS_TOKEN_TAG",
        tag: 25,
    },
    TokenFamily {
        name: "SDL GL host GL scene 2D render proxies",
        tag_const: "FFI_SDL_GL_SCENE_2D_RENDER_PROXIES_TOKEN_TAG",
        tag: 27,
    },
    TokenFamily {
        name: "SDL GL host GL render view resources",
        tag_const: "FFI_SDL_GL_RENDER_VIEW_RESOURCES_TOKEN_TAG",
        tag: 29,
    },
    TokenFamily {
        name: "SDL GL host GL effect state",
        tag_const: "FFI_SDL_GL_EFFECT_STATE_TOKEN_TAG",
        tag: 31,
    },
    TokenFamily {
        name: "SDL GL host GL render texture pool",
        tag_const: "FFI_SDL_GL_RENDER_TEXTURE_POOL_TOKEN_TAG",
        tag: 33,
    },
    TokenFamily {
        name: "SDL GL host GL shape renderer data",
        tag_const: "FFI_SDL_GL_SHAPE_RENDERER_DATA_TOKEN_TAG",
        tag: 35,
    },
    TokenFamily {
        name: "winit host handle",
        tag_const: "FFI_WINIT_HOST_TOKEN_TAG",
        tag: 37,
    },
    TokenFamily {
        name: "winit host lent app loop capability",
        tag_const: "FFI_WINIT_APP_LOOP_TOKEN_TAG",
        tag: 39,
    },
    TokenFamily {
        name: "winit host lent device",
        tag_const: "FFI_WINIT_DEVICE_TOKEN_TAG",
        tag: 41,
    },
    TokenFamily {
        name: "winit host lent input ingress capability",
        tag_const: "FFI_WINIT_INPUT_TOKEN_TAG",
        tag: 43,
    },
    TokenFamily {
        name: "winit host lent input source",
        tag_const: "FFI_WINIT_INPUT_SOURCE_TOKEN_TAG",
        tag: 45,
    },
    TokenFamily {
        name: "winit host lent lifecycle capability",
        tag_const: "FFI_WINIT_LIFECYCLE_TOKEN_TAG",
        tag: 47,
    },
    TokenFamily {
        name: "winit host lent surface",
        tag_const: "FFI_WINIT_SURFACE_TOKEN_TAG",
        tag: 49,
    },
    TokenFamily {
        name: "winit host lent wgpu capability",
        tag_const: "FFI_WINIT_WGPU_TOKEN_TAG",
        tag: 51,
    },
    TokenFamily {
        name: "winit host lent render target",
        tag_const: "FFI_WINIT_RENDER_TARGET_TOKEN_TAG",
        tag: 53,
    },
    TokenFamily {
        name: "net host handle",
        tag_const: "FFI_NET_HOST_TOKEN_TAG",
        tag: 55,
    },
    TokenFamily {
        name: "net host lent capability",
        tag_const: "FFI_NET_CAPABILITY_TOKEN_TAG",
        tag: 57,
    },
    TokenFamily {
        name: "SDL service host handle",
        tag_const: "FFI_SDL_SERVICE_HOST_TOKEN_TAG",
        tag: 65,
    },
    TokenFamily {
        name: "SDL service host lent capability",
        tag_const: "FFI_SDL_SERVICE_CARRIER_TOKEN_TAG",
        tag: 67,
    },
    TokenFamily {
        name: "image codecs host handle",
        tag_const: "FFI_IMAGE_CODECS_HOST_TOKEN_TAG",
        tag: 59,
    },
    TokenFamily {
        name: "image codecs host lent decode capabilities",
        tag_const: "FFI_IMAGE_CODECS_DECODE_TOKEN_TAG",
        tag: 61,
    },
    TokenFamily {
        name: "image codecs host lent encode capabilities",
        tag_const: "FFI_IMAGE_CODECS_ENCODE_TOKEN_TAG",
        tag: 63,
    },
    TokenFamily {
        name: "audio codecs host handle",
        tag_const: "FFI_AUDIO_CODECS_HOST_TOKEN_TAG",
        tag: 69,
    },
    TokenFamily {
        name: "audio codecs host lent decode capabilities",
        tag_const: "FFI_AUDIO_CODECS_DECODE_TOKEN_TAG",
        tag: 71,
    },
    TokenFamily {
        name: "audio codecs host lent codec capability",
        tag_const: "FFI_AUDIO_CODECS_CODEC_TOKEN_TAG",
        tag: 73,
    },
    TokenFamily {
        name: "text host handle",
        tag_const: "FFI_TEXT_HOST_TOKEN_TAG",
        tag: 75,
    },
    TokenFamily {
        name: "text host lent shaper capability",
        tag_const: "FFI_TEXT_SHAPER_TOKEN_TAG",
        tag: 77,
    },
    TokenFamily {
        name: "text host lent font-loading capability",
        tag_const: "FFI_TEXT_LOADER_TOKEN_TAG",
        tag: 79,
    },
    TokenFamily {
        name: "WGPU image host handle",
        tag_const: "FFI_WGPU_IMAGE_HOST_TOKEN_TAG",
        tag: 83,
    },
    TokenFamily {
        name: "WGPU image host lent capability",
        tag_const: "FFI_WGPU_IMAGE_CAPABILITY_TOKEN_TAG",
        tag: 85,
    },
    TokenFamily {
        name: "WGPU image host lent resolver state",
        tag_const: "FFI_WGPU_IMAGE_RESOLVER_TOKEN_TAG",
        tag: 87,
    },
    TokenFamily {
        name: "WGPU video host handle",
        tag_const: "FFI_WGPU_VIDEO_HOST_TOKEN_TAG",
        tag: 89,
    },
    TokenFamily {
        name: "WGPU video host lent capability",
        tag_const: "FFI_WGPU_VIDEO_CAPABILITY_TOKEN_TAG",
        tag: 91,
    },
    TokenFamily {
        name: "GL video host handle",
        tag_const: "FFI_GL_VIDEO_HOST_TOKEN_TAG",
        tag: 93,
    },
    TokenFamily {
        name: "GL video host lent capability",
        tag_const: "FFI_GL_VIDEO_CAPABILITY_TOKEN_TAG",
        tag: 95,
    },
    TokenFamily {
        name: "canvas host surface routing table",
        tag_const: "FFI_CANVAS_HOST_SURFACES_TOKEN_TAG",
        tag: 97,
    },
    TokenFamily {
        name: "WGPU image host lent bitmap readback capability",
        tag_const: "FFI_WGPU_IMAGE_READBACK_TOKEN_TAG",
        tag: 99,
    },
    TokenFamily {
        name: "SDL GL borrowed native texture",
        tag_const: "FFI_SDL_GL_NATIVE_TEXTURE_TOKEN_TAG",
        tag: 101,
    },
    TokenFamily {
        name: "WGPU owned native texture",
        tag_const: "FFI_WGPU_NATIVE_TEXTURE_TOKEN_TAG",
        tag: 103,
    },
    TokenFamily {
        name: "Unix IPC host handle",
        tag_const: "FFI_UNIX_IPC_HOST_TOKEN_TAG",
        tag: 105,
    },
    TokenFamily {
        name: "Unix IPC target handle",
        tag_const: "FFI_UNIX_IPC_TARGET_TOKEN_TAG",
        tag: 107,
    },
    TokenFamily {
        name: "Unix IPC message subscription",
        tag_const: "FFI_UNIX_IPC_SUBSCRIPTION_TOKEN_TAG",
        tag: 109,
    },
    TokenFamily {
        name: "Unix IPC invoke registration",
        tag_const: "FFI_UNIX_IPC_INVOKE_REGISTRATION_TOKEN_TAG",
        tag: 111,
    },
    TokenFamily {
        name: "Unix IPC invoke completion",
        tag_const: "FFI_UNIX_IPC_INVOKE_COMPLETION_TOKEN_TAG",
        tag: 113,
    },
    TokenFamily {
        name: "native platform host handle",
        tag_const: "FFI_NATIVE_PLATFORM_HOST_TOKEN_TAG",
        tag: 115,
    },
    TokenFamily {
        name: "native platform host lent capability",
        tag_const: "FFI_NATIVE_PLATFORM_CAPABILITY_TOKEN_TAG",
        tag: 117,
    },
    TokenFamily {
        name: "WGPU custom draw recorder",
        tag_const: "FFI_WGPU_CUSTOM_DRAW_TOKEN_TAG",
        tag: 119,
    },
    TokenFamily {
        name: "winit host lent app locale capability",
        tag_const: "FFI_WINIT_APP_LOCALE_TOKEN_TAG",
        tag: 121,
    },
    TokenFamily {
        name: "winit host lent element fullscreen capability",
        tag_const: "FFI_WINIT_ELEMENT_FULLSCREEN_TOKEN_TAG",
        tag: 123,
    },
    TokenFamily {
        name: "winit host lent shell external capability",
        tag_const: "FFI_WINIT_SHELL_EXTERNAL_TOKEN_TAG",
        tag: 125,
    },
    TokenFamily {
        name: "native canvas host handle",
        tag_const: "FFI_NATIVE_CANVAS_HOST_TOKEN_TAG",
        tag: 127,
    },
    TokenFamily {
        name: "native canvas host lent capability",
        tag_const: "FFI_NATIVE_CANVAS_CAPABILITY_TOKEN_TAG",
        tag: 129,
    },
    TokenFamily {
        name: "WGPU canvas image host handle",
        tag_const: "FFI_WGPU_CANVAS_IMAGE_HOST_TOKEN_TAG",
        tag: 131,
    },
    TokenFamily {
        name: "WGPU canvas image host lent capability",
        tag_const: "FFI_WGPU_CANVAS_IMAGE_CAPABILITY_TOKEN_TAG",
        tag: 133,
    },
    TokenFamily {
        name: "GL canvas image host handle",
        tag_const: "FFI_GL_CANVAS_IMAGE_HOST_TOKEN_TAG",
        tag: 135,
    },
    TokenFamily {
        name: "GL canvas image host lent capability",
        tag_const: "FFI_GL_CANVAS_IMAGE_CAPABILITY_TOKEN_TAG",
        tag: 137,
    },
    TokenFamily {
        name: "native shell host handle",
        tag_const: "FFI_NATIVE_SHELL_HOST_TOKEN_TAG",
        tag: 139,
    },
    TokenFamily {
        name: "native shell host lent process capability",
        tag_const: "FFI_NATIVE_SHELL_CAPABILITY_TOKEN_TAG",
        tag: 141,
    },
    TokenFamily {
        name: "native shell process handle",
        tag_const: "FFI_NATIVE_SHELL_PROCESS_TOKEN_TAG",
        tag: 143,
    },
    TokenFamily {
        name: "winit host lent power capabilities",
        tag_const: "FFI_WINIT_POWER_TOKEN_TAG",
        tag: 145,
    },
    TokenFamily {
        name: "winit host lent keep-awake capability",
        tag_const: "FFI_WINIT_POWER_KEEP_AWAKE_TOKEN_TAG",
        tag: 147,
    },
    TokenFamily {
        name: "winit host lent window or input carrier",
        tag_const: "FFI_WINIT_WINDOW_CARRIER_TOKEN_TAG",
        tag: 149,
    },
    TokenFamily {
        name: "direct caller WGPU context owner",
        tag_const: "FFI_CALLER_WGPU_CONTEXT_TOKEN_TAG",
        tag: 151,
    },
    TokenFamily {
        name: "direct caller WGPU device carrier",
        tag_const: "FFI_CALLER_WGPU_DEVICE_TOKEN_TAG",
        tag: 153,
    },
    TokenFamily {
        name: "direct caller WGPU capability carrier",
        tag_const: "FFI_CALLER_WGPU_CAPABILITY_TOKEN_TAG",
        tag: 155,
    },
    TokenFamily {
        name: "direct caller WGPU surface carrier",
        tag_const: "FFI_CALLER_WGPU_SURFACE_TOKEN_TAG",
        tag: 157,
    },
    TokenFamily {
        name: "direct caller WGPU resize carrier",
        tag_const: "FFI_CALLER_WGPU_RESIZE_TOKEN_TAG",
        tag: 159,
    },
    TokenFamily {
        name: "direct caller GL context owner",
        tag_const: "FFI_CALLER_GL_CONTEXT_TOKEN_TAG",
        tag: 161,
    },
    TokenFamily {
        name: "direct native event loop owner",
        tag_const: "FFI_NATIVE_EVENT_LOOP_TOKEN_TAG",
        tag: 163,
    },
    TokenFamily {
        name: "direct native window owner",
        tag_const: "FFI_NATIVE_WINDOW_TOKEN_TAG",
        tag: 165,
    },
    TokenFamily {
        name: "direct native window carrier",
        tag_const: "FFI_NATIVE_WINDOW_CARRIER_TOKEN_TAG",
        tag: 167,
    },
    TokenFamily {
        name: "direct caller GL object owner",
        tag_const: "FFI_CALLER_GL_OBJECT_TOKEN_TAG",
        tag: 169,
    },
    TokenFamily {
        name: "direct SDL WGPU compatibility owner",
        tag_const: "FFI_SDL_WGPU_LEGACY_TOKEN_TAG",
        tag: 171,
    },
    TokenFamily {
        name: "direct SDL GL compatibility owner",
        tag_const: "FFI_SDL_GL_LEGACY_TOKEN_TAG",
        tag: 173,
    },
    TokenFamily {
        name: "OpenAL host handle",
        tag_const: "FFI_OPENAL_HOST_TOKEN_TAG",
        tag: 175,
    },
    TokenFamily {
        name: "OpenAL host lent device capability",
        tag_const: "FFI_OPENAL_DEVICE_TOKEN_TAG",
        tag: 177,
    },
    TokenFamily {
        name: "OpenAL host lent mixer capability",
        tag_const: "FFI_OPENAL_MIXER_TOKEN_TAG",
        tag: 179,
    },
    TokenFamily {
        name: "OpenAL host lent stream capability",
        tag_const: "FFI_OPENAL_STREAM_TOKEN_TAG",
        tag: 181,
    },
    TokenFamily {
        name: "Media Foundation audio host handle",
        tag_const: "FFI_MEDIA_FOUNDATION_HOST_TOKEN_TAG",
        tag: 183,
    },
    TokenFamily {
        name: "Media Foundation audio host lent decode capabilities",
        tag_const: "FFI_MEDIA_FOUNDATION_DECODE_TOKEN_TAG",
        tag: 185,
    },
    TokenFamily {
        name: "Media Foundation audio host lent codec capability",
        tag_const: "FFI_MEDIA_FOUNDATION_CODEC_TOKEN_TAG",
        tag: 187,
    },
    TokenFamily {
        name: "AudioToolbox audio host handle",
        tag_const: "FFI_AUDIOTOOLBOX_HOST_TOKEN_TAG",
        tag: 189,
    },
    TokenFamily {
        name: "AudioToolbox audio host lent decode capabilities",
        tag_const: "FFI_AUDIOTOOLBOX_DECODE_TOKEN_TAG",
        tag: 191,
    },
    TokenFamily {
        name: "AudioToolbox audio host lent codec capability",
        tag_const: "FFI_AUDIOTOOLBOX_CODEC_TOKEN_TAG",
        tag: 193,
    },
    TokenFamily {
        name: "MediaCodec audio host handle",
        tag_const: "FFI_MEDIACODEC_HOST_TOKEN_TAG",
        tag: 195,
    },
    TokenFamily {
        name: "MediaCodec audio host lent decode capabilities",
        tag_const: "FFI_MEDIACODEC_DECODE_TOKEN_TAG",
        tag: 197,
    },
    TokenFamily {
        name: "MediaCodec audio host lent codec capability",
        tag_const: "FFI_MEDIACODEC_CODEC_TOKEN_TAG",
        tag: 199,
    },
    TokenFamily {
        name: "GStreamer audio host handle",
        tag_const: "FFI_GSTREAMER_HOST_TOKEN_TAG",
        tag: 201,
    },
    TokenFamily {
        name: "GStreamer audio host lent decode capabilities",
        tag_const: "FFI_GSTREAMER_DECODE_TOKEN_TAG",
        tag: 203,
    },
    TokenFamily {
        name: "GStreamer audio host lent codec capability",
        tag_const: "FFI_GSTREAMER_CODEC_TOKEN_TAG",
        tag: 205,
    },
    TokenFamily {
        name: "WGPU custom draw resource",
        tag_const: "FFI_WGPU_CUSTOM_RESOURCE_TOKEN_TAG",
        tag: 207,
    },
    TokenFamily {
        name: "SDL window gamepad rumble",
        tag_const: "FFI_SDL_RUMBLE_TOKEN_TAG",
        tag: 209,
    },
    TokenFamily {
        name: "SDL GL host GL caller buffer",
        tag_const: "FFI_SDL_GL_CUSTOM_BUFFER_TOKEN_TAG",
        tag: 211,
    },
    TokenFamily {
        name: "SDL GL host GL caller shader program",
        tag_const: "FFI_SDL_GL_CUSTOM_SHADER_PROGRAM_TOKEN_TAG",
        tag: 213,
    },
    TokenFamily {
        name: "SDL GL host GL caller sampler",
        tag_const: "FFI_SDL_GL_CUSTOM_SAMPLER_TOKEN_TAG",
        tag: 215,
    },
    TokenFamily {
        name: "SDL GL host GL caller texture",
        tag_const: "FFI_SDL_GL_CUSTOM_TEXTURE_TOKEN_TAG",
        tag: 217,
    },
    TokenFamily {
        name: "SDL GL host GL caller texture view",
        tag_const: "FFI_SDL_GL_CUSTOM_TEXTURE_VIEW_TOKEN_TAG",
        tag: 219,
    },
    TokenFamily {
        name: "SDL GL host GL caller render pipeline",
        tag_const: "FFI_SDL_GL_CUSTOM_RENDER_PIPELINE_TOKEN_TAG",
        tag: 221,
    },
    TokenFamily {
        name: "SDL GL host GL caller render pipeline descriptor",
        tag_const: "FFI_SDL_GL_CUSTOM_RENDER_PIPELINE_DESCRIPTOR_TOKEN_TAG",
        tag: 223,
    },
    TokenFamily {
        name: "SDL GL host GL custom draw",
        tag_const: "FFI_SDL_GL_CUSTOM_DRAW_TOKEN_TAG",
        tag: 225,
    },
];

/// Fails when two families share a tag or a tag is even or does not fit below the sequence.
pub fn check_token_families(families: &[TokenFamily]) -> Result<(), String> {
    let mut seen = std::collections::BTreeMap::new();
    for family in families {
        if family.tag % 2 == 0 || family.tag >= 1 << TAG_BITS {
            return Err(format!(
                "{} tag {} must be odd and below {}",
                family.name,
                family.tag,
                1usize << TAG_BITS
            ));
        }
        if let Some(other) = seen.insert(family.tag, family.name) {
            return Err(format!(
                "{} and {other} share token tag {}",
                family.name, family.tag
            ));
        }
    }
    return Ok(());
}

/// The constant declaring `name`'s tag in generated code.
pub fn family_tag_const(name: &str) -> String {
    let family = TOKEN_FAMILIES
        .iter()
        .find(|family| family.tag_const == name)
        .unwrap_or_else(|| panic!("no token family {name}"));
    return format!(
        "// The {} token family.\nconst {}: usize = {};\n",
        family.name, family.tag_const, family.tag
    );
}

/// The sequence, minting and family check every registry shares, with the render pass family.
pub fn generate_registry_token_support() -> String {
    check_token_families(TOKEN_FAMILIES).unwrap_or_else(|error| panic!("{error}"));
    return format!("{SUPPORT}{}", family_tag_const("FFI_RENDER_PASS_TOKEN_TAG"));
}

const SUPPORT: &str = r#"// Tagged opaque handles use an odd low-byte family tag. Registry-backed
// handles put a never-reissued process-wide sequence above that tag; direct owners put an aligned
// allocation address above it. Every consumer checks its family before resolving either form.
const FFI_REGISTRY_TOKEN_TAG_BITS: u32 = 8;
static FFI_REGISTRY_TOKEN_SEQUENCE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
// The token for `sequence` in the family `tag`, or None when the sequence no longer fits above the
// tag bits.
fn ffi_compose_registry_token(sequence: usize, tag: usize) -> Option<usize> {
    if sequence == 0 || sequence > usize::MAX >> FFI_REGISTRY_TOKEN_TAG_BITS {
        return None;
    }
    return Some(sequence << FFI_REGISTRY_TOKEN_TAG_BITS | tag);
}
// Draws the next sequence number and composes a token of the family `tag`. The counter never wraps:
// once exhausted it stays exhausted, and every later mint returns None.
fn ffi_mint_registry_token(tag: usize) -> Option<usize> {
    if ffi_is_registry_token_sequence_exhausted_for_test() {
        return None;
    }
    let mut current = FFI_REGISTRY_TOKEN_SEQUENCE.load(std::sync::atomic::Ordering::SeqCst);
    let sequence = loop {
        let next = current.checked_add(1)?;
        match FFI_REGISTRY_TOKEN_SEQUENCE.compare_exchange_weak(current, next, std::sync::atomic::Ordering::SeqCst, std::sync::atomic::Ordering::SeqCst) {
            Ok(_) => break next,
            Err(actual) => current = actual,
        }
    };
    return ffi_compose_registry_token(sequence, tag);
}
// Whether `token` is a token of the family `tag`; nothing else is ever looked up in its registry.
fn ffi_is_registry_token(token: usize, tag: usize) -> bool {
    return token & ((1 << FFI_REGISTRY_TOKEN_TAG_BITS) - 1) == tag && token >> FFI_REGISTRY_TOKEN_TAG_BITS != 0;
}
// Tags one 256-byte-aligned direct allocation without registering it. The allocation must stay live
// until the tagged handle is retired.
fn ffi_tag_direct_handle<T>(pointer: *mut T, tag: usize) -> Option<usize> {
    let address = pointer.expose_provenance();
    let tag_mask = (1 << FFI_REGISTRY_TOKEN_TAG_BITS) - 1;
    if address == 0 || address & tag_mask != 0 || tag == 0 || tag & !tag_mask != 0 {
        return None;
    }
    return Some(address | tag);
}
// Recovers a direct allocation address from one family-tagged handle. The caller's ownership
// contract guarantees that the allocation is still live.
fn ffi_resolve_direct_handle<T>(token: usize, tag: usize) -> Option<*mut T> {
    if !ffi_is_registry_token(token, tag) {
        return None;
    }
    let tag_mask = (1 << FFI_REGISTRY_TOKEN_TAG_BITS) - 1;
    return Some(std::ptr::with_exposed_provenance_mut(token & !tag_mask));
}
// Whether `value` has the shape of any tagged opaque handle. Tags are odd, so no ordinarily
// aligned address does: a consumer accepting both owned values and tagged handles resolves or
// refuses the latter before it ever dereferences the value as the public Rust type.
#[allow(dead_code)]
fn ffi_is_registry_token_shaped(value: usize) -> bool {
    return value & 1 == 1;
}
#[cfg(test)]
std::thread_local! {
    static FFI_REGISTRY_TOKEN_SEQUENCE_EXHAUSTED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}
#[cfg(test)]
fn ffi_is_registry_token_sequence_exhausted_for_test() -> bool {
    return FFI_REGISTRY_TOKEN_SEQUENCE_EXHAUSTED.with(|flag| flag.get());
}
#[cfg(not(test))]
fn ffi_is_registry_token_sequence_exhausted_for_test() -> bool {
    return false;
}
"#;
