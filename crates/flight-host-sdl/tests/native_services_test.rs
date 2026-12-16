//! Native-service lifecycle and capability tests.

//! flight-compiler: target-native

#[cfg(not(unix))]
fn main() {
    println!("skipped: the integrated storage provider requires Unix");
}

#[cfg(unix)]
use std::future::{Future, pending, poll_fn};
#[cfg(unix)]
use std::path::{Path, PathBuf};
#[cfg(unix)]
use std::sync::atomic::{AtomicUsize, Ordering};
#[cfg(unix)]
use std::sync::{Arc, Mutex, RwLock};
#[cfg(unix)]
use std::task::Poll;
#[cfg(unix)]
use std::time::{Duration, SystemTime, UNIX_EPOCH};

#[cfg(unix)]
use flight_filesystem::FileAtomicWriteData;
#[cfg(unix)]
use flight_host_sdl::{
    SdlAudioDeviceStatus, capture_sdl_service_audio, create_sdl_service_host,
    create_sdl_service_host_options, destroy_sdl_service_host, explain_sdl_audio_handle,
    explain_sdl_service_failure, get_sdl_service_audio_capabilities,
    get_sdl_service_audio_device_status, get_sdl_service_clipboard_capabilities,
    get_sdl_service_dialog_capabilities, get_sdl_service_file_system_capabilities,
    get_sdl_service_power_keep_awake_capability, get_sdl_service_preferences_capabilities,
    get_sdl_service_spawn_capability, get_sdl_service_timer_capability, pump_sdl_service_host,
};
#[cfg(unix)]
use flight_power::{
    HostPowerKeepAwakeCapability, PowerKeepAwakeAcquireReason, PowerKeepAwakeMode,
    PowerKeepAwakeReleaseReason, acquire_power_keep_awake, is_power_keep_awake_active,
    release_power_keep_awake,
};
#[cfg(unix)]
use flight_preferences::{StorageMutationOutcome, StorageValueOutcome};
#[cfg(unix)]
use futures::channel::oneshot;
#[cfg(unix)]
use futures::executor::block_on;

#[cfg(unix)]
fn main() {
    configure_dummy_drivers();
    if let Some(case) = std::env::var_os("FLIGHT_TEST_SDL_SCREENSAVER") {
        test_screen_saver_startup(case.to_str().unwrap());
        return;
    }
    // Each case needs a fresh SDL environment and a first video owner.
    for case in ["default", "application", "environment", "existing"] {
        let mut child = std::process::Command::new(std::env::current_exe().unwrap());
        child.env("FLIGHT_TEST_SDL_SCREENSAVER", case);
        child.env_remove("SDL_VIDEO_ALLOW_SCREENSAVER");
        if case == "environment" {
            child.env("SDL_VIDEO_ALLOW_SCREENSAVER", "0");
        }
        assert!(child.status().unwrap().success(), "screen saver: {case}");
    }
    // The dummy driver cannot inhibit sleep. Start suspended for the hold lifecycle tests.
    assert!(sdl3::hint::set_with_priority(
        "SDL_VIDEO_ALLOW_SCREENSAVER",
        "0",
        &sdl3::hint::Hint::Override
    ));
    let invalid_options = create_sdl_service_host_options(PathBuf::from("relative"), "suite-a");
    let invalid_failure = match create_sdl_service_host(&invalid_options) {
        Ok(_) => panic!("relative roots must be refused"),
        Err(failure) => failure,
    };
    assert!(
        explain_sdl_service_failure(&invalid_failure).contains("storage_root must be absolute")
    );
    let root = unique_temporary_root();
    std::fs::create_dir_all(&root).unwrap();
    let options = create_sdl_service_host_options(root.clone(), "suite-a");
    let mut host = create_sdl_service_host(&options).unwrap();

    test_spawn(&mut host);
    test_timers(&mut host);
    test_file_system(&host, &root);
    test_preferences(&host, &root);
    test_clipboard(&mut host);
    test_dialog_facets(&mut host);
    test_audio(&mut host);
    test_power(&mut host, &root);

    let stale_timer = get_sdl_service_timer_capability(&host).clone();
    let stale_audio = get_sdl_service_audio_capabilities(&host)
        .device
        .as_ref()
        .unwrap()
        .clone();
    let stale_files = get_sdl_service_file_system_capabilities(&host)
        .access
        .as_ref()
        .unwrap()
        .clone();
    let stale_clipboard = get_sdl_service_clipboard_capabilities(&host)
        .text
        .as_ref()
        .unwrap()
        .clone();
    let stale_spawn = get_sdl_service_spawn_capability(&host).clone();
    let mut pending_task = queue_pending_task(&stale_spawn);
    pump_sdl_service_host(&mut host).unwrap();
    let mut queued_task = queue_pending_task(&stale_spawn);
    assert_eq!(pending_task.try_recv().unwrap(), None);
    assert_eq!(queued_task.try_recv().unwrap(), None);

    let pending_read = (stale_clipboard.read_text)();
    destroy_sdl_service_host(host).unwrap();
    assert!(pending_task.try_recv().is_err());
    assert!(queued_task.try_recv().is_err());
    assert!(queue_pending_task(&stale_spawn).try_recv().is_err());
    assert!(block_on(pending_read).is_err());
    assert!(block_on((stale_clipboard.read_text)()).is_err());
    assert_eq!((stale_audio.create_device)(48_000.0).0, 0);
    assert!(explain_sdl_audio_handle(0).contains("invalid audio handle"));
    assert!(block_on((stale_files.file_exists.as_ref().unwrap())("after-destroy")).is_err());
    let fired = Arc::new(AtomicUsize::new(0));
    let callback_fired = fired.clone();
    (stale_timer.set_timeout)(
        0.0,
        Arc::new(move || {
            callback_fired.fetch_add(1, Ordering::SeqCst);
        }),
    );
    assert_eq!(fired.load(Ordering::SeqCst), 0);

    let host = create_sdl_service_host(&options).unwrap();
    let stale_spawn = get_sdl_service_spawn_capability(&host).clone();
    let mut queued_task = queue_pending_task(&stale_spawn);
    drop(host);
    assert!(queued_task.try_recv().is_err());
    assert!(queue_pending_task(&stale_spawn).try_recv().is_err());

    std::fs::remove_dir_all(root).unwrap();
    println!("sdl services tests passed");
}

