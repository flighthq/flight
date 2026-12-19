import flight.nativeapi.NativeBegin;
import flight.nativeapi.NativeEnd;
import flight.nativeapi.NativeVec;

import flight.nativeapi.Handles.CallbackCreateTextMeasureFunctionArg0;
import flight.nativeapi.Handles.CallbackCreateTextMeasureFunctionArg2;
import flight.nativeapi.NativeBuild;
import flight.nativeapi.NativeCompute;
import flight.nativeapi.NativeCreate;
import flight.nativeapi.NativeFree;
import flight.nativeapi.NativeGet;
import flight.nativeapi.NativeSet;

#if hl
private extern class Probe {
	@:hlNative("flight", "test_measure_address") public static function measure():hl.Bytes;
	@:hlNative("flight", "test_release_address") public static function release():hl.Bytes;
	@:hlNative("flight", "test_measure_calls") public static function calls():Int;
	@:hlNative("flight", "test_measure_releases") public static function releases():Int;
}
#end

#if cpp
@:cppFileCode('#include "@MEASURE_HEADER@"')
@:buildXml("<files id='haxe'><compilerflag value='-DFLIGHT_HOST_HEADLESS'/><compilerflag value='-I@FLIGHT_FFI_INCLUDE@'/><compilerflag value='-include'/><compilerflag value='@FLIGHT_FFI_HEADER@'/></files><target id='haxe'><lib name='-L@FLIGHT_FFI_LIBRARY@'/><lib name='-lflight_ffi'/><flag value='-Wl,-rpath,@FLIGHT_FFI_LIBRARY@'/></target>")
#end
class ManagedNativeTypeCheck {
	static function checkMeasure():Void {
		#if cpp
		var measure = CallbackCreateTextMeasureFunctionArg0.fromRaw(untyped __cpp__("&flight_test_measure"));
		var release = CallbackCreateTextMeasureFunctionArg2.fromRaw(untyped __cpp__("&flight_test_release"));
		var calls = () -> (untyped __cpp__("flight_measure_calls") : Int);
		var releases = () -> (untyped __cpp__("flight_measure_releases") : Int);
		#else
		var measure = CallbackCreateTextMeasureFunctionArg0.fromRaw(Probe.measure());
		var release = CallbackCreateTextMeasureFunctionArg2.fromRaw(Probe.release());
		var calls = () -> Probe.calls();
		var releases = () -> Probe.releases();
		#end
		var callback = NativeCreate.createTextMeasureFunction(measure, null, release);
		if (callback == null) throw "callback refused";
		var rich = NativeCreate.createRichText(null);
		NativeSet.setRichTextString(rich, "hello");
		var params = NativeBuild.buildRichTextLayoutParams(rich, callback);
		NativeFree.freeTextMeasureFunction(callback);
		if (params == null || releases() != 0) throw "lost retained callback";
		var result = NativeCreate.createTextLayoutResult();
		var beforeLayout = calls();
		NativeCompute.computeTextLayout(result, params);
		if (calls() <= beforeLayout) throw "text layout did not invoke the measure callback";
		if (NativeGet.getTextLayoutResultTextWidth(result) <= 0) throw "no measured width";
		NativeFree.freeTextLayoutParams(params);
		NativeFree.freeTextLayoutResultRef(result);
		NativeFree.freeNode(rich);
		if (releases() != 1) throw "incorrect release count";
	}

	static function checkBitmapReads():Void {
		var bitmap = NativeCreate.createBitmap(3, 2, haxe.Int64.ofInt(0x11223344));
		var region = NativeCreate.createBitmapRegion(bitmap, 1, 0, 2, 2);
		var histogram = NativeGet.getBitmapHistogram(region);
		if (NativeGet.getBitmapWidth(bitmap) != 3 || NativeGet.getBitmapHeight(bitmap) != 2)
			throw "bitmap dimensions";
		if (NativeGet.getBitmapHistogramBin(histogram, NativeGet.getImageChannelRed(), 17) != 4 ||
			NativeGet.getBitmapHistogramBin(histogram, NativeGet.getImageChannelAlpha(), 68) != 4)
			throw "bitmap histogram";
		NativeFree.freeBitmapHistogram(histogram);
		NativeFree.freeBitmapRegion(region);
		NativeFree.freeBitmapRef(bitmap);
	}

	static function main():Void {
		checkBitmapReads();
		checkMeasure();
		var commands = NativeVec.vecShapeCommandTokenCreate();
		var arrays = [commands];
		var byName = ["commands" => arrays[0]];
		var object = {commands: byName.get("commands")};
		if (NativeVec.vecShapeCommandTokenLen(object.commands) != 0) throw "expected empty list";
		var token = NativeCreate.createShapeCommandTokenFromNumber(42.5);
		if (!NativeVec.vecShapeCommandTokenPush(object.commands, token)) throw "push failed";
		NativeFree.freeShapeCommandToken(token);
		var borrowed = NativeVec.vecShapeCommandTokenGet(commands, 0);
		var number = new flight.nativeapi.Handles.Out<Float>(0.0);
		if (!NativeGet.getShapeCommandTokenNumber(borrowed, number) || number.value != 42.5)
			throw "number did not round trip";
		var flag = new flight.nativeapi.Handles.Out<Bool>(true);
		if (NativeGet.getShapeCommandTokenBoolean(borrowed, flag) || !flag.value)
			throw "wrong variant changed output";
		NativeVec.vecShapeCommandTokenFree(commands);
		var textToken = NativeCreate.createShapeCommandTokenFromString("Flight ✈");
		var text = NativeGet.getShapeCommandTokenString(textToken);
		if (text == null || text.readUtf8() != "Flight ✈") throw "UTF-8 did not round trip";
		NativeFree.freeString(text);
		NativeFree.freeShapeCommandToken(textToken);
		var pass = NativeBegin.beginWgpuRenderPass(null, null, null);
		if (pass != null) throw "invalid pass accepted";
		#if flight_custom_draw
		var draw = NativeBegin.beginWgpuCustomDraw(pass);
		if (draw != null || NativeSet.setWgpuCustomDrawScissorRect(draw, 0, 0, 1, 1)
			|| NativeEnd.endWgpuCustomDraw(draw))
			throw "invalid draw accepted";
		#end
		if (NativeEnd.endWgpuRenderPass(pass)) throw "invalid pass ended";
		Sys.println("MANAGED_NATIVE_RUNTIME_OK");
	}
}
