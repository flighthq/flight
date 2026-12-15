#if cpp
@:buildXml("<files id='haxe'><compilerflag value='-DFLIGHT_HOST_SHELL'/><compilerflag value='-I@FLIGHT_FFI_INCLUDE@'/><compilerflag value='-include'/><compilerflag value='@FLIGHT_FFI_HEADER@'/></files><target id='haxe'><lib name='-L@FLIGHT_FFI_LIBRARY@'/><lib name='-lflight_ffi'/><flag value='-Wl,-rpath,@FLIGHT_FFI_LIBRARY@'/></target>")
#end
class NativeShellSpawnRuntime {
	static function main():Void {
		#if cpp
		var host = flight.HostShell.createNativeShellHost();
		if (host == null) throw new haxe.Exception("Shell host unavailable");
		var capability = flight.HostShell.getNativeShellHostProcessCapability(host);
		if (capability == null) throw new haxe.Exception("Shell capability unavailable");
		// Allocate only the C output slot. The generated extern performs the launch.
		untyped __cpp__("char *flightSpawnError = nullptr");
		var process = flight.HostShell.spawnNativeShellProcess(capability,
			"/flight-missing-directory/no-such-child", null, 0, null, null, null, 0,
			untyped __cpp__("reinterpret_cast<void *>(&flightSpawnError)"));
		var reported:Bool = untyped __cpp__("flightSpawnError != nullptr && *flightSpawnError != 0");
		untyped __cpp__("flight_free_string(flightSpawnError)");
		flight.HostShell.destroyNativeShellHost(host);
		if (process != null || !reported) throw new haxe.Exception("Expected immediate launch refusal");
		Sys.println("NATIVE_SHELL_SPAWN_RUNTIME_OK target=hxcpp");
		#else
		throw new haxe.Exception("NativeShellSpawnRuntime requires hxcpp");
		#end
	}
}
