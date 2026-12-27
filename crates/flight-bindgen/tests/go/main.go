package main

/*
#include "../raw/flight_ffi.h"

// Test-only control for the cost of crossing the language boundary once per frame.
static void set_frame(void *data, size_t count, double x) {
    FlightNode **nodes = data;
    for (size_t i = 0; i < count; i++) flight_set_node2d_x(nodes[i], x);
}
*/
import "C"

import (
	"bytes"
	"encoding/binary"
	"fmt"
	"os"
	"runtime"
	"slices"
	"time"
	"unsafe"

	f "example.org/flight"
	"example.org/flight/raw"
)

func check(ok bool, what string) {
	if !ok {
		panic(what)
	}
}

func events(root, button f.HandleFlightNode) {
	rect := f.FlightCreateRectangle(0, 0, 8, 8)
	defer rect.Close()
	area := f.FlightCreateHitAreaFromRect(rect)
	defer area.Close()
	f.FlightSetNodeHitArea(button, area)
	f.FlightSetNodeHitTestEnabled(button, true)
	signals := f.FlightEnableInteractionSignals(button)
	defer signals.Close()
	manager := f.FlightCreateInteractionManager(root, f.HandleInteractionManagerOptions{})
	defer manager.Close()
	rejected := 0
	bad := f.FlightConnectInteractionSignalsOnPointerDown(f.HandleRefInteractionSignals{}, func(f.HandlePointerEventData) { panic("invalid owner") }, func() { rejected++ }, 0, false, f.HandleSignalScope{})
	check(bad.IsNil() && rejected == 1, "refused callback release")
	calls, releases := 0, 0
	listener := f.FlightConnectInteractionSignalsOnPointerDown(signals, func(data f.HandlePointerEventData) {
		check(!data.IsNil() && f.FlightGetPointerEventDataButton(data) == 0, "pointer payload")
		calls++
	}, func() { releases++ }, 0, false, f.HandleSignalScope{})
	defer listener.Close()
	send := func() { f.FlightDispatchInteractionPointerDown(manager, 4, 4, 0, f.HandleInteractionPointerOptions{}) }
	send()
	check(calls == 1 && releases == 0, fmt.Sprint("dispatch ", calls, releases))
	f.FlightDisconnectSignalConnection(listener)
	listener.Close()
	send()
	check(calls == 1 && releases == 1, fmt.Sprint("disconnect ", calls, releases))
}

func render(root f.HandleFlightNode) []byte {
	host := f.FlightCreateHeadlessHost(f.HandleHeadlessHostOptions{})
	defer host.Close()
	check(!host.IsNil(), "headless adapter required")
	target := f.FlightCreateHeadlessHostRenderTarget(host, 16, 16)
	state := f.FlightCreateWgpuRenderState(f.FlightGetHeadlessHostWgpuDevice(host), f.HandleWgpuRenderStateOptions{})
	defer state.Close()
	proxies := f.FlightCreateWgpuScene_2dRenderProxies()
	defer proxies.Close()
	defer f.FlightDestroyWgpuRenderState(state, proxies)
	f.FlightRegisterWgpuStandardMaterial(state)
	f.FlightRegisterWgpuScene2dRenderPreset(state)
	clear := f.FlightCreateRenderTargetClearColor(0, 0, 0, 1)
	defer clear.Close()
	f.FlightBeginWgpuFrame(state)
	check(f.FlightPrepareWgpuScene_2dRender(state, proxies, root), "prepare")
	pass := f.FlightBeginWgpuRenderPass(state, target, clear)
	defer pass.Close()
	check(f.FlightRenderWgpuScene2d(pass, proxies, root, f.HandleMatrix{}), "render")
	check(f.FlightEndWgpuRenderPass(pass), "end")
	f.FlightSubmitWgpuFrame(state)
	b := f.FlightCreateBitmapFromHeadlessScreenRenderTarget(target, 10000)
	defer b.Close()
	check(!b.IsNil(), "readback")
	var pixels []byte
	for i := uint32(0); i < 256; i++ {
		pixels = binary.LittleEndian.AppendUint32(pixels, f.FlightGetBitmapPixel(b, i%16, i/16))
	}
	check(!bytes.Equal(pixels[:4], pixels[len(pixels)-4:]), "empty scene")
	return pixels
}

