#if cpp
@:buildXml("<files id='haxe'><compilerflag value='-I@FLIGHT_FFI_INCLUDE@'/><compilerflag value='-include'/><compilerflag value='@FLIGHT_FFI_HEADER@'/></files><target id='haxe'><lib name='-L@FLIGHT_FFI_LIBRARY@'/><lib name='-lflight_ffi'/><flag value='-Wl,-rpath,@FLIGHT_FFI_LIBRARY@'/></target>")
#end
class NativeOptionOwnerFieldsRuntime {
	static function require(condition:Bool, message:String):Void {
		if (!condition) throw new haxe.Exception(message);
	}

	static function verify(target:String):Void {
		var options:flight.StandardPbrMaterialOptions = NativeOptionOwnerFieldsFfi.createOptions();
		require(!options.hasName(), '$target fresh name is present');
		require(options.name == null, '$target fresh name is not null');
		require(!options.hasRoughness(), '$target fresh roughness is present');
		require(options.roughness == null, '$target fresh roughness is not null');

		options.name = "";
		require(options.hasName(), '$target empty name is absent');
		require(options.name == "", '$target empty name did not round-trip');
		options.name = "gold";
		options.roughness = 0.5;
		options.doubleSided = false;
		require(options.name == "gold", '$target name did not round-trip');
		require(options.roughness == 0.5, '$target roughness did not round-trip');
		require(options.hasDoubleSided(), '$target false doubleSided is absent');

		var material = NativeOptionOwnerFieldsFfi.createGoldMaterial(cast options);
		require(material != null, '$target material creation returned null');
		require(NativeOptionOwnerFieldsFfi.getMaterialRoughness(material) == 0.5, '$target consumer lost roughness');
		NativeOptionOwnerFieldsFfi.freeMaterial(material);

		require(options.clearName(), '$target clear name failed');
		require(!options.hasName() && options.name == null, '$target name stayed present');
		options.roughness = null;
		require(!options.hasRoughness() && options.roughness == null, '$target null setter did not clear roughness');

		NativeOptionOwnerFieldsFfi.freeOptions(cast options);
		Sys.println('NATIVE_OPTION_OWNER_FIELDS_RUNTIME_OK target=$target');
	}

	static function main():Void {
		#if hl
		verify("HashLink");
		#elseif cpp
		verify("hxcpp");
		#else
		throw new haxe.Exception("NativeOptionOwnerFieldsRuntime requires HashLink or hxcpp");
		#end
	}
}

#if hl
private extern class NativeOptionOwnerFieldsFfi {
	@:hlNative("flight", "flight_create_standard_pbr_material_options")
	static function createOptions():flight._hl.StandardPbrMaterialOptions;
	@:hlNative("flight", "flight_create_gold_standard_pbr_material")
	static function createGoldMaterial(options:flight._hl.StandardPbrMaterialOptions):hl.Bytes;
	@:hlNative("flight", "flight_get_standard_pbr_material_roughness")
	static function getMaterialRoughness(material:hl.Bytes):Single;
	@:hlNative("flight", "flight_free_standard_pbr_material")
	static function freeMaterial(material:hl.Bytes):Void;
	@:hlNative("flight", "flight_free_standard_pbr_material_options")
	static function freeOptions(options:flight._hl.StandardPbrMaterialOptions):Void;
}
#elseif cpp
private extern class NativeOptionOwnerFieldsFfi {
	@:native("flight_create_standard_pbr_material_options")
	static function createOptions():flight._cpp.StandardPbrMaterialOptions;
	@:native("flight_create_gold_standard_pbr_material")
	static function createGoldMaterial(options:flight._cpp.StandardPbrMaterialOptions):cpp.Star<cpp.Void>;
	@:native("flight_get_standard_pbr_material_roughness")
	static function getMaterialRoughness(material:cpp.Star<cpp.Void>):Single;
	@:native("flight_free_standard_pbr_material")
	static function freeMaterial(material:cpp.Star<cpp.Void>):Void;
	@:native("flight_free_standard_pbr_material_options")
	static function freeOptions(options:flight._cpp.StandardPbrMaterialOptions):Void;
}
#end
