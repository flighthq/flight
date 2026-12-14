//! flight-compiler: nullable-options
//! flight-compiler: entity-runtime-state ClipRegionState.state

use std::sync::{Arc, RwLock};

use flight_entity::{EntityRuntimeSlot, Ref, allocate_entity};

use crate::clip_region_state::get_clip_region_state_binding;
use crate::types::ClipRegion;

pub(crate) struct ClipRegionState {
    runtime: EntityRuntimeSlot,
    pub(crate) state: Ref<ClipRegionRuntime>,
}

pub(crate) struct ClipRegionRuntime {
    pub pool: Vec<Ref<ClipRegion>>,
    pub pool_size: usize,
}

pub fn create_clip_region_state() -> Ref<ClipRegionState> {
    let mut out: ClipRegionState = allocate_entity();
    out.state = Arc::new(RwLock::new(ClipRegionRuntime {
        pool: Vec::new(),
        pool_size: 0,
    }));
    return Arc::new(RwLock::new(out));
}

pub fn acquire_clip_region_from_pool() -> Option<Ref<ClipRegion>> {
    let runtime = get_bound_clip_region_runtime();
    let mut runtime = runtime.write().unwrap();
    if runtime.pool_size == 0 {
        return None;
    }
    runtime.pool_size -= 1;
    return Some(runtime.pool[runtime.pool_size].clone());
}

fn clip_region_runtime_contains(runtime: &ClipRegionRuntime, clip: &Ref<ClipRegion>) -> bool {
    for index in 0..runtime.pool_size {
        if Arc::ptr_eq(&runtime.pool[index], clip) {
            return true;
        }
    }
    return false;
}

fn get_bound_clip_region_runtime() -> Ref<ClipRegionRuntime> {
    let binding: Ref<ClipRegionState> = get_clip_region_state_binding();
    let state = binding.read().unwrap();
    return get_clip_region_runtime(&state);
}

fn get_clip_region_runtime(state: &ClipRegionState) -> Ref<ClipRegionRuntime> {
    return state.state.clone();
}

pub fn is_clip_region_released(clip: &Ref<ClipRegion>) -> bool {
    let runtime = get_bound_clip_region_runtime();
    let runtime = runtime.read().unwrap();
    return clip_region_runtime_contains(&runtime, clip);
}

pub fn release_clip_region_to_pool(clip: &Ref<ClipRegion>) {
    let runtime = get_bound_clip_region_runtime();
    let mut runtime = runtime.write().unwrap();
    let index = runtime.pool_size;
    if index < runtime.pool.len() {
        runtime.pool[index] = clip.clone();
    } else {
        runtime.pool.push(clip.clone());
    }
    runtime.pool_size += 1;
}

impl Default for ClipRegionState {
    fn default() -> Self {
        return ClipRegionState {
            runtime: EntityRuntimeSlot::default(),
            state: Arc::new(RwLock::new(ClipRegionRuntime {
                pool: Vec::new(),
                pool_size: 0,
            })),
        };
    }
}

flight_entity::impl_entity!(ClipRegionState);
