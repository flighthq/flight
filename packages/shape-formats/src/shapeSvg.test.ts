// @vitest-environment jsdom
import { createMatrix } from '@flighthq/geometry/contract';
import {
  appendShapeBeginFill,
  appendShapeBeginGradientFill,
  appendShapeBeginTextureFill,
  appendShapeCircle,
  appendShapeDrawTriangles,
  appendShapeEndFill,
  appendShapeEndStroke,
  appendShapeLineGradientStyle,
  appendShapeLineStyle,
  appendShapeLineTo,
  appendShapeMoveTo,
  appendShapePath,
  appendShapeRectangle,
  createShape,
} from '@flighthq/shape/contract';
import type { Texture } from '@flighthq/texture/contract';

import { explainShapeSvg, formatShapeSvg } from './shapeSvg.ts';

describe('explainShapeSvg', () => {
  it('names texture paints and triangles once each, in order of first use', () => {
    const shape = createShape();
    appendShapeBeginTextureFill(shape, {} as Texture);
    appendShapeRectangle(shape, 0, 0, 4, 4);
    appendShapeDrawTriangles(shape, [0, 0, 1, 0, 0, 1]);
    appendShapeBeginTextureFill(shape, {} as Texture);
    expect(explainShapeSvg(shape)).toEqual({ unsupported: ['beginTextureFill', 'drawTriangles'] });
  });

  it('is empty for solid and gradient paints', () => {
    const shape = createShape();
    appendShapeBeginFill(shape, 0xff0000ff);
    appendShapeBeginGradientFill(shape, 'linear', [0xff0000ff, 0x0000ffff], [0, 255]);
    appendShapeLineStyle(shape, 2, 0x000000ff);
    expect(explainShapeSvg(shape)).toEqual({ unsupported: [] });
  });
});

