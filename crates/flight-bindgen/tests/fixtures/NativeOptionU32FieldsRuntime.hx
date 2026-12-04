#if cpp
@:buildXml("<files id='haxe'><compilerflag value='-I@FLIGHT_FFI_INCLUDE@'/><compilerflag value='-include'/><compilerflag value='@FLIGHT_FFI_HEADER@'/></files><target id='haxe'><lib name='-L@FLIGHT_FFI_LIBRARY@'/><lib name='-lflight_ffi'/><flag value='-Wl,-rpath,@FLIGHT_FFI_LIBRARY@'/></target>")
#end
class NativeOptionU32FieldsRuntime {
	static function require(condition:Bool, message:String):Void {
		if (!condition) throw new haxe.Exception(message);
	}

	static function verify(target:String):Void {
		var options = NativeOptionU32FieldsFfi.createOptions();
		require(!options.hasHeuristic(), '$target fresh heuristic is present');
		require(options.heuristic == null, '$target fresh heuristic is not null');

		options.heuristic = flight.BinPackHeuristic.BestAreaFit;
		require(options.hasHeuristic(), '$target assigned heuristic is absent');
		require(
			options.heuristic == flight.BinPackHeuristic.BestAreaFit,
			'$target enum heuristic did not round-trip'
		);

		// The native setter validates the enum discriminant and keeps the previous value on failure.
		options.heuristic = cast 99;
		require(
			options.heuristic == flight.BinPackHeuristic.BestAreaFit,
			'$target invalid enum discriminant changed the field'
		);

		// pack_rectangles is the real BinPackOptions consumer. Its empty-input path still resolves the
		// selected heuristic before producing a valid empty result.
		var rectangles = NativeOptionU32FieldsFfi.createRectangles();
		var result = NativeOptionU32FieldsFfi.packRectangles(rectangles, options);
		require(NativeOptionU32FieldsFfi.resultWidth(result) == 0, '$target consumer returned a non-empty width');
		require(NativeOptionU32FieldsFfi.resultHeight(result) == 0, '$target consumer returned a non-empty height');

		require(options.clearHeuristic(), '$target clear heuristic failed');
		require(!options.hasHeuristic() && options.heuristic == null, '$target heuristic stayed present');
		options.heuristic = flight.BinPackHeuristic.BestShortSideFit;
		options.heuristic = null;
		require(!options.hasHeuristic() && options.heuristic == null, '$target null setter did not clear heuristic');

		NativeOptionU32FieldsFfi.freeResult(result);
		NativeOptionU32FieldsFfi.freeRectangles(rectangles);
		NativeOptionU32FieldsFfi.freeOptions(options);
		Sys.println('NATIVE_OPTION_U32_FIELDS_RUNTIME_OK target=$target');
	}

	static function main():Void {
		#if hl
		verify("HashLink");
		#elseif cpp
		verify("hxcpp");
		#else
		throw new haxe.Exception("NativeOptionU32FieldsRuntime requires HashLink or hxcpp");
		#end
	}
}

#if hl
private extern class NativeOptionU32FieldsFfi {
	@:hlNative("flight", "flight_create_bin_pack_options")
	static function createOptions():flight._hl.BinPackOptions;
	@:hlNative("flight", "flight_free_bin_pack_options")
	static function freeOptions(options:flight._hl.BinPackOptions):Void;
	@:hlNative("flight", "flight_vec_packable_rectangle_create")
	static function createRectangles():hl.Bytes;
	@:hlNative("flight", "flight_vec_packable_rectangle_free")
	static function freeRectangles(rectangles:hl.Bytes):Void;
	@:hlNative("flight", "flight_pack_rectangles")
	static function packRectangles(rectangles:hl.Bytes, options:flight._hl.BinPackOptions):hl.Bytes;
	@:hlNative("flight", "flight_get_pack_result_width")
	static function resultWidth(result:hl.Bytes):Single;
	@:hlNative("flight", "flight_get_pack_result_height")
	static function resultHeight(result:hl.Bytes):Single;
	@:hlNative("flight", "flight_free_pack_result")
	static function freeResult(result:hl.Bytes):Void;
}
#elseif cpp
private extern class NativeOptionU32FieldsFfi {
	@:native("flight_create_bin_pack_options")
	static function createOptions():flight._cpp.BinPackOptions;
	@:native("flight_free_bin_pack_options")
	static function freeOptions(options:flight._cpp.BinPackOptions):Void;
	@:native("flight_vec_packable_rectangle_create")
	static function createRectangles():cpp.Star<cpp.Void>;
	@:native("flight_vec_packable_rectangle_free")
	static function freeRectangles(rectangles:cpp.Star<cpp.Void>):Void;
	@:native("flight_pack_rectangles")
	static function packRectangles(rectangles:cpp.Star<cpp.Void>, options:flight._cpp.BinPackOptions):cpp.Star<cpp.Void>;
	@:native("flight_get_pack_result_width")
	static function resultWidth(result:cpp.Star<cpp.Void>):Single;
	@:native("flight_get_pack_result_height")
	static function resultHeight(result:cpp.Star<cpp.Void>):Single;
	@:native("flight_free_pack_result")
	static function freeResult(result:cpp.Star<cpp.Void>):Void;
}
#end
