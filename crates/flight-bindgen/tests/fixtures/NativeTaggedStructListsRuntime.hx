#if cpp
@:buildXml("<files id='haxe'><compilerflag value='-I@FLIGHT_FFI_INCLUDE@'/><compilerflag value='-include'/><compilerflag value='@FLIGHT_FFI_HEADER@'/></files><target id='haxe'><lib name='-L@FLIGHT_FFI_LIBRARY@'/><lib name='-lflight_ffi'/><flag value='-Wl,-rpath,@FLIGHT_FFI_LIBRARY@'/></target>")
#end
class NativeTaggedStructListsRuntime {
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

	static function verify(target:String):Void {
		var color = flight.ColorKeyframe.create();
		color.time = 0.25;
		color.r = 0.5;
		color.g = 0.75;
		color.b = 1;
		var colors = flight.ColorKeyframeList.create();
		require(colors.push(color), '$target color push');
		color.time = 1;
		color.free();
		require(colors.length == 1, '$target color length');
		var colorView = colors.get(0);
		require(colorView.time == 0.25 && colorView.r == 0.5 && colorView.g == 0.75 && colorView.b == 1, '$target color copy/view');
		flight.Particles.particleColorCurveToKeyframes(colors, null, 0);
		require(colors.length == 0, '$target color consumer did not clear the tagged list');
		colors.free();

		var curve = flight.CurveKeyframe.create();
		curve.time = 0.5;
		curve.value = 0.75;
		var curves = flight.CurveKeyframeList.create();
		require(curves.push(curve), '$target curve push');
		curve.value = 0;
		curve.free();
		require(curves.length == 1 && curves.get(0).time == 0.5 && curves.get(0).value == 0.75, '$target curve copy/view');
		flight.Particles.particleCurveToKeyframes(curves, null, 0);
		require(curves.length == 0, '$target curve consumer did not clear the tagged list');
		curves.free();

		var segment = flight.TextSegment.create();
		segment.start = 3;
		segment.end = 8;
		segment.isWordLike = false;
		var segments = flight.TextSegmentList.create();
		require(segments.push(segment), '$target segment push');
		segment.start = 0;
		segment.free();
		require(segments.length == 1 && segments.get(0).start == 3 && segments.get(0).end == 8, '$target segment copy/view');
		require(rejects(function() {
			segments.get(1);
		}), '$target segment out-of-range get');
		segments.free();

		var source = flight.VideoResourceUrl.create();
		source.type = "video/mp4";
		var sources = flight.VideoResourceUrlList.create();
		require(sources.push(source), '$target video source push');
		source.type = null;
		source.free();
		require(sources.length == 1 && sources.get(0) != null, '$target video source copy/view');
		sources.free();

		Sys.println('NATIVE_TAGGED_STRUCT_LISTS_RUNTIME_OK target=$target families=4');
	}

	static function main():Void {
		#if hl
		verify("HashLink");
		#elseif cpp
		verify("hxcpp");
		#else
		throw new haxe.Exception("NativeTaggedStructListsRuntime requires HashLink or hxcpp");
		#end
	}
}
