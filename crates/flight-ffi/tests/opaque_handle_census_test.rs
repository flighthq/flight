use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum Group {
    Borrowed,
    Owned,
    Shared,
    Guard,
    Signal,
    Map,
    Slice,
    Vec,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Outcome {
    Generated,
    ExtensionPolicySkip,
    OwnershipPolicySkip,
    ClosureDeferred,
    UnmappedCarrier,
}

#[derive(Clone, Copy, Debug)]
enum Contract {
    BorrowedParam {
        parameter: &'static str,
        mutable: bool,
        nullable: bool,
    },
    // A retained callback lowered to `{p}_fn`, `{p}_ctx` and `{p}_release`, whose release guard
    // hands the context back exactly once.
    CallbackParam(&'static str),
    ClonedParam(&'static str),
    CopiedParam(&'static str),
    CheckedEnumParam(&'static str),
    BorrowedReturn,
    OwnedReturn,
    MapReturn,
    // An existing CanvasSurface is borrowed while the wrapper clones its private host identity.
    NativeSurfaceParam(&'static str),
    // An owned map the wrapper takes; a nullable one reads NULL as `None`.
    MapParam {
        parameter: &'static str,
        nullable: bool,
    },
    SliceParam(&'static str),
    // A string table crossing as `{p}_ptr` (an array of C strings) and `{p}_len`, copied into
    // owned strings for the call rather than reinterpreted as Rust strings.
    StringArrayParam(&'static str),
    SliceReturn,
    // An owned box the wrapper takes from C, documented as an ownership transfer.
    TakenParam(&'static str),
    VecParam {
        parameter: &'static str,
        owned: bool,
        nullable: bool,
    },
    VecReturn,
    ExtensionPolicySkip,
    OwnershipPolicySkip,
    ClosureDeferred,
    UnmappedCarrier,
}

#[derive(Clone, Copy, Debug)]
struct Candidate {
    function: &'static str,
    carrier: &'static str,
    group: Group,
    outcome: Outcome,
    contract: Contract,
}

macro_rules! generated {
    ($function:literal, $carrier:literal, $group:ident, $contract:expr) => {
        Candidate {
            function: $function,
            carrier: $carrier,
            group: Group::$group,
            outcome: Outcome::Generated,
            contract: $contract,
        }
    };
}

macro_rules! extension_skip {
    ($function:literal, $carrier:literal) => {
        Candidate {
            function: $function,
            carrier: $carrier,
            group: Group::Borrowed,
            outcome: Outcome::ExtensionPolicySkip,
            contract: Contract::ExtensionPolicySkip,
        }
    };
}

macro_rules! ownership_skip {
    ($function:literal, $carrier:literal, $group:ident) => {
        Candidate {
            function: $function,
            carrier: $carrier,
            group: Group::$group,
            outcome: Outcome::OwnershipPolicySkip,
            contract: Contract::OwnershipPolicySkip,
        }
    };
}

macro_rules! closure_deferred {
    ($function:literal, $carrier:literal, $group:ident) => {
        Candidate {
            function: $function,
            carrier: $carrier,
            group: Group::$group,
            outcome: Outcome::ClosureDeferred,
            contract: Contract::ClosureDeferred,
        }
    };
}

macro_rules! unmapped_carrier {
    ($function:literal, $carrier:literal, $group:ident) => {
        Candidate {
            function: $function,
            carrier: $carrier,
            group: Group::$group,
            outcome: Outcome::UnmappedCarrier,
            contract: Contract::UnmappedCarrier,
        }
    };
}

// This is the ratified the opaque handle work baseline inventory. Its group counts are part of the acceptance
// contract: 37 + 29 + 20 + 8 + 6 + 6 + 8 + 6 = 120 source functions. Each entry records the
// foreman-ratified decision, including policy exclusions and the pre-residual-skip closure/disposer deferral.
const OPAQUE_HANDLE_CANDIDATES: &[Candidate] = &[
    // Borrowed refs, borrowed returns, and the three by-design runtime method tables (37).
    generated!(
        "explain_bidi_class_kernel",
        "&BidiClassKernel",
        Borrowed,
        Contract::BorrowedParam {
            parameter: "bidi_class_kernel",
            mutable: false,
            nullable: false,
        }
    ),
    generated!(
        "get_bidi_runs",
        "&BidiClassKernel",
        Borrowed,
        Contract::BorrowedParam {
            parameter: "bidi_class_kernel",
            mutable: false,
            nullable: false,
        }
    ),
    generated!(
        "resolve_bidi_levels",
        "&BidiClassKernel",
        Borrowed,
        Contract::BorrowedParam {
            parameter: "bidi_class_kernel",
            mutable: false,
            nullable: false,
        }
    ),
    generated!(
        "capture_snapshot",
        "&SnapshotValue",
        Borrowed,
        Contract::BorrowedParam {
            parameter: "source",
            mutable: false,
            nullable: false,
        }
    ),
    generated!(
        "interpolate_snapshots",
        "&SnapshotValue",
        Borrowed,
        Contract::BorrowedParam {
            parameter: "out",
            mutable: false,
            nullable: false,
        }
    ),
    generated!(
        "restore_snapshot",
        "&SnapshotValue",
        Borrowed,
        Contract::BorrowedParam {
            parameter: "target",
            mutable: false,
            nullable: false,
        }
    ),
    generated!(
        "compute_skeleton_2d_clipping_attachment_vertices",
        "&ClippingAttachment2D",
        Borrowed,
        Contract::BorrowedParam {
            parameter: "attachment",
            mutable: false,
            nullable: false,
        }
    ),
    generated!(
        "get_skeleton_2d_clipping_attachment_slot_range",
        "&ClippingAttachment2D",
        Borrowed,
        Contract::BorrowedParam {
            parameter: "attachment",
            mutable: false,
            nullable: false,
        }
    ),
    generated!(
        "compute_skeleton_2d_point_attachment_position",
        "&PointAttachment2D",
        Borrowed,
        Contract::BorrowedParam {
            parameter: "attachment",
            mutable: false,
            nullable: false,
        }
    ),
    generated!(
        "compute_skeleton_2d_point_attachment_rotation",
        "&PointAttachment2D",
        Borrowed,
        Contract::BorrowedParam {
            parameter: "attachment",
            mutable: false,
            nullable: false,
        }
    ),
    generated!(
        "create_scene2d_from_lottie_document_with_registry",
        "&Value",
        Borrowed,
        Contract::BorrowedParam {
            parameter: "source",
            mutable: false,
            nullable: false,
        }
    ),
    generated!(
        "create_scene2d_from_lottie_document",
        "&Value",
        Borrowed,
        Contract::BorrowedParam {
            parameter: "source",
            mutable: false,
            nullable: false,
        }
    ),
    generated!(
        "explain_text_markup",
        "Option<&MarkupTagRegistry>",
        Borrowed,
        Contract::BorrowedParam {
            parameter: "registry",
            mutable: false,
            nullable: true,
        }
    ),
    generated!(
        "parse_text_markup",
        "Option<&MarkupTagRegistry>",
        Borrowed,
        Contract::BorrowedParam {
            parameter: "registry",
            mutable: false,
            nullable: true,
        }
    ),
    generated!(
        "get_skeleton_2d_slot_deform_offsets",
        "&Slot2D",
        Borrowed,
        Contract::BorrowedParam {
            parameter: "slot",
            mutable: false,
            nullable: false,
        }
    ),
    generated!(
        "set_skeleton_2d_slot_deform",
        "&mut Slot2D",
        Borrowed,
        Contract::BorrowedParam {
            parameter: "slot",
            mutable: true,
            nullable: false,
        }
    ),
    generated!(
        "set_skeleton_2d_skin",
        "&AttachmentSkin2D",
        Borrowed,
        Contract::BorrowedParam {
            parameter: "skin",
            mutable: false,
            nullable: false,
        }
    ),
    generated!(
        "get_skeleton_2d_skin",
        "Option<&AttachmentSkin2D>",
        Borrowed,
        Contract::BorrowedReturn
    ),
    generated!(
        "deform_skeleton_2d_mesh_attachment",
        "&MeshAttachment2D",
        Borrowed,
        Contract::BorrowedParam {
            parameter: "attachment",
            mutable: false,
            nullable: false,
        }
    ),
    generated!(
        "compute_skeleton_2d_region_attachment_vertices",
        "&RegionAttachment2D",
        Borrowed,
        Contract::BorrowedParam {
            parameter: "attachment",
            mutable: false,
            nullable: false,
        }
    ),
    generated!(
        "get_text_layout_measure_provider",
        "&TextLayoutMeasureState",
        Borrowed,
        Contract::BorrowedParam {
            parameter: "state",
            mutable: false,
            nullable: false,
        }
    ),
    generated!(
        "format_shape_json",
        "Option<&ShapeJsonFormatOptions>",
        Borrowed,
        Contract::BorrowedParam {
            parameter: "options",
            mutable: false,
            nullable: true,
        }
    ),
    generated!(
        "parse_shape_json",
        "Option<&ShapeJsonParseOptions>",
        Borrowed,
        Contract::BorrowedParam {
            parameter: "options",
            mutable: false,
            nullable: true,
        }
    ),
    generated!(
        "parse_user_agent_runtime",
        "Option<&Record<Unknown>>",
        Borrowed,
        Contract::BorrowedParam {
            parameter: "win",
            mutable: false,
            nullable: true,
        }
    ),
    generated!(
        "get_collision_face_query3d",
        "Option<&CollisionFaceQuery3D>",
        Borrowed,
        Contract::BorrowedReturn
    ),
    generated!(
        "get_collision_pair_test2d",
        "Option<&CollisionPairTest2D>",
        Borrowed,
        Contract::BorrowedReturn
    ),
    generated!(
        "get_collision_pair_test3d",
        "Option<&CollisionPairTest3D>",
        Borrowed,
        Contract::BorrowedReturn
    ),
    generated!(
        "get_collision_support2d",
        "Option<&CollisionSupport2D>",
        Borrowed,
        Contract::BorrowedReturn
    ),
    generated!(
        "get_collision_support3d",
        "Option<&CollisionSupport3D>",
        Borrowed,
        Contract::BorrowedReturn
    ),
    generated!(
        "get_audio_decode_slot",
        "Option<&HostAudioDecodeFormatCapability>",
        Borrowed,
        Contract::BorrowedReturn
    ),
    generated!(
        "get_particle_format_codec",
        "Option<&ParticleFormatCodec>",
        Borrowed,
        Contract::BorrowedReturn
    ),
    generated!(
        "select_texture_container",
        "Option<&TextureContainer>",
        Borrowed,
        Contract::BorrowedReturn
    ),
    generated!(
        "select_video_resource_url",
        "Option<&VideoResourceUrl>",
        Borrowed,
        Contract::BorrowedReturn
    ),
    generated!(
        "get_tilemap_signals",
        "Option<&TilemapSignals>",
        Borrowed,
        Contract::BorrowedReturn
    ),
    extension_skip!(
        "init_bounds_rectangle_runtime_trait",
        "Option<&BoundsRectangleRuntimeMethods>"
    ),
    extension_skip!(
        "init_transform2d_runtime_trait",
        "Option<&Transform2DRuntimeMethods>"
    ),
    generated!(
        "lerp_effect",
        "Option<&EffectFieldRoles>",
        Borrowed,
        Contract::SliceParam("roles")
    ),
    // Mutable or owned structs, aliases, and returns (28).
    generated!(
        "register_markup_class_styles",
        "&mut MarkupTagRegistry",
        Owned,
        Contract::BorrowedParam {
            parameter: "registry",
            mutable: true,
            nullable: false,
        }
    ),
    generated!(
        "register_markup_named_colors",
        "&mut MarkupTagRegistry",
        Owned,
        Contract::BorrowedParam {
            parameter: "registry",
            mutable: true,
            nullable: false,
        }
    ),
    generated!(
        "register_markup_tag",
        "&mut MarkupTagRegistry",
        Owned,
        Contract::BorrowedParam {
            parameter: "registry",
            mutable: true,
            nullable: false,
        }
    ),
    generated!(
        "register_standard_markup_tags",
        "&mut MarkupTagRegistry",
        Owned,
        Contract::BorrowedParam {
            parameter: "registry",
            mutable: true,
            nullable: false,
        }
    ),
    generated!(
        "create_markup_tag_registry",
        "MarkupTagRegistry",
        Owned,
        Contract::OwnedReturn
    ),
    generated!(
        "acquire_path_mesh",
        "&mut PathMeshPool",
        Owned,
        Contract::BorrowedParam {
            parameter: "pool",
            mutable: true,
            nullable: false,
        }
    ),
    generated!(
        "acquire_path_mesh_typed",
        "&mut PathMeshPool",
        Owned,
        Contract::BorrowedParam {
            parameter: "pool",
            mutable: true,
            nullable: false,
        }
    ),
    generated!(
        "release_path_mesh",
        "&mut PathMeshPool",
        Owned,
        Contract::BorrowedParam {
            parameter: "pool",
            mutable: true,
            nullable: false,
        }
    ),
    generated!(
        "release_path_mesh_typed",
        "&mut PathMeshPool",
        Owned,
        Contract::BorrowedParam {
            parameter: "pool",
            mutable: true,
            nullable: false,
        }
    ),
    generated!(
        "write_shape_geometry_command_end",
        "&mut ShapeGeometryEnd",
        Owned,
        Contract::BorrowedParam {
            parameter: "out",
            mutable: true,
            nullable: false,
        }
    ),
    generated!(
        "set_text_layout_measure_provider",
        "&mut TextLayoutMeasureState",
        Owned,
        Contract::BorrowedParam {
            parameter: "state",
            mutable: true,
            nullable: false,
        }
    ),
    generated!(
        "add_node_color_adjustment",
        "AdjustmentRef",
        Owned,
        Contract::ClonedParam("adjustment")
    ),
    generated!(
        "register_skeleton_2d_constraint_solver",
        "Skeleton2DConstraintSolver",
        Owned,
        Contract::ClonedParam("solve")
    ),
    generated!(
        "get_skeleton_2d_constraint_solver",
        "Option<Skeleton2DConstraintSolver>",
        Owned,
        Contract::OwnedReturn
    ),
    generated!(
        "explain_skeleton_2d_channel_interpolation",
        "Option<Skeleton2DCoercedInterpolation>",
        Owned,
        Contract::OwnedReturn
    ),
    generated!(
        "build_path_morph",
        "PathMorphBuildResult",
        Owned,
        Contract::OwnedReturn
    ),
    generated!(
        "build_stroke_path_geometry",
        "StrokePathGeometry",
        Owned,
        Contract::OwnedReturn
    ),
    generated!(
        "write_binary_file_chunks",
        "ByteChunkStream",
        Owned,
        Contract::TakenParam("chunks")
    ),
    generated!(
        "set_log_sink",
        "Option<LogSink>",
        Owned,
        Contract::ClonedParam("sink")
    ),
    generated!(
        "register_skeleton_2d_json_analyzer",
        "Detector",
        Owned,
        Contract::CallbackParam("detect")
    ),
    ownership_skip!("send_ipc_message", "IpcArguments", Owned),
    generated!(
        "find_nodes_in_marquee_selection",
        "Option<MarqueeSelectionMode>",
        Owned,
        Contract::CheckedEnumParam("mode")
    ),
    generated!(
        "create_canvas_surface_from_native_handle",
        "Option<NativeSurfaceHandle>",
        Owned,
        Contract::NativeSurfaceParam("handle")
    ),
    generated!(
        "create_animation_state_machine",
        "Option<StateRef>",
        Owned,
        Contract::OwnedReturn
    ),
    generated!(
        "transition_animation_state_machine",
        "StateRef",
        Owned,
        Contract::BorrowedParam {
            parameter: "machine",
            mutable: true,
            nullable: false,
        }
    ),
    generated!(
        "register_particle_format",
        "ParticleFormatCodec",
        Owned,
        Contract::ClonedParam("codec")
    ),
    generated!(
        "create_animation_channel",
        "TargetRef",
        Owned,
        Contract::ClonedParam("target_ref")
    ),
    generated!(
        "find_requirement_catalog_entries",
        "RequirementFacet",
        Owned,
        Contract::CopiedParam("facet")
    ),
    generated!(
        "create_tween_timer",
        "Tween<TimerTarget>",
        Owned,
        Contract::OwnedReturn
    ),
    // Arc/Ref carriers (20).
    generated!(
        "disable_text_label_guards",
        "&Ref<TextLayoutContext>",
        Shared,
        Contract::BorrowedParam {
            parameter: "context",
            mutable: false,
            nullable: false,
        }
    ),
    generated!(
        "enable_text_label_guards",
        "&Ref<TextLayoutContext>",
        Shared,
        Contract::BorrowedParam {
            parameter: "context",
            mutable: false,
            nullable: false,
        }
    ),
    generated!(
        "create_rich_text",
        "Option<Ref<TextLayoutContext>>",
        Shared,
        Contract::ClonedParam("layout_context")
    ),
    generated!(
        "create_text_label",
        "Option<Ref<TextLayoutContext>>",
        Shared,
        Contract::ClonedParam("layout_context")
    ),
    generated!(
        "create_bitmap_from_image_source",
        "&Arc<HostImageSource>",
        Shared,
        Contract::BorrowedParam {
            parameter: "source",
            mutable: false,
            nullable: false,
        }
    ),
    generated!(
        "explain_bitmap_readback",
        "&Arc<HostImageSource>",
        Shared,
        Contract::BorrowedParam {
            parameter: "source",
            mutable: false,
            nullable: false,
        }
    ),
    generated!(
        "create_image_resource",
        "Arc<HostImageSource>",
        Shared,
        Contract::ClonedParam("image")
    ),
    generated!(
        "initialize_glyph_rasterizer_backend_from_glyph_outline_source",
        "Arc<GlyphOutlineSource>",
        Shared,
        Contract::ClonedParam("source")
    ),
    generated!(
        "allocate_glyph_rasterizer_backend_from_glyph_outline_source",
        "Arc<GlyphOutlineSource>",
        Shared,
        Contract::ClonedParam("source")
    ),
    generated!(
        "create_skeleton_2d_draw_order_animation_target",
        "&Ref<Vec<Option<NodeRef>>>",
        Shared,
        Contract::BorrowedParam {
            parameter: "nodes",
            mutable: false,
            nullable: false,
        }
    ),
    generated!(
        "create_skeleton_2d_draw_order_channel",
        "&Ref<Vec<Option<NodeRef>>>",
        Shared,
        Contract::BorrowedParam {
            parameter: "nodes",
            mutable: false,
            nullable: false,
        }
    ),
    generated!(
        "set_node_color_adjustments",
        "Option<Ref<Vec<AdjustmentRef>>>",
        Shared,
        Contract::ClonedParam("value")
    ),
    generated!(
        "get_node_color_adjustments",
        "Option<Ref<Vec<AdjustmentRef>>>",
        Shared,
        Contract::OwnedReturn
    ),
    generated!(
        "load_video_resource_from_blob",
        "&Arc<Blob>",
        Shared,
        Contract::BorrowedParam {
            parameter: "blob",
            mutable: false,
            nullable: false,
        }
    ),
    generated!(
        "create_compressed_image_resource",
        "Arc<CompressedImageData>",
        Shared,
        Contract::ClonedParam("compressed")
    ),
    generated!(
        "register_rive_core_object_handler",
        "Arc<RiveCoreObjectHandler>",
        Shared,
        Contract::ClonedParam("importer")
    ),
    generated!(
        "register_spritesheet_format",
        "Arc<SpritesheetFormatEntry>",
        Shared,
        Contract::ClonedParam("entry")
    ),
    generated!(
        "get_spritesheet_format",
        "Option<Arc<SpritesheetFormatEntry>>",
        Shared,
        Contract::OwnedReturn
    ),
    generated!(
        "register_texture_atlas_format",
        "Arc<TextureAtlasFormatEntry>",
        Shared,
        Contract::ClonedParam("entry")
    ),
    generated!(
        "get_texture_atlas_format",
        "Option<Arc<TextureAtlasFormatEntry>>",
        Shared,
        Contract::OwnedReturn
    ),
    // Guard state params (8).
    generated!(
        "apply_animation_clip_to_skeleton_2d",
        "&Skeleton2DGuardState",
        Guard,
        Contract::BorrowedParam {
            parameter: "guards",
            mutable: false,
            nullable: false,
        }
    ),
    generated!(
        "compute_skeleton_2d_bounding_box_attachment_vertices",
        "&Skeleton2DGuardState",
        Guard,
        Contract::BorrowedParam {
            parameter: "guards",
            mutable: false,
            nullable: false,
        }
    ),
    generated!(
        "deform_skeleton_2d_path_attachment",
        "&Skeleton2DGuardState",
        Guard,
        Contract::BorrowedParam {
            parameter: "guards",
            mutable: false,
            nullable: false,
        }
    ),
    generated!(
        "skin_skeleton_2d_attachment_points",
        "&Skeleton2DGuardState",
        Guard,
        Contract::BorrowedParam {
            parameter: "guards",
            mutable: false,
            nullable: false,
        }
    ),
    generated!(
        "disable_skeleton_2d_guards",
        "&mut Skeleton2DGuardState",
        Guard,
        Contract::BorrowedParam {
            parameter: "state",
            mutable: true,
            nullable: false,
        }
    ),
    generated!(
        "enable_skeleton_2d_guards",
        "&mut Skeleton2DGuardState",
        Guard,
        Contract::BorrowedParam {
            parameter: "state",
            mutable: true,
            nullable: false,
        }
    ),
    generated!(
        "disable_text_markup_guards",
        "&mut TextMarkupGuardState",
        Guard,
        Contract::BorrowedParam {
            parameter: "state",
            mutable: true,
            nullable: false,
        }
    ),
    generated!(
        "enable_text_markup_guards",
        "&mut TextMarkupGuardState",
        Guard,
        Contract::BorrowedParam {
            parameter: "state",
            mutable: true,
            nullable: false,
        }
    ),
    // Signal and SignalSlot carriers (6).
    closure_deferred!("connect_signal_at_frame_rate", "&Signal<FrameTick>", Signal),
    generated!(
        "enable_clock_signals",
        "Signal<FrameTick>",
        Signal,
        Contract::OwnedReturn
    ),
    generated!(
        "on_tray_balloon_event",
        "SignalSlot<TrayBalloonEvent>",
        Signal,
        Contract::CallbackParam("listener")
    ),
    generated!(
        "on_tray_drop",
        "SignalSlot<TrayDropEvent>",
        Signal,
        Contract::CallbackParam("listener")
    ),
    generated!(
        "on_tray_interaction",
        "SignalSlot<TrayInteractionEvent>",
        Signal,
        Contract::CallbackParam("listener")
    ),
    generated!(
        "on_tray_menu_selection",
        "SignalSlot<TrayMenuSelectionEvent>",
        Signal,
        Contract::CallbackParam("listener")
    ),
    // HashMap carriers (6).
    generated!(
        "report_import_diagnostic",
        "Option<HashMap<String, ImportDiagnosticDetailValue>>",
        Map,
        Contract::MapParam {
            parameter: "detail",
            nullable: true,
        }
    ),
    generated!(
        "serialize_log_error",
        "HashMap<String, LogValue>",
        Map,
        Contract::MapReturn
    ),
    unmapped_carrier!("create_child_log_context", "HashMap<String, LogValue>", Map),
    generated!(
        "collect_dragon_bones_section_counts",
        "Option<HashMap<String, usize>>",
        Map,
        Contract::MapReturn
    ),
    generated!(
        "collect_spine_binary_section_counts",
        "Option<HashMap<String, usize>>",
        Map,
        Contract::MapReturn
    ),
    generated!(
        "collect_spine_json_section_counts",
        "Option<HashMap<String, usize>>",
        Map,
        Contract::MapReturn
    ),
    // Slice carriers (8).
    generated!(
        "index_of_bone",
        "&[Bone2D]",
        Slice,
        Contract::SliceParam("bones")
    ),
    generated!(
        "index_of_spine_slot",
        "&[Slot2D]",
        Slice,
        Contract::SliceParam("slots")
    ),
    generated!(
        "migrate_storage",
        "&[&StorageMigration]",
        Slice,
        Contract::SliceParam("migrations")
    ),
    generated!(
        "create_rive_animation_clips",
        "&[Option<Node2DRef>]",
        Slice,
        Contract::SliceParam("nodes")
    ),
    generated!(
        "read_spine_binary_string_reference",
        "&[Option<String>]",
        Slice,
        Contract::StringArrayParam("strings")
    ),
    generated!(
        "get_bitmap_text_pages",
        "&[BitmapTextPage]",
        Slice,
        Contract::SliceReturn
    ),
    generated!(
        "spritesheet_all_formats",
        "&[SpritesheetFormatDescriptor]",
        Slice,
        Contract::SliceReturn
    ),
    generated!(
        "texture_atlas_all_formats",
        "&[TextureAtlasFormatDescriptor]",
        Slice,
        Contract::SliceReturn
    ),
    // Vec carriers (6).
    generated!(
        "read_swf_filter_list",
        "&mut Vec<SwfAdjustmentRef>",
        Vec,
        Contract::VecParam {
            parameter: "out_adjustments",
            owned: false,
            nullable: false,
        }
    ),
    generated!(
        "create_skeleton_2d",
        "Vec<Bone2D>",
        Vec,
        Contract::TakenParam("bones")
    ),
    generated!(
        "report_requirement",
        "Option<&mut Vec<Requirement>>",
        Vec,
        Contract::VecParam {
            parameter: "sink",
            owned: false,
            nullable: true,
        }
    ),
    generated!(
        "build_spine_segment_easings",
        "Option<Vec<EasingFn>>",
        Vec,
        Contract::VecReturn
    ),
    generated!(
        "build_spine_binary_segment_easings",
        "Option<Vec<EasingFn>>",
        Vec,
        Contract::VecReturn
    ),
    generated!(
        "build_tilemap_layers_from_tiled",
        "Option<Vec<TilemapData>>",
        Vec,
        Contract::VecReturn
    ),
];

const PRE_OPAQUE_HANDLE_GENERATED_SOURCES: usize = 3278;
const PRE_OPAQUE_HANDLE_SKIPPED_SOURCES: usize = 805;
// the residual skip work promotes eleven of the residual pre-residual-skip skips. Its own census test pins the exact names;
// this keeps the opaque handle work's historical delta additive when the suites run together.
const RESIDUAL_SKIP_GENERATED_SOURCES: usize = 11;
// the bitmap region work adds one TypeScript-public source, `share_bitmap`, which generates; it widens the total
// and the generated set without touching the opaque handle work's own delta.
const BITMAP_REGION_GENERATED_SOURCES: usize = 1;
// the interaction signal work scans flight-interaction: all 60 new public sources generate, `set_node_hit_area`
// through the HitArea variant constructors. the residual skip work's census test pins the names.
const INTERACTION_SIGNAL_GENERATED_SOURCES: usize = 60;
const INTERACTION_SIGNAL_SKIPPED_SOURCES: usize = 0;
// The wgpu backend scan's generated sources, less the fixed-kind wgpu node renderer registrars that
// the kind-taking registrar with a borrowed built-in renderer handle replaced.
const BACKEND_SCAN_GENERATED_SOURCES: usize =
    168 - REMOVED_FIXED_KIND_RENDERER_REGISTRARS + HOST_SDL_SCAN_GENERATED_SOURCES;
const BACKEND_SCAN_SKIPPED_SOURCES: usize = 64 + HOST_SDL_SCAN_SKIPPED_SOURCES;
// The WGPU custom-draw commands that take a custom draw's borrow, their detached recorder forms,
// and the recorder's create and encode: the generator cannot lower a borrowed draw, so the custom
// draw C bridge calls the recorder forms by hand under the draw token.
const WGPU_CUSTOM_DRAW_BRIDGED_SKIPPED_SOURCES: usize = 24;
const BACKEND_SCAN_MONOMORPHIZED_EXTRAS: usize = 8 + HOST_SDL_SCAN_MONOMORPHIZED_EXTRAS;
// The host-sdl build also scans the GL backend crates through the SDL host section: 172
// TypeScript-public sources generate, 82 are public backend, safety or host-seam policy skips, 99
// are non-public, and 4 more monomorphized extras emit. Every other build adds none.
const HOST_SDL_SCAN_GENERATED_SOURCES: usize = if cfg!(feature = "host-sdl") { 172 } else { 0 };
const HOST_SDL_SCAN_SKIPPED_SOURCES: usize = if cfg!(feature = "host-sdl") { 181 } else { 0 };
const HOST_SDL_SCAN_MONOMORPHIZED_EXTRAS: usize = if cfg!(feature = "host-sdl") { 4 } else { 0 };
// The TypeScript-root census fixed scanner discovery (braced, globbed and renamed crate-root
// re-exports, contract-only TypeScript-root functions, library files named like tests, and string
// or char literals that hid later functions from brace counting). It adds these sources.
// One hundred thirty-five of them are explicit-state seam constructors and producers: non-public,
// generated, never skipped.
const ROOT_DISCOVERY_GENERATED_SOURCES: usize =
    1452 + STATE_SEAM_SOURCES - CANONICAL_CARRIER_SKIPPED_SOURCES;
// Canonical carriers have no borrowed `&T` return or `&[&T]` element form; these three sources
// became actionable skips when C began holding them only as their one shared handle.
const CANONICAL_CARRIER_SKIPPED_SOURCES: usize = 3;
const STATE_SEAM_SOURCES: usize = 135;
const ROOT_DISCOVERY_SKIPPED_SOURCES: usize = 366 + CANONICAL_CARRIER_SKIPPED_SOURCES;
const ROOT_DISCOVERY_MONOMORPHIZED_EXTRAS: usize = 142;
#[allow(dead_code)]
const ROOT_DISCOVERY_PUBLIC_SOURCES: usize = 1503;
#[allow(dead_code)]
const ROOT_DISCOVERY_NON_PUBLIC_SOURCES: usize = 315;
#[allow(dead_code)]
const ROOT_DISCOVERY_NON_PUBLIC_GENERATED: usize = STATE_SEAM_SOURCES;
// Of the 54 public skips discovery adds, 11 are ownership policy and 43 are actionable lowering
// gaps, each recorded in the root census residual.
#[allow(dead_code)]
const ROOT_DISCOVERY_PUBLIC_POLICY_SKIPS: usize = 11;
#[allow(dead_code)]
const ROOT_DISCOVERY_PUBLIC_ACTIONABLE_SKIPS: usize = 40 + CANONICAL_CARRIER_SKIPPED_SOURCES;

// The producer fixed point also finds pre-opaque-handle wrappers that consumed boxes no public wrapper
// could produce. They are removals from the baseline generated set, not members of the original
// opaque-fallback skip inventory. create_animation_clip and explain_host_capability_slot left this
// set once C could build their owned channel and backend lists, and create_skin_2d once its wrapper
// copied its scalar streams from C pointers.
const OPAQUE_HANDLE_BASELINE_GENERATED_OWNERSHIP_SKIPS: &[&str] = &[];

const PRE_OPAQUE_HANDLE_EXTENSION_POLICY_SKIPS: &[&str] = &[];
const PRE_OPAQUE_HANDLE_OWNERSHIP_POLICY_SKIPS: &[&str] = &[];
const PRE_OPAQUE_HANDLE_SAFETY_POLICY_SKIPS: &[&str] = &[];

fn generated_wrappers() -> &'static str {
    crate::generated("ffi_generated.rs")
}

fn generated_header() -> &'static str {
    crate::generated("flight_ffi.h")
}

fn generated_stats() -> &'static str {
    crate::generated("ffi_stats.txt")
}

// The GL-only scan had one unused skip before the two native device reads landed.
// Account for the one additional slot only while both queries lack a device provider.
fn gl_device_snapshot_skip_delta(stats: &str) -> usize {
    if !cfg!(feature = "gl")
        || cfg!(any(
            feature = "host-headless",
            feature = "host-sdl",
            feature = "host-winit",
            feature = "caller-wgpu"
        ))
    {
        return 0;
    }
    let queries = ["get_wgpu_device_downlevel_flags", "get_wgpu_device_limits"];
    usize::from(queries.iter().all(|query| {
        let decision = format!("no_ts_public_export({query})");
        stats.lines().any(|line| {
            line.strip_prefix("  skip:")
                .and_then(|row| row.strip_suffix(&decision))
                .is_some_and(|count| count.trim() == "1")
        })
    }))
}

fn source_census(stats: &str) -> (usize, usize, usize) {
    let line = stats.lines().next().expect("FFI source census line");
    let line = line
        .strip_prefix("FFI source decisions: ")
        .expect("FFI source census prefix");
    let (total, line) = line.split_once(" total, ").expect("total source census");
    let (generated, skipped) = line
        .split_once(" generated, ")
        .expect("generated source census");
    let skipped = skipped
        .strip_suffix(" skipped")
        .expect("skipped source census");
    return (
        total.parse().unwrap(),
        generated.parse().unwrap(),
        skipped.parse().unwrap(),
    );
}

fn wrapper_census(stats: &str) -> (usize, usize, usize) {
    let line = stats.lines().nth(1).expect("FFI wrapper census line");
    let line = line
        .strip_prefix("FFI emitted wrappers: ")
        .expect("FFI wrapper census prefix");
    let (total, line) = line.split_once(" total, ").expect("total wrapper census");
    let (sources, extras) = line
        .split_once(" generated sources, ")
        .expect("source wrapper census");
    let extras = extras
        .strip_suffix(" monomorphized extras")
        .expect("extra wrapper census");
    return (
        total.parse().unwrap(),
        sources.parse().unwrap(),
        extras.parse().unwrap(),
    );
}

fn policy_decisions(stats: &str) -> Vec<String> {
    let mut decisions = Vec::new();
    for line in stats.lines() {
        let Some(rest) = line.strip_prefix("  skip:") else {
            continue;
        };
        let start = [
            "extension_policy_skip(",
            "ownership_policy_skip(",
            "safety_policy_skip(",
        ]
        .into_iter()
        .find_map(|needle| rest.find(needle));
        let Some(start) = start else {
            continue;
        };
        let count: usize = rest[..start].trim().parse().expect("policy decision count");
        assert_eq!(
            count, 1,
            "policy decisions must identify one source: {line}"
        );
        decisions.push(rest[start..].to_string());
    }
    return decisions;
}

fn insert_policy(expected: &mut BTreeSet<String>, category: &str, names: &[&str]) {
    for name in names {
        assert!(
            expected.insert(format!("{category}({name})")),
            "duplicate declared policy decision {category}({name})"
        );
    }
}

fn generator_source() -> &'static str {
    include_str!("../build.rs")
}

fn opaque_handle_failure_heading(source: &str, stats: &str) -> &'static str {
    if source.contains("const SKIP_TYPES:")
        || stats.contains("skip_type_param(")
        || stats.contains("skip_type_return(")
    {
        return "EXPECTED PRE-OPAQUE-HANDLE ACCEPTANCE FAILURE";
    }
    if !source.contains("static PRODUCIBLE_TYPES:") {
        return "EXPECTED OPAQUE HANDLE CENSUS SAFETY REPAIR FAILURE";
    }
    return "OPAQUE HANDLE CENSUS ACCEPTANCE FAILURE";
}

fn wrapper_block<'a>(wrappers: &'a str, symbol: &str) -> Option<&'a str> {
    let marker = format!("pub unsafe extern \"C\" fn {symbol}(");
    let start = wrappers.find(&marker)?;
    let rest = &wrappers[start..];
    let end = rest.find("\n}\n").map_or(rest.len(), |index| index + 3);
    Some(&rest[..end])
}

fn header_entry<'a>(header: &'a str, symbol: &str) -> Option<(&'a str, Option<&'a str>)> {
    let needle = format!(" {symbol}(");
    let lines: Vec<&str> = header.lines().collect();
    let index = lines.iter().position(|line| line.contains(&needle))?;
    let comment = index
        .checked_sub(1)
        .and_then(|previous| lines[previous].starts_with("/*").then_some(lines[previous]));
    Some((lines[index], comment))
}

fn push_error(errors: &mut Vec<String>, condition: bool, message: impl FnOnce() -> String) {
    if !condition {
        errors.push(message());
    }
}

fn parameter_clone_count(block: &str, parameter: &str) -> usize {
    let direct = format!("(*{parameter}).clone()");
    let cast = format!("(*({parameter} as *const ");
    return block
        .lines()
        .filter(|line| {
            line.contains(&direct)
                || line
                    .find(&cast)
                    .is_some_and(|start| line[start..].contains(")).clone()"))
        })
        .count();
}

fn assert_owned_return(candidate: &Candidate, block: &str, header: &str, errors: &mut Vec<String>) {
    let symbol = format!("flight_{}", candidate.function);
    push_error(errors, block.contains("Box::into_raw(Box::new("), || {
        format!(
            "{} ({}) does not box its owned return",
            candidate.function, candidate.carrier
        )
    });
    let Some((_, comment)) = header_entry(header, &symbol) else {
        return;
    };
    let comment = comment.unwrap_or("");
    push_error(
        errors,
        comment.starts_with("/* Caller owns the return value; call "),
        || {
            format!(
                "{} ({}) lacks the caller-owns header comment",
                candidate.function, candidate.carrier
            )
        },
    );
    let Some(free) = comment
        .split_once("; call ")
        .and_then(|(_, rest)| rest.strip_suffix(" when done. */"))
    else {
        return;
    };
    push_error(errors, header.contains(&format!("void {free}(")), || {
        format!("{} names missing paired free {free}", candidate.function)
    });
    push_error(
        errors,
        generated_wrappers().contains(&format!("fn {free}(")),
        || {
            format!(
                "{} names unimplemented paired free {free}",
                candidate.function
            )
        },
    );
}

fn assert_result_accessors(function: &str, require_key: bool, errors: &mut Vec<String>) {
    let wrappers = generated_wrappers();
    let prefix = format!("flight_{function}_result_");
    for suffix in ["len", "get", "free"] {
        push_error(
            errors,
            wrappers.contains(&format!("fn {prefix}{suffix}(")),
            || format!("{function} lacks its {prefix}{suffix} accessor"),
        );
    }
    if require_key {
        push_error(
            errors,
            wrappers.contains(&format!("fn {prefix}get_key("))
                || wrappers.contains(&format!("fn {prefix}keys(")),
            || format!("{function} lacks a map key accessor"),
        );
    }
}

#[test]
fn opaque_handle_inventory_is_exact_unique_and_complete() {
    assert_eq!(
        OPAQUE_HANDLE_CANDIDATES.len(),
        120,
        "the opaque handle work inventory omission"
    );

    let mut names = BTreeSet::new();
    for candidate in OPAQUE_HANDLE_CANDIDATES {
        assert!(
            names.insert(candidate.function),
            "duplicate the opaque handle work inventory entry {}",
            candidate.function
        );
        assert!(!candidate.carrier.is_empty());
    }

    let counts: BTreeMap<Group, usize> =
        OPAQUE_HANDLE_CANDIDATES
            .iter()
            .fold(BTreeMap::new(), |mut counts, candidate| {
                *counts.entry(candidate.group).or_default() += 1;
                counts
            });
    assert_eq!(
        counts,
        BTreeMap::from([
            (Group::Borrowed, 37),
            (Group::Owned, 29),
            (Group::Shared, 20),
            (Group::Guard, 8),
            (Group::Signal, 6),
            (Group::Map, 6),
            (Group::Slice, 8),
            (Group::Vec, 6),
        ])
    );
    assert_eq!(
        OPAQUE_HANDLE_CANDIDATES
            .iter()
            .filter(|candidate| candidate.outcome == Outcome::Generated)
            .count(),
        115
    );
    assert_eq!(
        OPAQUE_HANDLE_CANDIDATES
            .iter()
            .filter(|candidate| candidate.outcome == Outcome::ExtensionPolicySkip)
            .count(),
        2
    );
    assert_eq!(
        OPAQUE_HANDLE_CANDIDATES
            .iter()
            .filter(|candidate| candidate.outcome == Outcome::OwnershipPolicySkip)
            .count(),
        1
    );
    assert_eq!(
        OPAQUE_HANDLE_CANDIDATES
            .iter()
            .filter(|candidate| candidate.outcome == Outcome::ClosureDeferred)
            .count(),
        1
    );
    assert_eq!(
        OPAQUE_HANDLE_CANDIDATES
            .iter()
            .filter(|candidate| candidate.outcome == Outcome::UnmappedCarrier)
            .count(),
        1
    );
}

#[test]
fn opaque_handle_source_decisions_stay_within_their_ledger_bounds() {
    let stats = generated_stats();
    let heading = opaque_handle_failure_heading(generator_source(), stats);
    let generated_additions = OPAQUE_HANDLE_CANDIDATES
        .iter()
        .filter(|candidate| candidate.outcome == Outcome::Generated)
        .count();
    let generated_removals = OPAQUE_HANDLE_BASELINE_GENERATED_OWNERSHIP_SKIPS.len();
    let expected_generated = PRE_OPAQUE_HANDLE_GENERATED_SOURCES + generated_additions
        - generated_removals
        + RESIDUAL_SKIP_GENERATED_SOURCES
        + BITMAP_REGION_GENERATED_SOURCES
        + INTERACTION_SIGNAL_GENERATED_SOURCES
        + BACKEND_SCAN_GENERATED_SOURCES
        + ROOT_DISCOVERY_GENERATED_SOURCES;
    // The GL scan without SDL also sees the borrowed GL and WGPU blend constant, GL stencil
    // reference, GL batch draw and explain, and WGPU immediate commands and their detached recorder
    // forms, and the WGPU caller-owned target draw bracket and its recorder. Only count these while the draw-token
    // bridges own them.
    let bridged_command_skips = if cfg!(feature = "gl") && !cfg!(feature = "host-sdl") {
        [
            "no_ts_public_export(begin_wgpu_custom_render_target_draw)",
            "no_ts_public_export(create_wgpu_custom_render_target_recorder)",
            "no_ts_public_export(end_wgpu_custom_render_target_draw)",
            "no_ts_public_export(draw_gl_custom_batch)",
            "no_ts_public_export(draw_gl_custom_draw_recorder_batch)",
            "no_ts_public_export(draw_gl_custom_draw_recorder_indexed_batch)",
            "no_ts_public_export(draw_gl_custom_indexed_batch)",
            "no_ts_public_export(explain_gl_custom_draw_batch)",
            "no_ts_public_export(explain_gl_custom_indexed_draw_batch)",
            "no_ts_public_export(set_gl_custom_draw_blend_constant)",
            "no_ts_public_export(set_gl_custom_draw_recorder_blend_constant)",
            "no_ts_public_export(set_gl_custom_draw_recorder_stencil_reference)",
            "no_ts_public_export(set_gl_custom_draw_stencil_reference)",
            "no_ts_public_export(draw_wgpu_custom_batch)",
            "no_ts_public_export(draw_wgpu_custom_draw_recorder_batch)",
            "no_ts_public_export(draw_wgpu_custom_draw_recorder_indexed_batch)",
            "no_ts_public_export(draw_wgpu_custom_indexed_batch)",
            "no_ts_public_export(explain_wgpu_custom_draw_batch)",
            "no_ts_public_export(explain_wgpu_custom_indexed_draw_batch)",
            "no_ts_public_export(set_wgpu_custom_draw_blend_constant)",
            "no_ts_public_export(set_wgpu_custom_draw_immediates)",
            "no_ts_public_export(set_wgpu_custom_draw_recorder_blend_constant)",
            "no_ts_public_export(set_wgpu_custom_draw_recorder_immediates)",
            "no_ts_public_export(set_wgpu_custom_draw_recorder_stencil_reference)",
            "no_ts_public_export(set_wgpu_custom_draw_stencil_reference)",
        ]
        .iter()
        .filter(|reason| {
            stats.lines().any(|line| {
                line.strip_prefix("  skip:")
                    .and_then(|row| row.strip_suffix(**reason))
                    .is_some_and(|count| count.trim() == "1")
            })
        })
        .count()
    } else {
        0
    };
    // The GL scan without SDL also sees the contract-only wgpu device request helpers a native host
    // calls with its adapter before any device exists; TypeScript keeps them off the public lane.
    let device_request_skips = if cfg!(feature = "gl") && !cfg!(feature = "host-sdl") {
        [
            "no_ts_public_export(get_wgpu_requested_features)",
            "no_ts_public_export(get_wgpu_requested_limits)",
        ]
        .iter()
        .filter(|reason| {
            stats.lines().any(|line| {
                line.strip_prefix("  skip:")
                    .and_then(|row| row.strip_suffix(**reason))
                    .is_some_and(|count| count.trim() == "1")
            })
        })
        .count()
    } else {
        0
    };
    // The GL scan without SDL also sees the effect passes that end into a caller's target; each
    // keeps its sibling end bracket's policy skip. Only count these while that policy owns them.
    let effect_pass_to_target_skips = if cfg!(feature = "gl") && !cfg!(feature = "host-sdl") {
        [
            "host_seam_policy_skip(end_gl_effect_pass_to_target: the GL context section restores the effect child-pass bracket)",
            "nested_bracket_policy_skip(end_wgpu_effect_pass_to_target: nested effect pass consumes a caller-owned render-pass borrow)",
        ]
        .iter()
        .filter(|reason| {
            stats.lines().any(|line| {
                line.strip_prefix("  skip:")
                    .and_then(|row| row.strip_suffix(**reason))
                    .is_some_and(|count| count.trim() == "1")
            })
        })
        .count()
    } else {
        0
    };
    let expected_skipped = PRE_OPAQUE_HANDLE_SKIPPED_SOURCES - generated_additions
        + generated_removals
        - RESIDUAL_SKIP_GENERATED_SOURCES
        + INTERACTION_SIGNAL_SKIPPED_SOURCES
        + BACKEND_SCAN_SKIPPED_SOURCES
        + WGPU_CUSTOM_DRAW_BRIDGED_SKIPPED_SOURCES
        + bridged_command_skips
        + device_request_skips
        + effect_pass_to_target_skips
        + ROOT_DISCOVERY_SKIPPED_SOURCES
        + gl_device_snapshot_skip_delta(stats);
    // The ledger is a floor on generated sources and wrappers and a ceiling on skips: later work
    // may generate more or skip less without editing it, and the perimeter may grow.
    let (_, generated, skipped) = source_census(stats);
    assert!(
        generated >= expected_generated,
        "{heading}: generated sources fell from {expected_generated} to {generated}"
    );
    assert!(
        skipped <= expected_skipped,
        "{heading}: skipped sources rose from {expected_skipped} to {skipped}"
    );
    let expected_extras =
        97 + BACKEND_SCAN_MONOMORPHIZED_EXTRAS + ROOT_DISCOVERY_MONOMORPHIZED_EXTRAS;
    let (wrappers, wrapper_sources, _) = wrapper_census(stats);
    assert!(
        wrapper_sources >= expected_generated && wrappers >= expected_generated + expected_extras,
        "{heading}: emitted wrappers fell below the ledger: {wrappers} total, {wrapper_sources} generated sources"
    );

    let mut changed_names = BTreeSet::new();
    for candidate in OPAQUE_HANDLE_CANDIDATES
        .iter()
        .filter(|candidate| candidate.outcome != Outcome::ClosureDeferred)
    {
        assert!(
            changed_names.insert(candidate.function),
            "duplicate the opaque handle work changed source {}",
            candidate.function
        );
    }
    for name in OPAQUE_HANDLE_BASELINE_GENERATED_OWNERSHIP_SKIPS.iter() {
        assert!(
            changed_names.insert(name),
            "duplicate the opaque handle work changed source {name}"
        );
    }
    assert_eq!(
        changed_names.len(),
        119,
        "complete the opaque handle work changed-source inventory"
    );

    let mut expected_policy = BTreeSet::new();
    insert_policy(
        &mut expected_policy,
        "extension_policy_skip",
        PRE_OPAQUE_HANDLE_EXTENSION_POLICY_SKIPS,
    );
    insert_policy(
        &mut expected_policy,
        "ownership_policy_skip",
        PRE_OPAQUE_HANDLE_OWNERSHIP_POLICY_SKIPS,
    );
    insert_policy(
        &mut expected_policy,
        "safety_policy_skip",
        PRE_OPAQUE_HANDLE_SAFETY_POLICY_SKIPS,
    );
    for candidate in OPAQUE_HANDLE_CANDIDATES {
        match candidate.outcome {
            Outcome::ExtensionPolicySkip => insert_policy(
                &mut expected_policy,
                "extension_policy_skip",
                &[candidate.function],
            ),
            Outcome::OwnershipPolicySkip => insert_policy(
                &mut expected_policy,
                "ownership_policy_skip",
                &[candidate.function],
            ),
            Outcome::Generated | Outcome::ClosureDeferred | Outcome::UnmappedCarrier => {}
        }
    }
    insert_policy(
        &mut expected_policy,
        "ownership_policy_skip",
        OPAQUE_HANDLE_BASELINE_GENERATED_OWNERSHIP_SKIPS,
    );

    let actual_policy = policy_decisions(stats);
    let actual_unique: BTreeSet<_> = actual_policy.iter().cloned().collect();
    assert_eq!(
        actual_policy.len(),
        actual_unique.len(),
        "duplicate source policy decision"
    );
    assert!(
        expected_policy.is_subset(&actual_unique),
        "{heading}: every the opaque handle work policy decision must remain in the final policy set"
    );

    let wrappers = generated_wrappers();
    let header = generated_header();
    for function in OPAQUE_HANDLE_BASELINE_GENERATED_OWNERSHIP_SKIPS {
        let symbol = format!("flight_{function}");
        assert!(wrapper_block(wrappers, &symbol).is_none());
        assert!(header_entry(header, &symbol).is_none());
        assert!(stats.contains(&format!("ownership_policy_skip({function})")));
    }
}

// Before the opaque handle work lands this test intentionally fails with an "expected pre-opaque-handle" prefix. Inventory
// defects are separate failures in `opaque_handle_inventory_is_exact_unique_and_complete`; once SKIP_TYPES
// disappears, every diagnostic below is a genuine generated-contract regression.
#[test]
fn opaque_handle_generated_surface_satisfies_every_inventory_contract() {
    let wrappers = generated_wrappers();
    let header = generated_header();
    let stats = generated_stats();
    let source = generator_source();
    let mut errors = Vec::new();

    push_error(&mut errors, !source.contains("const SKIP_TYPES:"), || {
        "generator still declares SKIP_TYPES".to_string()
    });
    push_error(&mut errors, !stats.contains("skip_type_param("), || {
        "stats still contain skip_type_param".to_string()
    });
    push_error(&mut errors, !stats.contains("skip_type_return("), || {
        "stats still contain skip_type_return".to_string()
    });

    for candidate in OPAQUE_HANDLE_CANDIDATES {
        let symbol = format!("flight_{}", candidate.function);
        let marker = format!("fn {symbol}(");
        let promoted_by_residual_skip = matches!(
            candidate.function,
            "connect_signal_at_frame_rate" | "create_child_log_context"
        );
        // A lowering gap (not a policy decision) that later work closes generates like any other
        // promoted source; it is checked as emitted, not pinned as skipped.
        let promoted_later = matches!(
            candidate.outcome,
            Outcome::ClosureDeferred | Outcome::UnmappedCarrier
        ) && wrappers.matches(&marker).count() == 1;
        let expected_occurrences = usize::from(
            candidate.outcome == Outcome::Generated || promoted_by_residual_skip || promoted_later,
        );
        push_error(
            &mut errors,
            wrappers.matches(&marker).count() == expected_occurrences,
            || {
                format!(
                    "{} must emit exactly {expected_occurrences} source wrapper(s)",
                    candidate.function
                )
            },
        );
        if promoted_by_residual_skip || promoted_later {
            push_error(&mut errors, header_entry(header, &symbol).is_some(), || {
                format!(
                    "{} was promoted by the residual skip work but lacks a C header entry",
                    candidate.function
                )
            });
            continue;
        }
        if candidate.outcome != Outcome::Generated {
            push_error(
                &mut errors,
                wrapper_block(wrappers, &symbol).is_none(),
                || {
                    format!(
                        "{} must remain a by-design the opaque handle work skip",
                        candidate.function
                    )
                },
            );
            push_error(&mut errors, header_entry(header, &symbol).is_none(), || {
                format!("{} leaked into the C header", candidate.function)
            });
            match candidate.outcome {
                Outcome::ExtensionPolicySkip => push_error(
                    &mut errors,
                    stats.contains(&format!("extension_policy_skip({})", candidate.function)),
                    || {
                        format!(
                            "{} is not classified extension_policy_skip",
                            candidate.function
                        )
                    },
                ),
                Outcome::OwnershipPolicySkip => push_error(
                    &mut errors,
                    stats.contains(&format!("ownership_policy_skip({})", candidate.function)),
                    || {
                        format!(
                            "{} is not classified ownership_policy_skip",
                            candidate.function
                        )
                    },
                ),
                Outcome::ClosureDeferred => push_error(
                    &mut errors,
                    stats.contains("closure_return(Arc<dyn Fn() + Send + Sync>)"),
                    || {
                        format!(
                            "{} is not deferred to the ordinary pre-residual-skip closure-return skip",
                            candidate.function
                        )
                    },
                ),
                Outcome::UnmappedCarrier => push_error(
                    &mut errors,
                    stats.contains("unmapped_param(Option<Option<String>>)")
                        && candidate.function == "create_child_log_context",
                    || {
                        format!(
                            "{} is not pinned to its remaining nested-optional carrier gap",
                            candidate.function
                        )
                    },
                ),
                Outcome::Generated => unreachable!(),
            }
            continue;
        }

        let Some(block) = wrapper_block(wrappers, &symbol) else {
            errors.push(format!(
                "{} ({}) is absent from generated Rust",
                candidate.function, candidate.carrier
            ));
            continue;
        };
        let Some((prototype, comment)) = header_entry(header, &symbol) else {
            errors.push(format!(
                "{} ({}) is absent from the C header",
                candidate.function, candidate.carrier
            ));
            continue;
        };

        match candidate.contract {
            Contract::BorrowedParam {
                parameter,
                mutable,
                nullable,
            } => {
                let pointer = if mutable { "*mut" } else { "*const" };
                push_error(
                    &mut errors,
                    block.contains(&format!("{parameter}: {pointer}")),
                    || {
                        format!(
                            "{} does not lower borrowed {} as {pointer}",
                            candidate.function, candidate.carrier
                        )
                    },
                );
                push_error(
                    &mut errors,
                    !block.contains(&format!("Box::from_raw({parameter}")),
                    || format!("{} consumes borrowed {parameter}", candidate.function),
                );
                if nullable {
                    push_error(
                        &mut errors,
                        block.contains(&format!("{parameter}.is_null()")),
                        || format!("{} loses nullable {parameter}", candidate.function),
                    );
                }
            }
            Contract::CallbackParam(parameter) => {
                push_error(
                    &mut errors,
                    [
                        format!("{parameter}_fn: Option<extern \"C\" fn("),
                        format!("let Some({parameter}_fn) = {parameter}_fn else {{"),
                        format!("{parameter}_ctx: *mut std::ffi::c_void"),
                        format!("{parameter}_release: Option<extern \"C\" fn(*mut std::ffi::c_void)>"),
                        format!(
                            "FfiSignalCallbackRelease {{ ctx: {parameter}_ctx as usize, release: {parameter}_release }}"
                        ),
                    ]
                    .iter()
                    .all(|needle| block.contains(needle.as_str())),
                    || {
                        format!(
                            "{} does not lower callback {parameter} to a released fn/ctx/release triple",
                            candidate.function
                        )
                    },
                );
            }
            Contract::ClonedParam(parameter) => {
                push_error(
                    &mut errors,
                    parameter_clone_count(block, parameter) == 1
                        && !block.contains(&format!("Box::from_raw({parameter}")),
                    || {
                        format!(
                            "{} does not clone shared parameter {parameter}",
                            candidate.function
                        )
                    },
                );
                push_error(
                    &mut errors,
                    prototype.contains("cloned; caller retains its handle"),
                    || format!("{} lacks its cloned-handle comment", candidate.function),
                );
            }
            Contract::CopiedParam(parameter) => {
                push_error(
                    &mut errors,
                    !block.contains(&format!("Box::from_raw({parameter}"))
                        && !prototype.contains("ownership transferred"),
                    || format!("{} consumes Copy parameter {parameter}", candidate.function),
                );
            }
            Contract::CheckedEnumParam(parameter) => {
                push_error(
                    &mut errors,
                    block.contains("ffi_enum_from_u32!")
                        && !block.contains("transmute")
                        && block.contains(parameter),
                    || {
                        format!(
                            "{} does not check enum parameter {parameter}",
                            candidate.function
                        )
                    },
                );
            }
            Contract::BorrowedReturn => {
                push_error(
                    &mut errors,
                    block
                        .lines()
                        .next()
                        .is_some_and(|line| line.contains("-> *const"))
                        && !block.contains("Box::into_raw"),
                    || format!("{} does not return a borrowed pointer", candidate.function),
                );
                push_error(
                    &mut errors,
                    comment.is_some_and(|line| line.contains("Borrowed return; do not free")),
                    || format!("{} lacks its borrowed-return comment", candidate.function),
                );
            }
            Contract::OwnedReturn => {
                assert_owned_return(candidate, block, header, &mut errors);
            }
            Contract::MapReturn => {
                assert_owned_return(candidate, block, header, &mut errors);
                assert_result_accessors(candidate.function, true, &mut errors);
            }
            Contract::NativeSurfaceParam(parameter) => {
                push_error(
                    &mut errors,
                    block.contains(&format!(
                        "{parameter}: *const flight_sdk::Ref<flight_sdk::CanvasSurface>"
                    )) && block.contains(&format!("if {parameter}.is_null()"))
                        && block.contains("flight_sdk::get_surface_handle(")
                        && block.contains(&format!("drop(ffi_surface_guard_{parameter});"))
                        && !block.contains(&format!("Box::from_raw({parameter}"))
                        && !prototype.contains("ownership transferred"),
                    || {
                        format!(
                            "{} does not borrow a CanvasSurface and clone its private native identity",
                            candidate.function
                        )
                    },
                );
                push_error(
                    &mut errors,
                    header.contains(
                        "The handle parameter is a borrowed CanvasSurface carrier. The wrapper clones its private NativeSurfaceHandle for the new surface",
                    ),
                    || {
                        format!(
                            "{} lacks its borrowed native surface lifetime contract",
                            candidate.function
                        )
                    },
                );
            }
            Contract::SliceParam(parameter) => {
                push_error(
                    &mut errors,
                    block.contains(&format!("{parameter}_ptr: *const"))
                        && block.contains(&format!("{parameter}_len: usize"))
                        && block.contains("ffi_slice_from_raw_parts"),
                    || {
                        format!(
                            "{} does not lower {} to a borrowed ptr+len pair",
                            candidate.function, candidate.carrier
                        )
                    },
                );
            }
            Contract::StringArrayParam(parameter) => {
                push_error(
                    &mut errors,
                    block.contains(&format!("{parameter}_ptr: *const *const std::ffi::c_char"))
                        && block.contains(&format!("{parameter}_len: usize"))
                        && block.contains("c_string_array(")
                        && !block.contains("as *const Option<String>")
                        && !block.contains("as *const String"),
                    || {
                        format!(
                            "{} does not copy {} from a C string array",
                            candidate.function, candidate.carrier
                        )
                    },
                );
            }
            Contract::SliceReturn => {
                push_error(
                    &mut errors,
                    block
                        .lines()
                        .next()
                        .is_some_and(|line| line.contains("-> *const"))
                        && block
                            .lines()
                            .next()
                            .is_some_and(|line| line.contains("*mut usize"))
                        && block.contains(".as_ptr()")
                        && !block.contains("Box::into_raw"),
                    || {
                        format!(
                            "{} does not lower its borrowed slice return to ptr+len",
                            candidate.function
                        )
                    },
                );
                push_error(
                    &mut errors,
                    comment.is_some_and(|line| line.contains("Borrowed return; do not free")),
                    || format!("{} lacks its borrowed-slice comment", candidate.function),
                );
            }
            Contract::VecParam {
                parameter,
                owned,
                nullable,
            } => {
                if owned {
                    push_error(
                        &mut errors,
                        block.contains(&format!("Box::from_raw({parameter}"))
                            && prototype.contains("ownership transferred"),
                        || {
                            format!(
                                "{} does not consume owned Vec {parameter}",
                                candidate.function
                            )
                        },
                    );
                } else {
                    push_error(
                        &mut errors,
                        block.contains(&format!("{parameter}: *mut"))
                            && !block.contains(&format!("Box::from_raw({parameter}")),
                        || {
                            format!(
                                "{} does not borrow mutable Vec {parameter}",
                                candidate.function
                            )
                        },
                    );
                    if nullable {
                        push_error(
                            &mut errors,
                            block.contains(&format!("{parameter}.is_null()"))
                                || (candidate.function == "report_requirement"
                                    && block.contains(&format!(
                                        "ffi_requirement_list_values({parameter})"
                                    ))),
                            || format!("{} loses nullable Vec {parameter}", candidate.function),
                        );
                    }
                }
            }
            Contract::TakenParam(parameter) => {
                push_error(
                    &mut errors,
                    block.contains(&format!("Box::from_raw({parameter}"))
                        && prototype.contains("ownership transferred"),
                    || format!("{} does not take owned {parameter}", candidate.function),
                );
            }
            Contract::MapParam {
                parameter,
                nullable,
            } => {
                push_error(
                    &mut errors,
                    block.contains(&format!("Box::from_raw({parameter}"))
                        && prototype.contains("ownership transferred"),
                    || {
                        format!(
                            "{} does not consume owned map {parameter}",
                            candidate.function
                        )
                    },
                );
                if nullable {
                    push_error(
                        &mut errors,
                        block.contains(&format!("{parameter}.is_null()")),
                        || format!("{} loses nullable map {parameter}", candidate.function),
                    );
                }
            }
            Contract::VecReturn => {
                assert_owned_return(candidate, block, header, &mut errors);
                assert_result_accessors(candidate.function, false, &mut errors);
            }
            Contract::ExtensionPolicySkip
            | Contract::OwnershipPolicySkip
            | Contract::ClosureDeferred
            | Contract::UnmappedCarrier => unreachable!(),
        }
    }

    if !errors.is_empty() {
        let heading = opaque_handle_failure_heading(source, stats);
        panic!(
            "{heading} ({} issue(s)):\n{}",
            errors.len(),
            errors.join("\n")
        );
    }
}

const REMOVED_FIXED_KIND_RENDERER_REGISTRARS: usize = 15;
