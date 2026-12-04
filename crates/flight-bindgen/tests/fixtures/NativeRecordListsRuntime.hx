#if cpp
@:buildXml("<files id='haxe'><compilerflag value='-I@FLIGHT_FFI_INCLUDE@'/><compilerflag value='-include'/><compilerflag value='@FLIGHT_FFI_HEADER@'/></files><target id='haxe'><lib name='-L@FLIGHT_FFI_LIBRARY@'/><lib name='-lflight_ffi'/><flag value='-Wl,-rpath,@FLIGHT_FFI_LIBRARY@'/></target>")
#end
class NativeRecordListsRuntime {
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

	static function parsePixi():flight.PixiParseResult {
		var json = '{"behaviors":[]}';
		#if hl
		var bytes = haxe.io.Bytes.ofString(json);
		return cast NativeRecordListsFfi.parsePixi(bytes.getData());
		#elseif cpp
		return cast NativeRecordListsFfi.parsePixi(json);
		#else
		throw new haxe.Exception("NativeRecordListsRuntime requires HashLink or hxcpp");
		#end
	}

	static function verify(target:String):Void {
		var result = parsePixi();
		require(result != null, '$target Pixi parser returned null');
		var diagnostics = result.diagnostics;
		require(diagnostics.length == 1, '$target expected one real Pixi diagnostic');
		var diagnostic:flight.ImportDiagnosticView = diagnostics.get(0);
		require(diagnostic != null, '$target borrowed diagnostic view is null');
		require(rejects(function() {
			diagnostics.get(1);
		}), '$target out-of-range borrowed view lookup did not fail');
		NativeRecordListsFfi.freePixi(result);
		Sys.println('NATIVE_RECORD_LISTS_RUNTIME_OK target=$target family=ImportDiagnostic fields=7');
	}

	static function main():Void {
		#if hl
		verify("HashLink");
		#elseif cpp
		verify("hxcpp");
		#else
		throw new haxe.Exception("NativeRecordListsRuntime requires HashLink or hxcpp");
		#end
	}
}

#if hl
private extern class NativeRecordListsFfi {
	@:hlNative("flight", "flight_parse_pixi_particle_document")
	static function parsePixi(json:hl.Bytes):flight._hl.PixiParseResult;
	@:hlNative("flight", "flight_free_pixi_parse_result")
	static function freePixi(result:flight._hl.PixiParseResult):Void;
}
#elseif cpp
private extern class NativeRecordListsFfi {
	@:native("flight_parse_pixi_particle_document")
	static function parsePixi(json:cpp.ConstCharStar):flight._cpp.PixiParseResult;
	@:native("flight_free_pixi_parse_result")
	static function freePixi(result:flight._cpp.PixiParseResult):Void;
}
#end
