//! flight-compiler: target-native

use flight_effects::{EffectRef, create_convolution_effect};
use flight_effects_wgpu::contract::*;
use flight_render_wgpu::*;

use crate::support::*;

use std::panic::{AssertUnwindSafe, catch_unwind};

// The weight-buffer writes recorded for a frame: every buffer write the ring did not make.
fn recorded_weight_writes(
    records: &std::sync::Arc<std::sync::Mutex<Vec<WgpuCommandRecord>>>,
) -> Vec<WgpuBufferWriteRecord> {
    return records
        .lock()
        .unwrap()
        .iter()
        .filter_map(|record| match record {
            WgpuCommandRecord::WriteBuffer(write) if write.data.len() == 57 * 16 => {
                Some(write.clone())
            }
            _ => None,
        })
        .collect();
}

fn get_weights(write: &WgpuBufferWriteRecord) -> Vec<f32> {
    return write
        .data
        .chunks(4)
        .map(|bytes| f32::from_ne_bytes(bytes.try_into().unwrap()))
        .collect();
}

fn create_kernel_effect(matrix: Vec<f32>, size: f64) -> EffectRef {
    let effect = create_convolution_effect();
    {
        let mut effect = effect.write().unwrap();
        effect.matrix = matrix;
        effect.matrix_x = size;
        effect.matrix_y = size;
    }
    return effect;
}

mod apply_convolution_effect_large_kernel_to_wgpu {
    use super::*;

    // Two passes in one frame: each writes its kernel to a buffer of its own, so neither write can
    // replace the other before the submit. The header still rides in the ring.
    #[test]
    fn writes_each_pass_kernel_into_its_own_buffer() {
        assert_eq!(MAX_CONVOLUTION_EFFECT_WGPU_LARGE_KERNEL_SIZE, 225);
        let mut state = create_wgpu_render_state_for_test(None);
        let source = create_test_target(&state, 32, 16);
        let dest = create_test_target(&state, 32, 16);
        let first: Vec<f32> = (0..225).map(|index| index as f32).collect();
        let second: Vec<f32> = (0..225).map(|index| -(index as f32)).collect();
        let effects = [
            create_kernel_effect(first.clone(), 15.0),
            create_kernel_effect(second.clone(), 15.0),
        ];
        let records = record_test_commands(&state);
        with_test_frame(&mut state, |state| {
            for effect in &effects {
                let effect = effect.read().unwrap();
                let effect = effect
                    .as_any()
                    .downcast_ref::<flight_effects::ConvolutionEffect>()
                    .unwrap();
                apply_convolution_effect_large_kernel_to_wgpu(
                    state,
                    &source.read().unwrap(),
                    &dest.read().unwrap(),
                    effect,
                );
            }
        });

        let writes = recorded_weight_writes(&records);
        assert_eq!(writes.len(), 2);
        assert_ne!(writes[0].buffer, writes[1].buffer);
        assert_eq!(&get_weights(&writes[0])[..225], &first[..]);
        assert_eq!(&get_weights(&writes[1])[..225], &second[..]);
        let ints = recorded_effect_uniform_ints(&records);
        assert_eq!(&ints[0][2..4], &[15, 15]);
        assert_eq!(recorded_draws(&records).len(), 2);
    }

    #[test]
    fn panics_when_the_kernel_exceeds_fifteen_by_fifteen() {
        let mut state = create_wgpu_render_state_for_test(None);
        let source = create_test_target(&state, 8, 8);
        let dest = create_test_target(&state, 8, 8);
        let effect = create_convolution_effect();
        {
            let mut effect = effect.write().unwrap();
            effect.matrix = vec![1.0; 256];
            effect.matrix_x = 16.0;
            effect.matrix_y = 16.0;
        }
        let result = catch_unwind(AssertUnwindSafe(|| {
            with_test_frame(&mut state, |state| {
                apply_convolution_effect_large_kernel_to_wgpu(
                    state,
                    &source.read().unwrap(),
                    &dest.read().unwrap(),
                    &effect.read().unwrap(),
                );
            });
        }));
        assert!(result.is_err());
    }
}

mod register_wgpu_convolution_effect_large_kernel {
    use super::*;

    #[test]
    fn registers_the_large_kernel_runner_under_convolution_effect_on_only_the_supplied_state() {
        let mut state = create_wgpu_render_state_for_test(None);
        let other = create_wgpu_render_state_for_test(None);
        register_wgpu_convolution_effect_large_kernel(&mut state);
        let expected: WgpuEffectRunner = wgpu_convolution_effect_large_kernel_runner;
        assert!(
            get_wgpu_effect_runner(&state, "ConvolutionEffect")
                .is_some_and(|runner| std::ptr::fn_addr_eq(runner, expected))
        );
        assert!(get_wgpu_effect_runner(&other, "ConvolutionEffect").is_none());
    }
}

mod wgpu_convolution_effect_large_kernel_runner {
    use super::*;

    #[test]
    fn routes_the_runner_context_through_to_the_pass() {
        let mut state = create_wgpu_render_state_for_test(None);
        let source = create_test_target(&state, 16, 8);
        let dest = create_test_target(&state, 16, 8);
        let mut pool = create_wgpu_render_target_pool();
        let effect = create_kernel_effect(vec![0.0; 121], 11.0);
        let records = record_test_commands(&state);
        with_test_frame(&mut state, |state| {
            let mut context = WgpuEffectContext {
                state,
                source: source.clone(),
                dest: dest.clone(),
                pool: &mut pool,
                scene_depth_texture: None,
                scene_velocity_texture: None,
            };
            wgpu_convolution_effect_large_kernel_runner(&mut context, &*effect.read().unwrap());
        });
        assert_eq!(
            recorded_pass_views(&records).last(),
            Some(&dest.read().unwrap().view)
        );
    }
}
