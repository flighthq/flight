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
