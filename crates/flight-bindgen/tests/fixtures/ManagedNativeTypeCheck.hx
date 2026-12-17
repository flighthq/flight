import flight.nativeapi.NativeBegin;
import flight.nativeapi.NativeEnd;
import flight.nativeapi.NativeVec;

#if cpp
@:buildXml("<files id='haxe'><compilerflag value='-I@FLIGHT_FFI_INCLUDE@'/><compilerflag value='-include'/><compilerflag value='@FLIGHT_FFI_HEADER@'/></files><target id='haxe'><lib name='-L@FLIGHT_FFI_LIBRARY@'/><lib name='-lflight_ffi'/><flag value='-Wl,-rpath,@FLIGHT_FFI_LIBRARY@'/></target>")
#end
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
		Sys.println("MANAGED_NATIVE_RUNTIME_OK");
	}
}