#[cfg(unix)]
fn configure_dummy_drivers() {
    // SAFETY: The harness is single-threaded and changes the process environment before SDL init.
    // SDL3 reads SDL_VIDEO_DRIVER and SDL_AUDIO_DRIVER before the legacy names, so both are pinned
    // to keep an inherited driver choice from overriding the dummy drivers.
    unsafe {
        std::env::set_var("SDL_AUDIO_DRIVER", "dummy");
        std::env::set_var("SDL_AUDIODRIVER", "dummy");
        std::env::set_var("SDL_VIDEO_DRIVER", "dummy");
        std::env::set_var("SDL_VIDEODRIVER", "dummy");
    }
}

#[cfg(unix)]
fn test_audio(host: &mut flight_host_sdl::SdlServiceHost) {
    let capabilities = get_sdl_service_audio_capabilities(host).clone();
    let device = capabilities
        .device
        .as_ref()
        .expect("audio device slot")
        .clone();
    let mixer = capabilities
        .mixer
        .as_ref()
        .expect("audio mixer slot")
        .clone();
    let registry = flight_host_sdl::get_sdl_service_software_audio_mixer(host);
    let supported = mixer.is_effect_kind_supported.as_ref().unwrap();
    let kind = "AudioReverbEffect";
    assert!(supported(kind));
    flight_media_mixer::register_software_audio_effect_processor(registry, kind, None);
    assert!(!supported(kind));
    flight_media_mixer::register_software_audio_effect_processor(
        registry,
        kind,
        Some(Arc::new(
            flight_media_mixer::create_software_audio_reverb_effect_processor,
        )),
    );
    assert!(supported(kind));
    let device_handle = (device.create_device)(48_000.0);
    assert_ne!(device_handle.0, 0);
    assert_eq!(
        get_sdl_service_audio_device_status(host, device_handle),
        SdlAudioDeviceStatus::Pending
    );

    let left = Arc::new(RwLock::new(vec![0.1_f32, 0.2, 0.3, 0.4].into_boxed_slice()));
    let right = Arc::new(RwLock::new(vec![0.5_f32, 0.6, 0.7, 0.8].into_boxed_slice()));
    let channels = [left, right];
    let buffer = (device.create_buffer)(device_handle, 2, 4, 48_000.0, &channels);
    let source = (device.create_source)(device_handle, buffer);
    let graph = (mixer.create_mixer_graph)(device_handle, 0.5);
    let bus = (mixer.create_bus_node)(graph, 0.5, 0.0);
    (mixer.route_source_to_bus)(graph, source, bus);
    let ended = Arc::new(AtomicUsize::new(0));
    let ended_callback = ended.clone();
    (device.on_source_ended)(
        source,
        Some(Arc::new(move || {
            ended_callback.fetch_add(1, Ordering::SeqCst);
        })),
    );
    (device.start_source)(source, 0.0, 0.0);
    let captured = capture_sdl_service_audio(host, device_handle, 4).unwrap();
    assert_eq!(
        captured,
        vec![0.025, 0.125, 0.05, 0.15, 0.075, 0.175, 0.1, 0.2]
    );
    assert_eq!(ended.load(Ordering::SeqCst), 0);

    pump_sdl_service_host(host).unwrap();
    assert_eq!(ended.load(Ordering::SeqCst), 1);
    assert_eq!(
        get_sdl_service_audio_device_status(host, device_handle),
        SdlAudioDeviceStatus::Ready
    );

    let second = (device.create_source)(device_handle, buffer);
    (mixer.route_source_to_default)(graph, second);
    (device.start_source)(second, 0.0, 2.0 / 48_000.0);
    let ordered = capture_sdl_service_audio(host, device_handle, 2).unwrap();
    assert_eq!(ordered, vec![0.05, 0.25, 0.1, 0.3]);
    let fading = (device.create_source)(device_handle, buffer);
    (mixer.route_source_to_bus)(graph, fading, bus);
    (mixer.set_bus_node_gain)(graph, bus, 0.0);
    (mixer.fade_bus_node_gain)(graph, bus, 1.0, 2.0 / 48_000.0 * 1_000.0);
    (device.start_source)(fading, 0.0, 3.0 / 48_000.0);
    let faded = capture_sdl_service_audio(host, device_handle, 3).unwrap();
    let expected = [0.0, 0.0, 0.05, 0.15, 0.15, 0.35];
    assert!(
        faded
            .iter()
            .zip(expected)
            .all(|(actual, expected)| (actual - expected).abs() < 0.000_001)
    );
    let public_mix = flight_media::create_audio_mixer(&mixer, device_handle, None);
    let public_bus = flight_media::create_audio_bus();
    public_bus.write().unwrap().gain = 0.5;
    let resource = flight_audio::create_audio_resource_from_samples(&channels, 48_000.0);
    let channel = flight_media::play_audio_resource(&device, device_handle, &resource, None)
        .expect("public audio channel");
    flight_media::route_audio_channel_to_mixer_bus(&mixer, &public_mix, &channel, &public_bus);
    assert_eq!(
        capture_sdl_service_audio(host, device_handle, 4).unwrap(),
        vec![0.05, 0.25, 0.1, 0.3, 0.15, 0.35, 0.2, 0.4]
    );
    flight_media::destroy_audio_channel(&channel);
    flight_media::destroy_audio_mixer(&mixer, &public_mix);

    // A 24 kHz mono stream on the 48 kHz device mixes with a clip source through the same
    // per-source gain and pan: each queued frame spans two output frames, and a dry queue renders
    // silence without advancing the position.
    let stream_host = capabilities
        .stream
        .as_ref()
        .expect("audio stream slot")
        .clone();
    let stream = flight_media::create_audio_stream(1, 24_000.0);
    assert!(flight_media::play_audio_stream(
        &device,
        &stream_host,
        device_handle,
        &stream
    ));
    assert!(flight_media::queue_audio_stream_samples(
        &stream,
        &[0.5, 0.25]
    ));
    assert_eq!(flight_media::get_audio_stream_pending_length(&stream), 2);
    assert_eq!(flight_media::get_audio_stream_position(&stream), 0);
    flight_media::set_audio_stream_gain(&stream, 0.5);
    flight_media::set_audio_stream_pan(&stream, 1.0);
    let clip = (device.create_source)(device_handle, buffer);
    (device.start_source)(clip, 0.0, 0.0);
    let mixed = capture_sdl_service_audio(host, device_handle, 6).unwrap();
    let expected = [
        0.1, 0.75, 0.2, 0.85, 0.3, 0.825, 0.4, 0.925, 0.0, 0.0, 0.0, 0.0,
    ];
    assert!(
        mixed
            .iter()
            .zip(expected)
            .all(|(actual, expected)| (actual - expected).abs() < 0.000_001),
        "{mixed:?}"
    );
    assert_eq!(flight_media::get_audio_stream_pending_length(&stream), 0);
    assert_eq!(flight_media::get_audio_stream_position(&stream), 2);

    assert!(flight_media::queue_audio_stream_samples(&stream, &[1.0]));
    flight_media::pause_audio_stream(&stream);
    assert_eq!(
        capture_sdl_service_audio(host, device_handle, 2).unwrap(),
        vec![0.0; 4]
    );
    assert_eq!(flight_media::get_audio_stream_pending_length(&stream), 1);
    flight_media::resume_audio_stream(&stream);
    assert_eq!(
        capture_sdl_service_audio(host, device_handle, 2).unwrap(),
        vec![0.0, 0.5, 0.0, 0.5]
    );
    assert_eq!(flight_media::get_audio_stream_position(&stream), 3);

    let stereo = flight_media::create_audio_stream(2, 48_000.0);
    assert!(flight_media::play_audio_stream(
        &device,
        &stream_host,
        device_handle,
        &stereo
    ));
    assert!(!(stream_host.queue_stream_samples)(
        flight_media::get_audio_stream_source_handle(&stereo),
        &[0.1, 0.2, 0.3],
    ));
    assert!(!(stream_host.queue_stream_samples)(clip, &[0.1]));
    assert_eq!(
        (stream_host.create_stream_source)(device_handle, 0, 48_000.0).0,
        0
    );
    assert_eq!(
        (stream_host.create_stream_source)(flight_host::AudioDeviceHandle(-7), 1, 48_000.0).0,
        0
    );
    flight_media::destroy_audio_stream(&stereo);
    flight_media::destroy_audio_stream(&stream);
    assert_eq!(
        (stream_host.get_stream_position)(flight_media::get_audio_stream_source_handle(&stream)),
        0
    );

    // A stream routed to a public mixer bus before it plays takes the bus on play: the half-gain
    // bus halves each queued frame. Unrouting returns the live source to the graph's default output
    // at full gain, and destroying the mixer leaves the stream playing unrouted.
    let routed_mix = flight_media::create_audio_mixer(&mixer, device_handle, None);
    let routed_bus = flight_media::create_audio_bus();
    routed_bus.write().unwrap().gain = 0.5;
    let routed = flight_media::create_audio_stream(1, 48_000.0);
    flight_media::route_audio_stream_to_mixer_bus(&mixer, &routed_mix, &routed, &routed_bus);
    assert!(flight_media::play_audio_stream(
        &device,
        &stream_host,
        device_handle,
        &routed
    ));
    assert!(flight_media::queue_audio_stream_samples(
        &routed,
        &[0.4, 0.8, 0.2, 0.6]
    ));
    assert_eq!(
        capture_sdl_service_audio(host, device_handle, 2).unwrap(),
        vec![0.2, 0.2, 0.4, 0.4]
    );
    flight_media::unroute_audio_stream_from_mixer_bus(&mixer, &routed_mix, &routed);
    assert_eq!(
        capture_sdl_service_audio(host, device_handle, 1).unwrap(),
        vec![0.2, 0.2]
    );
    flight_media::route_audio_stream_to_mixer_bus(&mixer, &routed_mix, &routed, &routed_bus);
    flight_media::destroy_audio_mixer(&mixer, &routed_mix);
    assert_eq!(
        capture_sdl_service_audio(host, device_handle, 2).unwrap(),
        vec![0.6, 0.6, 0.0, 0.0]
    );
    assert_eq!(flight_media::get_audio_stream_position(&routed), 4);
    flight_media::destroy_audio_stream(&routed);
    (device.destroy_source)(clip);

    let removed = (device.create_source)(device_handle, buffer);
    (device.on_source_ended)(
        removed,
        Some(Arc::new(|| {
            panic!("a destroyed source must not dispatch its pending callback")
        })),
    );
    (device.start_source)(removed, 0.0, 0.0);
    capture_sdl_service_audio(host, device_handle, 4).unwrap();
    (device.destroy_source)(removed);
    pump_sdl_service_host(host).unwrap();

    let before_resume = (device.get_device_time)(device_handle);
    (device.resume_device)(device_handle);
    pump_sdl_service_host(host).unwrap();

    let deadline = std::time::Instant::now() + Duration::from_secs(2);
    while (device.get_device_time)(device_handle) == before_resume
        && std::time::Instant::now() < deadline
    {
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!((device.get_device_time)(device_handle) > before_resume);

    (device.destroy_source)(source);
    (device.destroy_source)(source);
    (mixer.destroy_bus_node)(graph, bus);
    (mixer.destroy_mixer_graph)(graph);
    (device.destroy_buffer)(buffer);
    (device.destroy_device)(device_handle);
    (device.destroy_device)(device_handle);
    pump_sdl_service_host(host).unwrap();
    assert_eq!(
        get_sdl_service_audio_device_status(host, device_handle),
        SdlAudioDeviceStatus::Invalid
    );
}

#[cfg(unix)]
fn test_clipboard(host: &mut flight_host_sdl::SdlServiceHost) {
    let capabilities = get_sdl_service_clipboard_capabilities(host).clone();
    let text = capabilities.text.expect("dummy SDL video clipboard");
    let write = (text.write_text)("Flight • 飛行".to_string());
    pump_sdl_service_host(host).unwrap();
    assert!(block_on(write).unwrap());
    let has = (text.has_text)();
    let read = (text.read_text)();
    pump_sdl_service_host(host).unwrap();
    assert!(block_on(has).unwrap());
    assert_eq!(block_on(read).unwrap(), "Flight • 飛行");
    let clear = (text.clear)();
    pump_sdl_service_host(host).unwrap();
    assert!(block_on(clear).unwrap());
}

#[cfg(unix)]
fn test_dialog_facets(host: &mut flight_host_sdl::SdlServiceHost) {
    let dialogs = get_sdl_service_dialog_capabilities(host).clone();
    assert!(dialogs.directory_open.is_some());
    assert!(dialogs.file_open.is_some());
    assert!(dialogs.file_save.is_some());
    assert!(dialogs.image_open.is_none());
    assert!(dialogs.photo_capture.is_none());
    assert!(dialogs.prompt.is_none());
    assert!(dialogs.video_capture.is_none());

    let controller = flight_stream::create_abort_controller();
    flight_stream::abort_controller(&controller, None);
    let mut cancelled_options = flight_dialog::contract::create_open_file_dialog_options();
    cancelled_options.signal = Some(controller.signal);
    let cancelled = (dialogs.file_open.unwrap().open)(&cancelled_options);
    let checkbox = (dialogs.message.unwrap().message)(&flight_dialog::MessageDialogOptions {
        checkbox_label: Some("Remember".to_string()),
        buttons: None,
        cancel_id: None,
        checkbox_checked: None,
        default_id: None,
        detail: None,
        kind: None,
        message: "Unsupported options".to_string(),
        parent_window: None,
        signal: None,
        title: None,
    });
    pump_sdl_service_host(host).unwrap();
    assert!(
        block_on(cancelled)
            .unwrap_err()
            .message
            .contains("cancelled")
    );
    assert!(block_on(checkbox).unwrap_err().message.contains("checkbox"));
}

#[cfg(unix)]
fn test_file_system(host: &flight_host_sdl::SdlServiceHost, root: &Path) {
    let files = get_sdl_service_file_system_capabilities(host)
        .access
        .as_ref()
        .unwrap();
    assert!(block_on((files.make_directory.as_ref().unwrap())("data")).unwrap());
    assert!(
        block_on((files.write_text_file.as_ref().unwrap())(
            "data/item.txt",
            "alpha",
            None,
        ))
        .unwrap()
    );
    assert!(
        block_on((files.append_text_file.as_ref().unwrap())(
            "data/item.txt",
            "-beta",
            None,
        ))
        .unwrap()
    );
    assert_eq!(
        block_on((files.read_text_file.as_ref().unwrap())(
            "data/item.txt",
            None
        ))
        .unwrap()
        .unwrap(),
        "alpha-beta"
    );
    assert_eq!(
        block_on((files.read_text_file.as_ref().unwrap())(
            "data/missing.txt",
            None
        ))
        .unwrap(),
        None
    );
    assert!(!block_on((files.file_exists.as_ref().unwrap())("data/missing.txt")).unwrap());
    let stat = files.stat_file.as_ref().unwrap();
    for missing in [
        "data/missing.txt",
        "absent/child.txt",
        "data/item.txt/child",
    ] {
        assert_eq!(
            block_on(stat(missing)),
            Ok(None),
            "{missing} reports absence"
        );
    }
    let item = block_on(stat("data/item.txt")).unwrap().unwrap();
    assert_eq!(item.size, "alpha-beta".len());
    assert!(!item.is_directory && item.modified_time > 0.0);
    let data = block_on(stat("data")).unwrap().unwrap();
    assert!(data.is_directory && data.modified_time > 0.0);
    assert!(
        block_on((files.write_file_atomic.as_ref().unwrap())(
            "data/atomic.txt",
            FileAtomicWriteData::Text(flight_filesystem::FileAtomicWriteText { data: "atomic" }),
            None,
        ))
        .unwrap()
    );
    assert!(block_on((files.read_text_file.as_ref().unwrap())("../escape", None)).is_err());
    assert!(
        block_on((files.read_text_file.as_ref().unwrap())(
            root.parent().unwrap().to_str().unwrap(),
            None,
        ))
        .is_err()
    );
    assert!(!root.parent().unwrap().join("escape").exists());

    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(root.parent().unwrap(), root.join("link")).unwrap();
        assert!(
            block_on((files.read_text_file.as_ref().unwrap())(
                "link/escape",
                None
            ))
            .is_err()
        );
        std::fs::remove_file(root.join("link")).unwrap();
    }

    let controller = flight_stream::create_abort_controller();
    flight_stream::abort_controller(&controller, None);
    assert!(
        block_on((files.write_text_file.as_ref().unwrap())(
            "data/cancelled",
            "must not be written",
            Some(&controller.signal),
        ))
        .is_err()
    );
    assert!(!root.join("data/cancelled").exists());

    let moved_root = root.with_extension("moved");
    std::fs::rename(root, &moved_root).unwrap();
    std::fs::create_dir(root).unwrap();
    let result = block_on((files.read_text_file.as_ref().unwrap())(
        "data/item.txt",
        None,
    ));
    std::fs::remove_dir(root).unwrap();
    std::fs::rename(&moved_root, root).unwrap();
    assert_eq!(result.unwrap().as_deref(), Some("alpha-beta"));

    let entries = block_on((files.read_directory_recursive.as_ref().unwrap())(
        "data", None,
    ))
    .unwrap();
    assert_eq!(entries.len(), 2);
}

