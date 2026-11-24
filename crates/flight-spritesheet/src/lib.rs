//! flight-compiler: target-native

mod spritesheet;
mod spritesheet_animation;
mod spritesheet_data;
mod spritesheet_frame;
mod spritesheet_from;
mod spritesheet_player;
mod spritesheet_validation;
mod sugar;
mod types;

pub mod contract;

// Public lane: the functions the pinned TS `index.ts` names, its exported data types, the D9e string
// tables, and the types their signatures require. The construction initializers stay in `contract`.
pub use contract::Spritesheet;
pub use contract::SpritesheetAnimation;
pub use contract::SpritesheetAnimationData;
pub use contract::SpritesheetAnimationDirection;
pub use contract::SpritesheetAnimationFrameNameOptions;
pub use contract::SpritesheetData;
pub use contract::SpritesheetFrame;
pub use contract::SpritesheetFrameData;
pub use contract::SpritesheetFramePattern;
pub use contract::SpritesheetFramePatternName;
pub use contract::SpritesheetFramePatternRegExp;
pub use contract::SpritesheetPlayer;
pub use contract::SpritesheetPlayerPool;
pub use contract::SpritesheetValidationDiagnostic;
pub use contract::SpritesheetValidationSeverity;
pub use contract::acquire_spritesheet_player;
pub use contract::clone_spritesheet;
pub use contract::clone_spritesheet_player;
pub use contract::create_spritesheet;
pub use contract::create_spritesheet_animation;
pub use contract::create_spritesheet_animation_data;
pub use contract::create_spritesheet_animation_from_frame_names;
pub use contract::create_spritesheet_data;
pub use contract::create_spritesheet_frame;
pub use contract::create_spritesheet_frame_data;
pub use contract::create_spritesheet_from_data;
pub use contract::create_spritesheet_from_grid;
pub use contract::create_spritesheet_player;
pub use contract::create_spritesheet_player_pool;
pub use contract::dispose_spritesheet_player;
pub use contract::get_spritesheet_animation;
pub use contract::get_spritesheet_animation_direction_string;
pub use contract::get_spritesheet_data_image_height;
pub use contract::get_spritesheet_data_image_width;
pub use contract::get_spritesheet_data_scale;
pub use contract::get_spritesheet_parse_diagnostic_severity_string;
pub use contract::get_spritesheet_player_frame;
pub use contract::get_spritesheet_player_frame_at;
pub use contract::get_spritesheet_validation_severity_string;
pub use contract::parse_spritesheet_animation_direction;
pub use contract::parse_spritesheet_parse_diagnostic_severity;
pub use contract::parse_spritesheet_validation_severity;
pub use contract::pause_spritesheet_player;
pub use contract::play_spritesheet_animation;
pub use contract::queue_spritesheet_animation;
pub use contract::release_spritesheet_player;
pub use contract::resume_spritesheet_player;
pub use contract::seek_spritesheet_player_to_frame;
pub use contract::seek_spritesheet_player_to_time;
pub use contract::stop_spritesheet_player;
pub use contract::update_spritesheet_player;
pub use contract::validate_spritesheet;
pub use contract::validate_spritesheet_data;
