use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, RwLock};

use flight_audio_effects::{
    AUDIO_COMPRESSOR_EFFECT_KIND, AUDIO_DELAY_EFFECT_KIND, AUDIO_FILTER_EFFECT_KIND,
    AUDIO_REVERB_EFFECT_KIND, AudioEffectFields, AudioEffectRef, AudioFilterType,
    create_audio_compressor_effect, create_audio_delay_effect, create_audio_filter_effect,
    create_audio_reverb_effect, impl_audio_effect, initialize_audio_effect,
};
use flight_host::{AudioBufferHandle, AudioDeviceHandle, AudioSourceHandle, ProviderRef};
use flight_media::{
    HostAudioDeviceCapability, HostAudioMixerCapability, HostAudioStreamCapability,
};
use flight_media_mixer::*;

const RATE: f32 = 48_000.0;

struct Rig {
    buffer: AudioBufferHandle,
    device: HostAudioDeviceCapability,
    handle: AudioDeviceHandle,
    mixer: HostAudioMixerCapability,
    state: Arc<SoftwareAudioMixer>,
    stream: HostAudioStreamCapability,
}

// One device and a four-frame stereo buffer: left 0.1..0.4, right 0.5..0.8.
fn rig() -> Rig {
    let provider: ProviderRef = Arc::new(());
    let state = create_software_audio_mixer(&provider);
    let capabilities = create_software_audio_mixer_capabilities(&state);
    let device = capabilities.device.unwrap();
    let handle = (device.create_device)(RATE);
    let left = Arc::new(RwLock::new(vec![0.1_f32, 0.2, 0.3, 0.4].into_boxed_slice()));
    let right = Arc::new(RwLock::new(vec![0.5_f32, 0.6, 0.7, 0.8].into_boxed_slice()));
    let buffer = (device.create_buffer)(handle, 2, 4, RATE, &[left, right]);
    return Rig {
        buffer,
        device,
        handle,
        mixer: capabilities.mixer.unwrap(),
        state,
        stream: capabilities.stream.unwrap(),
    };
}

fn start(rig: &Rig) -> AudioSourceHandle {
    let source = (rig.device.create_source)(rig.handle, rig.buffer);
    (rig.device.start_source)(source, 0.0, 0.0);
    return source;
}

// A mono stream on a bus of a fresh graph whose master gain is 1, already playing `samples`.
fn play_on_bus(
    rig: &Rig,
    samples: &[f32],
) -> (
    flight_host::AudioMixerGraphHandle,
    flight_host::AudioBusNodeHandle,
) {
    let graph = (rig.mixer.create_mixer_graph)(rig.handle, 1.0);
    let bus = (rig.mixer.create_bus_node)(graph, 1.0, 0.0);
    let source = (rig.stream.create_stream_source)(rig.handle, 1, RATE);
    assert!((rig.stream.queue_stream_samples)(source, samples));
    (rig.mixer.route_source_to_bus)(graph, source, bus);
    (rig.device.start_source)(source, 0.0, 0.0);
    return (graph, bus);
}

#[derive(Clone, Debug, Default)]
struct VendorAudioEffect {
    gain: f32,
    fields: AudioEffectFields,
}

impl_audio_effect!(VendorAudioEffect);

// A caller processor that scales every sample: enough to see it run, with no allocation in process.
struct ScaleProcessor {
    gain: f32,
}

impl SoftwareAudioEffectProcessor for ScaleProcessor {
    fn process(&mut self, frames: &mut [f32]) {
        for sample in frames.iter_mut() {
            *sample *= self.gain;
        }
    }

    fn update(&mut self, effect: &dyn flight_audio_effects::AudioEffect, _: f32) {
        let any: &dyn std::any::Any = effect;
        self.gain = any.downcast_ref::<VendorAudioEffect>().unwrap().gain;
    }
}

// A factory for "acme:gain" that counts how many processors it builds.
fn counting_gain_factory(
    gain: f32,
    built: &Arc<AtomicUsize>,
) -> SoftwareAudioEffectProcessorFactory {
    let built = built.clone();
    return Arc::new(move |_effect, _sample_rate| {
        built.fetch_add(1, Ordering::SeqCst);
        return Some(Box::new(ScaleProcessor { gain }) as Box<dyn SoftwareAudioEffectProcessor>);
    });
}

fn vendor_effect(kind: &str) -> AudioEffectRef {
    let mut vendor: VendorAudioEffect = flight_entity::allocate_entity();
    initialize_audio_effect(&mut vendor, kind);
    return Arc::new(RwLock::new(vendor));
}

fn mix(rig: &Rig, frames: usize) -> Vec<f32> {
    let mut out = vec![9.0; frames * 2];
    mix_software_audio_frames(&mut out, &rig.state, rig.handle);
    return out;
}

fn assert_samples(actual: &[f32], expected: &[f32]) {
    assert_eq!(actual.len(), expected.len());
    for (actual_sample, expected_sample) in actual.iter().zip(expected) {
        assert!(
            (actual_sample - expected_sample).abs() < 1e-6,
            "{actual:?} != {expected:?}"
        );
    }
}

mod create_software_audio_mixer {
    use super::*;

    #[test]
    fn starts_with_no_devices_or_commands() {
        let provider: ProviderRef = Arc::new(());
        let state = create_software_audio_mixer(&provider);
        assert!(take_software_audio_mixer_commands(&state).is_empty());
        assert_eq!(
            get_software_audio_device_status(&state, AudioDeviceHandle(1)),
            SoftwareAudioDeviceStatus::Invalid
        );
    }
}

mod create_software_audio_mixer_capabilities {
    use super::*;

    #[test]
    fn refuses_invalid_rates_buffers_and_foreign_handles() {
        let rig = rig();
        assert_eq!((rig.device.create_device)(0.0).0, 0);
        assert_eq!((rig.device.create_device)(f32::NAN).0, 0);
        let short = Arc::new(RwLock::new(vec![0.0_f32; 2].into_boxed_slice()));
        assert_eq!(
            (rig.device.create_buffer)(rig.handle, 1, 4, RATE, &[short]).0,
            0
        );
        assert_eq!(
            (rig.device.create_source)(AudioDeviceHandle(999), rig.buffer).0,
            0
        );
    }

