#if cpp
@:buildXml("<files id='haxe'><compilerflag value='-I@FLIGHT_FFI_INCLUDE@'/><compilerflag value='-include'/><compilerflag value='@FLIGHT_FFI_HEADER@'/></files><target id='haxe'><lib name='-L@FLIGHT_FFI_LIBRARY@'/><lib name='-lflight_ffi'/><flag value='-Wl,-rpath,@FLIGHT_FFI_LIBRARY@'/></target>")
#end
class NativeDirectEnumFieldsRuntime {
	static function require(condition:Bool, message:String):Void {
		if (!condition) throw new haxe.Exception(message);
	}

	static function verify(target:String):Void {
		var track = NativeDirectEnumFieldsFfi.createTrack();
		require(track.interpolation == flight.AnimationInterpolation.Linear, '$target fresh track is not linear');

		track.interpolation = flight.AnimationInterpolation.Step;
		require(track.interpolation == flight.AnimationInterpolation.Step, '$target step assignment did not round-trip');

		var clone = NativeDirectEnumFieldsFfi.cloneTrack(track);
		require(clone.interpolation == flight.AnimationInterpolation.Step, '$target clone did not consume step interpolation');

		// The native setter validates the enum discriminant and keeps the previous value on failure.
		track.interpolation = cast 99;
		require(track.interpolation == flight.AnimationInterpolation.Step, '$target invalid enum changed the track');

		track.interpolation = flight.AnimationInterpolation.Cubic;
		var cubicClone = NativeDirectEnumFieldsFfi.cloneTrack(track);
		require(cubicClone.interpolation == flight.AnimationInterpolation.Cubic, '$target clone did not consume cubic interpolation');

		NativeDirectEnumFieldsFfi.freeTrack(cubicClone);
		NativeDirectEnumFieldsFfi.freeTrack(clone);
		NativeDirectEnumFieldsFfi.freeTrack(track);
		Sys.println('NATIVE_DIRECT_ENUM_FIELDS_RUNTIME_OK target=$target family=AnimationTrack.interpolation');
	}

	static function main():Void {
		#if hl
		verify("HashLink");
		#elseif cpp
		verify("hxcpp");
		#else
		throw new haxe.Exception("NativeDirectEnumFieldsRuntime requires HashLink or hxcpp");
		#end
	}
}

#if hl
private extern class NativeDirectEnumFieldsFfi {
	@:hlNative("flight", "flight_create_animation_track")
	static function createTrack():flight._hl.AnimationTrack;
	@:hlNative("flight", "flight_clone_animation_track")
	static function cloneTrack(track:flight._hl.AnimationTrack):flight._hl.AnimationTrack;
	@:hlNative("flight", "flight_free_animation_track")
	static function freeTrack(track:flight._hl.AnimationTrack):Void;
}
#elseif cpp
private extern class NativeDirectEnumFieldsFfi {
	@:native("flight_create_animation_track")
	static function createTrack():flight._cpp.AnimationTrack;
	@:native("flight_clone_animation_track")
	static function cloneTrack(track:flight._cpp.AnimationTrack):flight._cpp.AnimationTrack;
	@:native("flight_free_animation_track")
	static function freeTrack(track:flight._cpp.AnimationTrack):Void;
}
#end
