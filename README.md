# Flight

[![CI](https://github.com/flighthq/flight/actions/workflows/tests.yml/badge.svg?branch=develop)](https://github.com/flighthq/flight/actions/workflows/tests.yml?query=branch%3Adevelop) [![npm](https://img.shields.io/npm/v/@flighthq/sdk?logo=npm)](https://www.npmjs.com/package/@flighthq/sdk)

Flight is a modular SDK for building interactive graphics and apps in TypeScript and Rust. Its more than 150 packages span 2D and 3D graphics, physics, animation, media, input, asset formats, application lifecycle, and desktop/mobile platform APIs.

The API is cellular: explicit passes over plain data, self-identifying names, clear ownership, and no work at import time. A function can be understood in isolation; an application can import one capability without inheriting an engine. Those same properties keep the codebase grepable for agents, portable to compiled targets, and small in production builds.

Build a scene once and choose a renderer — Canvas 2D, DOM, WebGL 2, or WebGPU — by registering only the implementations it uses. Compose the same small primitives into a game, visualization, media experience, desktop tool, or mobile application.

## Try It

See Flight render its own [live introduction](https://flighthq.dev), browse the [examples gallery](https://flighthq.dev/examples/), compare [ports from established frameworks](https://ports.flighthq.ai), or run the gallery locally:

```sh
npm install
npm run examples
```

## Getting Started

### TypeScript

```sh
npm install @flighthq/sdk @flighthq/host-web
```

Draw a circle on a canvas:

```ts
import { webHostCanvas, webHostSurfaceDisplay } from '@flighthq/host-web';
import {
  addNodeChild,
  appendShapeBeginFill,
  appendShapeCircle,
  appendShapeEndFill,
  beginCanvasRenderPass,
  createCanvasView,
  createDisplayObject,
  createShape,
  endCanvasRenderPass,
  prepareScene2DRender,
  renderCanvasScene2D,
  setSurfaceDisplaySize,
} from '@flighthq/sdk';

// State the logical size and pixel ratio once. The view sizes the canvas backing store at that ratio and
// configures a render state with every built-in 2D renderer; it writes no CSS, so the page shows it at the
// logical size here (fitWebSurfaceCanvas from @flighthq/host-web fits it to a container instead).
const pixelRatio = window.devicePixelRatio || 1;
const view = createCanvasView(webHostCanvas, 550, 400, pixelRatio);
setSurfaceDisplaySize(webHostSurfaceDisplay, view.surface, view.width, view.height);
const canvas = view.screen.canvas;
document.body.appendChild(canvas);

// The root stays unscaled: the scene is authored in logical units (550x400).
const root = createDisplayObject();

const ball = createShape();
// Colours are packed 0xRRGGBBAA integers, alpha included: 0x3d7fffff is opaque blue. There is no separate
// alpha argument. packColor(r, g, b, a) builds one from channels in 0..1, packOpaqueColor(0xRRGGBB) from a
// CSS-style hex value; both are exported by @flighthq/sdk.
appendShapeBeginFill(ball, 0x3d7fffff);
appendShapeCircle(ball, 0, 0, 40);
appendShapeEndFill(ball);
ball.x = 100;
ball.y = 200;
addNodeChild(root, ball);

function render(): void {
  if (!prepareScene2DRender(view.state, root)) return;
  const pass = beginCanvasRenderPass(view.state, view.screen, { color: [0.05, 0.06, 0.08, 1] });
  // The view's transform scales logical units to backing pixels, passed explicitly on every draw.
  renderCanvasScene2D(pass, root, view.renderTransform);
  endCanvasRenderPass(pass);
}

render();
```

The same scene renders through DOM, WebGL 2, or WebGPU by creating that backend's render state and registering its renderers. The scene itself does not change.

### Rust

```sh
cargo add flight-sdk flight-host-winit pollster
```

Draw the same circle in a native window:

```rust
use std::sync::{Arc, RwLock};

use flight_host_winit::*;
use flight_sdk::*;

fn main() {
    let mut host = create_winit_host(&WinitHostOptions {
        title: "Hello, Flight".to_string(),
        width: 550.0,
        height: 400.0,
        visible: true,
        power_preference: WinitHostPowerPreference::None,
    })
    .expect("open a window");

    // Connect wgpu to the window.
    let wgpu = get_winit_host_wgpu_capability(&host).clone();
    let drawable = (wgpu.create)(&create_app_window(), 550.0, 400.0).expect("create a drawable");
    let surface: SurfaceRef = allocate_surface::<SurfaceBase>(Some(drawable));
    let gpu = pollster::block_on(create_wgpu_acquisition(&wgpu, &surface, None))
        .expect("find a graphics device");
    let mut state = create_wgpu_render_state(&gpu.device, None);
    register_wgpu_scene2d_render_preset(&mut state);
    let screen = create_wgpu_screen_render_target(&wgpu, &gpu.device, &surface, None);
    let target = WgpuRenderTarget::Screen(Arc::new(RwLock::new(screen)));

    let root: NodeRef = create_display_object();

    let ball = create_shape();
    append_shape_begin_fill(&ball, 0x3d7fffff);
    append_shape_circle(&ball, 275.0, 200.0, 40.0);
    append_shape_end_fill(&ball);
    let ball: NodeRef = ball;
    add_node_child(&root, &ball);

    let clear = RenderTargetClear {
        color: Some([0.05, 0.06, 0.08, 1.0]),
        colors: None,
        depth: Some(1.0),
        stencil: None,
    };
    let mut proxies = RenderProxies2D::default();
    while let Ok(WinitPumpStatus::Continue) = pump_winit_host(&mut host) {
        prepare_scene_2d_render(&mut state, &mut proxies, &root);
        let mut pass = begin_wgpu_render_pass(&mut state, &target, Some(&clear));
        render_wgpu_scene2d(&mut pass, &mut proxies, &root, None);
        end_wgpu_render_pass(pass);
    }
}
```

Functions and types keep the same names in both languages, following each language's conventions: `createShape` in TypeScript is `create_shape` in Rust.

The next sections continue the TypeScript example.

### Animation

Start a loop, and move the circle with a tween:

```ts
import { webHostLoop, webHostLifecycle } from '@flighthq/host-web';
import {
  connectSignal,
  createAppLoop,
  createTween,
  createTweenManager,
  easeOutElastic,
  invalidateNodeLocalTransform,
  startAppLoop,
  updateTweens,
} from '@flighthq/sdk';

const tweens = createTweenManager();
const tween = createTween(tweens, ball, 1000, { x: 450 }, { ease: easeOutElastic });
connectSignal(tween.onUpdate, () => invalidateNodeLocalTransform(ball));

const loop = createAppLoop();
connectSignal(loop.onUpdate, (delta) => updateTweens(tweens, delta));
connectSignal(loop.onRender, render);
startAppLoop(webHostLoop, webHostLifecycle, loop);
```

### Interaction

Respond when someone presses the circle:

```ts
import { createWebInputIngressSource, webHostInputIngress } from '@flighthq/host-web';
import {
  attachPointerInput,
  connectInputToInteraction,
  connectInteractionSignal,
  createInputManager,
  createInteractionManager,
  invalidateNodeAppearance,
  registerDefaultHitTests,
  registerDefaultShapeBoundsCommands,
  setNodeHitTestEnabled,
} from '@flighthq/sdk';

// Hit tests use a node's bounds, and a shape's bounds come from its drawing commands' bounds handlers.
registerDefaultHitTests();
registerDefaultShapeBoundsCommands();
setNodeHitTestEnabled(ball, true);

const input = createInputManager();
// Pointer positions arrive local to the canvas in its logical units (550x400 here), wherever the page places or
// scales it, once the source is told the ratio the view was created with.
attachPointerInput(webHostInputIngress, input, createWebInputIngressSource(canvas, view.pixelRatio));

// The root is unscaled, so hit testing runs in the same logical units as the pointer.
const interaction = createInteractionManager(root);
connectInputToInteraction(input, interaction);

connectInteractionSignal(interaction, ball, 'onPointerDown', () => {
  ball.alpha = 0.5;
  invalidateNodeAppearance(ball);
});
connectInteractionSignal(interaction, ball, 'onPointerUp', () => {
  ball.alpha = 1;
  invalidateNodeAppearance(ball);
});
```

### Sound

Play a sound on each press:

```ts
import { webHostAudioDecode, webHostNet } from '@flighthq/host-web';
import type { AudioDeviceHandle } from '@flighthq/sdk';
import { loadAudioResourceFromUrl, playAudioResource, webHostAudioDevice } from '@flighthq/sdk';

const sound = await loadAudioResourceFromUrl(webHostNet, webHostAudioDecode, 'click.mp3');

let device: AudioDeviceHandle | null = null;

// Browsers only allow sound after a click or tap, so open the audio device on the first one.
connectInteractionSignal(interaction, ball, 'onPointerDown', () => {
  device ??= webHostAudioDevice.createDevice(44100);
  playAudioResource(webHostAudioDevice, device, sound);
});
```

## Rendering Model

Flight separates authored data from backend work:

1. Build a graph from display objects, sprites, text, shapes, tilemaps, particles, or 3D scene nodes.
2. Create a backend render state for Canvas 2D, DOM, WebGL2, or WebGPU.
3. Register only the renderers and effect backends the scene needs.
4. Run the explicit prepare/update pass.
5. Draw through the selected backend.

Canvas and DOM are lightweight host-web paths. WebGL2 and WebGPU add GPU render targets, cached pipelines, shader/material registries, post-processing, clipping, masking, velocity, render caches, 2D batching, and 3D forward renderers with a 20-material Cook-Torrance PBR + classic/NPR/debug shader library.

## Platform Scope

Flight currently spans more than 150 independently importable, publishable packages. The public API can be inspected with:

```sh
npm run api
npm run api -- --json
```

The published `@flighthq/sdk` package carries the same map as plain text, readable without tooling at a stable path, `node_modules/@flighthq/sdk/docs/`:

| File | Contents |
| --- | --- |
| `api.txt` | Every package with a one-line purpose, grouped by area, and every public function with its signature |
| `needs.txt` | Common tasks ("draw text", "save a setting", "vibrate") and the functions that do them |
| `features.txt` | Feature keywords and the packages that own them |
| `cookbook/` | Recipes for a small 2D game: setup, redrawn shapes, text, pointer input, game-time and real-time tweens, generated sound, saved preferences, haptics. Each recipe is compiled and run by a test |

Major areas:

| Area | Packages |
| --- | --- |
| Core and data | `types`, `entity`, `node`, `signals`, `math`, `geometry`, `color`, `layout`, `compression` |
| 2D graphics | `scene2d`, `bitmap`, `shape`, `path`, `clip`, `text`, `tilemap`, `quadbatch` |
| 3D graphics | `scene3d`, `mesh`, `materials`, `shading`, `lighting`, `texture`, `camera`, `skeleton3d`, `picking` |
| Rendering | `render`, Canvas/DOM scene renderers, WebGL 2 and WebGPU cores, and 2D/3D GPU renderers |
| Effects and imaging | `adjustments`, `effects`, Canvas/WebGL/WebGPU effect executors, `image`, `image-codec`, `capture` |
| Text | `textlayout`, `textshaper`, `textsegment`, `textbidi`, `textinput`, `glyphatlas`, `bitmapfont`, `bitmaptext`, `text-markup` |
| Animation and simulation | `easing`, `tween`, `spring`, `animation`, `timeline`, `movieclip`, `spritesheet`, `motionpath`, `clock`, `particles` |
| Games and interaction | `input`, `interaction`, `collision`, `physics2d`, `spatial`, `flow`, `statechart`, `snapshot` |
| Resources and formats | Loaders and structured importers for images, fonts, atlases, tilemaps, particles, SVG, SWF, glTF, OBJ/MTL, 3DS, MD2/MD5, AWD2, and more |
| Application and media | `app`, `audio`, `video`, `media`, `mediasession`, `intl`, `log`, `debug` |
| Platform integration | Web-first APIs for storage, networking, filesystem, clipboard, dialogs, notifications, sensors, windows, lifecycle, and other OS/device capabilities |
| Native hosts | Explicit `Host` values for Electron, Tauri, and Capacitor |
| Tooling | Capture and baseline tooling, cross-renderer smoke/parity checks, conformance fixtures, API/export/package/order/portability gates, and bundle-size budgets |

All packages are published under `@flighthq/`. Applications and examples usually import from `@flighthq/sdk`:

```ts
import { addNodeChild, createBitmap, createShape } from '@flighthq/sdk';
```

Library code should prefer the smallest package root that provides the needed API:

```ts
import { createTween, updateTweens } from '@flighthq/tween';
```

Platform `Host` values are explicit. Browser applications pass the ready-made `webHost` or the narrow `webHost*` values they need; Tauri and Capacitor applications construct `tauriHost` or `capacitorHost` from their injected native APIs. The application-facing API remains stable across those hosts.

## Stability

Flight is pre-1.0. Until 1.0, any minor release (0.7 to 0.8, for example) may rename, remove, or change the signature of public API, with no deprecation period, because the API is still being shaped toward its final form. Every `@flighthq/*` package shares one version and is released together, so upgrade them together. Each release's changes, breaking ones included, are recorded in its notes on [GitHub Releases](https://github.com/flighthq/flight/releases); see [CHANGELOG.md](CHANGELOG.md) for how those notes are produced.

## Engineering Confidence

Flight is pre-release software, so confidence comes from the engineering path behind each change. Code changes are exercised by two unit-test lanes, a full TypeScript build, package and public-API validation, bundle-size budgets, and browser-render smoke and parity checks across DOM, Canvas, WebGL, and WebGPU. Nightly runs add coverage thresholds and generated API-surface checks.

`main` is a machine-managed known-good pointer: it advances only to commits whose CI run succeeded. Version releases verify that exact tagged commit passed CI before publishing the complete package graph to npm with provenance.

The repository also keeps reliability concerns visible in the design: imports are side-effect-free, feature families use explicit registries, resource ownership and allocation are named, format importers report structured diagnostics, source stays inside a checked compiled-target-portable subset, and render output is tested across interchangeable backends.

## Examples

The gallery includes focused examples for shapes, text, interaction, animation, tilemaps, particles, collision, application flow, audio/video, file-format loading, and 3D scenes covering materials, picking, and fire. Where a capability is shared, the gallery lets you switch the same scene among supported renderers.

Build a specific example:

```sh
npm run build --workspace=examples/packages/shapes
```

Run a renderer-specific example dev server:

```sh
npm run dev:canvas --workspace=examples/packages/shapes
npm run dev:dom --workspace=examples/packages/shapes
npm run dev:webgl --workspace=examples/packages/shapes
npm run dev:webgpu --workspace=examples/packages/scene3d
```

## Repository

```sh
git clone https://github.com/flighthq/flight.git
cd flight
npm install
```

```text
packages/      Workspace packages published as @flighthq/*
examples/      Standalone Vite example apps
conformance/   Import fixtures and structured conformance checks
tools/         Gallery, functional scenes, capture harness, and repo utilities
scripts/       Validation, API, coverage, ordering, size, and build scripts
```

Useful checks:

```sh
npm run check              # package, type, API, export, portability, docs, and style gates
npm run test               # unit tests across all packages
npm run size               # gzip output size against committed budgets
npm run test:smoke         # fail on browser/runtime/render errors
npm run test:parity        # compare output across render backends
npm run test:regression    # compare output against committed fingerprints
```