func scene() {
	root := f.FlightCreateNode2d("container")
	defer root.Close()
	sprite := f.FlightCreateSprite()
	defer sprite.Close()
	shape := f.FlightCreateShape()
	defer shape.Close()
	text := f.FlightCreateNativeText()
	defer text.Close()
	bitmap := f.FlightCreateBitmap(2, 2, 0xff00ffff)
	defer bitmap.Close()
	source := f.FlightBitmapAsTextureSource(bitmap)
	defer source.Close()
	opts := f.FlightCreateCreateTexture_2dOptions()
	defer opts.Close()
	spec := f.FlightCreateCreateTextureOptionsFromTexture_2d(opts)
	defer spec.Close()
	texture := f.FlightCreateTexture(spec)
	defer texture.Close()
	f.FlightSetTextureSourceTexture(texture, source)
	check(f.FlightSetSpriteTexture(sprite, texture), "bitmap sprite")
	f.FlightAppendShapeBeginFill(shape, 0xff3300ff)
	f.FlightAppendShapeRectangle(shape, 0, 0, 8, 8)
	f.FlightAppendShapeEndFill(shape)
	for _, child := range []f.HandleFlightNode{shape, sprite, text} {
		f.FlightAddNodeChild(root, child).Close()
	}
	f.FlightSetNodeChildIndex(root, shape, 2)
	check(f.FlightGetNodeChildIndex(root, shape) == 2, "order")
	check(f.FlightSetNode2dX(sprite, 10) && f.FlightGetNode2dX(sprite) == 10, "transform")
	check(f.FlightSetNode2dAlpha(sprite, .5) && f.FlightGetNode2dAlpha(sprite) == .5, "alpha")
	check(f.FlightSetNode2dVisible(sprite, false) && !f.FlightGetNode2dVisible(sprite), "visibility")
	check(f.FlightSetNode2dBlendMode(sprite, 1, true) && f.FlightGetNode2dBlendMode(sprite) == 1, "blend")
	check(f.FlightSetNodeName(sprite, "飛行") && f.FlightGetNodeName(sprite) == "飛行", "owned string")
	check(f.FlightGetNodeChildAt(root, 99).IsNil(), "sentinel")
	events(root, shape)
	pixels := render(root)
	ref, err := os.ReadFile(os.Args[1])
	if err != nil {
		panic(err)
	}
	check(bytes.Equal(pixels, ref), "C pixel comparison")
	f.FlightRemoveNodeChild(root, shape).Close()
	check(f.FlightGetNodeChildCount(root) == 2, "remove")
}

func data() {
	flushes := 0
	point := func(float64, float64) bool { return false }
	rect := func(float64, float64, float64, float64) bool { return false }
	f.FlightDefaultShapeBoundsFlush(f.FlightShapeBoundsContextVTable{
		ClosePath:    func() bool { return false },
		CubicCurveTo: func(float64, float64, float64, float64, float64, float64) bool { return false },
		DrawCircle:   func(float64, float64, float64) bool { return false },
		DrawEllipse:  rect, DrawRectangle: rect,
		DrawRoundedRectangle: func(float64, float64, float64, float64, float64) bool { return false },
		ExpandPoint:          point, LineTo: point, MoveTo: point,
		FlushPath:        func() bool { flushes++; return true },
		QuadraticCurveTo: rect,
		SetStrokeStyle:   func(float64, uint32, uint32, float64) bool { return false },
	})
	check(flushes == 1, "shape bounds vtable dispatch")

	original := f.FlightCreateSprite()
	copyOfHandle := original
	f.FlightFreeNode(original)
	check(copyOfHandle.IsNil(), "release through copy")
	copyOfHandle.Close()
	matrix := f.FlightCreateMatrix4()
	defer matrix.Close()
	values := []float32{1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16}
	f.FlightSetMatrix4FromFloat32Array(matrix, 0, values)
	out := make([]float32, 16)
	f.FlightWriteMatrix4ToFloat32Array(out, 0, matrix)
	check(slices.Equal(values, out), "matrix")
	b := f.FlightCreateBitmap(2, 1, 0)
	defer b.Close()
	region := f.FlightCreateBitmapRegion(b, 0, 0, 2, 1)
	defer region.Close()
	pixels := []byte{1, 2, 3, 255, 4, 5, 6, 255}
	f.FlightWriteBitmapPixels(region, pixels)
	got := make([]byte, len(pixels))
	f.FlightExtractBitmapPixels(got, region)
	check(bytes.Equal(got, pixels), "pixels")
	var channels [4]f.HandleRefBitmap = f.FlightSplitBitmapChannels(b)
	for i, channel := range channels {
		check(!channel.IsNil(), "owned channel")
		row := f.FlightCreateBitmapRegion(channel, 0, 0, 2, 1)
		f.FlightExtractBitmapPixels(got, row)
		row.Close()
		check(got[0] == pixels[i] && got[4] == pixels[i+4], "channel contents")
		channel.Close()
		check(channels[i].IsNil(), "channel released")
	}
	for _, channel := range f.FlightSplitBitmapChannels(f.HandleRefBitmap{}) {
		check(channel.IsNil(), "empty channel on refused split")
	}
	d := f.FlightCreateRenderTargetDescriptor()
	defer d.Close()
	space := f.RenderTargetColorSpaceSrgb
	check(f.FlightSetRenderTargetDescriptorColorSpaceOptional(d, &space), "set optional")
	read := f.FlightGetRenderTargetDescriptorColorSpaceOptional(d)
	check(read != nil && *read == space, "read optional")
	check(f.FlightSetRenderTargetDescriptorColorSpaceOptional(d, nil) && f.FlightGetRenderTargetDescriptorColorSpaceOptional(d) == nil, "clear optional")
	light := f.FlightCreateDirectionalLightOptions()
	defer light.Close()
	for _, splits := range [][]float64{{0.25, 0.5, 1}, {}} {
		check(f.FlightSetDirectionalLightOptionsCascadeSplitsOptional(light, &splits), "set slice")
		got := f.FlightGetDirectionalLightOptionsCascadeSplitsOptional(light)
		check(got != nil && slices.Equal(*got, splits), "optional slice")
	}
	check(f.FlightSetDirectionalLightOptionsCascadeSplitsOptional(light, nil) && f.FlightGetDirectionalLightOptionsCascadeSplitsOptional(light) == nil, "absent slice")
}