#[cfg(unix)]
fn acquire_keep_awake_off_thread(
    host: &mut flight_host_sdl::SdlServiceHost,
    capability: &HostPowerKeepAwakeCapability,
) -> PowerKeepAwakeAcquireReason {
    let capability = capability.clone();
    let worker =
        std::thread::spawn(move || block_on(acquire_power_keep_awake(&capability, None)).reason);
    // Another thread's request waits for the owner's pump, which applies it on the creator thread.
    while !worker.is_finished() {
        pump_sdl_service_host(host).unwrap();
        std::thread::sleep(Duration::from_millis(1));
    }
    return worker.join().unwrap();
}

#[cfg(unix)]
fn create_power_service_host(root: &Path, name: &str) -> flight_host_sdl::SdlServiceHost {
    let owner_root = root.join(name);
    std::fs::create_dir_all(&owner_root).unwrap();
    return create_sdl_service_host(&create_sdl_service_host_options(owner_root, name)).unwrap();
}

#[cfg(unix)]
fn get_keep_awake(host: &flight_host_sdl::SdlServiceHost) -> HostPowerKeepAwakeCapability {
    return get_sdl_service_power_keep_awake_capability(host)
        .expect("dummy SDL video keep-awake")
        .clone();
}

#[cfg(unix)]
fn is_screen_saver_enabled() -> bool {
    // SAFETY: the video owner is live and the query runs on its creator thread.
    return unsafe { sdl3::sys::video::SDL_ScreenSaverEnabled() };
}

