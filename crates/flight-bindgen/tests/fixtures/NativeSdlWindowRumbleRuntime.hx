import flight.Input;

#if cpp
@:buildXml("<files id='haxe'><compilerflag value='-DFLIGHT_HOST_SDL'/><compilerflag value='-I@FLIGHT_FFI_INCLUDE@'/><compilerflag value='-include'/><compilerflag value='@FLIGHT_FFI_HEADER@'/></files><target id='haxe'><lib name='-L@FLIGHT_FFI_LIBRARY@'/><lib name='-lflight_ffi'/><flag value='-Wl,-rpath,@FLIGHT_FFI_LIBRARY@'/></target>")
#end
class NativeSdlWindowRumbleRuntime {
	static function main():Void {
		#if cpp
		var host = flight.HostSdl.createSdlHost(null);
		if (host == null) throw new haxe.Exception("SDL window unavailable");
		var rumble = flight.HostSdl.getSdlHostGamepadRumbleCapability(host);
		if (rumble == null) throw new haxe.Exception("Missing window rumble capability");
		var raw = flight._cpp.raw.RawC0.createGamepadRumbleOptions();
		var options:flight.GamepadRumbleOptions = cast raw;
		options.durationMs = 100;
		options.strongMagnitude = 0.5;
		options.weakMagnitude = 0.25;
		if (playInputGamepadRumble(rumble, -1, options) || resetInputGamepadRumble(rumble, -1))
			throw new haxe.Exception("Invalid gamepad slot accepted");
		flight.HostSdl.destroySdlHost(host);
		if (playInputGamepadRumble(rumble, 0, options) || resetInputGamepadRumble(rumble, 0))
			throw new haxe.Exception("Expired window rumble loan accepted");
		flight._cpp.raw.RawF.freeGamepadRumbleOptions(raw);
		Sys.println("NATIVE_SDL_WINDOW_RUMBLE_RUNTIME_OK target=hxcpp");
		#else
		throw new haxe.Exception("NativeSdlWindowRumbleRuntime requires hxcpp");
		#end
	}
}
