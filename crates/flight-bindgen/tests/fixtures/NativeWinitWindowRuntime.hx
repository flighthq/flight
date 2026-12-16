#if cpp
@:buildXml("<files id='haxe'><compilerflag value='-DFLIGHT_HOST_WINIT'/><compilerflag value='-I@FLIGHT_FFI_INCLUDE@'/><compilerflag value='-include'/><compilerflag value='@FLIGHT_FFI_HEADER@'/></files><target id='haxe'><lib name='-L@FLIGHT_FFI_LIBRARY@'/><lib name='-lflight_ffi'/><flag value='-Wl,-rpath,@FLIGHT_FFI_LIBRARY@'/></target>")
#end
class NativeWinitWindowRuntime {
	static function require(condition:Bool, message:String):Void {
		if (!condition) throw new haxe.Exception(message);
	}

	static function main():Void {
		#if cpp
		var host = flight.HostWinit.createWinitHost("Flight Haxe winit proof", 64, 48, true,
			flight.WinitHostPowerPreference.HighPerformance);
		require(host != null, "Haxe extern did not open a winit window");
		var live:flight.WinitHost = cast host;
		var locales = new Array<String>();
		while (true) {
			var tag = flight.HostWinit.getWinitHostPreferredLocale(live, locales.length);
			if (tag == null) break;
			locales.push(tag);
		}
		require(locales.join(",") == "fr-CA,fr,en-US", "Incomplete locale preferences");
		require(flight.HostWinit.requestWinitHostPointerLock(live, true), "Lock request refused");
		var result = flight.HostWinit.pollWinitHostPointerLock(live);
		require(result == 0 || result == 3, "Invalid lock outcome");
		if (result == 0) {
			require(flight.HostWinit.requestWinitHostPointerLock(live, false), "Release refused");
			require(flight.HostWinit.pollWinitHostPointerLock(live) == 0, "Release failed");
		}
		var probe = flight.App.createAppWindow();
		var focus = flight.HostWinit.getWinitHostWindowFocusCapability(live);
		var fullscreen = flight.HostWinit.getWinitHostWindowFullscreenCapability(live);
		var state = flight.HostWinit.getWinitHostWindowStateCapability(live);
		var geometry = flight.HostWinit.getWinitHostWindowGeometryCapability(live);
		if (focus == null || fullscreen == null || state == null || geometry == null)
			throw new haxe.Exception("Missing winit window query capability");
		require(flight.App.getWindowFocusState(focus, probe) >= 0, "No initial focus state");
		require(flight.App.getWindowFullscreenState(fullscreen, probe) == 0, "Unexpected initial fullscreen");
		require(flight.App.getWindowMaximizedState(state, probe) >= 0, "No initial maximize state");
		require(flight.App.getWindowMinimizedState(state, probe) >= 0, "No initial minimize state");
		require(flight.App.getWindowScreenId(geometry, probe) >= 1, "No initial screen");
		flight.App.freeAppWindowRef(probe);
		var keepAwake = flight.HostWinit.getWinitHostPowerKeepAwakeCapability(live);
		if (keepAwake == null) throw new haxe.Exception("Haxe extern did not borrow display keep-awake");
		require(flight.HostWinit.setWinitHostDisplayKeepAwake(keepAwake, true), "Haxe extern could not hold the display awake");
		require(flight.HostWinit.setWinitHostDisplayKeepAwake(keepAwake, false), "Haxe extern could not release display keep-awake");
		require(flight.HostWinit.pumpWinitHost(live, null) != 2, "Haxe extern could not pump the winit window");
		require(flight.HostWinit.destroyWinitHost(live), "Haxe extern could not destroy the winit window");
		flight.HostWinit.freeWinitHost(live);
		Sys.println("NATIVE_WINIT_WINDOW_RUNTIME_OK target=hxcpp");
		#else
		throw new haxe.Exception("NativeWinitWindowRuntime requires hxcpp");
		#end
	}
}