    #[test]
    fn applies_gain_and_pan() {
        let rig = rig();
        let source = start(&rig);
        (rig.device.set_source_gain)(source, 0.5);
        (rig.device.set_source_pan)(source, 1.0);
        assert_samples(&mix(&rig, 2), &[0.0, 0.25, 0.0, 0.3]);
    }

    #[test]
    fn routes_through_master_and_bus_gain_and_fades_a_bus() {
        let rig = rig();
        let graph = (rig.mixer.create_mixer_graph)(rig.handle, 0.5);
        let bus = (rig.mixer.create_bus_node)(graph, 0.0, 0.0);
        let source = start(&rig);
        (rig.mixer.route_source_to_bus)(graph, source, bus);
        (rig.mixer.fade_bus_node_gain)(graph, bus, 1.0, 2.0 / RATE * 1_000.0);
        assert_samples(&mix(&rig, 3), &[0.0, 0.0, 0.05, 0.15, 0.15, 0.35]);
        (rig.mixer.route_source_to_default)(graph, source);
        assert_samples(&mix(&rig, 1), &[0.2, 0.4]);
    }

    #[test]
    fn compresses_above_the_knee_and_releases_below_it() {
        let rig = rig();
        let (graph, bus) = play_on_bus(&rig, &[1.0, 0.01]);
        let compressor = create_audio_compressor_effect();
        {
            let mut params = compressor.write().unwrap();
            params.attack = 0.0;
            params.release = 0.0;
            params.knee = 0.0;
            params.threshold = -20.0;
            params.ratio = 2.0;
        }
        let chain: Vec<AudioEffectRef> = vec![compressor];
        assert!((rig.mixer.set_bus_node_effects.as_ref().unwrap())(
            graph, bus, &chain
        ));
        let peak = 0.1_f32.sqrt();
        assert_samples(&mix(&rig, 2), &[peak, peak, 0.01, 0.01]);
    }

    #[test]
    fn reverb_delays_the_wet_signal_then_rings_across_callbacks() {
        let rig = rig();
        let (graph, bus) = play_on_bus(&rig, &[1.0]);
        let room = create_audio_reverb_effect();
        {
            let mut params = room.write().unwrap();
            params.pre_delay = 2.0 / RATE;
            params.mix = 1.0;
            params.decay_time = 0.1;
        }
        let chain: Vec<AudioEffectRef> = vec![room.clone()];
        assert!((rig.mixer.set_bus_node_effects.as_ref().unwrap())(
            graph, bus, &chain
        ));
        assert_samples(&mix(&rig, 2), &[0.0; 4]);
        room.write().unwrap().pre_delay = 3.0 / RATE;
        assert!((rig.mixer.set_bus_node_effects.as_ref().unwrap())(
            graph, bus, &chain
        ));
        assert_samples(&mix(&rig, 1), &[0.0; 2]);
        assert_samples(&mix(&rig, 1), &[0.25, 0.25]);
        room.write().unwrap().decay_time = 0.05;
        assert!((rig.mixer.set_bus_node_effects.as_ref().unwrap())(
            graph, bus, &chain
        ));
        let tail = mix(&rig, 4096);
        assert!(tail.iter().all(|s| s.is_finite()));
        assert!(tail.iter().filter(|s| s.abs() > 0.001).count() > 4);
        assert!(mix(&rig, 4096).iter().all(|s| s.abs() < 0.01));
    }

    #[test]
    fn places_stereo_taps_independently_and_damps_only_feedback() {
        let rig = rig();
        let (graph, bus) = play_on_bus(&rig, &[1.0]);
        let delay = create_audio_delay_effect();
        {
            let mut params = delay.write().unwrap();
            params.left_delay_time = 1.0 / RATE;
            params.right_delay_time = 2.0 / RATE;
            params.damping = 0.5;
            params.feedback = 0.5;
            params.mix = 1.0;
        }
        let chain: Vec<AudioEffectRef> = vec![delay];
        assert!((rig.mixer.set_bus_node_effects.as_ref().unwrap())(
            graph, bus, &chain
        ));
        assert_samples(&mix(&rig, 2), &[0.0, 0.0, 1.0, 0.0]);
        assert_samples(&mix(&rig, 2), &[0.25, 1.0, 0.1875, 0.0]);
    }

    #[test]
    fn sweeps_delay_taps_without_erasing_the_impulse_on_sources_and_buses() {
        for on_bus in [false, true] {
            let rig = rig();
            let source = (rig.stream.create_stream_source)(rig.handle, 1, RATE);
            assert!((rig.stream.queue_stream_samples)(source, &[1.0]));
            let graph = (rig.mixer.create_mixer_graph)(rig.handle, 1.0);
            let bus = (rig.mixer.create_bus_node)(graph, 1.0, 0.0);
            (rig.mixer.route_source_to_bus)(graph, source, bus);
            (rig.device.start_source)(source, 0.0, 0.0);
            let set = |effects: &[AudioEffectRef]| {
                if on_bus {
                    (rig.mixer.set_bus_node_effects.as_ref().unwrap())(graph, bus, effects)
                } else {
                    (rig.device.set_source_effects.as_ref().unwrap())(source, effects)
                }
            };

            // Each new descriptor moves the tap back one frame, following the same impulse.
            for age in 0..=8 {
                let delay = create_audio_delay_effect();
                let mix_level = 1.0 - age as f32 / 16.0;
                {
                    let mut params = delay.write().unwrap();
                    params.delay_time = age.max(1) as f32 / RATE;
                    params.feedback = 0.5;
                    params.mix = mix_level;
                }
                assert!(set(&[delay]));
                let expected = if age == 0 { 0.0 } else { mix_level };
                assert_samples(&mix(&rig, 1), &[expected; 2]);
            }

            // The newest repeat is still available when shortening the delay.
            let delay = create_audio_delay_effect();
            delay.write().unwrap().delay_time = 1.0 / RATE;
            delay.write().unwrap().mix = 1.0;
            assert!(set(&[delay.clone()]));
            assert_samples(&mix(&rig, 1), &[0.5; 2]);
            assert!(set(&[delay, create_audio_filter_effect()]));
            assert_samples(&mix(&rig, 1), &[0.0; 2]);
        }
    }

