#if cpp
@:buildXml("<files id='haxe'><compilerflag value='-I@FLIGHT_FFI_INCLUDE@'/><compilerflag value='-include'/><compilerflag value='@FLIGHT_FFI_HEADER@'/></files><target id='haxe'><lib name='-L@FLIGHT_FFI_LIBRARY@'/><lib name='-lflight_ffi'/><flag value='-Wl,-rpath,@FLIGHT_FFI_LIBRARY@'/></target>")
#end
class NativeParticleObjectListRuntime {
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

	static function countVisible(pool:flight.ParticleObjectList):Int {
		var visible = 0;
		for (index in 0...pool.length) {
			if (pool.get(index).visible) visible++;
		}
		return visible;
	}

	// The same pool lifecycle as flight-ffi's strict-C particle_objects.c: a template copied into a
	// four-slot pool and released before simulation, one burst of two, death at the 0.5 s lifetime,
	// and completion after the 1 s duration.
	static function verify(target:String):Void {
		var template = flight.ParticleObject.create();
		require(template.alpha == 1 && template.scaleX == 1 && !template.visible, '$target default object');
		template.alpha = 0.25;
		template.x = 7;

		var pool = flight.ParticleObjectList.create();
		for (_ in 0...4) require(pool.push(template), '$target push copies the template');
		require(pool.length == 4, '$target pool has four slots');
		require(rejects(function() {
			pool.get(4);
		}), '$target out-of-range get was not rejected');

		// The pool owns copies: editing and releasing the template leaves every slot intact.
		template.alpha = 0.75;
		template.free();
		var slot = pool.get(3);
		require(slot.alpha == 0.25 && slot.x == 7, '$target slots keep the pushed values');

		var config = flight.Particles.createParticleEmitterConfig(null);
		config.spawnRate = 0;
		config.burstCount = 2;
		config.burstInterval = 0;
		config.lifetimeMin = 0.5;
		config.lifetimeMax = 0.5;
		config.duration = 1;
		config.looping = false;
		var state = flight.Particles.createParticleObjectsState();

		require(!flight.Particles.isParticleObjectsComplete(pool, state, config), '$target fresh emitter complete');
		flight.Particles.updateParticleObjects(pool, state, config, 0.1, null);
		require(countVisible(pool) == 2, '$target burst spawned ${countVisible(pool)}, expected 2');
		require(!pool.get(3).visible && pool.get(3).alpha == 0.25, '$target unspawned slot changed');

		flight.Particles.updateParticleObjects(pool, state, config, 0.5, null);
		require(countVisible(pool) == 0, '$target particles outlived their lifetime');
		require(!flight.Particles.isParticleObjectsComplete(pool, state, config), '$target complete before duration');

		// step takes the same pool, with no force or collider lists.
		flight.Particles.stepParticleObjects(pool, state, config, 0.5, null, null, null);
		require(flight.Particles.isParticleObjectsComplete(pool, state, config), '$target not complete after duration');

		flight.Particles.freeParticleObjectsState(state);
		flight.Particles.freeParticleEmitterConfig(config);
		pool.free();
		Sys.println('NATIVE_PARTICLE_OBJECT_LIST_RUNTIME_OK target=$target slots=4');
	}

	static function main():Void {
		#if hl
		verify("HashLink");
		#elseif cpp
		verify("hxcpp");
		#else
		throw new haxe.Exception("NativeParticleObjectListRuntime requires HashLink or hxcpp");
		#end
	}
}
