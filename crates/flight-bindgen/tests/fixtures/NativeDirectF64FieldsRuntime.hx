#if cpp
@:buildXml("<files id='haxe'><compilerflag value='-I@FLIGHT_FFI_INCLUDE@'/><compilerflag value='-include'/><compilerflag value='@FLIGHT_FFI_HEADER@'/></files><target id='haxe'><lib name='-L@FLIGHT_FFI_LIBRARY@'/><lib name='-lflight_ffi'/><flag value='-Wl,-rpath,@FLIGHT_FFI_LIBRARY@'/></target>")
#end
class NativeDirectF64FieldsRuntime {
	static function require(condition:Bool, message:String):Void {
		if (!condition) throw new haxe.Exception(message);
	}

	static function closeEnough(actual:Float, expected:Float):Bool {
		return Math.abs(actual - expected) < 0.000000001;
	}

	static function verify(target:String):Void {
		var left = NativeDirectF64FieldsFfi.createMassData();
		var right = NativeDirectF64FieldsFfi.createMassData();
		require(closeEnough(left.mass, 0.0), '$target fresh mass data is not zero');

		left.mass = 2.0;
		right.mass = 3.0;
		NativeDirectF64FieldsFfi.combineMassData(left, right);
		require(closeEnough(left.mass, 5.0), '$target native combine did not consume typed mass setters');

		NativeDirectF64FieldsFfi.computeBoxMassData(1.0, 2.0, 3.0, 4.0, left);
		require(closeEnough(left.mass, 192.0), '$target typed mass getter did not observe native box computation');
		require(closeEnough(left.inertiaXx, 832.0), '$target typed inertia getter did not observe native box computation');

		left.centerX = 7.25;
		require(closeEnough(left.centerX, 7.25), '$target typed centerX setter did not round-trip');

		NativeDirectF64FieldsFfi.freeMassData(right);
		NativeDirectF64FieldsFfi.freeMassData(left);
		Sys.println('NATIVE_DIRECT_F64_FIELDS_RUNTIME_OK target=$target family=Physics3DMassData.mass');
	}

	static function main():Void {
		#if hl
		verify("HashLink");
		#elseif cpp
		verify("hxcpp");
		#else
		throw new haxe.Exception("NativeDirectF64FieldsRuntime requires HashLink or hxcpp");
		#end
	}
}

#if hl
private extern class NativeDirectF64FieldsFfi {
	@:hlNative("flight", "flight_create_physics_3d_mass_data")
	static function createMassData():flight._hl.Physics3DMassData;
	@:hlNative("flight", "flight_combine_physics_3d_mass_data")
	static function combineMassData(target:flight._hl.Physics3DMassData, addend:flight._hl.Physics3DMassData):Void;
	@:hlNative("flight", "flight_compute_physics_3d_box_mass_data")
	static function computeBoxMassData(halfX:Float, halfY:Float, halfZ:Float, density:Float, out:flight._hl.Physics3DMassData):Void;
	@:hlNative("flight", "flight_free_physics3_dmass_data")
	static function freeMassData(value:flight._hl.Physics3DMassData):Void;
}
#elseif cpp
private extern class NativeDirectF64FieldsFfi {
	@:native("flight_create_physics_3d_mass_data")
	static function createMassData():flight._cpp.Physics3DMassData;
	@:native("flight_combine_physics_3d_mass_data")
	static function combineMassData(target:flight._cpp.Physics3DMassData, addend:flight._cpp.Physics3DMassData):Void;
	@:native("flight_compute_physics_3d_box_mass_data")
	static function computeBoxMassData(halfX:Float, halfY:Float, halfZ:Float, density:Float, out:flight._cpp.Physics3DMassData):Void;
	@:native("flight_free_physics3_dmass_data")
	static function freeMassData(value:flight._cpp.Physics3DMassData):Void;
}
#end
