#if cpp
@:buildXml("<files id='haxe'><compilerflag value='-I@FLIGHT_FFI_INCLUDE@'/><compilerflag value='-include'/><compilerflag value='@FLIGHT_FFI_HEADER@'/></files><target id='haxe'><lib name='-L@FLIGHT_FFI_LIBRARY@'/><lib name='-lflight_ffi'/><flag value='-Wl,-rpath,@FLIGHT_FFI_LIBRARY@'/></target>")
#end
class NativeDirectStringFieldsRuntime {
	static function require(condition:Bool, message:String):Void {
		if (!condition) throw new haxe.Exception(message);
	}

	#if hl
	static function utf8(value:String):hl.Bytes {
		var encoded = haxe.io.Bytes.ofString(value);
		var raw = new hl.Bytes(encoded.length + 1);
		raw.blit(0, encoded.getData(), 0, encoded.length);
		raw.setUI8(encoded.length, 0);
		return raw;
	}
	#end

	static function create():Dynamic {
		#if hl
		return NativeDirectStringFieldsFfi.create(utf8("hero"), utf8("hero.png"), utf8("image"));
		#elseif cpp
		return NativeDirectStringFieldsFfi.create("hero", "hero.png", "image");
		#else
		throw new haxe.Exception("NativeDirectStringFieldsRuntime requires HashLink or hxcpp");
		#end
	}

	static function verify(target:String):Void {
		#if hl
		var descriptor:flight._hl.AssetDescriptor = create();
		#elseif cpp
		var descriptor:flight._cpp.AssetDescriptor = create();
		#end
		require(descriptor.id == "hero", '$target initial direct string did not round-trip');

		descriptor.id = "flight-✓";
		descriptor.url = "https://example.test/☃";
		require(descriptor.id == "flight-✓", '$target Unicode id did not round-trip');
		require(descriptor.id == "flight-✓", '$target repeated owned getter did not round-trip');
		require(descriptor.url == "https://example.test/☃", '$target Unicode URL did not round-trip');

		NativeDirectStringFieldsFfi.free(descriptor);
		Sys.println('NATIVE_DIRECT_STRING_FIELDS_RUNTIME_OK target=$target family=AssetDescriptor fields=id,url');
	}

	static function main():Void {
		#if hl
		verify("HashLink");
		#elseif cpp
		verify("hxcpp");
		#else
		throw new haxe.Exception("NativeDirectStringFieldsRuntime requires HashLink or hxcpp");
		#end
	}
}

#if hl
private extern class NativeDirectStringFieldsFfi {
	@:hlNative("flight", "flight_create_asset_descriptor")
	static function create(id:hl.Bytes, url:hl.Bytes, assetType:hl.Bytes):flight._hl.AssetDescriptor;
	@:hlNative("flight", "flight_free_asset_descriptor_ref")
	static function free(value:flight._hl.AssetDescriptor):Void;
}
#elseif cpp
private extern class NativeDirectStringFieldsFfi {
	@:native("flight_create_asset_descriptor")
	static function create(id:cpp.ConstCharStar, url:cpp.ConstCharStar, assetType:cpp.ConstCharStar):flight._cpp.AssetDescriptor;
	@:native("flight_free_asset_descriptor_ref")
	static function free(value:flight._cpp.AssetDescriptor):Void;
}
#end