#[cfg(unix)]
fn acquire(capability: &HostPowerKeepAwakeCapability) -> PowerKeepAwakeAcquireReason {
    return block_on(acquire_power_keep_awake(capability, None)).reason;
}

#[cfg(unix)]
fn release(capability: &HostPowerKeepAwakeCapability) -> PowerKeepAwakeReleaseReason {
    return block_on(release_power_keep_awake(capability)).reason;
}

#[cfg(unix)]
fn test_screen_saver_startup(case: &str) {
    let root = unique_temporary_root();
    std::fs::create_dir_all(&root).unwrap();
    for window in [false, true] {
        if case == "application" {
            // Even an application choice at the lowest priority takes precedence.
            assert!(sdl3::hint::set_with_priority(
                "SDL_VIDEO_ALLOW_SCREENSAVER",
                "0",
                &sdl3::hint::Hint::Default
            ));
        }
        // An existing video owner may already be inhibiting sleep without setting a hint.
        let _existing = (case == "existing").then(|| {
            let sdl = sdl3::init().unwrap();
            let video = sdl.video().unwrap();
            assert!(!is_screen_saver_enabled());
            return video;
        });
        let enabled = if window {
            let owner = flight_host_sdl::create_sdl_event_loop().unwrap();
            let enabled = is_screen_saver_enabled();
            flight_host_sdl::destroy_sdl_event_loop(owner).unwrap();
            enabled
        } else {
            let host = create_power_service_host(&root, "startup");
            let enabled = is_screen_saver_enabled();
            if case == "default" {
                assert_eq!(sdl3::hint::get("SDL_VIDEO_ALLOW_SCREENSAVER"), None);
            }
            if enabled {
                // Dummy refuses inhibition. A failed acquisition must restore the switch.
                let capability = get_keep_awake(&host);
                assert_eq!(acquire(&capability), PowerKeepAwakeAcquireReason::Failed);
                assert!(!is_power_keep_awake_active(&capability));
                assert!(is_screen_saver_enabled());
            }
            destroy_sdl_service_host(host).unwrap();
            enabled
        };
        assert_eq!(enabled, case == "default", "window={window}, case={case}");
    }
    std::fs::remove_dir_all(root).unwrap();
}