describe('formatShapeSvg', () => {
  it('writes a solid fill as an opaque colour, with a viewBox around the geometry', () => {
    const shape = createShape();
    appendShapeBeginFill(shape, 0x3d7fffff);
    appendShapeRectangle(shape, 10, 20, 30, 40);
    appendShapeEndFill(shape);
    expect(formatShapeSvg(shape)).toBe(
      '<svg xmlns="http://www.w3.org/2000/svg" viewBox="10 20 30 40" width="30" height="40">' +
        '<path d="M10 20L40 20L40 60L10 60Z" fill="#3d7fff"/></svg>',
    );
  });

  it('writes a translucent colour as a colour plus opacity', () => {
    const shape = createShape();
    appendShapeBeginFill(shape, 0xff000080);
    appendShapeRectangle(shape, 0, 0, 1, 1);
    expect(formatShapeSvg(shape)).toContain('fill="#ff0000" fill-opacity="0.502"');
  });

  it('writes strokes with width, caps, joints, miter limit and non-scaling strokes, padding the viewBox', () => {
    const shape = createShape();
    appendShapeLineStyle(shape, 4, 0x00ff00ff, { caps: 'none', joints: 'miter', miterLimit: 5, scaleMode: 'none' });
    appendShapeMoveTo(shape, 0, 0);
    appendShapeLineTo(shape, 10, 0);
    const svg = formatShapeSvg(shape);
    expect(svg).toContain(
      '<path d="M0 0L10 0" stroke="#00ff00" fill="none" stroke-width="4" stroke-linecap="butt" ' +
        'stroke-linejoin="miter" stroke-miterlimit="5" vector-effect="non-scaling-stroke"/>',
    );
    expect(svg).toContain('viewBox="-2 -2 14 4"');
  });

  it('starts a stroke from the pen when its first command is a line', () => {
    const shape = createShape();
    appendShapeMoveTo(shape, 5, 6);
    appendShapeLineStyle(shape, 1, 0x000000ff);
    appendShapeLineTo(shape, 7, 8);
    expect(formatShapeSvg(shape)).toContain('<path d="M5 6L7 8"');
  });

  it('starts a fill from the pen when its first command is a line', () => {
    const shape = createShape();
    appendShapeMoveTo(shape, 1, 2);
    appendShapeBeginFill(shape, 0x000000ff);
    appendShapeLineTo(shape, 3, 2);
    appendShapeLineTo(shape, 3, 4);
    expect(formatShapeSvg(shape)).toContain('<path d="M1 2L3 2L3 4" fill="#000000"/>');
  });

  it('writes a linear gradient over the renderer gradient box with its matrix, stops, spread and interpolation', () => {
    const shape = createShape();
    appendShapeBeginGradientFill(
      shape,
      'linear',
      [0xff0000ff, 0x0000ff80],
      [0, 255],
      createMatrix(0.5, 0, 0, 0.5, 100, 50),
      'reflect',
      'linearRGB',
    );
    appendShapeRectangle(shape, 0, 0, 200, 100);
    const svg = formatShapeSvg(shape);
    expect(svg).toContain(
      '<defs><linearGradient id="shape-gradient-0" gradientUnits="userSpaceOnUse" x1="-819.2" y1="0" ' +
        'x2="819.2" y2="0" gradientTransform="matrix(0.5 0 0 0.5 100 50)" spreadMethod="reflect" ' +
        'color-interpolation="linearRGB"><stop offset="0" stop-color="#ff0000"/>' +
        '<stop offset="1" stop-color="#0000ff" stop-opacity="0.502"/></linearGradient></defs>',
    );
    expect(svg).toContain('fill="url(#shape-gradient-0)"');
  });

  it('writes a radial gradient with its focal point and a gradient stroke', () => {
    const shape = createShape();
    appendShapeBeginGradientFill(shape, 'radial', [0xffffffff, 0x000000ff], [0, 128], null, 'pad', 'rgb', 0.5);
    appendShapeCircle(shape, 0, 0, 10);
    appendShapeEndFill(shape);
    appendShapeLineGradientStyle(shape, 2, 'linear', [0xff0000ff, 0x00ff00ff], [0, 255]);
    appendShapeMoveTo(shape, 0, 0);
    appendShapeLineTo(shape, 5, 0);
    const svg = formatShapeSvg(shape, { idPrefix: 'g' });
    expect(svg).toContain(
      '<radialGradient id="g0" gradientUnits="userSpaceOnUse" cx="0" cy="0" r="819.2" fx="409.6" fy="0">',
    );
    expect(svg).toContain(`<stop offset="${128 / 255}" stop-color="#000000"/>`);
    expect(svg).toContain('<linearGradient id="g1"');
    expect(svg).toContain('stroke="url(#g1)" fill="none" stroke-width="2"');
  });

  it('keeps an even-odd path winding as the fill rule', () => {
    const shape = createShape();
    appendShapeBeginFill(shape, 0x000000ff);
    appendShapePath(shape, [1, 2, 2, 2], [0, 0, 4, 0, 4, 4, 0, 4], 'evenOdd');
    expect(formatShapeSvg(shape)).toContain('fill="#000000" fill-rule="evenodd"/>');
  });

  it('emits fills and strokes in the order their spans complete', () => {
    const shape = createShape();
    appendShapeLineStyle(shape, 1, 0x000000ff);
    appendShapeBeginFill(shape, 0xff0000ff);
    appendShapeRectangle(shape, 0, 0, 2, 2);
    appendShapeEndFill(shape);
    appendShapeEndStroke(shape);
    const svg = formatShapeSvg(shape);
    expect(svg.indexOf('fill="#ff0000"')).toBeLessThan(svg.indexOf('stroke="#000000"'));
  });

  it('leaves texture fills out and keeps the rest', () => {
    const shape = createShape();
    appendShapeBeginTextureFill(shape, {} as Texture);
    appendShapeRectangle(shape, 0, 0, 5, 5);
    appendShapeBeginFill(shape, 0x00ff00ff);
    appendShapeRectangle(shape, 10, 10, 2, 2);
    const svg = formatShapeSvg(shape);
    expect(svg.match(/<path /g)).toHaveLength(1);
    expect(svg).toContain('viewBox="10 10 2 2"');
  });

  it('rounds coordinates to the requested precision', () => {
    const shape = createShape();
    appendShapeBeginFill(shape, 0x000000ff);
    appendShapeRectangle(shape, 0.12345, 0, 1, 1);
    expect(formatShapeSvg(shape, { precision: 2 })).toContain('viewBox="0.12 0 1 1"');
  });

  it('produces well-formed SVG markup', () => {
    const shape = createShape();
    appendShapeBeginGradientFill(shape, 'radial', [0xffffff80, 0x000000ff], [0, 255], createMatrix(1, 0, 0, 1, 5, 5));
    appendShapeCircle(shape, 5, 5, 5);
    appendShapeLineStyle(shape, 1, 0x00000080);
    appendShapeRectangle(shape, 0, 0, 10, 10);
    const document = new DOMParser().parseFromString(formatShapeSvg(shape), 'image/svg+xml');
    expect(document.getElementsByTagName('parsererror')).toHaveLength(0);
    expect(document.documentElement.getElementsByTagName('path')).toHaveLength(2);
    expect(document.documentElement.getElementsByTagName('radialGradient')).toHaveLength(1);
  });

  it('writes an empty document for a shape with nothing to draw', () => {
    expect(formatShapeSvg(createShape())).toBe(
      '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 0 0" width="0" height="0"></svg>',
    );
  });
});
