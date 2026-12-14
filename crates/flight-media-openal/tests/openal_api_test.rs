use super::*;

mod explain_openal_api {
    use super::*;

    #[test]
    fn reports_a_library_that_does_not_open() {
        assert_eq!(
            explain_openal_api(Some("/nonexistent/libopenal.so.1")),
            OpenAlApiExplanationReason::LibraryMissing
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn reports_a_library_that_is_not_openal() {
        assert_eq!(
            explain_openal_api(Some("libc.so.6")),
            OpenAlApiExplanationReason::EntryPointMissing
        );
    }
}

mod load_openal_api {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, RwLock};

    use flight_audio_effects::{AudioEffectRef, create_audio_reverb_effect};
    use flight_entity::Ref;
    use flight_host::AudioDeviceHandle;

    use super::*;

    // Needs OpenAL Soft installed (libopenal.so.1); run with `--ignored` where it is. Plays a tenth of
    // a second of tone through a reverb bus on the default output, or on a null output when OpenAL
    // Soft is configured with one, and waits for the ended listener.
    #[test]
    #[ignore]
    fn plays_through_installed_openal_soft() {
        let api = load_openal_api(None).expect("OpenAL Soft is installed");
        assert_eq!(
            explain_openal_audio_device(&api, None),
            OpenAlAudioDeviceExplanationReason::Ready
        );
        assert!(!list_openal_output_devices(&api).is_empty());
        let host = create_openal_audio_host(&api, None);
        let audio = get_openal_audio_host_capabilities(&host);
        let device = audio.device.clone().unwrap();
        let mixer = audio.mixer.clone().unwrap();
        let handle = (device.create_device)(48_000.0);
        assert_ne!(handle, AudioDeviceHandle(0));
        let tone: Vec<f32> = (0..4_800)
            .map(|frame| (frame as f32 * 0.05).sin() * 0.1)
            .collect();
        let samples: Ref<Box<[f32]>> = Arc::new(RwLock::new(tone.into_boxed_slice()));
        let buffer = (device.create_buffer)(handle, 1, 4_800, 48_000.0, &[samples]);
        let source = (device.create_source)(handle, buffer);
        let graph = (mixer.create_mixer_graph)(handle, 1.0);
        let bus = (mixer.create_bus_node)(graph, 0.8, 0.0);
        let reverb: AudioEffectRef = create_audio_reverb_effect();
        assert!((mixer.set_bus_node_effects.as_ref().unwrap())(
            graph,
            bus,
            &[reverb]
        ));
        (mixer.route_source_to_bus)(graph, source, bus);
        let ended = Arc::new(AtomicBool::new(false));
        let flag = ended.clone();
        (device.on_source_ended)(
            source,
            Some(Arc::new(move || flag.store(true, Ordering::SeqCst))),
        );
        (device.resume_device)(handle);
        (device.start_source)(source, 0.0, 0.0);
        let started = std::time::Instant::now();
        while !ended.load(Ordering::SeqCst) && started.elapsed().as_secs() < 5 {
            pump_openal_audio_host(&host);
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert!(ended.load(Ordering::SeqCst));
        assert!((device.get_device_time)(handle) > 0.0);
        destroy_openal_audio_host(&host);
    }

    #[test]
    fn returns_none_without_a_library() {
        assert!(load_openal_api(Some("/nonexistent/libopenal.so.1")).is_none());
    }
}