#[cfg(unix)]
fn test_power(host: &mut flight_host_sdl::SdlServiceHost, root: &Path) {
    let first = get_keep_awake(host);
    assert!(!is_screen_saver_enabled());
    assert!(!is_power_keep_awake_active(&first));
    assert_eq!(
        block_on(acquire_power_keep_awake(
            &first,
            Some(PowerKeepAwakeMode::PreventAppSuspension)
        ))
        .reason,
        PowerKeepAwakeAcquireReason::Unavailable
    );
    assert_eq!(release(&first), PowerKeepAwakeReleaseReason::Inactive);

    let mut second = create_power_service_host(root, "power-second");
    let second_keep_awake = get_keep_awake(&second);
    assert_eq!(acquire(&first), PowerKeepAwakeAcquireReason::Ok);
    assert_eq!(acquire(&first), PowerKeepAwakeAcquireReason::Ok);
    assert_eq!(
        acquire_keep_awake_off_thread(&mut second, &second_keep_awake),
        PowerKeepAwakeAcquireReason::Ok
    );
    assert!(is_power_keep_awake_active(&first));
    assert!(is_power_keep_awake_active(&second_keep_awake));

    // Each owner releases only its own hold.
    assert_eq!(release(&first), PowerKeepAwakeReleaseReason::Ok);
    assert_eq!(release(&first), PowerKeepAwakeReleaseReason::Inactive);
    assert!(is_power_keep_awake_active(&second_keep_awake));

    // Destroying an owner drops its hold and refuses its stale capability.
    assert_eq!(
        acquire_keep_awake_off_thread(host, &first),
        PowerKeepAwakeAcquireReason::Ok
    );
    destroy_sdl_service_host(second).unwrap();
    assert!(!is_power_keep_awake_active(&second_keep_awake));
    assert_eq!(
        acquire(&second_keep_awake),
        PowerKeepAwakeAcquireReason::Unavailable
    );
    assert_eq!(
        release(&second_keep_awake),
        PowerKeepAwakeReleaseReason::Inactive
    );
    assert!(is_power_keep_awake_active(&first));

    // A capability-level destroy drops the hold and refuses later requests on a live owner.
    let third = create_power_service_host(root, "power-third");
    let third_keep_awake = get_keep_awake(&third);
    assert_eq!(acquire(&third_keep_awake), PowerKeepAwakeAcquireReason::Ok);
    (third_keep_awake.destroy.as_ref().unwrap())();
    assert!(!is_power_keep_awake_active(&third_keep_awake));
    assert_eq!(
        acquire(&third_keep_awake),
        PowerKeepAwakeAcquireReason::Unavailable
    );
    drop(third);

    assert_eq!(release(&first), PowerKeepAwakeReleaseReason::Ok);
    assert!(!is_power_keep_awake_active(&first));
    assert!(!is_screen_saver_enabled());
}