    #[test]
    fn echoes_a_bus_through_its_delay_and_rings_out_after_the_input_ends() {
        let rig = rig();
        let (graph, bus) = play_on_bus(&rig, &[1.0, 0.0, 0.0, 0.0]);
        let delay = create_audio_delay_effect();
        {
            let mut delay = delay.write().unwrap();
            delay.delay_time = 2.0 / RATE;
            delay.feedback = 0.5;
            delay.mix = 0.5;
        }
        let chain: Vec<AudioEffectRef> = vec![delay];
        assert!((rig.mixer.set_bus_node_effects.clone().unwrap())(
            graph, bus, &chain
        ));
        // Dry half of the impulse, then a repeat every two frames at half the previous one.
        assert_samples(&mix(&rig, 4), &[0.5, 0.5, 0.0, 0.0, 0.5, 0.5, 0.0, 0.0]);
        assert_samples(
            &mix(&rig, 4),
            &[0.25, 0.25, 0.0, 0.0, 0.125, 0.125, 0.0, 0.0],
        );
    }

    #[test]
    fn echoes_a_source_through_its_own_chain_before_its_gain_and_pan() {
        let rig = rig();
        let source = (rig.stream.create_stream_source)(rig.handle, 1, RATE);
        assert!((rig.stream.queue_stream_samples)(
            source,
            &[1.0, 0.0, 0.0, 0.0]
        ));
        (rig.device.set_source_gain)(source, 0.5);
        (rig.device.set_source_pan)(source, 1.0);
        (rig.device.start_source)(source, 0.0, 0.0);
        let delay = create_audio_delay_effect();
        {
            let mut delay = delay.write().unwrap();
            delay.delay_time = 2.0 / RATE;
            delay.feedback = 0.5;
            delay.mix = 0.5;
        }
        let vendor: AudioEffectRef = Arc::new(RwLock::new(flight_entity::allocate_entity::<
            VendorAudioEffect,
        >()));
        let set_effects = rig.device.set_source_effects.clone().unwrap();
        // The vendor kind has no handler here, so it is left out and the echo alone runs.
        assert!(set_effects(source, &[delay, vendor]));
        // The echoed impulse at half gain, panned hard right; the repeats ring on after the queue runs dry.
        assert_samples(&mix(&rig, 4), &[0.0, 0.25, 0.0, 0.0, 0.0, 0.25, 0.0, 0.0]);
        assert_samples(
            &mix(&rig, 4),
            &[0.0, 0.125, 0.0, 0.0, 0.0, 0.0625, 0.0, 0.0],
        );
        assert!(!set_effects(AudioSourceHandle(999), &[]));
    }

    #[test]
    fn filters_a_bus_so_a_low_pass_keeps_a_steady_level_and_a_high_pass_removes_it() {
        for (filter_type, expected) in [
            (AudioFilterType::LowPass, 1.0),
            (AudioFilterType::HighPass, 0.0),
        ] {
            let rig = rig();
            let (graph, bus) = play_on_bus(&rig, &[1.0; 4_800]);
            let filter = create_audio_filter_effect();
            filter.write().unwrap().filter_type = filter_type;
            let chain: Vec<AudioEffectRef> = vec![filter];
            assert!((rig.mixer.set_bus_node_effects.clone().unwrap())(
                graph, bus, &chain
            ));
            let out = mix(&rig, 4_800);
            let settled = &out[out.len() - 2..];
            assert!(
                (settled[0] - expected).abs() < 1e-3,
                "{filter_type:?}: {settled:?}"
            );
            // The first frame is shaped too: a 1 kHz low-pass lets only part of a step through at once.
            assert!(
                out[0] < 0.1 || filter_type == AudioFilterType::HighPass,
                "{:?}",
                &out[..2]
            );
        }
    }

    #[test]
    fn leaves_out_an_effect_kind_it_has_no_handler_for() {
        let rig = rig();
        let (graph, bus) = play_on_bus(&rig, &[1.0, 0.0, 0.0, 0.0]);
        let is_supported = rig.mixer.is_effect_kind_supported.clone().unwrap();
        assert!(!is_supported("acme:chorus"));
        assert!(
            is_supported(AUDIO_REVERB_EFFECT_KIND) && is_supported(AUDIO_COMPRESSOR_EFFECT_KIND)
        );
        assert!(is_supported(AUDIO_FILTER_EFFECT_KIND) && is_supported(AUDIO_DELAY_EFFECT_KIND));
        let mut vendor: VendorAudioEffect = flight_entity::allocate_entity();
        initialize_audio_effect(&mut vendor, "acme:chorus");
        let vendor: AudioEffectRef = Arc::new(RwLock::new(vendor));
        assert!((rig.mixer.set_bus_node_effects.clone().unwrap())(
            graph,
            bus,
            &[vendor]
        ));
        assert_samples(&mix(&rig, 2), &[1.0, 1.0, 0.0, 0.0]);
    }

    #[test]
    fn feeds_a_bus_through_its_parent_buses_to_the_master() {
        let rig = rig();
        let graph = (rig.mixer.create_mixer_graph)(rig.handle, 1.0);
        let group = (rig.mixer.create_bus_node)(graph, 0.5, 0.0);
        let music = (rig.mixer.create_bus_node)(graph, 0.5, 0.0);
        let set_parent = rig.mixer.set_bus_node_parent.clone().unwrap();
        assert!(set_parent(graph, music, Some(group)));
        let source = start(&rig);
        (rig.mixer.route_source_to_bus)(graph, source, music);
        // Each bus on the way scales the source: 0.5 * 0.5.
        assert_samples(&mix(&rig, 1), &[0.025, 0.125]);
        (rig.mixer.set_bus_node_pan)(graph, group, 1.0);
        assert_samples(&mix(&rig, 1), &[0.0, 0.15]);
        assert!(set_parent(graph, music, None));
        assert_samples(&mix(&rig, 1), &[0.15, 0.35]);
    }

