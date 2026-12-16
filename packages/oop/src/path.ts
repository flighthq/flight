import type { MatrixLike, RectangleLike, Vector2Like } from '@flighthq/geometry/contract';
import type {
  ContourOrientation,
  Path as PathRaw,
  PathMesh as PathMeshRaw,
  PathMeshTyped as PathMeshTypedRaw,
  PathMorph,
  PathMorphBuildResult,
  PathMorphCreationExplanation,
  PathSegment,
  PathWinding,
  StrokePathGeometry,
  StrokePathTessellationExplanation,
  StrokeStyle,
} from '@flighthq/path/contract';
import {
  appendPathArc,
  appendPathCircle,
  appendPathClose,
  appendPathCubicCurveTo,
  appendPathEllipse,
  appendPathEllipticalArcTo,
  appendPathLineTo,
  appendPathMoveTo,
  appendPathPolygon,
  appendPathPolyline,
  appendPathQuadraticCurveTo,
  appendPathRectangle,
  appendPathRoundedRectangle,
  appendPathRoundedRectangleWithCornerRadii,
  appendPathTangentArcTo,
  buildPathMorph,
  buildStrokePathGeometry,
  cleanPath,
  clonePath,
  containsPathPoint,
  copyPath,
  createPath,
  createPathMorph,
  dashPath,
  decimatePath,
  explainPathMorphCreation,
  explainStrokePathTessellation,
  fitPathCurves,
  flattenPath,
  forEachPathSegment,
  getPathBounds,
  getPathContourLengths,
  getPathContourOrientation,
  getPathCurvatureAtDistance,
  getPathLastPoint,
  getPathLength,
  getPathNearestPoint,
  getPathPointAtDistance,
  getPathPositionAtDistance,
  getPathSegmentCurvatureAtParameter,
  getPathSegmentPointAtParameter,
  getPathSegmentTangentAtParameter,
  getPathSignedArea,
  getPathTangentAtDistance,
  reversePath,
  samplePathMorph,
  strokePath,
  tessellatePath,
  tessellatePathInto,
  tessellatePathTyped,
  tessellatePathTypedInto,
  tessellateStrokePath,
  transformPath,
  translatePath,
} from '@flighthq/path/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import type { Matrix } from './matrix.ts';
import { PathMesh } from './pathMesh.ts';
import { PathMeshTyped } from './pathMeshTyped.ts';
import type { Rectangle } from './rectangle.ts';
import type { Vector2 } from './vector2.ts';

export class Path extends Entity {
  declare readonly raw: PathRaw;

  constructor(raw: PathRaw = createPath()) {
    super(raw);
  }

  /**
   * Creates an empty path with the given winding rule, `NonZero` when omitted (TS
   * `createPath(winding = 'nonZero')`).
   */
  static create(winding?: PathWinding): Path {
    return new Path(createPath(winding));
  }

  static override from(raw: PathRaw): Path {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Path(raw);
    if (wrapper instanceof Path) return wrapper;
    throw new TypeError('Cannot create Path: the entity already has a different wrapper');
  }

  get commands(): number[] {
    return this.raw.commands;
  }

  set commands(value: number[]) {
    this.raw.commands = value;
  }

  get data(): number[] {
    return this.raw.data;
  }

  set data(value: number[]) {
    this.raw.data = value;
  }

  /**
   * Returns the current pen position after the last command, or None for an empty path.
   */
  get lastPoint(): readonly [number, number] | null {
    return getPathLastPoint(this.raw);
  }

  get winding(): PathWinding {
    return this.raw.winding;
  }

  set winding(value: PathWinding) {
    this.raw.winding = value;
  }

  /**
   * Approximates an arc centered at (center_x, center_y) from start_angle to end_angle with the
   * given radius. Uses one or more cubic bezier segments spanning at most pi/2 each.
   */
  appendArc(
    centerX: number,
    centerY: number,
    radius: number,
    startAngle: number,
    endAngle: number,
    anticlockwise?: boolean,
    connectToCurrent?: boolean,
  ): void {
    appendPathArc(this.raw, centerX, centerY, radius, startAngle, endAngle, anticlockwise, connectToCurrent);
  }

