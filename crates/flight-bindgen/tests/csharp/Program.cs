using System;
using System.Diagnostics;
using System.IO;
using System.Runtime.InteropServices;
using Flight;

using var api = new Api(args[0]);
if (args[1] == "window") { Window(); return; }
if (args[1] == "cost") { Cost(); return; }

Render(File.ReadAllBytes(args[1]));
Events();
Data();
using var missing = api.FlightGetNodeChildAt(default, -1);
Check(missing.IsNull, "expected null sentinel");
Console.WriteLine("5 sentinel passed");

static void Check(bool ok, string step)
{
    if (!ok) throw new InvalidOperationException(step);
}

void Graph(FlightNodeHandle scene)
{
    using var root = api.FlightCreateDisplayObject();
    using var sprite = api.FlightCreateSprite();
    using var shape = api.FlightCreateShape();
    using var bitmap = api.FlightCreateBitmap(2, 2, 0xff0000ff);
    using var source = api.FlightBitmapAsTextureSource(bitmap);
    using var texture = api.FlightCreateTexture(default);
    api.FlightSetTextureSourceTexture(texture, source);
    using var image = api.FlightCreateSprite();
    Check(api.FlightSetSpriteTexture(image, texture), "bitmap sprite");
    using var text = api.FlightCreateNativeText();
    foreach (var child in new[] { sprite, shape, image, text })
    {
        using var added = api.FlightAddNodeChild(root, child);
        Check(api.FlightNodeEquals(child, added), "add");
    }
    Check(api.FlightGetNodeChildCount(root) == 4, "child count");
    api.FlightSetNodeChildIndex(root, text, 0);
    Check(api.FlightGetNodeChildIndex(root, text) == 0, "reorder");
    Check(api.FlightSetNode2dX(sprite, 12.5) && api.FlightGetNode2dX(sprite) == 12.5, "transform");
    Check(api.FlightSetNode2dAlpha(sprite, 0.5f) && api.FlightGetNode2dAlpha(sprite) == 0.5f, "alpha");
    Check(api.FlightSetNode2dVisible(sprite, false) && !api.FlightGetNode2dVisible(sprite), "visible");
    Check(api.FlightSetNode2dBlendMode(sprite, 3, true) && api.FlightGetNode2dBlendMode(sprite) == 3, "blend");
    Check(api.FlightSetNodeName(text, "label") && api.FlightGetNodeName(text) == "label", "name");
    using var removed = api.FlightRemoveNodeChild(root, shape);
    Check(api.FlightNodeEquals(shape, removed) && api.FlightGetNodeChildCount(root) == 3, "remove");
    api.FlightAppendShapeBeginFill(shape, 0x0000ffff);
    api.FlightAppendShapeCircle(shape, 43, 26, 3);
    api.FlightAppendShapeEndFill(shape);
    using var restored = api.FlightAddNodeChild(root, shape);
    Check(api.FlightSetNode2dX(image, 42), "position bitmap");
    using var attached = api.FlightAddNodeChild(scene, root);
    Check(api.FlightNodeEquals(root, attached), "attach graph to scene");
    Console.WriteLine("1 scene graph passed");
}

