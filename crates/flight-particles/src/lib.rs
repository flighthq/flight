//! flight-compiler: target-native

mod apply_particle_collisions;
mod apply_particle_forces;
mod curve;
mod particle_emitter_config;
mod particle_emitter_signals;
mod particle_emitter_state;
mod particle_objects_state;
mod particle_spawn_offset;
mod step_particle_objects;
mod sugar;
mod types;
mod update_particle_objects;
mod validate_particle_emitter_config;

pub mod contract;

// Public lane: the names exported by the pinned TS `index.ts`, plus the Rust types and their
// constructors that the public signatures require. Contract-only seams (initialize_*,
// ensure_*_capacity, write_particle_spawn_offset, internal helpers) stay in `contract`.

// types
pub use contract::ColliderMode;
pub use contract::ColorKeyframe;
pub use contract::CurveKeyframe;
pub use contract::EmitterShape;
pub use contract::ForceFalloff;
pub use contract::ParticleBlendMode;
pub use contract::ParticleCollider;
pub use contract::ParticleConfigIssue;
pub use contract::ParticleDeathEvent;
pub use contract::ParticleEmitterCallbacks;
pub use contract::ParticleEmitterConfig;
pub use contract::ParticleEmitterConfigOptions;
pub use contract::ParticleEmitterSignals;
pub use contract::ParticleEmitterState;
pub use contract::ParticleForce;
pub use contract::ParticleObject;
pub use contract::ParticleObjectCallbacks;
pub use contract::ParticleObjectsState;
pub use contract::ParticleObjectsUpdateOptions;
pub use contract::ParticleSpawnEvent;

pub use contract::ATTRACTOR_FORCE_KIND;
pub use contract::CIRCLE_COLLIDER_KIND;
pub use contract::CURL_NOISE_FORCE_KIND;
pub use contract::DRAG_FORCE_KIND;
pub use contract::PLANE_COLLIDER_KIND;
pub use contract::POINT_GRAVITY_WELL_FORCE_KIND;
pub use contract::RECTANGLE_COLLIDER_KIND;
pub use contract::SPHERE_COLLIDER_KIND;
pub use contract::TURBULENCE_FORCE_KIND;
pub use contract::VORTEX_FORCE_KIND;
pub use contract::WIND_FORCE_KIND;

// particleBlendMode — export *
pub use contract::particle_blend_mode_as_str;

// applyParticleCollisions — export *
pub use contract::apply_particle_collisions;
pub use contract::apply_particle_object_collisions;

// applyParticleForces — export *
pub use contract::apply_particle_forces;
pub use contract::apply_particle_object_forces;

// curve — export *
pub use contract::build_particle_color_curve;
pub use contract::build_particle_curve;
pub use contract::lerp_hsv_direct;
pub use contract::lerp_hsv_in_place;
pub use contract::particle_color_curve_from_keyframes;
pub use contract::particle_color_curve_to_keyframes;
pub use contract::particle_curve_from_keyframes;
pub use contract::particle_curve_to_keyframes;
pub use contract::sample_particle_color_curve;
pub use contract::sample_particle_curve;

// particleEmitterConfig — export *
pub use contract::create_particle_emitter_config;
pub use contract::create_particle_emitter_config_options;
pub use contract::get_particle_emitter_config_alpha_end;
pub use contract::get_particle_emitter_config_alpha_start;
pub use contract::get_particle_emitter_config_burst_count;
pub use contract::get_particle_emitter_config_burst_interval;
pub use contract::get_particle_emitter_config_color_end_b;
pub use contract::get_particle_emitter_config_color_end_g;
pub use contract::get_particle_emitter_config_color_end_r;
pub use contract::get_particle_emitter_config_color_end_variance_b;
pub use contract::get_particle_emitter_config_color_end_variance_g;
pub use contract::get_particle_emitter_config_color_end_variance_r;
pub use contract::get_particle_emitter_config_color_start_b;
pub use contract::get_particle_emitter_config_color_start_g;
pub use contract::get_particle_emitter_config_color_start_r;
pub use contract::get_particle_emitter_config_color_start_variance_b;
pub use contract::get_particle_emitter_config_color_start_variance_g;
pub use contract::get_particle_emitter_config_color_start_variance_r;
pub use contract::get_particle_emitter_config_direction_x;
pub use contract::get_particle_emitter_config_direction_y;
pub use contract::get_particle_emitter_config_direction_z;
pub use contract::get_particle_emitter_config_duration;
pub use contract::get_particle_emitter_config_emitter_cone_angle;
pub use contract::get_particle_emitter_config_emitter_depth;
pub use contract::get_particle_emitter_config_emitter_height;
pub use contract::get_particle_emitter_config_emitter_radius;
pub use contract::get_particle_emitter_config_emitter_shape;
pub use contract::get_particle_emitter_config_emitter_width;
pub use contract::get_particle_emitter_config_frame_count;
pub use contract::get_particle_emitter_config_frame_rate;
pub use contract::get_particle_emitter_config_gravity_x;
pub use contract::get_particle_emitter_config_gravity_y;
pub use contract::get_particle_emitter_config_gravity_z;
pub use contract::get_particle_emitter_config_lifetime_max;
pub use contract::get_particle_emitter_config_lifetime_min;
pub use contract::get_particle_emitter_config_loop;
pub use contract::get_particle_emitter_config_max_particles;
pub use contract::get_particle_emitter_config_region_id_max;
pub use contract::get_particle_emitter_config_region_id_min;
pub use contract::get_particle_emitter_config_rotation_speed_max;
pub use contract::get_particle_emitter_config_rotation_speed_min;
pub use contract::get_particle_emitter_config_scale_end;
pub use contract::get_particle_emitter_config_scale_max;
pub use contract::get_particle_emitter_config_scale_min;
pub use contract::get_particle_emitter_config_spawn_rate;
pub use contract::get_particle_emitter_config_speed_max;
pub use contract::get_particle_emitter_config_speed_min;
pub use contract::get_particle_emitter_config_spread;
pub use contract::get_particle_emitter_config_velocity_inheritance;
pub use contract::get_particle_emitter_config_world_space;

// particleEmitterSignals — selective (index.ts exports only enable + get)
pub use contract::enable_particle_emitter_signals;
pub use contract::get_particle_emitter_signals;

// particleEmitterState — selective (index.ts exports only create)
pub use contract::PARTICLE_VELOCITY_STRIDE;
pub use contract::create_particle_emitter_state;

// particleObjectsState — selective (index.ts exports only create)
pub use contract::create_particle_objects_state;

// stepParticleObjects — export *
pub use contract::step_particle_objects;

// updateParticleObjects — export *
pub use contract::is_particle_objects_complete;
pub use contract::update_particle_objects;

// validateParticleEmitterConfig — export *
pub use contract::normalize_particle_emitter_config;
pub use contract::validate_particle_emitter_config;