  /**
   * Approximates a circle centered at (center_x, center_y) with the given radius using four cubic
   * bezier segments. Appends a MOVE_TO before the circle and a CLOSE at the end.
   */
  appendCircle(centerX: number, centerY: number, radius: number): void {
    appendPathCircle(this.raw, centerX, centerY, radius);
  }

  /**
   * Closes the current contour back to the most recent MOVE_TO origin.
   */
  appendClose(): void {
    appendPathClose(this.raw);
  }

  /**
   * Appends a CUBIC_CURVE_TO command with two control points and an anchor.
   */
  appendCubicCurveTo(
    controlX1: number,
    controlY1: number,
    controlX2: number,
    controlY2: number,
    x: number,
    y: number,
  ): void {
    appendPathCubicCurveTo(this.raw, controlX1, controlY1, controlX2, controlY2, x, y);
  }

  /**
   * Approximates an axis-aligned ellipse using four cubic bezier segments.
   */
  appendEllipse(centerX: number, centerY: number, radiusX: number, radiusY: number): void {
    appendPathEllipse(this.raw, centerX, centerY, radiusX, radiusY);
  }

  /**
   * Appends an SVG-style elliptic arc from the current point to (end_x, end_y).
   */
  appendEllipticalArcTo(
    radiusX: number,
    radiusY: number,
    xAxisRotation: number,
    largeArc: boolean,
    sweep: boolean,
    endX: number,
    endY: number,
  ): void {
    appendPathEllipticalArcTo(this.raw, radiusX, radiusY, xAxisRotation, largeArc, sweep, endX, endY);
  }

  /**
   * Appends a LINE_TO command and its point to the path.
   */
  appendLineTo(x: number, y: number): void {
    appendPathLineTo(this.raw, x, y);
  }

  /**
   * Appends a MOVE_TO command and its point to the path.
   */
  appendMoveTo(x: number, y: number): void {
    appendPathMoveTo(this.raw, x, y);
  }

  /**
   * Appends a closed polygon from a flat array of coordinate pairs.
   */
  appendPolygon(points: ArrayLike<number>): void {
    appendPathPolygon(this.raw, points);
  }

  /**
   * Appends an open polyline from a flat array of coordinate pairs.
   */
  appendPolyline(points: ArrayLike<number>): void {
    appendPathPolyline(this.raw, points);
  }

  /**
   * Appends a QUADRATIC_CURVE_TO command with its control point and anchor.
   */
  appendQuadraticCurveTo(controlX: number, controlY: number, x: number, y: number): void {
    appendPathQuadraticCurveTo(this.raw, controlX, controlY, x, y);
  }

  /**
   * Appends a closed axis-aligned rectangle.
   */
  appendRectangle(x: number, y: number, width: number, height: number): void {
    appendPathRectangle(this.raw, x, y, width, height);
  }

  /**
   * Appends a closed rounded rectangle with uniform corner radius.
   */
  appendRoundedRectangle(x: number, y: number, width: number, height: number, radius: number): void {
    appendPathRoundedRectangle(this.raw, x, y, width, height, radius);
  }

  /**
   * Appends a closed rounded rectangle with per-corner radii.
   */
  appendRoundedRectangleWithCornerRadii(
    x: number,
    y: number,
    width: number,
    height: number,
    topLeft: number,
    topRight: number,
    bottomRight: number,
    bottomLeft: number,
  ): void {
    appendPathRoundedRectangleWithCornerRadii(
      this.raw,
      x,
      y,
      width,
      height,
      topLeft,
      topRight,
      bottomRight,
      bottomLeft,
    );
  }

  /**
   * Appends an arc tangent to the two lines (pen, x1, y1) and (x1, y1, x2, y2).
   */
  appendTangentArcTo(x1: number, y1: number, x2: number, y2: number, radius: number): void {
    appendPathTangentArcTo(this.raw, x1, y1, x2, y2, radius);
  }