    #[test]
    fn refuses_a_bus_parent_that_would_make_a_cycle_or_cross_graphs() {
        let rig = rig();
        let graph = (rig.mixer.create_mixer_graph)(rig.handle, 1.0);
        let other_graph = (rig.mixer.create_mixer_graph)(rig.handle, 1.0);
        let top = (rig.mixer.create_bus_node)(graph, 1.0, 0.0);
        let middle = (rig.mixer.create_bus_node)(graph, 1.0, 0.0);
        let bottom = (rig.mixer.create_bus_node)(graph, 0.5, 0.0);
        let foreign = (rig.mixer.create_bus_node)(other_graph, 1.0, 0.0);
        let set_parent = rig.mixer.set_bus_node_parent.clone().unwrap();
        assert!(set_parent(graph, middle, Some(top)));
        assert!(set_parent(graph, bottom, Some(middle)));
        assert!(!set_parent(graph, top, Some(bottom)));
        assert!(!set_parent(graph, top, Some(top)));
        assert!(!set_parent(graph, top, Some(foreign)));
        // Destroying a parent sends its children to the master instead of silencing them.
        (rig.mixer.destroy_bus_node)(graph, middle);
        let source = start(&rig);
        (rig.mixer.route_source_to_bus)(graph, source, bottom);
        assert_samples(&mix(&rig, 1), &[0.05, 0.25]);
    }

    #[test]
    fn source_sends_copy_the_voice_after_pan_without_moving_the_dry_route() {
        let rig = rig();
        let graph = (rig.mixer.create_mixer_graph)(rig.handle, 1.0);
        let other = (rig.mixer.create_mixer_graph)(rig.handle, 1.0);
        let dry = (rig.mixer.create_bus_node)(graph, 0.5, 0.0);
        let aux = (rig.mixer.create_bus_node)(graph, 1.0, 0.0);
        let source = start(&rig);
        (rig.mixer.route_source_to_bus)(graph, source, dry);
        (rig.device.set_source_pan)(source, 1.0);
        (rig.device.set_source_gain)(source, 0.5);
        let send = rig.mixer.set_source_send.as_ref().unwrap();
        assert!(send(graph, source, aux, 0.5));
        assert!(!send(other, source, aux, 1.0));
        assert_samples(&mix(&rig, 1), &[0.0, 0.25]);
        assert!(send(graph, source, aux, 0.25));
        assert_samples(&mix(&rig, 1), &[0.0, 0.225]);
        assert!(send(graph, source, aux, 0.0));
        assert_samples(&mix(&rig, 1), &[0.0, 0.175]);
        assert!(send(graph, source, aux, 1.0));
        (rig.mixer.destroy_bus_node)(graph, aux);
        assert!(!send(graph, source, aux, 1.0));
        assert_samples(&mix(&rig, 1), &[0.0, 0.2]);
    }

    #[test]
    fn stream_sends_sum_on_the_bus_and_expire_with_the_graph() {
        let rig = rig();
        let graph = (rig.mixer.create_mixer_graph)(rig.handle, 1.0);
        let aux = (rig.mixer.create_bus_node)(graph, 0.5, 0.0);
        let send = rig.mixer.set_source_send.as_ref().unwrap();
        for _ in 0..2 {
            let source = (rig.stream.create_stream_source)(rig.handle, 1, RATE);
            assert!((rig.stream.queue_stream_samples)(source, &[0.2, 0.2]));
            (rig.device.start_source)(source, 0.0, 0.0);
            assert!(send(graph, source, aux, 0.5));
        }
        assert_samples(&mix(&rig, 1), &[0.5, 0.5]);
        (rig.mixer.destroy_mixer_graph)(graph);
        assert_samples(&mix(&rig, 1), &[0.4, 0.4]);
    }

    #[test]
    fn copies_a_bus_into_another_bus_through_a_send() {
        let rig = rig();
        let graph = (rig.mixer.create_mixer_graph)(rig.handle, 1.0);
        // The send's bus is created first, so a mix that ran buses by creation order would run it before
        // the bus that sends into it.
        let aux = (rig.mixer.create_bus_node)(graph, 1.0, 0.0);
        let dry = (rig.mixer.create_bus_node)(graph, 0.5, 0.0);
        let set_send = rig.mixer.set_bus_node_send.clone().unwrap();
        assert!(set_send(graph, dry, aux, 0.5));
        let source = start(&rig);
        (rig.mixer.route_source_to_bus)(graph, source, dry);
        // Frame (0.1, 0.5): the dry bus's 0.5 reaches the master directly, and again through the send
        // at 0.5.
        assert_samples(&mix(&rig, 1), &[0.075, 0.375]);
        // The send copies the bus after its pan, and the send's bus applies its own.
        (rig.mixer.set_bus_node_pan)(graph, dry, 1.0);
        (rig.mixer.set_bus_node_gain)(graph, aux, 2.0);
        // Frame (0.2, 0.6) panned hard right gives (0, 0.3); the send's bus adds 0.3 * 0.5 * 2.
        assert_samples(&mix(&rig, 1), &[0.0, 0.6]);
        assert!(set_send(graph, dry, aux, 0.0));
        assert_samples(&mix(&rig, 1), &[0.0, 0.35]);
    }