func window() {
	loop := f.FlightCreateSdlNativeEventLoop()
	defer loop.Close()
	options := f.FlightCreateSdlHostOptions("Flight", 128, 96, true)
	defer options.Close()
	check(f.FlightSetSdlHostOptionsRenderBackend(options, 2), "backend")
	w := f.FlightCreateSdlNativeWindowFromOptions(loop, options, nil)
	defer w.Close()
	check(!w.IsNil(), "window")
	var descriptor raw.FlightNativeWindowDescriptor
	descriptor.StructSize = uint32(unsafe.Sizeof(descriptor))
	check(f.FlightGetNativeWindowDescriptor(w, &descriptor) && descriptor.Window != 0, "window descriptor")
	for i := 0; i < 5; i++ {
		check(f.FlightPumpNativeEventLoop(loop, nil) == 0, "pump")
	}
	check(f.FlightDestroyNativeWindow(w), "close")
	fmt.Println("five SDL frames passed")
}

func cost() {
	const count, frames = 10000, 100
	nodes := make([]f.HandleFlightNode, count)
	pointers := make([]unsafe.Pointer, count)
	for i := range nodes {
		nodes[i] = f.FlightCreateSprite()
		defer nodes[i].Close()
		pointers[i] = nodes[i].Pointer()
		check(f.FlightSetNode2dX(nodes[i], 1), "initial X")
	}
	start := time.Now()
	var sum float64
	for range 1000000 {
		sum += f.FlightGetNode2dX(nodes[0])
	}
	elapsed := time.Since(start)
	check(sum == 1000000, "getter sum")
	fmt.Println("1M getters", elapsed)
	for _, batch := range []bool{false, true} {
		start = time.Now()
		for frame := 1; frame <= frames; frame++ {
			if batch {
				C.set_frame(unsafe.Pointer(unsafe.SliceData(pointers)), count, C.double(frame))
			} else {
				for _, node := range nodes {
					f.FlightSetNode2dX(node, float64(frame))
				}
			}
		}
		elapsed = time.Since(start)
		for _, node := range nodes {
			check(f.FlightGetNode2dX(node) == frames, "final X")
			f.FlightSetNode2dX(node, 0)
		}
		fmt.Printf("10k X setters/frame (test-only C loop = %t) %v\n", batch, elapsed/frames)
	}
}

func main() {
	runtime.LockOSThread()
	defer runtime.UnlockOSThread()
	data()
	scene()
	fmt.Println("Go scenarios 1-5 passed")
	if slices.Contains(os.Args, "--window") {
		window()
	}
	if slices.Contains(os.Args, "--cost") {
		cost()
	}
}