  /**
   * Shared preparation used by the production constructor and its diagnostic.
   */
  buildMorph(end: Path | Readonly<PathRaw>): PathMorphBuildResult {
    return buildPathMorph(this.raw, end instanceof Entity ? end.raw : end);
  }

  /**
   * Shared stroke kernel used by both strokePath and tessellateStrokePath.
   */
  buildStrokeGeometry(style: Readonly<StrokeStyle>, tolerance: number): StrokePathGeometry {
    return buildStrokePathGeometry(this.raw, style, tolerance);
  }

  /**
   * Cleans `source` by flattening curves and removing redundant vertices from each contour.
   * Removes consecutive coincident points, near-collinear vertices, and zero-area spikes.
   * Alias-safe: captures all input before writing to `out`.
   */
  clean(tolerance: number, out: Path | PathRaw, flattenTolerance?: number): void {
    cleanPath(this.raw, tolerance, out instanceof Entity ? out.raw : out, flattenTolerance);
  }

  /**
   * Allocates a new `Path` that is a deep copy of `source`.
   */
  clone(): Path {
    return Path.from(clonePath(this.raw));
  }

  /**
   * Tests whether point (px, py) lies inside the path using the path's winding rule.
   * Curves are adaptively flattened before the winding number test.
   */
  containsPoint(px: number, py: number, tolerance?: number): boolean {
    return containsPathPoint(this.raw, px, py, tolerance);
  }

  /**
   * Copies commands, data, and winding into the caller's path, retaining its field storage.
   */
  copy(out: Path = this): Path {
    copyPath(out.raw, this.raw);
    return out;
  }

  /**
   * Allocates a prepared interpolation between two paths. Returns `undefined` when the paths
   * are incompatible (different winding, contour count, closedness, or orientation).
   */
  createMorph(end: Path | Readonly<PathRaw>): PathMorph | null {
    return createPathMorph(this.raw, end instanceof Entity ? end.raw : end);
  }

  /**
   * Splits `source` into dashed sub-paths according to the given dash pattern and offset.
   * An empty or all-zero dash array copies the source unchanged (solid stroke). Alias-safe.
   */
  dash(dash: ArrayLike<number>, dashOffset: number, out: Path | PathRaw, tolerance?: number): void {
    dashPath(this.raw, dash, dashOffset, out instanceof Entity ? out.raw : out, tolerance);
  }

  /**
   * Decimates `source` by flattening curves and applying Douglas-Peucker point reduction.
   * Removes points that deviate less than `tolerance` from the decimated line.
   * Alias-safe: `out` may be the same object as `source`.
   */
  decimate(tolerance: number, out: Path | PathRaw, flattenTolerance?: number): void {
    decimatePath(this.raw, tolerance, out instanceof Entity ? out.raw : out, flattenTolerance);
  }

  /**
   * Pure diagnostic twin of create_path_morph. Re-runs preparation, retains and mutates nothing,
   * and returns detached data explaining whether the two paths have compatible morph topology.
   */
  explainMorphCreation(end: Path | Readonly<PathRaw>): PathMorphCreationExplanation {
    return explainPathMorphCreation(this.raw, end instanceof Entity ? end.raw : end);
  }

  /**
   * Pure diagnostic twin of tessellate_stroke_path. Re-runs the shared validation, retains
   * and mutates nothing, and returns detached plain data explaining a null mesh.
   */
  explainStrokeTessellation(style: Readonly<StrokeStyle>, tolerance?: number): StrokePathTessellationExplanation {
    return explainStrokePathTessellation(this.raw, style, tolerance);
  }

  /**
   * Re-curves a polyline (or any flattened path) into smooth cubic bezier segments using
   * Schneider's algorithm. Alias-safe.
   */
  fitCurves(tolerance: number, out: Path | PathRaw, flattenTolerance?: number): void {
    fitPathCurves(this.raw, tolerance, out instanceof Entity ? out.raw : out, flattenTolerance);
  }