    #[test]
    fn refuses_a_bus_send_that_would_make_a_cycle_or_cross_graphs() {
        let rig = rig();
        let graph = (rig.mixer.create_mixer_graph)(rig.handle, 1.0);
        let other_graph = (rig.mixer.create_mixer_graph)(rig.handle, 1.0);
        let group = (rig.mixer.create_bus_node)(graph, 1.0, 0.0);
        let dry = (rig.mixer.create_bus_node)(graph, 1.0, 0.0);
        let aux = (rig.mixer.create_bus_node)(graph, 1.0, 0.0);
        let foreign = (rig.mixer.create_bus_node)(other_graph, 1.0, 0.0);
        let set_parent = rig.mixer.set_bus_node_parent.clone().unwrap();
        let set_send = rig.mixer.set_bus_node_send.clone().unwrap();
        assert!(set_parent(graph, dry, Some(group)));
        assert!(set_send(graph, dry, aux, 1.0));
        assert!(!set_send(graph, aux, dry, 1.0));
        assert!(!set_send(graph, group, dry, 1.0));
        assert!(!set_parent(graph, aux, Some(dry)));
        assert!(!set_send(graph, dry, dry, 1.0));
        assert!(!set_send(graph, dry, foreign, 1.0));
        // Removing a send that would close a cycle is still allowed, since it removes nothing.
        assert!(set_send(graph, aux, dry, 0.0));
        // Destroying the send's bus drops the send, leaving the dry path.
        (rig.mixer.destroy_bus_node)(graph, aux);
        let source = start(&rig);
        (rig.mixer.route_source_to_bus)(graph, source, dry);
        assert_samples(&mix(&rig, 1), &[0.1, 0.5]);
    }

    // An emitter at (x, y, z) with the given model, for a source heard from a fresh graph.
    fn place(rig: &Rig, source: AudioSourceHandle, emitter: &flight_media::AudioEmitter) {
        let graph = (rig.mixer.create_mixer_graph)(rig.handle, 1.0);
        let set_emitter = rig.mixer.set_source_emitter.clone().unwrap();
        assert!(set_emitter(graph, source, Some(emitter)));
    }

    fn emitter_at(x: f32, y: f32, z: f32) -> flight_media::AudioEmitter {
        let emitter = flight_media::create_audio_emitter();
        let mut out = emitter.read().unwrap().clone();
        out.x = x;
        out.y = y;
        out.z = z;
        return out;
    }

    #[test]
    fn pans_a_positioned_source_by_its_azimuth_and_lowers_it_by_distance() {
        let rig = rig();
        let graph = (rig.mixer.create_mixer_graph)(rig.handle, 1.0);
        let set_emitter = rig.mixer.set_source_emitter.clone().unwrap();
        let set_listener = rig.mixer.set_graph_listener.clone().unwrap();
        let source = start(&rig);
        // Straight ahead at distance 2 under the inverse law: half level, no pan.
        assert!(set_emitter(
            graph,
            source,
            Some(&emitter_at(0.0, 0.0, -2.0))
        ));
        assert_samples(&mix(&rig, 1), &[0.05, 0.25]);
        // Hard right: the left channel folds into the right.
        assert!(set_emitter(graph, source, Some(&emitter_at(2.0, 0.0, 0.0))));
        assert_samples(&mix(&rig, 1), &[0.0, 0.4]);
        // Hard left: the right channel folds into the left.
        assert!(set_emitter(
            graph,
            source,
            Some(&emitter_at(-2.0, 0.0, 0.0))
        ));
        assert_samples(&mix(&rig, 1), &[0.5, 0.0]);
        // A listener turned to face +x hears an emitter on +x straight ahead.
        let listener = flight_media::create_audio_listener();
        {
            let mut listener = listener.write().unwrap();
            listener.forward_x = 1.0;
            listener.forward_z = 0.0;
        }
        assert!(set_listener(graph, &listener.read().unwrap()));
        assert!(set_emitter(graph, source, Some(&emitter_at(2.0, 0.0, 0.0))));
        assert_samples(&mix(&rig, 1), &[0.2, 0.4]);
    }

    #[test]
    fn follows_each_distance_law_and_the_emitter_cone() {
        let linear = rig();
        let source = start(&linear);
        let mut emitter = emitter_at(0.0, 0.0, -2.5);
        emitter.distance_model = flight_media::AudioDistanceModel::Linear;
        emitter.max_distance = 3.0;
        place(&linear, source, &emitter);
        // 1 - (2.5 - 1) / (3 - 1) = 0.25.
        assert_samples(&mix(&linear, 1), &[0.025, 0.125]);

        let exponential = rig();
        let source = start(&exponential);
        let mut emitter = emitter_at(0.0, 0.0, -2.0);
        emitter.distance_model = flight_media::AudioDistanceModel::Exponential;
        emitter.rolloff = 2.0;
        place(&exponential, source, &emitter);
        // (2 / 1) ^ -2 = 0.25.
        assert_samples(&mix(&exponential, 1), &[0.025, 0.125]);

        let cone = rig();
        let source = start(&cone);
        let mut emitter = emitter_at(0.0, 0.0, -2.0);
        // Facing away from the listener, outside a 180-degree outer cone: 0.5 for the cone times 0.5
        // for the distance.
        emitter.direction_z = -1.0;
        emitter.cone_inner_angle = 90.0;
        emitter.cone_outer_angle = 180.0;
        emitter.cone_outer_gain = 0.5;
        place(&cone, source, &emitter);
        assert_samples(&mix(&cone, 1), &[0.025, 0.125]);
    }

    #[test]
    fn unpositions_a_source_and_refuses_a_foreign_graph_or_unknown_source() {
        let rig = rig();
        let graph = (rig.mixer.create_mixer_graph)(rig.handle, 1.0);
        let set_emitter = rig.mixer.set_source_emitter.clone().unwrap();
        let set_listener = rig.mixer.set_graph_listener.clone().unwrap();
        let source = start(&rig);
        assert!(set_emitter(
            graph,
            source,
            Some(&emitter_at(0.0, 0.0, -2.0))
        ));
        assert!(set_emitter(graph, source, None));
        assert_samples(&mix(&rig, 1), &[0.1, 0.5]);
        assert!(!set_emitter(graph, AudioSourceHandle(999), None));
        let listener = flight_media::create_audio_listener();
        assert!(!set_listener(
            flight_host::AudioMixerGraphHandle(999),
            &listener.read().unwrap()
        ));
        // Destroying the graph drops the position, so the source plays as it was.
        assert!(set_emitter(
            graph,
            source,
            Some(&emitter_at(0.0, 0.0, -2.0))
        ));
        (rig.mixer.destroy_mixer_graph)(graph);
        assert_samples(&mix(&rig, 1), &[0.2, 0.6]);
    }