void Render(byte[] reference)
{
    const string scene = """
        <svg xmlns="http://www.w3.org/2000/svg" width="48" height="32"><rect width="48" height="32" fill="#ffffff"/><rect x="6" y="4" width="30" height="18" fill="#ff0000"/><rect x="24" y="10" width="16" height="14" fill="#00ff00"/></svg>
        """;
    using var host = api.FlightCreateNativeCanvasHost();
    var capability = api.FlightGetNativeCanvasHostCapability(host);
    using var routes = api.FlightCreateCanvasHostSurfaces();
    using var surface = api.FlightCreateCanvasHostSurface(routes, capability, 48, 32);
    using var options = api.FlightCanvasScene2dRenderPreset();
    Check(api.FlightSetCanvasRenderStateOptionsCanvasHost(options, capability), "set canvas host");
    using var state = api.FlightCreateCanvasRenderState(options);
    api.FlightRegisterCanvasHost(state, capability);
    api.FlightEnableCanvasClip(state);
    using var target = api.FlightCreateCanvasScreenRenderTarget(surface);
    using var proxies = api.FlightCreateCanvasScene2dRenderProxies();
    using var root = api.FlightCreateScene2dFromSvgDocument(scene, default, default);
    Graph(root);
    using var red = api.FlightGetNodeChildAt(root, 1);
    using var green = api.FlightGetNodeChildAt(root, 2);
    byte[] rgba = new byte[48 * 32 * 4];
    void Draw()
    {
        Check(api.FlightPrepareCanvasScene2dRender(state, proxies, root), "prepare");
        using var pass = api.FlightBeginCanvasRenderPass(state, target, default);
        api.FlightRenderCanvasScene2d(state, proxies, pass, root, default);
        api.FlightEndCanvasRenderPass(state, pass);
        Check(api.FlightReadNativeCanvasSurfacePixels(host, surface, rgba, out uint w, out uint h)
            && w == 48 && h == 32, "read back");
    }
    Draw();
    Check(!rgba.AsSpan().SequenceEqual(reference), "frame must change");
    using var clip = api.FlightCreateClipRegionFromCircle(18, 9, 5, 0.1);
    Check(api.FlightSetNode2dClip(red, clip) && api.FlightSetNode2dVisible(green, false), "clip");
    api.FlightInvalidateNodeAppearance(green);
    Draw();
    Check(rgba.AsSpan().SequenceEqual(reference), "C pixel reference");
    api.FlightDestroyCanvasRenderState(state, proxies);
    target.Dispose();
    api.FlightDestroyCanvasHostSurface(routes, surface);
    Console.WriteLine("2 headless render passed (6144 RGBA bytes)");
}

void Events()
{
    using var root = api.FlightCreateNode2d(null);
    using var button = api.FlightCreateNode2d(null);
    using var added = api.FlightAddNodeChild(root, button);
    api.FlightSetNode2dX(button, 50);
    using var rect = api.FlightCreateRectangle(0, 0, 20, 20);
    using var hit = api.FlightCreateHitAreaFromRect(rect);
    api.FlightSetNodeHitArea(button, hit);
    api.FlightSetNodeHitTestEnabled(button, true);
    using var manager = api.FlightCreateInteractionManager(root, default);
    const InteractionSignalName signal = InteractionSignalName.OnPointerDown;
    int calls = 0, releases = 0;
    using var slot = api.FlightConnectInteractionSignal(manager, button, (uint)signal,
        _ => ++calls, default, () => ++releases);
    Check(!slot.IsNull, "connect");
    GC.Collect();
    api.FlightDispatchInteractionPointerDown(manager, 55, 5, 0, default);
    Check(calls == 1 && releases == 0, "dispatch");
    api.FlightDisconnectInteractionSignal(manager, button, signal, slot);
    api.FlightDispatchInteractionPointerDown(manager, 55, 5, 0, default);
    Check(calls == 1 && releases == 1, "disconnect");
    using var rejected = api.FlightConnectInteractionSignal(manager, button, uint.MaxValue,
        _ => ++calls, default, () => ++releases);
    Check(rejected.IsNull && calls == 1 && releases == 2, "rejected callback release");
    Console.WriteLine("3 event and one context release passed");
}

