#if cpp
@:buildXml("<files id='haxe'><compilerflag value='-I@FLIGHT_FFI_INCLUDE@'/><compilerflag value='-include'/><compilerflag value='@FLIGHT_FFI_HEADER@'/></files><target id='haxe'><lib name='-L@FLIGHT_FFI_LIBRARY@'/><lib name='-lflight_ffi'/><flag value='-Wl,-rpath,@FLIGHT_FFI_LIBRARY@'/></target>")
#end
class NativeOptionScalarFieldsRuntime {
	static function require(condition:Bool, message:String):Void {
		if (!condition) throw new haxe.Exception(message);
	}

	static function verify(target:String):Void {
		var options = flight.Particles.createParticleEmitterConfigOptions();
		require(!options.hasSpawnRate(), '$target fresh spawnRate is present');
		require(options.spawnRate == null, '$target fresh spawnRate is not null');

		options.spawnRate = 12.5;
		require(options.hasSpawnRate(), '$target assigned spawnRate is absent');
		require(options.spawnRate == 12.5, '$target spawnRate did not round-trip');

		// False must remain distinguishable from absence.
		options.looping = false;
		require(options.hasLooping(), '$target false looping is absent');
		require(options.looping == false, '$target false looping did not round-trip');

		var config = flight.Particles.createParticleEmitterConfig(options);
		require(
			flight.Particles.getParticleEmitterConfigSpawnRate(config) == 12.5,
			'$target downstream config did not consume spawnRate'
		);

		require(options.clearSpawnRate(), '$target clear spawnRate failed');
		require(!options.hasSpawnRate() && options.spawnRate == null, '$target spawnRate stayed present');
		options.looping = null;
		require(!options.hasLooping() && options.looping == null, '$target null setter did not clear looping');

		flight.Particles.freeParticleEmitterConfig(config);
		flight.Particles.freeParticleEmitterConfigOptions(options);
		Sys.println('NATIVE_OPTION_SCALAR_FIELDS_RUNTIME_OK target=$target');
	}

	static function main():Void {
		#if hl
		verify("HashLink");
		#elseif cpp
		verify("hxcpp");
		#else
		throw new haxe.Exception("NativeOptionScalarFieldsRuntime requires HashLink or hxcpp");
		#end
	}
}