    #[test]
    fn refuses_invalid_streams_and_partial_frames() {
        let rig = rig();
        assert_eq!((rig.stream.create_stream_source)(rig.handle, 0, RATE).0, 0);
        assert_eq!((rig.stream.create_stream_source)(rig.handle, 1, 0.0).0, 0);
        assert_eq!(
            (rig.stream.create_stream_source)(rig.handle, 1, f32::NAN).0,
            0
        );
        assert_eq!(
            (rig.stream.create_stream_source)(AudioDeviceHandle(999), 1, RATE).0,
            0
        );
        let stereo = (rig.stream.create_stream_source)(rig.handle, 2, RATE);
        assert!(!(rig.stream.queue_stream_samples)(stereo, &[0.1, 0.2, 0.3]));
        assert_eq!((rig.stream.get_stream_pending_length)(stereo), 0);
        let clip = (rig.device.create_source)(rig.handle, rig.buffer);
        assert!(!(rig.stream.queue_stream_samples)(clip, &[0.1, 0.2]));
        assert_eq!((rig.stream.get_stream_position)(clip), 0);
        (rig.device.destroy_source)(stereo);
        assert!(!(rig.stream.queue_stream_samples)(stereo, &[0.1, 0.2]));
    }

    #[test]
    fn routes_a_stream_through_a_bus_with_source_gain_and_pan() {
        let rig = rig();
        let graph = (rig.mixer.create_mixer_graph)(rig.handle, 0.5);
        let bus = (rig.mixer.create_bus_node)(graph, 0.5, 0.0);
        let stream = (rig.stream.create_stream_source)(rig.handle, 2, RATE);
        assert!((rig.stream.queue_stream_samples)(
            stream,
            &[0.4, 0.8, 0.8, 0.4]
        ));
        (rig.device.set_source_gain)(stream, 2.0);
        (rig.device.set_source_pan)(stream, -0.5);
        (rig.mixer.route_source_to_bus)(graph, stream, bus);
        (rig.device.start_source)(stream, 0.0, 0.0);
        assert_samples(&mix(&rig, 2), &[0.2, 0.2, 0.4, 0.1]);
    }

    #[test]
    fn streams_queued_frames_resampled_beside_a_clip_and_waits_when_dry() {
        let rig = rig();
        let stream = (rig.stream.create_stream_source)(rig.handle, 1, RATE / 2.0);
        assert!((rig.stream.queue_stream_samples)(stream, &[0.5, 0.25]));
        assert_eq!((rig.stream.get_stream_pending_length)(stream), 2);
        (rig.device.set_source_pan)(stream, 1.0);
        (rig.device.start_source)(stream, 0.0, 0.0);
        start(&rig);
        // Each 24 kHz frame spans two 48 kHz output frames; the clip ends after four frames.
        assert_samples(
            &mix(&rig, 6),
            &[0.1, 1.0, 0.2, 1.0, 0.3, 0.95, 0.4, 1.0, 0.0, 0.0, 0.0, 0.0],
        );
        assert_eq!((rig.stream.get_stream_pending_length)(stream), 0);
        assert_eq!((rig.stream.get_stream_position)(stream), 2);

        assert!((rig.stream.queue_stream_samples)(stream, &[1.0]));
        (rig.device.stop_source)(stream);
        assert_samples(&mix(&rig, 2), &[0.0; 4]);
        assert_eq!((rig.stream.get_stream_pending_length)(stream), 1);
        assert_eq!((rig.stream.get_stream_position)(stream), 2);
        (rig.device.start_source)(stream, 0.0, 0.0);
        assert_samples(&mix(&rig, 2), &[0.0, 1.0, 0.0, 1.0]);
        assert_eq!((rig.stream.get_stream_position)(stream), 3);
    }
}

mod dispatch_software_audio_mixer_callbacks {
    use super::*;

    fn counting_listener(count: &Arc<AtomicUsize>) -> Option<Arc<dyn Fn() + Send + Sync>> {
        let count = count.clone();
        return Some(Arc::new(move || {
            count.fetch_add(1, Ordering::SeqCst);
        }));
    }

    #[test]
    fn asks_a_playing_stream_for_samples_once_per_fall_to_its_low_water_length() {
        let rig = rig();
        let stream = (rig.stream.create_stream_source)(rig.handle, 1, RATE);
        let needs = Arc::new(AtomicUsize::new(0));
        let on_stream_needs_samples = rig.stream.on_stream_needs_samples.clone().unwrap();
        on_stream_needs_samples(stream, 2, counting_listener(&needs));
        assert!((rig.stream.queue_stream_samples)(stream, &[0.1; 5]));
        // A stopped stream renders nothing and is never asked.
        mix(&rig, 4);
        dispatch_software_audio_mixer_callbacks(&rig.state);
        assert_eq!(needs.load(Ordering::SeqCst), 0);
        (rig.device.start_source)(stream, 0.0, 0.0);
        mix(&rig, 2);
        dispatch_software_audio_mixer_callbacks(&rig.state);
        assert_eq!(
            needs.load(Ordering::SeqCst),
            0,
            "3 pending is above the mark"
        );
        mix(&rig, 1);
        assert_eq!(
            needs.load(Ordering::SeqCst),
            0,
            "only the pump runs listeners"
        );
        dispatch_software_audio_mixer_callbacks(&rig.state);
        assert_eq!(needs.load(Ordering::SeqCst), 1);
        mix(&rig, 2);
        dispatch_software_audio_mixer_callbacks(&rig.state);
        assert_eq!(
            needs.load(Ordering::SeqCst),
            1,
            "still below the mark: not re-armed"
        );
        assert!((rig.stream.queue_stream_samples)(stream, &[0.1; 3]));
        mix(&rig, 1);
        dispatch_software_audio_mixer_callbacks(&rig.state);
        assert_eq!(needs.load(Ordering::SeqCst), 2, "the refill re-armed it");
        on_stream_needs_samples(stream, 2, None);
        mix(&rig, 4);
        dispatch_software_audio_mixer_callbacks(&rig.state);
        assert_eq!(
            needs.load(Ordering::SeqCst),
            2,
            "a cleared listener never runs"
        );
    }

