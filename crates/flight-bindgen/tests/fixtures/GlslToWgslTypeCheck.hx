import flight.GlslToWgsl;
import flight.GlslShaderStage;

#if cpp
@:buildXml("<files id='haxe'><compilerflag value='-I@FLIGHT_FFI_INCLUDE@'/><compilerflag value='-include'/><compilerflag value='@FLIGHT_FFI_HEADER@'/></files><target id='haxe'><lib name='-L@FLIGHT_FFI_LIBRARY@'/><lib name='-lflight_ffi'/><flag value='-Wl,-rpath,@FLIGHT_FFI_LIBRARY@'/></target>")
#end
class GlslToWgslTypeCheck {
	static function main():Void {
		var source = "#version 450\nlayout(location=0) out vec4 color; void main() { color = vec4(1.0); }";
		var wgsl:Null<String> = translateGlslToWgsl(source, GlslShaderStage.Fragment);
		if (wgsl == null || wgsl.indexOf("@fragment") < 0) throw "translation failed";
		if (explainGlslToWgsl(source, GlslShaderStage.Fragment) != null) throw "unexpected refusal";
		var invalid = "#version 450\nvoid main(";
		if (translateGlslToWgsl(invalid, GlslShaderStage.Fragment) != null) throw "invalid GLSL accepted";
		var reason:Null<String> = explainGlslToWgsl(invalid, GlslShaderStage.Fragment);
		if (reason == null || reason.length == 0) throw "missing diagnostic";
	}
}