void Data()
{
    float[] values = new float[16], copied = new float[16];
    for (int i = 0; i < 16; ++i) values[i] = i + 0.5f;
    using var matrix = api.FlightCreateMatrix4();
    api.FlightSetMatrix4FromFloat32Array(matrix, 0, values);
    api.FlightWriteMatrix4ToFloat32Array(copied, 0, matrix);
    Check(copied.AsSpan().SequenceEqual(values), "matrix");
    using var node = api.FlightCreateShape();
    const string name = "Tromsø ✈ 空";
    Check(api.FlightSetNodeName(node, name) && api.FlightGetNodeName(node) == name, "UTF-8");
    using var bitmap = api.FlightCreateBitmap(2, 1, 0);
    using var region = api.FlightCreateBitmapRegion(bitmap, 0, 0, 2, 1);
    byte[] pixels = [1, 2, 3, 255, 4, 5, 6, 255];
    byte[] read = new byte[pixels.Length];
    api.FlightWriteBitmapPixels(region, pixels);
    api.FlightExtractBitmapPixels(read, region);
    Check(read.AsSpan().SequenceEqual(pixels), "bulk pixels");
    using var opts = api.FlightCreateBitmapBoxBlurOptions();
    Check(api.FlightSetBitmapBoxBlurOptionsRadiusX(opts, 8)
        && api.FlightGetBitmapBoxBlurOptionsRadiusX(opts) == 8
        && api.FlightSetBitmapBoxBlurOptionsRadiusX(opts, null)
        && api.FlightGetBitmapBoxBlurOptionsRadiusX(opts) is null, "optional field");
    Console.WriteLine("4 data round trips passed");
}

void Window()
{
    int thread = Environment.CurrentManagedThreadId;
    using var loop = api.FlightCreateSdlNativeEventLoop();
    using var opts = api.FlightCreateSdlHostOptions("Flight", 160, 120, true);
    Check(api.FlightSetSdlHostOptionsRenderBackend(opts, 2), "external renderer");
    using var window = api.FlightCreateSdlNativeWindowFromOptions(loop, opts, out string? error);
    Check(!window.IsNull, error ?? "window");
    for (int frame = 0; frame < 5; ++frame)
        Check(thread == Environment.CurrentManagedThreadId && api.FlightPumpNativeEventLoop(loop, out _) == 0, "pump");
    Check(api.FlightGetNativeWindowMetrics(window, out uint w, out uint h, out _) && w > 0 && h > 0, "metrics");
    Console.WriteLine("6 window passed (5 frames)");
}

unsafe void Cost()
{
    using var node = api.FlightCreateSprite();
    api.FlightSetNode2dX(node, 1);
    double sum = 0;
    var timer = Stopwatch.StartNew();
    for (int i = 0; i < 1_000_000; ++i) sum += api.FlightGetNode2dX(node);
    timer.Stop();
    Check(sum == 1_000_000, "getter");
    Console.WriteLine($"1M getters {timer.Elapsed.TotalMilliseconds:F3} ms");

    // Use the same raw pointers in both loops. Never unwrap a typed handle.
    const int count = 10_000, frames = 100;
    var nodes = new FlightNode*[count];
    nint shim = NativeLibrary.Load(args[2]);
    try
    {
        var loop = (delegate* unmanaged[Cdecl]<FlightNode**, nuint, double, byte>)
            NativeLibrary.GetExport(shim, "test_set_x");
        var setX = api.Raw.FlightSetNode2dX;
        var getX = api.Raw.FlightGetNode2dX;
        for (int i = 0; i < count; ++i)
        {
            nodes[i] = api.Raw.FlightCreateSprite();
            Check(nodes[i] != null, "sprite allocation");
        }
        fixed (FlightNode** pointers = nodes)
        {
            Check(loop(pointers, count, 0) != 0, "warm up C loop");
            timer.Restart();
            for (int frame = 1; frame <= frames; ++frame)
                foreach (var target in nodes)
                    if (setX(target, frame) == 0) throw new InvalidOperationException("set X");
            timer.Stop();
            Console.WriteLine($"10k direct X writes {timer.Elapsed.TotalMilliseconds / frames:F3} ms/frame");
            foreach (var target in nodes)
                Check(getX(target) == frames && setX(target, 0) != 0, "direct X");
            timer.Restart();
            for (int frame = 1; frame <= frames; ++frame)
                if (loop(pointers, count, frame) == 0) throw new InvalidOperationException("C loop");
            timer.Stop();
            foreach (var target in nodes) Check(getX(target) == frames, "C loop X");
            Console.WriteLine($"10k test-only C loop X writes {timer.Elapsed.TotalMilliseconds / frames:F3} ms/frame (one crossing, public batch unavailable)");
        }
    }
    finally
    {
        foreach (var target in nodes)
            if (target != null) api.Raw.FlightFreeNode(target);
        NativeLibrary.Free(shim);
    }
}