    #[test]
    fn runs_a_completion_listener_once_and_only_when_dispatched() {
        let rig = rig();
        let source = start(&rig);
        let ended = Arc::new(AtomicUsize::new(0));
        let counter = ended.clone();
        (rig.device.on_source_ended)(
            source,
            Some(Arc::new(move || {
                counter.fetch_add(1, Ordering::SeqCst);
            })),
        );
        mix(&rig, 4);
        assert_eq!(ended.load(Ordering::SeqCst), 0);
        dispatch_software_audio_mixer_callbacks(&rig.state);
        dispatch_software_audio_mixer_callbacks(&rig.state);
        assert_eq!(ended.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn skips_a_source_destroyed_after_it_ended() {
        let rig = rig();
        let source = start(&rig);
        (rig.device.on_source_ended)(source, Some(Arc::new(|| panic!("destroyed source"))));
        mix(&rig, 4);
        (rig.device.destroy_source)(source);
        dispatch_software_audio_mixer_callbacks(&rig.state);
    }
}

mod dispose_software_audio_mixer {
    use super::*;

    #[test]
    fn silences_output_and_makes_retained_capabilities_fail_closed() {
        let rig = rig();
        start(&rig);
        dispose_software_audio_mixer(&rig.state);
        assert_samples(&mix(&rig, 2), &[0.0; 4]);
        assert_eq!((rig.device.create_device)(RATE).0, 0);
        assert!(take_software_audio_mixer_commands(&rig.state).is_empty());
    }
}

mod get_software_audio_device_status {
    use super::*;

    #[test]
    fn is_pending_until_a_host_reports_and_invalid_once_destroyed() {
        let rig = rig();
        assert_eq!(
            get_software_audio_device_status(&rig.state, rig.handle),
            SoftwareAudioDeviceStatus::Pending
        );
        (rig.device.destroy_device)(rig.handle);
        assert_eq!(
            get_software_audio_device_status(&rig.state, rig.handle),
            SoftwareAudioDeviceStatus::Invalid
        );
    }
}

mod is_software_audio_effect_kind_registered {
    use super::*;

    #[test]
    fn registers_all_four_built_ins_per_mixer() {
        let rig = rig();
        for kind in [
            AUDIO_DELAY_EFFECT_KIND,
            AUDIO_FILTER_EFFECT_KIND,
            AUDIO_REVERB_EFFECT_KIND,
            AUDIO_COMPRESSOR_EFFECT_KIND,
        ] {
            assert!(is_software_audio_effect_kind_registered(&rig.state, kind));
        }
        register_software_audio_effect_processor(&rig.state, AUDIO_REVERB_EFFECT_KIND, None);
        assert!(!is_software_audio_effect_kind_registered(
            &rig.state,
            AUDIO_REVERB_EFFECT_KIND
        ));
    }
}

mod mix_software_audio_frames {
    use super::*;

    #[test]
    fn renders_silence_and_holds_the_clock_and_queue_while_the_device_is_suspended() {
        let rig = rig();
        start(&rig);
        let suspend_device = rig.device.suspend_device.clone().unwrap();
        suspend_device(rig.handle);
        assert_samples(&mix(&rig, 2), &[0.0; 4]);
        assert_eq!((rig.device.get_device_time)(rig.handle), 0.0);
        (rig.device.resume_device)(rig.handle);
        assert_samples(&mix(&rig, 1), &[0.1, 0.5]);
    }

    #[test]
    fn interleaves_then_overwrites_the_rest_with_silence_and_advances_the_clock() {
        let rig = rig();
        start(&rig);
        assert_samples(
            &mix(&rig, 6),
            &[0.1, 0.5, 0.2, 0.6, 0.3, 0.7, 0.4, 0.8, 0.0, 0.0, 0.0, 0.0],
        );
        assert_eq!(
            (rig.device.get_device_time)(rig.handle),
            6.0 / f64::from(RATE)
        );
    }

    #[test]
    fn sums_sources_and_clamps_the_mix() {
        let rig = rig();
        start(&rig);
        start(&rig);
        assert_samples(&mix(&rig, 1), &[0.2, 1.0]);
    }
}

mod register_software_audio_effect_processor {
    use super::*;

    #[test]
    fn updates_custom_parameters_and_rebuilds_on_order_length_or_factory_change() {
        let rig = rig();
        let (graph, bus) = play_on_bus(&rig, &[1.0; 8]);
        let built = Arc::new(AtomicUsize::new(0));
        let factory = counting_gain_factory(0.5, &built);
        for kind in ["acme:a", "acme:b"] {
            register_software_audio_effect_processor(&rig.state, kind, Some(factory.clone()));
        }
        let mut params: VendorAudioEffect = flight_entity::allocate_entity();
        initialize_audio_effect(&mut params, "acme:a");
        params.gain = 0.25;
        let a: AudioEffectRef = Arc::new(RwLock::new(params));
        let b = vendor_effect("acme:b");
        let set = rig.mixer.set_bus_node_effects.as_ref().unwrap();
        assert!(set(graph, bus, &[vendor_effect("acme:a")]));
        assert_samples(&mix(&rig, 1), &[0.5; 2]);
        assert!(set(graph, bus, &[a.clone()]));
        assert_samples(&mix(&rig, 1), &[0.25; 2]);
        assert_eq!(built.load(Ordering::SeqCst), 1);
        assert!(set(graph, bus, &[a.clone(), b.clone()]));
        assert_eq!(built.load(Ordering::SeqCst), 3);
        assert!(set(graph, bus, &[b.clone(), a.clone()]));
        assert_eq!(built.load(Ordering::SeqCst), 5);
        register_software_audio_effect_processor(
            &rig.state,
            "acme:a",
            Some(counting_gain_factory(1.0, &built)),
        );
        assert!(set(graph, bus, &[b, a]));
        assert_eq!(built.load(Ordering::SeqCst), 7);
        assert_samples(&mix(&rig, 1), &[0.5; 2]);
    }

    // The caller's processor runs inside the actual mixer: a bus chain with the registered kind is
    // scaled, the capabilities and explain query now accept the kind, each chain gets its own fresh
    // processor, and mixing never builds another one.
    #[test]
    fn runs_a_caller_processor_on_a_bus_with_a_fresh_instance_per_chain() {
        let rig = rig();
        let built = Arc::new(AtomicUsize::new(0));
        let effect = vendor_effect("acme:gain");
        assert_eq!(
            flight_media::explain_audio_mixer_effect(&rig.mixer, &effect),
            flight_media::contract::AudioEffectExplanationReason::KindUnsupported
        );
        register_software_audio_effect_processor(
            &rig.state,
            "acme:gain",
            Some(counting_gain_factory(0.25, &built)),
        );
        assert!((rig.mixer.is_effect_kind_supported.clone().unwrap())(
            "acme:gain"
        ));
        assert!((rig
            .device
            .is_source_effect_kind_supported
            .clone()
            .unwrap())("acme:gain"));
        assert_eq!(
            flight_media::explain_audio_mixer_effect(&rig.mixer, &effect),
            flight_media::contract::AudioEffectExplanationReason::Ready
        );
        let (graph, bus) = play_on_bus(&rig, &[1.0, 0.5, 0.0, 0.0]);
        let quiet = (rig.mixer.create_bus_node)(graph, 1.0, 0.0);
        let chain: Vec<AudioEffectRef> = vec![effect];
        let set_effects = rig.mixer.set_bus_node_effects.clone().unwrap();
        assert!(set_effects(graph, bus, &chain));
        assert!(set_effects(graph, quiet, &chain));
        assert_eq!(built.load(Ordering::SeqCst), 2);
        assert_samples(&mix(&rig, 2), &[0.25, 0.25, 0.125, 0.125]);
        for _ in 0..8 {
            mix(&rig, 64);
        }
        assert_eq!(built.load(Ordering::SeqCst), 2);
    }

    // Chains already set keep the processors they were built with; a chain set after the kind is
    // unregistered leaves it out, and the explain query reports it unsupported again.
    #[test]
    fn unregistering_affects_only_chains_set_afterwards() {
        let rig = rig();
        let built = Arc::new(AtomicUsize::new(0));
        register_software_audio_effect_processor(
            &rig.state,
            "acme:gain",
            Some(counting_gain_factory(0.5, &built)),
        );
        let (graph, bus) = play_on_bus(&rig, &[1.0; 8]);
        let effect = vendor_effect("acme:gain");
        let chain: Vec<AudioEffectRef> = vec![effect.clone()];
        let set_effects = rig.mixer.set_bus_node_effects.clone().unwrap();
        assert!(set_effects(graph, bus, &chain));
        register_software_audio_effect_processor(&rig.state, "acme:gain", None);
        assert!(!is_software_audio_effect_kind_registered(
            &rig.state,
            "acme:gain"
        ));
        assert_samples(&mix(&rig, 1), &[0.5, 0.5]);
        assert!(set_effects(graph, bus, &chain));
        assert_samples(&mix(&rig, 1), &[1.0, 1.0]);
        assert_eq!(
            flight_media::explain_audio_mixer_effect(&rig.mixer, &effect),
            flight_media::contract::AudioEffectExplanationReason::KindUnsupported
        );
        assert_eq!(built.load(Ordering::SeqCst), 1);
    }

    // The registry belongs to one mixer: registering on it changes no other mixer.
    #[test]
    fn registers_per_mixer_without_ambient_state() {
        let first = rig();
        let second = rig();
        register_software_audio_effect_processor(
            &first.state,
            "acme:gain",
            Some(counting_gain_factory(0.5, &Arc::new(AtomicUsize::new(0)))),
        );
        assert!(is_software_audio_effect_kind_registered(
            &first.state,
            "acme:gain"
        ));
        assert!(!is_software_audio_effect_kind_registered(
            &second.state,
            "acme:gain"
        ));
        assert!(!(second.mixer.is_effect_kind_supported.clone().unwrap())(
            "acme:gain"
        ));
    }
}

mod set_software_audio_device_sample_rate {
    use super::*;

    #[test]
    fn resamples_sources_to_the_rate_the_native_stream_opened_at() {
        let rig = rig();
        set_software_audio_device_sample_rate(&rig.state, rig.handle, RATE / 2.0);
        start(&rig);
        assert_samples(&mix(&rig, 3), &[0.1, 0.5, 0.3, 0.7, 0.0, 0.0]);
    }
}

mod set_software_audio_device_status {
    use super::*;

    #[test]
    fn records_the_outcome_for_a_live_device_only() {
        let rig = rig();
        let failed = SoftwareAudioDeviceStatus::Failed("no device".to_string());
        set_software_audio_device_status(&rig.state, rig.handle, failed.clone());
        set_software_audio_device_status(&rig.state, AudioDeviceHandle(999), failed.clone());
        assert_eq!(
            get_software_audio_device_status(&rig.state, rig.handle),
            failed
        );
        assert_eq!(
            get_software_audio_device_status(&rig.state, AudioDeviceHandle(999)),
            SoftwareAudioDeviceStatus::Invalid
        );
    }
}

mod take_software_audio_mixer_commands {
    use super::*;

    #[test]
    fn returns_device_work_in_request_order_and_empties_the_queue() {
        let rig = rig();
        (rig.device.suspend_device.clone().unwrap())(rig.handle);
        (rig.device.resume_device)(rig.handle);
        (rig.device.destroy_device)(rig.handle);
        let commands = take_software_audio_mixer_commands(&rig.state);
        assert!(matches!(
            commands[..],
            [
                SoftwareAudioCommand::Open(opened, RATE),
                SoftwareAudioCommand::Suspend(suspended),
                SoftwareAudioCommand::Resume(resumed),
                SoftwareAudioCommand::Destroy(destroyed),
            ] if [opened, suspended, resumed, destroyed] == [rig.handle; 4]
        ));
        assert!(take_software_audio_mixer_commands(&rig.state).is_empty());
    }
}
