#if cpp
@:buildXml("<files id='haxe'><compilerflag value='-I@FLIGHT_FFI_INCLUDE@'/><compilerflag value='-include'/><compilerflag value='@FLIGHT_FFI_HEADER@'/></files><target id='haxe'><lib name='-L@FLIGHT_FFI_LIBRARY@'/><lib name='-lflight_ffi'/><flag value='-Wl,-rpath,@FLIGHT_FFI_LIBRARY@'/></target>")
#end
class NativeByteResultRuntime {
	static function require(condition:Bool, message:String):Void {
		if (!condition) throw new haxe.Exception(message);
	}

	static function rejects(action:Void->Void):Bool {
		try {
			action();
		} catch (_:Dynamic) {
			return true;
		}
		return false;
	}

	static function verify(result:flight.ByteResult, target:String):Void {
		require(result.length > 0, '$target result was empty');
		var originalLength = result.length;
		var copied = result.toBytes();
		require(copied.length == originalLength, '$target copy length changed');
		for (index in 0...originalLength) {
			require(result.get(index) == copied.get(index), '$target get/toBytes mismatch[$index]');
		}

		result.free();
		require(result.length == 0, '$target free did not clear length');
		result.free();
		require(rejects(function() {
			result.get(0);
		}), '$target get after free was not rejected');
		require(rejects(function() {
			result.toBytes();
		}), '$target toBytes after free was not rejected');
		Sys.println('NATIVE_BYTE_RESULT_RUNTIME_OK target=$target bytes=$originalLength');
	}

	static function verifyPrefix(hex:String, limit:Int, expected:flight.DeflateDecodeFailureReason, consumed:Int):Void {
		var input = haxe.io.Bytes.ofHex(hex);
		#if hl
		var ptr:hl.Bytes = input.getData();
		#elseif cpp
		var ptr:cpp.Star<cpp.Void> = untyped __cpp__("(void*){0}->GetBase()", input.getData());
		#end
		var raw = 0; // CompressionFraming.Raw
		var member = flight.Compression.decodeDeflateMember(ptr, input.length, limit, raw);
		require(member.reason == expected, "wrong member failure");
		require(member.consumedLength == consumed, "wrong consumed length");
		var prefix = flight.Compression.copyDeflateDecodeData(member);
		NativeMemberFfi.free(member);
		require(prefix.length == 2 && prefix.toBytes().toString() == "AB", "wrong independent prefix");
		prefix.free();
	}

	static function main():Void {
		verifyPrefix("010300fcff4142", 0, flight.DeflateDecodeFailureReason.Incomplete, 7);
		verifyPrefix("000200fdff41420763", 0, flight.DeflateDecodeFailureReason.Data, 8);
		verifyPrefix("010300fcff414243", 2, flight.DeflateDecodeFailureReason.OutputLimit, 7);
		#if hl
		var input = haxe.io.Bytes.ofString("native-byte-result-native-byte-result");
		var nativeInput:hl.Bytes = input.getData();
		verify(flight.Compression.compressDeflate(nativeInput, input.length), "HashLink");
		#elseif cpp
		verify(flight.Encoding.encodeUtf8("native-byte-result"), "hxcpp");
		#else
		throw new haxe.Exception("NativeByteResultRuntime requires HashLink or hxcpp");
		#end
	}
}

#if hl
private extern class NativeMemberFfi {
	@:hlNative("flight", "flight_free_deflate_decode_result")
	static function free(member:flight._hl.DeflateDecodeResult):Void;
}
#elseif cpp
private extern class NativeMemberFfi {
	@:native("flight_free_deflate_decode_result")
	static function free(member:flight._cpp.DeflateDecodeResult):Void;
}
#end
