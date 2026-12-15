#if cpp
@:buildXml("<files id='haxe'><compilerflag value='-DFLIGHT_HOST_SDL_SERVICES'/><compilerflag value='-I@FLIGHT_FFI_INCLUDE@'/><compilerflag value='-include'/><compilerflag value='@FLIGHT_FFI_HEADER@'/></files><target id='haxe'><lib name='-L@FLIGHT_FFI_LIBRARY@'/><lib name='-lflight_ffi'/><flag value='-Wl,-rpath,@FLIGHT_FFI_LIBRARY@'/></target>")
#end
class NativeSdlGamepadRuntime {
	static function main():Void {
		#if cpp
		var host = flight.HostSdlServices.createSdlServiceHost(Sys.getCwd(), "flight-gamepad");
		if (host == null) throw new haxe.Exception("SDL service unavailable");
		if (!flight.HostSdlServices.setSdlServiceHostGamepadRawMapped(host, true))
			throw new haxe.Exception("Could not request the physical view");
		if (!flight.HostSdlServices.pumpSdlServiceHost(host))
			throw new haxe.Exception("Could not pump the service");
		var count = flight.HostSdlServices.getSdlServiceHostGamepadEventCount(host);
		if (flight.HostSdlServices.getSdlServiceHostGamepadEventKind(host, count) != -1)
			throw new haxe.Exception("Past-end event accepted");
		if (flight.HostSdlServices.getSdlServiceHostGamepadModelId(host, -1) != null)
			throw new haxe.Exception("Invalid slot has a model");
		if (!flight.HostSdlServices.destroySdlServiceHost(host))
			throw new haxe.Exception("Could not destroy the service");
		Sys.println("NATIVE_SDL_GAMEPAD_RUNTIME_OK target=hxcpp");
		#else
		throw new haxe.Exception("NativeSdlGamepadRuntime requires hxcpp");
		#end
	}
}