#[cfg(unix)]
fn test_preferences(host: &flight_host_sdl::SdlServiceHost, root: &Path) {
    let capabilities = get_sdl_service_preferences_capabilities(host);
    let local = capabilities.local.as_ref().unwrap();
    let change = capabilities.change.as_ref().unwrap();
    let changes = Arc::new(AtomicUsize::new(0));
    let change_count = changes.clone();
    let release = (change.subscribe)(Arc::new(move |_change| {
        change_count.fetch_add(1, Ordering::SeqCst);
    }))
    .unwrap();
    assert!(matches!(
        (local.set_item)("../key", "value"),
        StorageMutationOutcome::Ok
    ));
    assert!(matches!(
        (local.get_item)("../key"),
        StorageValueOutcome::Ok(ref result) if result.value.as_deref() == Some("value")
    ));
    assert!(matches!(
        (local.keys)(),
        StorageValueOutcome::Ok(ref result) if result.value == vec!["../key".to_string()]
    ));
    assert_eq!(changes.load(Ordering::SeqCst), 1);
    assert!(!root.join("key").exists());
    assert!(root.join("preferences").is_dir());
    release();
    assert!(matches!(
        (local.remove_item)("../key"),
        StorageMutationOutcome::Ok
    ));
    assert_eq!(changes.load(Ordering::SeqCst), 1);
    (change.destroy)();
    (change.destroy)();
    assert!((change.subscribe)(Arc::new(|_| {})).is_none());
}

