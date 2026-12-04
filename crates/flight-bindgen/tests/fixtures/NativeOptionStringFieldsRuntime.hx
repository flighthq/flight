#if cpp
@:buildXml("<files id='haxe'><compilerflag value='-I@FLIGHT_FFI_INCLUDE@'/><compilerflag value='-include'/><compilerflag value='@FLIGHT_FFI_HEADER@'/></files><target id='haxe'><lib name='-L@FLIGHT_FFI_LIBRARY@'/><lib name='-lflight_ffi'/><flag value='-Wl,-rpath,@FLIGHT_FFI_LIBRARY@'/></target>")
#end
class NativeOptionStringFieldsRuntime {
	static function require(condition:Bool, message:String):Void {
		if (!condition) throw new haxe.Exception(message);
	}

	static function takeProtocolUrl(parts:flight.ProtocolUrlParts):String {
		#if hl
		var raw = flight._hl._fn.Protocol.createProtocolUrl(cast parts);
		var value = @:privateAccess String.fromUTF8(raw);
		flight._hl.OptionStringFieldFfi.freeString(raw);
		return value;
		#elseif cpp
		var raw = flight._cpp._fn.Protocol.createProtocolUrl(cast parts);
		var value:String = (cast raw : cpp.ConstCharStar);
		flight._cpp.OptionStringFieldFfi.freeString(cast raw);
		return value;
		#else
		throw new haxe.Exception("NativeOptionStringFieldsRuntime requires HashLink or hxcpp");
		#end
	}

	static function verify(target:String):Void {
		var parts = NativeOptionStringPartsFfi.create();
		require(!parts.hasScheme(), '$target fresh scheme is present');
		require(parts.scheme == null, '$target fresh scheme is not null');

		// An empty string must remain distinguishable from absence.
		parts.scheme = "";
		require(parts.hasScheme(), '$target empty scheme is absent');
		require(parts.scheme == "", '$target empty scheme did not round-trip');

		parts.scheme = "flight";
		parts.host = "example.test";
		parts.path = "items";
		require(parts.scheme == "flight", '$target scheme did not round-trip');
		require(parts.host == "example.test", '$target host did not round-trip');
		require(parts.path == "items", '$target path did not round-trip');
		require(
			takeProtocolUrl(parts) == "flight://example.test/items",
			'$target downstream URL consumer did not receive copied strings'
		);

		require(parts.clearScheme(), '$target clear scheme failed');
		require(!parts.hasScheme() && parts.scheme == null, '$target scheme stayed present');
		parts.host = null;
		require(!parts.hasHost() && parts.host == null, '$target null setter did not clear host');

		NativeOptionStringPartsFfi.free(parts);
		Sys.println('NATIVE_OPTION_STRING_FIELDS_RUNTIME_OK target=$target');
	}

	static function main():Void {
		#if hl
		verify("HashLink");
		#elseif cpp
		verify("hxcpp");
		#else
		throw new haxe.Exception("NativeOptionStringFieldsRuntime requires HashLink or hxcpp");
		#end
	}
}

#if hl
private extern class NativeOptionStringPartsFfi {
	@:hlNative("flight", "flight_create_protocol_url_parts")
	static function create():flight._hl.ProtocolUrlParts;
	@:hlNative("flight", "flight_free_protocol_url_parts")
	static function free(parts:flight._hl.ProtocolUrlParts):Void;
}
#elseif cpp
private extern class NativeOptionStringPartsFfi {
	@:native("flight_create_protocol_url_parts")
	static function create():flight._cpp.ProtocolUrlParts;
	@:native("flight_free_protocol_url_parts")
	static function free(parts:flight._cpp.ProtocolUrlParts):Void;
}
#end
