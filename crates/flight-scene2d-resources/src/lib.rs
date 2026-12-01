//! flight-compiler: target-native

//! Renderer-neutral Scene2D document acquisition, import, slot resolution, and resource loading.

mod built_in_scene2d_document_importers;
mod enable_scene2d_resource_failure_guards;
mod load_scene2d_audio_resources;
mod load_scene2d_image_resources;
mod resolve_scene2d_resources;
mod scene2d_document;
mod scene2d_document_importer_registry;
mod scene2d_document_source;
mod scene2d_resource_diagnostics;
mod scene2d_slot_reference;
mod types;

pub mod contract;

pub use contract::LoadScene2DAudioResourcesOptions;
pub use contract::LoadScene2DImageResourcesOptions;
pub use contract::ResolveScene2DResourcesOptions;
pub use contract::Scene2DAudioResourceLoadProgress;
pub use contract::Scene2DAudioResources;
pub use contract::Scene2DDocument;
pub use contract::Scene2DDocumentFetchFuture;
pub use contract::Scene2DDocumentFetchProgress;
pub use contract::Scene2DDocumentFetcher;
pub use contract::Scene2DDocumentImportContext;
pub use contract::Scene2DDocumentImporter;
pub use contract::Scene2DDocumentImporterEntry;
pub use contract::Scene2DDocumentImporterMatcher;
pub use contract::Scene2DDocumentImporterRegistry;
pub use contract::Scene2DDocumentLoadOptions;
pub use contract::Scene2DImageResourceLoadProgress;
pub use contract::Scene2DImageResources;
pub use contract::Scene2DResourceCoverageCount;
pub use contract::Scene2DResourceCoverageExplanation;
pub use contract::Scene2DResourceFailureClock;
pub use contract::Scene2DResourceFailureGuard;
pub use contract::Scene2DResourceFailureGuardState;
pub use contract::Scene2DResourceFailureGuardStateRef;
pub use contract::Scene2DResourceFailureNotice;
pub use contract::Scene2DResourceFailureOperation;
pub use contract::Scene2DResourceFailureReason;
pub use contract::Scene2DResources;
pub use contract::Scene2DSlotContentResolver;
pub use contract::Scene2DSlotResolution;
pub use contract::are_scene2d_resource_failure_guards_enabled;
pub use contract::create_scene2d_document;
pub use contract::create_scene2d_document_from_bytes;
pub use contract::create_scene2d_document_importer_registry;
pub use contract::create_scene2d_resource_failure_guard_state;
pub use contract::create_scene2d_slot_reference;
pub use contract::disable_scene2d_resource_failure_guards;
pub use contract::enable_scene2d_resource_failure_guards;
pub use contract::explain_scene2d_resource_coverage;
pub use contract::load_scene2d_audio_resources;
pub use contract::load_scene2d_document_from_url;
pub use contract::load_scene2d_image_resources;
pub use contract::register_lottie_scene2d_document_importer;
pub use contract::register_rive_scene2d_document_importer;
pub use contract::register_scene2d_document_importer;
pub use contract::register_svg_scene2d_document_importer;
pub use contract::resolve_scene2d_resources;
pub use contract::set_scene2d_slot_reference_content;
pub use contract::unregister_scene2d_document_importer;