  /**
   * Flattens a Path's curves into straight-line contours. Each contour is a flat
   * [x0, y0, x1, y1, ...] polyline. Quadratic and cubic segments are adaptively subdivided
   * until their deviation from a chord is within `tolerance` (path units).
   * A CLOSE verb appends the contour's start point, making the closure explicit.
   */
  flatten(tolerance?: number): number[][] {
    return flattenPath(this.raw, tolerance);
  }

  /**
   * Decodes every segment in `path` and passes each to `visitor` in order. WIDE_MOVE_TO and WIDE_LINE_TO are
   * normalized to their moveTo and lineTo equivalents (the dummy coordinate pair is dropped).
   * NO_OP verbs are skipped silently.
   */
  forEachSegment(visitor: (arg0: PathSegment) => void): void {
    forEachPathSegment(this.raw, visitor);
  }

  /**
   * Computes the axis-aligned bounding rectangle of `path` including true bezier extrema.
   * Writes the result into `out`. Returns `true` if the path contains any geometry;
   * returns `false` and sets `out` to an empty zero-rectangle for an empty path.
   */
  getBounds(out: Rectangle | RectangleLike): boolean {
    return getPathBounds(this.raw, out instanceof Entity ? out.raw : out);
  }

  /**
   * Returns an array of arc lengths, one per contour in the path.
   */
  getContourLengths(tolerance?: number): number[] {
    return getPathContourLengths(this.raw, tolerance);
  }

  /**
   * Returns the orientation of the path's primary (first) contour.
   */
  getContourOrientation(tolerance?: number): ContourOrientation {
    return getPathContourOrientation(this.raw, tolerance);
  }

  /**
   * Returns the signed curvature of the path at `distance` arc-length units from the start.
   * Positive curvature is a left turn in screen space (y-down). Returns 0 for empty paths,
   * straight segments, or degenerate geometry.
   */
  getCurvatureAtDistance(distance: number, tolerance?: number): number {
    return getPathCurvatureAtDistance(this.raw, distance, tolerance);
  }

  /**
   * Returns the total arc length of `path` by summing the Euclidean lengths of all flattened segments.
   */
  getLength(tolerance?: number): number {
    return getPathLength(this.raw, tolerance);
  }

  /**
   * Finds the closest point on `path` to (px, py), writing the result into `out`.
   * Returns the distance from (px, py) to the nearest point. Returns -1 and leaves
   * `out` unchanged for an empty path.
   */
  getNearestPoint(px: number, py: number, out: Vector2 | Vector2Like, tolerance?: number): number {
    return getPathNearestPoint(this.raw, px, py, out instanceof Entity ? out.raw : out, tolerance);
  }

  /**
   * Evaluates the point on the path at `distance` arc-length units from the start.
   * Returns `true` if the path has geometry; `false` for an empty path.
   */
  getPointAtDistance(distance: number, out: Vector2 | Vector2Like, tolerance?: number): boolean {
    return getPathPointAtDistance(this.raw, distance, out instanceof Entity ? out.raw : out, tolerance);
  }

  /**
   * Evaluates both the point and the unit tangent at `distance`.
   */
  getPositionAtDistance(
    distance: number,
    pointOut: Vector2 | Vector2Like,
    tangentOut: Vector2 | Vector2Like,
    tolerance?: number,
  ): boolean {
    return getPathPositionAtDistance(
      this.raw,
      distance,
      pointOut instanceof Entity ? pointOut.raw : pointOut,
      tangentOut instanceof Entity ? tangentOut.raw : tangentOut,
      tolerance,
    );
  }

  /**
   * Returns the signed curvature at parameter `t` on the n-th segment of `path`.
   * Returns `undefined` if `segmentIndex` is out of range.
   */
  getSegmentCurvatureAtParameter(segmentIndex: number, t: number): number | null {
    return getPathSegmentCurvatureAtParameter(this.raw, segmentIndex, t);
  }

  /**
   * Evaluates the point at parameter `t` on the n-th segment of `path`.
   * Returns `true` on success; `false` if `segmentIndex` is out of range.
   */
  getSegmentPointAtParameter(segmentIndex: number, t: number, out: Vector2 | Vector2Like): boolean {
    return getPathSegmentPointAtParameter(this.raw, segmentIndex, t, out instanceof Entity ? out.raw : out);
  }

