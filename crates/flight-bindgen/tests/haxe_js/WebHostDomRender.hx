// A Haxe JavaScript program written against generated externs only: the web host and the DOM renderer
// come from the typed TypeScript externs, the scene graph and platform queries from the Rust-derived ones.
// It binds built-in renderers to kinds with the kind-taking registrar and renders one native text node into
// a DOM container, then prints what the container holds for the runner to check.
import flight.HostWeb;
import flight.Render;
import flight.Scene2dDom;
import flight._js._fn.Node;
import flight._js._fn.Platform;
import flight._js._fn.Scene2D;
import flight._js._fn.Text;

class WebHostDomRender {
	static function main() {
		var host = HostWeb.webHost;
		// The web host's platform capability, typed by the Rust-derived externs, read by a Rust-derived query.
		var platform:String = Platform.getPlatformKind(host.platform.info);

		var document = js.Browser.document;
		var container = document.createElement("div");
		document.body.appendChild(container);

		var root = Scene2D.createDisplayObject();
		var label = Text.createNativeText();
		Text.setNativeTextString(label, "Hello from Haxe");
		Node.addNodeChild(root, label);
		// The Rust-derived externs carry no kind constants; a node reports its own kind.
		var rootKind:String = root.kind;
		var labelKind:String = label.kind;

		var state = Scene2dDom.createDomRenderState(container);
		// TypeScript checks renderer methods bivariantly, so a Node2D renderer registers where any node's
		// renderer is taken; Haxe function types are contravariant, so the narrowing is an explicit cast.
		Render.registerNodeRenderer(state, rootKind, cast Scene2dDom.domScene2DRenderer);
		var unbound = renderFrame(state, root, container);

		Render.registerNodeRenderer(state, labelKind, cast Scene2dDom.domNativeTextRenderer);
		var bound = renderFrame(state, root, container);

		js.Browser.console.log("FLIGHT_RESULT " + haxe.Json.stringify({
			platform: platform,
			rootKind: rootKind,
			labelKind: labelKind,
			unbound: unbound,
			bound: bound,
		}));
	}

	// Prepares and renders one frame, and returns the container's text and element count.
	static function renderFrame(state:flight._js.DomRenderState, root:Dynamic, container:js.html.Element):Dynamic {
		var prepared = Render.prepareScene2DRender(state, root);
		Scene2dDom.renderDomScene2D(state, root);
		return {
			prepared: prepared,
			text: container.textContent,
			elements: container.getElementsByTagName("*").length,
		};
	}
}