#[cfg(unix)]
fn queue_pending_task(spawn: &flight_host::HostSpawnCapability) -> oneshot::Receiver<()> {
    let (lifetime, dropped) = oneshot::channel();
    (spawn.spawn)(Box::pin(async move {
        let _lifetime = lifetime;
        pending::<()>().await;
    }));
    return dropped;
}

#[cfg(unix)]
fn test_spawn(host: &mut flight_host_sdl::SdlServiceHost) {
    let spawn = get_sdl_service_spawn_capability(host).clone();
    let timers = get_sdl_service_timer_capability(host).clone();
    assert!(Arc::ptr_eq(&spawn.provider, &timers.provider));

    let (send, mut receive) = oneshot::channel();
    let polls = Arc::new(AtomicUsize::new(0));
    let polled = polls.clone();
    let creator = std::thread::current().id();
    let worker_spawn = spawn.clone();
    std::thread::spawn(move || {
        (worker_spawn.spawn)(Box::pin(poll_fn(move |context| {
            assert_eq!(std::thread::current().id(), creator);
            polled.fetch_add(1, Ordering::SeqCst);
            return std::pin::Pin::new(&mut receive)
                .poll(context)
                .map(|received| received.unwrap());
        })));
    })
    .join()
    .unwrap();

    assert_eq!(polls.load(Ordering::SeqCst), 0);
    pump_sdl_service_host(host).unwrap();
    assert_eq!(polls.load(Ordering::SeqCst), 1);
    pump_sdl_service_host(host).unwrap();
    assert_eq!(polls.load(Ordering::SeqCst), 1);
    std::thread::spawn(move || send.send(()).unwrap())
        .join()
        .unwrap();
    pump_sdl_service_host(host).unwrap();
    assert_eq!(polls.load(Ordering::SeqCst), 2);

    let (timer_send, timer_receive) = oneshot::channel();
    let (report, mut completed) = oneshot::channel();
    let nested_spawn = spawn.clone();
    (spawn.spawn)(Box::pin(async move {
        timer_receive.await.unwrap();
        let mut first = true;
        poll_fn(|context| {
            if std::mem::take(&mut first) {
                context.waker().wake_by_ref();
                return Poll::Pending;
            }
            return Poll::Ready(());
        })
        .await;
        (nested_spawn.spawn)(Box::pin(async move { report.send(()).unwrap() }));
    }));
    pump_sdl_service_host(host).unwrap();
    assert_eq!(completed.try_recv().unwrap(), None);

    let timer_send = Mutex::new(Some(timer_send));
    (timers.set_timeout)(
        0.0,
        Arc::new(move || timer_send.lock().unwrap().take().unwrap().send(()).unwrap()),
    );
    for _ in 0..2 {
        pump_sdl_service_host(host).unwrap();
        assert_eq!(completed.try_recv().unwrap(), None);
    }
    pump_sdl_service_host(host).unwrap();
    assert_eq!(completed.try_recv().unwrap(), Some(()));
}

