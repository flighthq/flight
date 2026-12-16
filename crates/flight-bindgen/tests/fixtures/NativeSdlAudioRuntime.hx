#if cpp
@:buildXml("<files id='haxe'><compilerflag value='-DFLIGHT_HOST_SDL_SERVICES'/><compilerflag value='-I@FLIGHT_FFI_INCLUDE@'/><compilerflag value='-include'/><compilerflag value='@FLIGHT_FFI_HEADER@'/></files><target id='haxe'><lib name='-L@FLIGHT_FFI_LIBRARY@'/><lib name='-lflight_ffi'/><flag value='-Wl,-rpath,@FLIGHT_FFI_LIBRARY@'/></target>")
@:cppFileCode('
static void flight_test_process(float *samples, size_t frames, float *scratch, size_t count, float rate) {
    if (count) for (size_t i = 0; i < 2 * frames; ++i) samples[i] *= scratch[0];
}
static void flight_test_update(const float *parameters, size_t length, float *scratch, size_t count, float rate) {
    if (count) scratch[0] = 0.5f;
}
')
#end
class NativeSdlAudioRuntime {
	static function require(ok:Bool, message:String):Void {
		if (!ok) throw new haxe.Exception(message);
	}

	static function main():Void {
		#if cpp
		var host = flight.HostSdlServices.createSdlServiceHost(Sys.getCwd(), "flight-audio");
		if (host == null) throw new haxe.Exception("SDL service unavailable");
		for (kind in ["AudioCompressorEffect", "AudioReverbEffect", "AudioDelayEffect", "AudioFilterEffect"]) {
			require(flight.HostSdlServices.isSdlServiceAudioEffectRegistered(host, kind), kind);
			require(flight.HostSdlServices.setSdlServiceAudioBuiltinEnabled(host, kind, false), "disable");
			require(!flight.HostSdlServices.isSdlServiceAudioEffectRegistered(host, kind), "still registered");
			require(flight.HostSdlServices.setSdlServiceAudioBuiltinEnabled(host, kind, true), "restore");
		}
		// The mixer invokes native functions on the audio thread. Keep managed closures out of it.
		var process:flight.SdlServicesHostProcessCallback = untyped __cpp__("&flight_test_process");
		var update:flight.SdlServicesHostUpdateCallback = untyped __cpp__("&flight_test_update");
		var custom = "FlightTestEffect";
		require(flight.HostSdlServices.registerSdlServiceAudioEffectProcessor(host, custom, 1, process, update), "register");
		require(flight.HostSdlServices.isSdlServiceAudioEffectRegistered(host, custom), "registration absent");
		require(flight.HostSdlServices.registerSdlServiceAudioEffectProcessor(host, custom, 0, null, null), "unregister");
		require(!flight.HostSdlServices.isSdlServiceAudioEffectRegistered(host, custom), "registration retained");
		var audio = flight.HostSdlServices.getSdlServiceHostAudioDevice(host);
		var streams = flight.HostSdlServices.getSdlServiceHostAudioStream(host);
		var mixerHost = flight.HostSdlServices.getSdlServiceHostAudioMixer(host);
		if (audio == null || streams == null || mixerHost == null) throw new haxe.Exception("Missing audio capability");

		// The device constructor and releases are C support functions outside the media module.
		var device:flight.AudioDeviceHandle = untyped __cpp__("flight_create_audio_device_handle({0}, 48000.0f)", audio);
		var mixer = flight.Media.createAudioMixer(mixerHost, device, null);
		var stream = flight.Media.createAudioStream(2, 48000);
		var aux = flight.Media.createAudioBus();
		require(!flight.Media.setAudioStreamSend(mixerHost, mixer, stream, aux, 0.5), "stopped stream");
		require(flight.Media.playAudioStream(audio, streams, device, stream), "play");
		require(flight.Media.setAudioStreamSend(mixerHost, mixer, stream, aux, 0.5), "send");
		require(flight.Media.setAudioStreamSend(mixerHost, mixer, stream, aux, 0), "remove");
		flight.Media.destroyAudioStream(stream);
		flight.Media.destroyAudioMixer(mixerHost, mixer);
		untyped __cpp__("flight_free_audio_stream_ref({0})", (cast stream : cpp.Pointer<cpp.Void>).raw);
		untyped __cpp__("flight_free_audio_bus_ref({0})", (cast aux : cpp.Pointer<cpp.Void>).raw);
		untyped __cpp__("flight_free_audio_mixer_ref({0})", (cast mixer : cpp.Pointer<cpp.Void>).raw);
		untyped __cpp__("flight_destroy_audio_device({0}, {1})", audio, device);
		untyped __cpp__("flight_free_audio_device_handle({0})", device);
		require(flight.HostSdlServices.destroySdlServiceHost(host), "destroy");
		require(!flight.HostSdlServices.isSdlServiceAudioEffectRegistered(host, "AudioDelayEffect"), "stale host");
		Sys.println("NATIVE_SDL_AUDIO_RUNTIME_OK target=hxcpp");
		#else
		throw new haxe.Exception("NativeSdlAudioRuntime requires hxcpp");
		#end
	}
}
