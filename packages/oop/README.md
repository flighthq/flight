# @flighthq/oop

A class layer over the Flight SDK for TypeScript: one class per constructible type, with that type's functions as its methods. It is a convenience for one language, generated from the functional API, and never the API itself. No Flight package imports it, so the functional packages and their bundle sizes are unaffected by it.

```ts
import { DisplayObject, Sprite } from '@flighthq/oop';

const root = new DisplayObject();
const sprite = new Sprite();
sprite.x = 10;
sprite.rotation = 45;
root.addChild(sprite);
```

## What a class is

- A class holds one plain Flight entity as `raw`. `Sprite.from(raw)` returns the one wrapper of that entity, creating it on first use; an entity reached through a general API (`node.parent`) is wrapped as the most specific class the application has imported for its `kind`.
- Inside this package a class has the plain name of the data it wraps; the data type is imported as `<Name>Raw` (`import type { Sprite as SpriteRaw }`). No core package exports a `Raw` name.
- Fields and zero-argument getters are properties; a field with a `set<Type><Field>` function is written through that function. A node kind's payload reads as the node's own: `sprite.texture` for `sprite.data.texture`.
- A function that writes an `out` of the receiver's type writes in place and returns the object, with an optional `out` last: `a.add(b)` changes `a`; `a.add(b, result)` writes `result`.
- Every argument accepts a wrapper or the plain data.

## Size

A class cannot be tree-shaken by method: importing `Sprite` keeps every method of `Sprite` and its ancestors, and every function those methods call. The same program written both ways, measured with the repository's shipping pipeline (Rollup and terser, gzip), on the tree that introduced this package:

| program                                                          | functions |  classes |
| ---------------------------------------------------------------- | --------: | -------: |
| vector math: create two vectors, add, normalize, read the length |   0.29 KB |  1.39 KB |
| rectangle: create, merge, inflate, hit-test a point              |   0.49 KB |  1.67 KB |
| scene: a sprite, positioned and rotated, added to a container    |   1.56 KB | 12.37 KB |

The functional twins of the snippets above:

```ts
// vector math
import { addVector2, createVector2, getVector2Length, normalizeVector2 } from '@flighthq/geometry';

const position = createVector2(3, 4);
const velocity = createVector2(1, 2);
addVector2(position, position, velocity);
normalizeVector2(velocity, velocity);
getVector2Length(position);

// the same with classes
import { Vector2 } from '@flighthq/oop';

const position = Vector2.create(3, 4);
const velocity = Vector2.create(1, 2);
position.add(velocity);
velocity.normalize();
position.length;
```

```ts
// rectangle
import { containsRectanglePoint, createRectangle, inflateRectangle, mergeRectangle } from '@flighthq/geometry';

const bounds = createRectangle(0, 0, 100, 50);
mergeRectangle(bounds, bounds, createRectangle(80, 40, 40, 40));
inflateRectangle(bounds, bounds, 4, 4);
containsRectanglePoint(bounds, { x: 110, y: 70 });

// the same with classes
import { Rectangle } from '@flighthq/oop';

const bounds = Rectangle.create(0, 0, 100, 50);
bounds.merge(Rectangle.create(80, 40, 40, 40)).inflate(4, 4);
bounds.containsPoint({ x: 110, y: 70 });
```

```ts
// scene
import { addNodeChild } from '@flighthq/node';
import { createDisplayObject, createSprite } from '@flighthq/scene2d';

const root = createDisplayObject();
const sprite = createSprite();
sprite.x = 10;
sprite.rotation = 45;
addNodeChild(root, sprite);
```

## Generation

`npm run generate --workspace=packages/oop` regenerates `src/` from the public lanes of the other packages; `npm run generate:check --workspace=packages/oop` fails when the committed output is stale. Run it after the packages it reads are regenerated. The generator type-checks its own output and retries a member that does not compile under its full function name, then leaves it out; `report.json` lists every class, its members, the functions that stay functions-only, and the reason for each member left out. `src/entity.ts` (the base class and wrapper lookup) and `src/entityClasses.ts` (the kind table) are hand-written.

Each class has a generated test that calls every member with sentinel inputs against a spy of the function it calls, and checks that the function received exactly those inputs, with the wrapper's `raw` in the receiver's place, and that the result came back as the function returned it.