#[cfg(unix)]
fn test_timers(host: &mut flight_host_sdl::SdlServiceHost) {
    let timers = get_sdl_service_timer_capability(host).clone();
    let timeout_count = Arc::new(AtomicUsize::new(0));
    let callback_count = timeout_count.clone();
    (timers.set_timeout)(
        f64::NAN,
        Arc::new(move || {
            callback_count.fetch_add(1, Ordering::SeqCst);
        }),
    );
    assert_eq!(timeout_count.load(Ordering::SeqCst), 0);
    let before = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    let wall_clock = (timers.now_ms)();
    let after = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    assert!(wall_clock >= before.as_secs_f64() * 1_000.0);
    assert!(wall_clock <= after.as_secs_f64() * 1_000.0);
    pump_sdl_service_host(host).unwrap();
    assert_eq!(timeout_count.load(Ordering::SeqCst), 1);

    let later_cancel = Arc::new(Mutex::new(None::<flight_host::TimerHandle>));
    let earlier_cancel = later_cancel.clone();
    (timers.set_timeout)(
        0.0,
        Arc::new(move || {
            let later = earlier_cancel.lock().unwrap().take().unwrap();
            (later.cancel)();
        }),
    );
    *later_cancel.lock().unwrap() = Some((timers.set_timeout)(
        0.0,
        Arc::new(|| panic!("a cancelled timer in the due snapshot must not run")),
    ));
    let far_future = (timers.set_timeout)(
        f64::MAX,
        Arc::new(|| panic!("a large positive delay must not become immediately due")),
    );
    pump_sdl_service_host(host).unwrap();
    (far_future.cancel)();

    let cancelled_count = Arc::new(AtomicUsize::new(0));
    let cancelled_callback = cancelled_count.clone();
    let cancelled = (timers.set_timeout)(
        -1.0,
        Arc::new(move || {
            cancelled_callback.fetch_add(1, Ordering::SeqCst);
        }),
    );
    (cancelled.cancel)();
    (cancelled.cancel)();
    pump_sdl_service_host(host).unwrap();
    assert_eq!(cancelled_count.load(Ordering::SeqCst), 0);

    let interval_count = Arc::new(AtomicUsize::new(0));
    let interval_callback = interval_count.clone();
    let interval = (timers.set_interval)(
        f64::NAN,
        Arc::new(move || {
            interval_callback.fetch_add(1, Ordering::SeqCst);
        }),
    );
    std::thread::sleep(Duration::from_millis(2));
    pump_sdl_service_host(host).unwrap();
    assert_eq!(interval_count.load(Ordering::SeqCst), 1);
    (interval.cancel)();
    std::thread::sleep(Duration::from_millis(2));
    pump_sdl_service_host(host).unwrap();
    assert_eq!(interval_count.load(Ordering::SeqCst), 1);

    let reentrant_count = Arc::new(AtomicUsize::new(0));
    let outer_count = reentrant_count.clone();
    let reentrant_timers = timers.clone();
    (timers.set_timeout)(
        0.0,
        Arc::new(move || {
            outer_count.fetch_add(1, Ordering::SeqCst);
            let inner_count = outer_count.clone();
            (reentrant_timers.set_timeout)(
                0.0,
                Arc::new(move || {
                    inner_count.fetch_add(1, Ordering::SeqCst);
                }),
            );
        }),
    );
    pump_sdl_service_host(host).unwrap();
    assert_eq!(reentrant_count.load(Ordering::SeqCst), 1);
    pump_sdl_service_host(host).unwrap();
    assert_eq!(reentrant_count.load(Ordering::SeqCst), 2);

    let worker_count = Arc::new(AtomicUsize::new(0));
    let worker_callback = worker_count.clone();
    let worker_timers = timers.clone();
    std::thread::spawn(move || {
        (worker_timers.set_timeout)(
            0.0,
            Arc::new(move || {
                worker_callback.fetch_add(1, Ordering::SeqCst);
            }),
        );
    })
    .join()
    .unwrap();
    assert_eq!(worker_count.load(Ordering::SeqCst), 0);
    pump_sdl_service_host(host).unwrap();
    assert_eq!(worker_count.load(Ordering::SeqCst), 1);
}

#[cfg(unix)]
fn unique_temporary_root() -> PathBuf {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    return std::env::current_dir()
        .unwrap()
        .join("review-output")
        .join(format!(
            "flight-host-sdl-services-{}-{nonce}",
            std::process::id()
        ));
}

#[cfg(unix)]
mod capture_sdl_service_audio {
    #[test]
    fn is_exercised_on_the_main_thread() {}
}

#[cfg(unix)]
mod create_sdl_service_host {
    #[test]
    fn is_exercised_on_the_main_thread() {}
}

#[cfg(unix)]
mod create_sdl_service_host_options {
    #[test]
    fn is_exercised_on_the_main_thread() {}
}

#[cfg(unix)]
mod destroy_sdl_service_host {
    #[test]
    fn is_exercised_on_the_main_thread() {}
}

#[cfg(unix)]
mod explain_sdl_audio_handle {
    #[test]
    fn is_exercised_on_the_main_thread() {}
}

#[cfg(unix)]
mod explain_sdl_service_failure {
    #[test]
    fn is_exercised_on_the_main_thread() {}
}

#[cfg(unix)]
mod get_sdl_service_audio_capabilities {
    #[test]
    fn is_exercised_on_the_main_thread() {}
}

#[cfg(unix)]
mod get_sdl_service_software_audio_mixer {
    #[test]
    fn is_exercised_on_the_main_thread() {}
}

#[cfg(unix)]
mod get_sdl_service_audio_device_status {
    #[test]
    fn is_exercised_on_the_main_thread() {}
}

#[cfg(unix)]
mod get_sdl_service_clipboard_capabilities {
    #[test]
    fn is_exercised_on_the_main_thread() {}
}

#[cfg(unix)]
mod get_sdl_service_dialog_capabilities {
    #[test]
    fn is_exercised_on_the_main_thread() {}
}

#[cfg(unix)]
mod get_sdl_service_file_system_capabilities {
    #[test]
    fn is_exercised_on_the_main_thread() {}
}

#[cfg(unix)]
mod get_sdl_service_power_keep_awake_capability {
    #[test]
    fn is_exercised_on_the_main_thread() {}
}

#[cfg(unix)]
mod get_sdl_service_preferences_capabilities {
    #[test]
    fn is_exercised_on_the_main_thread() {}
}

#[cfg(unix)]
mod get_sdl_service_spawn_capability {
    #[test]
    fn is_exercised_on_the_main_thread() {}
}

#[cfg(unix)]
mod get_sdl_service_timer_capability {
    #[test]
    fn is_exercised_on_the_main_thread() {}
}

#[cfg(unix)]
mod pump_sdl_service_host {
    #[test]
    fn is_exercised_on_the_main_thread() {}
}