  /**
   * Evaluates the tangent direction at parameter `t` on the n-th segment of `path`.
   * Returns `true` on success; `false` if `segmentIndex` is out of range.
   */
  getSegmentTangentAtParameter(segmentIndex: number, t: number, out: Vector2 | Vector2Like): boolean {
    return getPathSegmentTangentAtParameter(this.raw, segmentIndex, t, out instanceof Entity ? out.raw : out);
  }

  /**
   * Returns the signed area of the path (summed across all contours) by applying the shoelace
   * formula to the flattened contours.
   */
  getSignedArea(tolerance?: number): number {
    return getPathSignedArea(this.raw, tolerance);
  }

  /**
   * Evaluates the unit tangent direction of the path at `distance` arc-length units.
   */
  getTangentAtDistance(distance: number, out: Vector2 | Vector2Like, tolerance?: number): boolean {
    return getPathTangentAtDistance(this.raw, distance, out instanceof Entity ? out.raw : out, tolerance);
  }

  /**
   * Reverses the winding direction of all contours in `source` and writes the result into `out`.
   * Alias-safe: `out` may be the same object as `source`.
   */
  reverse(out: Path | PathRaw): void {
    reversePath(this.raw, out instanceof Entity ? out.raw : out);
  }

  /**
   * Samples a prepared morph into `out`. Progress is not clamped: 0 and 1 are the endpoints,
   * while values outside that range permit deliberate easing overshoot.
   */
  sampleMorph(morph: Readonly<PathMorph>, progress: number): this {
    samplePathMorph(this.raw, morph, progress);
    return this;
  }

  /**
   * Converts a centerline Path into its fill outline.
   */
  stroke(style: Readonly<StrokeStyle>, tolerance?: number): Path {
    return Path.from(strokePath(this.raw, style, tolerance));
  }

  /**
   * Triangulates a path's fill into a PathMesh by flattening its curves, then ear-clipping each contour.
   */
  tessellate(tolerance?: number): PathMesh {
    return PathMesh.from(tessellatePath(this.raw, tolerance));
  }

  /**
   * Tessellates into an existing `PathMesh`, clearing and reusing its backing arrays.
   */
  tessellateInto(out: PathMesh | PathMeshRaw, tolerance?: number): void {
    tessellatePathInto(this.raw, out instanceof Entity ? out.raw : out, tolerance);
  }

  /**
   * Builds a non-overlapping triangle mesh directly from stroke cross-sections.
   * Returns `undefined` if the centerline or its offset outline is pathological.
   */
  tessellateStroke(style: Readonly<StrokeStyle>, tolerance?: number): PathMesh | null {
    const raw = tessellateStrokePath(this.raw, style, tolerance);
    return raw === null || raw === undefined ? raw : PathMesh.from(raw);
  }

  tessellateTyped(tolerance?: number): PathMeshTyped {
    return PathMeshTyped.from(tessellatePathTyped(this.raw, tolerance));
  }

  tessellateTypedInto(out: PathMeshTyped | PathMeshTypedRaw, tolerance?: number): void {
    tessellatePathTypedInto(this.raw, out instanceof Entity ? out.raw : out, tolerance);
  }

  /**
   * Applies a 2D affine matrix to all anchor and control-point coordinate pairs in `source`,
   * writing the result into `out`. Alias-safe. Commands and winding are copied unchanged.
   */
  transform(matrix: Matrix | Readonly<MatrixLike>, out: Path | PathRaw): void {
    transformPath(this.raw, matrix instanceof Entity ? matrix.raw : matrix, out instanceof Entity ? out.raw : out);
  }

  /**
   * Translates all points in `source` by (dx, dy). Alias-safe.
   */
  translate(dx: number, dy: number, out: Path | PathRaw): void {
    translatePath(this.raw, dx, dy, out instanceof Entity ? out.raw : out);
  }
}
