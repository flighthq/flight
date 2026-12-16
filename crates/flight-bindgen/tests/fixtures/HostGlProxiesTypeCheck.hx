// Type-checked, never run: the FLIGHT_GL facade's proxies flow from create through prepare and free
// with no cast, and each GL carrier is its own type.
class HostGlProxiesTypeCheck {
	static function prepare(host:flight.GlContext, source:flight.FlightNode):Bool {
		var state:Null<flight.GlRenderState> = flight.HostGl.createGlRenderState(host, null);
		var proxies:Null<flight.GlScene2DRenderProxies> = flight.HostGl.createGlScene2dRenderProxies(host);
		if (state == null || proxies == null) return false;
		var prepared = flight.HostGl.prepareGlScene2dRender(state, proxies, source);
		flight.HostGl.freeGlScene2dRenderProxies(proxies);
		return prepared;
	}

	static function main():Void {
		var _ = prepare;
	}
}
