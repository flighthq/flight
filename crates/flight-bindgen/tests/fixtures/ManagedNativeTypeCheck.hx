import flight.nativeapi.NativeBegin;
import flight.nativeapi.NativeEnd;
import flight.nativeapi.NativeVec;

class ManagedNativeTypeCheck {
	static function main():Void {
		var commands = NativeVec.vecShapeCommandTokenCreate();
		var arrays = [commands];
		var byName = ["commands" => arrays[0]];
		var object = {commands: byName.get("commands")};
		if (NativeVec.vecShapeCommandTokenLen(object.commands) != 0) throw "expected empty list";
		NativeVec.vecShapeCommandTokenFree(commands);
		var pass = NativeBegin.beginWgpuRenderPass(null, null, null);
		if (pass != null) throw "invalid pass accepted";
		var draw = NativeBegin.beginWgpuCustomDraw(pass);
		if (draw != null || NativeEnd.endWgpuCustomDraw(draw)) throw "invalid draw accepted";
	}
}
