//! flight-compiler: target-native

mod dialog;
mod file_dialog;
mod host_explain;
mod media_dialog;
mod types;

pub mod contract;

// Public lane: the 15 functions the pinned TS `index.ts` names, the D9e string tables, and the
// types their signatures require. `initialize_file_dialog_handle` stays in `contract`, as in the
// source.
pub use contract::CapturePhotoDialogOptions;
pub use contract::CaptureVideoDialogOptions;
pub use contract::DialogImage;
pub use contract::DialogImageSelection;
pub use contract::DialogPhotoSelection;
pub use contract::DialogProviderFuture;
pub use contract::DialogVideo;
pub use contract::DialogVideoSelection;
pub use contract::DirectoryOpenDialogResult;
pub use contract::FileDialogFilter;
pub use contract::FileDialogHandle;
pub use contract::FileDialogHandleKind;
pub use contract::FileDialogHandleMethods;
pub use contract::FileDialogHandleOperations;
pub use contract::FileDialogHandleSelection;
pub use contract::FileDialogReadBinary;
pub use contract::FileDialogReadText;
pub use contract::FileDialogSelection;
pub use contract::FileDialogWriteBinary;
pub use contract::FileDialogWriteText;
pub use contract::FileOpenDialogResult;
pub use contract::FileSaveDialogResult;
pub use contract::HostDialogCapabilities;
pub use contract::HostDirectoryOpenDialogCapability;
pub use contract::HostFileOpenDialogCapability;
pub use contract::HostFileSaveDialogCapability;
pub use contract::HostImageOpenDialogCapability;
pub use contract::HostMessageDialogCapability;
pub use contract::HostPhotoCaptureDialogCapability;
pub use contract::HostPromptDialogCapability;
pub use contract::HostVideoCaptureDialogCapability;
pub use contract::ImageOpenDialogResult;
pub use contract::MediaCaptureDialogFacingMode;
pub use contract::MessageDialogKind;
pub use contract::MessageDialogOptions;
pub use contract::MessageDialogResult;
pub use contract::OpenDirectoryDialogOptions;
pub use contract::OpenFileDialogOptions;
pub use contract::OpenImageDialogOptions;
pub use contract::PhotoCaptureDialogResult;
pub use contract::PromptDialogOptions;
pub use contract::SaveFileDialogOptions;
pub use contract::VideoCaptureDialogResult;
pub use contract::create_file_dialog_handle;
pub use contract::create_message_dialog_options;
pub use contract::get_file_dialog_handle_kind_string;
pub use contract::get_file_dialog_handle_operations;
pub use contract::get_media_capture_dialog_facing_mode_string;
pub use contract::get_message_dialog_kind_string;
pub use contract::parse_file_dialog_handle_kind;
pub use contract::parse_media_capture_dialog_facing_mode;
pub use contract::parse_message_dialog_kind;
pub use contract::show_capture_photo_dialog;
pub use contract::show_capture_video_dialog;
pub use contract::show_confirm_dialog;
pub use contract::show_error_box;
pub use contract::show_error_dialog;
pub use contract::show_info_dialog;
pub use contract::show_message_dialog;
pub use contract::show_open_directory_dialog;
pub use contract::show_open_file_dialog;
pub use contract::show_open_image_dialog;
pub use contract::show_prompt_dialog;
pub use contract::show_save_file_dialog;
pub use contract::show_warning_dialog;
