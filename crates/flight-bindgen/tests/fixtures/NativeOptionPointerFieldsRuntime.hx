#if cpp
@:buildXml("<files id='haxe'><compilerflag value='-I@FLIGHT_FFI_INCLUDE@'/><compilerflag value='-include'/><compilerflag value='@FLIGHT_FFI_HEADER@'/></files><target id='haxe'><lib name='-L@FLIGHT_FFI_LIBRARY@'/><lib name='-lflight_ffi'/><flag value='-Wl,-rpath,@FLIGHT_FFI_LIBRARY@'/></target>")
#end
class NativeOptionPointerFieldsRuntime {
	static function require(condition:Bool, message:String):Void {
		if (!condition) throw new haxe.Exception(message);
	}

	static function verify(target:String):Void {
		var states = NativeOptionPointerFieldsFfi.createStates();
		var authored = NativeOptionPointerFieldsFfi.createState();
		require(!states.hasHover() && states.hover == null, '$target fresh pointer field is present');

		authored.x = 0.5;
		states.hover = authored;
		require(states.hasHover(), '$target assigned pointer field is absent');
		var first:flight.FlightDocumentInteractiveState = cast states.hover;
		require(first != null && first.x == 0.5, '$target owned getter clone has the wrong value');
		first.free();

		// The setter borrows and clones: later mutations to the source handle do not affect the field.
		authored.x = 0.75;
		var second:flight.FlightDocumentInteractiveState = cast states.hover;
		require(second != null && second.x == 0.5, '$target borrowed setter retained the source handle');
		second.free();

		require(states.clearHover(), '$target pointer clear failed');
		states.hover = authored;
		states.hover = null;
		require(!states.hasHover() && states.hover == null, '$target null setter did not clear pointer field');

		authored.free();
		NativeOptionPointerFieldsFfi.freeStates(states);
		Sys.println('NATIVE_OPTION_POINTER_FIELDS_RUNTIME_OK target=$target');
	}

	static function main():Void {
		#if hl
		verify("HashLink");
		#elseif cpp
		verify("hxcpp");
		#else
		throw new haxe.Exception("NativeOptionPointerFieldsRuntime requires HashLink or hxcpp");
		#end
	}
}

#if hl
private extern class NativeOptionPointerFieldsFfi {
	@:hlNative("flight", "flight_create_flight_document_interactive_states")
	static function createStates():flight._hl.FlightDocumentInteractiveStates;
	@:hlNative("flight", "flight_free_flight_document_interactive_states")
	static function freeStates(states:flight._hl.FlightDocumentInteractiveStates):Void;
	@:hlNative("flight", "flight_create_flight_document_interactive_state")
	static function createState():flight._hl.FlightDocumentInteractiveState;
}
#elseif cpp
private extern class NativeOptionPointerFieldsFfi {
	@:native("flight_create_flight_document_interactive_states")
	static function createStates():flight._cpp.FlightDocumentInteractiveStates;
	@:native("flight_free_flight_document_interactive_states")
	static function freeStates(states:flight._cpp.FlightDocumentInteractiveStates):Void;
	@:native("flight_create_flight_document_interactive_state")
	static function createState():flight._cpp.FlightDocumentInteractiveState;
}
#end
