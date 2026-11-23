//! flight-compiler: target-native

mod host_explain;
mod mediasession;
mod types;

pub mod contract;

// The public lane exposes media-session operations, their payloads and constructors, and the D9e
// string tables. `initialize_media_session_action_signal` stays in `contract`.
pub use contract::HostMediaSessionActionCapability;
pub use contract::HostMediaSessionCapabilities;
pub use contract::HostMediaSessionCapability;
pub use contract::MediaSessionAction;
pub use contract::MediaSessionActionDetails;
pub use contract::MediaSessionActionListener;
pub use contract::MediaSessionActionSignal;
pub use contract::MediaSessionActionUnsubscribe;
pub use contract::MediaSessionArtwork;
pub use contract::MediaSessionClearMetadataOutcome;
pub use contract::MediaSessionClearMetadataReason;
pub use contract::MediaSessionClearPositionStateOutcome;
pub use contract::MediaSessionClearPositionStateReason;
pub use contract::MediaSessionMetadata;
pub use contract::MediaSessionOperationBlockReason;
pub use contract::MediaSessionOperationOutcome;
pub use contract::MediaSessionOperationReason;
pub use contract::MediaSessionPlaybackState;
pub use contract::MediaSessionPositionState;
pub use contract::MediaSessionSetMetadataOutcome;
pub use contract::MediaSessionSetMetadataReason;
pub use contract::MediaSessionSetPlaybackStateOutcome;
pub use contract::MediaSessionSetPlaybackStateReason;
pub use contract::MediaSessionSetPositionStateOutcome;
pub use contract::MediaSessionSetPositionStateReason;
pub use contract::append_media_session_artwork;
pub use contract::attach_media_session_action;
pub use contract::clear_media_session_metadata;
pub use contract::clear_media_session_position_state;
pub use contract::create_default_media_session_metadata;
pub use contract::create_media_session_action_signal;
pub use contract::create_media_session_metadata;
pub use contract::create_media_session_position_state;
pub use contract::destroy_media_session;
pub use contract::detach_media_session_action;
pub use contract::dispose_media_session_action_signal;
pub use contract::get_media_session_action_string;
pub use contract::get_media_session_clear_metadata_reason_string;
pub use contract::get_media_session_clear_position_state_reason_string;
pub use contract::get_media_session_operation_block_reason_string;
pub use contract::get_media_session_operation_reason_string;
pub use contract::get_media_session_playback_state_string;
pub use contract::get_media_session_set_metadata_reason_string;
pub use contract::get_media_session_set_playback_state_reason_string;
pub use contract::get_media_session_set_position_state_reason_string;
pub use contract::parse_media_session_action;
pub use contract::parse_media_session_clear_metadata_reason;
pub use contract::parse_media_session_clear_position_state_reason;
pub use contract::parse_media_session_operation_block_reason;
pub use contract::parse_media_session_operation_reason;
pub use contract::parse_media_session_playback_state;
pub use contract::parse_media_session_set_metadata_reason;
pub use contract::parse_media_session_set_playback_state_reason;
pub use contract::parse_media_session_set_position_state_reason;
pub use contract::set_media_session_metadata;
pub use contract::set_media_session_playback_state;
pub use contract::set_media_session_position_state;
