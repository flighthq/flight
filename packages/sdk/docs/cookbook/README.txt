FLIGHT SDK COOKBOOK: A SMALL 2D GAME

Each recipe is one TypeScript file that does one job, written against @flighthq/sdk and @flighthq/host-web
exactly as an application would import them. The comment at the top of each file shows how to call it
in a browser. Every recipe is compiled with the rest of the repository by `npm run typecheck` and run by
the test file beside it (`npm run test`), so a recipe that stops matching the API fails the build.

Install:

  npm install @flighthq/sdk @flighthq/host-web

Recipes, in the order a game needs them:

  setup.ts        Put a canvas on the page at the device pixel ratio and draw a scene into it.
  redraw.ts       A shape that is cleared and redrawn when its value changes (a health bar).
  text-label.ts   A text label, such as the score.
  pointer.ts      Pointer input through the interaction manager: react when a node is pressed.
  tweens.ts       Tweens on game time (pauses, slows down) and on real time (keeps running).
  sound.ts        A sound effect generated from samples, played on the first tap.
  preferences.ts  Saved settings and a best score that survive a reload.
  haptics.ts      A buzz on a hit, where the device has a vibration motor.
  game.ts         All of the above wired together into a tap-the-target game.

Two rules every recipe follows:

  - Colours are packed 0xRRGGBBAA integers, alpha included: 0xf1c40fff is opaque yellow and 0x00000080
    is half-transparent black. Build one with packColor(r, g, b, a) or packOpaqueColor(0xRRGGBB).
  - Nothing happens behind your back. Rendering, time, input and storage each go through a function you
    call and a host value you pass, so every effect in a recipe is visible in its code.

Looking for a function the recipes do not use? See ../needs.txt (task to function), ../features.txt
(feature keyword to package) and ../api.txt (every public function).
