import type { Aabb as AabbRaw, AabbLike, BoundingSphereLike, Matrix4Like } from '@flighthq/geometry/contract';
import type {
  MeshGeometry as MeshGeometryRaw,
  MeshGeometryFromAttributesOptions,
  MeshGeometryOptions,
  MeshMorph,
  MeshMorphBindPose,
  MeshSkinBindPose,
  MeshSubset,
  MeshTriangleVertexIndices as MeshTriangleVertexIndicesRaw,
  PrimitiveTopology,
  VertexAttributeLayout,
} from '@flighthq/meshgeometry/contract';
import {
  addMeshGeometrySubset,
  blendMeshGeometryMorph,
  captureMeshMorphBindPose,
  centerMeshGeometry,
  cloneMeshGeometry,
  cloneMeshGeometryForDeformation,
  cloneMeshGeometryMetadata,
  compactMeshGeometryVertices,
  computeMeshGeometryBoundingSphere,
  computeMeshGeometryBounds,
  computeMeshGeometryFlatNormals,
  computeMeshGeometryNormals,
  computeMeshGeometryPositionGroups,
  computeMeshGeometryTangents,
  computeMeshGeometryWireframeIndices,
  convertMeshGeometryLayout,
  createBoxMeshGeometry,
  createCapsuleMeshGeometry,
  createCircleMeshGeometry,
  createConeMeshGeometry,
  createCylinderMeshGeometry,
  createDodecahedronMeshGeometry,
  createIcosahedronMeshGeometry,
  createIcosphereMeshGeometry,
  createMeshGeometry,
  createMeshGeometryFromAttributes,
  createOctahedronMeshGeometry,
  createPlaneMeshGeometry,
  createPolyhedronMeshGeometry,
  createQuadMeshGeometry,
  createRingMeshGeometry,
  createSphereMeshGeometry,
  createTetrahedronMeshGeometry,
  createTorusKnotMeshGeometry,
  createTorusMeshGeometry,
  destroyMeshGeometryGlData,
  destroyMeshGeometryWgpuData,
  expandMeshGeometryIndices,
  getMeshGeometryIndexCount,
  getMeshGeometryMorphBindPose,
  getMeshGeometrySkinBindPose,
  getMeshGeometrySubsetTriangleCount,
  getMeshGeometryTriangleCount,
  getMeshGeometryTriangleSubsetIndex,
  getMeshGeometryTriangleVertexIndices,
  getMeshGeometryVertexColor0,
  getMeshGeometryVertexCount,
  getMeshGeometryVertexJoints0,
  getMeshGeometryVertexNormal,
  getMeshGeometryVertexPosition,
  getMeshGeometryVertexTangent,
  getMeshGeometryVertexUv0,
  getMeshGeometryVertexUv1,
  getMeshGeometryVertexWeights0,
  hasMeshGeometrySkin,
  indexMeshGeometryVertices,
  invalidateMeshGeometry,
  offsetMeshGeometryUvs,
  refreshMeshGeometryBounds,
  scaleMeshGeometry,
  scaleMeshGeometryUvs,
  setMeshGeometryMorphBindPose,
  setMeshGeometrySkinBindPose,
  setMeshGeometrySubsets,
  setMeshGeometryVertexColor0,
  setMeshGeometryVertexJoints0,
  setMeshGeometryVertexNormal,
  setMeshGeometryVertexPosition,
  setMeshGeometryVertexTangent,
  setMeshGeometryVertexUv0,
  setMeshGeometryVertexUv1,
  setMeshGeometryVertexWeights0,
  transformMeshGeometry,
  transformMeshGeometryInto,
  translateMeshGeometry,
  validateMeshGeometry,
  weldMeshGeometryVertices,
} from '@flighthq/meshgeometry/contract';

import { Aabb } from './aabb.ts';
import type { BoundingSphere } from './boundingSphere.ts';
import { Entity, getEntityWrapperAs } from './entity.ts';
import type { Matrix4 } from './matrix4.ts';
import type { MeshTriangleVertexIndices } from './meshTriangleVertexIndices.ts';

export class MeshGeometry extends Entity {
  declare readonly raw: MeshGeometryRaw;

  constructor(raw: MeshGeometryRaw) {
    super(raw);
  }

  static create(options: Readonly<MeshGeometryOptions>): MeshGeometry {
    return new MeshGeometry(createMeshGeometry(options));
  }

  static createBox(width?: number, height?: number, depth?: number): MeshGeometry {
    return MeshGeometry.from(createBoxMeshGeometry(width, height, depth));
  }

  static createCapsule(radius?: number, height?: number, radialSegments?: number, capSegments?: number): MeshGeometry {
    return MeshGeometry.from(createCapsuleMeshGeometry(radius, height, radialSegments, capSegments));
  }

  static createCircle(radius?: number, segments?: number): MeshGeometry {
    return MeshGeometry.from(createCircleMeshGeometry(radius, segments));
  }

  static createCone(radius?: number, height?: number, radialSegments?: number, capped?: boolean): MeshGeometry {
    return MeshGeometry.from(createConeMeshGeometry(radius, height, radialSegments, capped));
  }

  static createCylinder(
    topRadius?: number,
    bottomRadius?: number,
    height?: number,
    radialSegments?: number,
    capped?: boolean,
  ): MeshGeometry {
    return MeshGeometry.from(createCylinderMeshGeometry(topRadius, bottomRadius, height, radialSegments, capped));
  }

  static createDodecahedron(radius?: number, detail?: number): MeshGeometry {
    return MeshGeometry.from(createDodecahedronMeshGeometry(radius, detail));
  }

  static createFromAttributes(options: Readonly<MeshGeometryFromAttributesOptions>): MeshGeometry {
    return MeshGeometry.from(createMeshGeometryFromAttributes(options));
  }

  static createIcosahedron(radius?: number, detail?: number): MeshGeometry {
    return MeshGeometry.from(createIcosahedronMeshGeometry(radius, detail));
  }

  static createIcosphere(radius?: number, subdivisions?: number): MeshGeometry {
    return MeshGeometry.from(createIcosphereMeshGeometry(radius, subdivisions));
  }

  static createOctahedron(radius?: number, detail?: number): MeshGeometry {
    return MeshGeometry.from(createOctahedronMeshGeometry(radius, detail));
  }

  static createPlane(width?: number, depth?: number, widthSegments?: number, depthSegments?: number): MeshGeometry {
    return MeshGeometry.from(createPlaneMeshGeometry(width, depth, widthSegments, depthSegments));
  }

  static createPolyhedron(
    vertexPositions: readonly (readonly [number, number, number])[],
    faceIndices: readonly (readonly [number, number, number])[],
    radius?: number,
    detail?: number,
  ): MeshGeometry {
    return MeshGeometry.from(createPolyhedronMeshGeometry(vertexPositions, faceIndices, radius, detail));
  }

  static createQuad(width?: number, height?: number): MeshGeometry {
    return MeshGeometry.from(createQuadMeshGeometry(width, height));
  }

  static createRing(innerRadius?: number, outerRadius?: number, segments?: number): MeshGeometry {
    return MeshGeometry.from(createRingMeshGeometry(innerRadius, outerRadius, segments));
  }

  static createSphere(radius?: number, widthSegments?: number, heightSegments?: number): MeshGeometry {
    return MeshGeometry.from(createSphereMeshGeometry(radius, widthSegments, heightSegments));
  }

  static createTetrahedron(radius?: number, detail?: number): MeshGeometry {
    return MeshGeometry.from(createTetrahedronMeshGeometry(radius, detail));
  }

  static createTorus(radius?: number, tube?: number, radialSegments?: number, tubularSegments?: number): MeshGeometry {
    return MeshGeometry.from(createTorusMeshGeometry(radius, tube, radialSegments, tubularSegments));
  }

  static createTorusKnot(
    radius?: number,
    tube?: number,
    tubularSegments?: number,
    radialSegments?: number,
    p?: number,
    q?: number,
  ): MeshGeometry {
    return MeshGeometry.from(createTorusKnotMeshGeometry(radius, tube, tubularSegments, radialSegments, p, q));
  }

  static override from(raw: MeshGeometryRaw): MeshGeometry {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new MeshGeometry(raw);
    if (wrapper instanceof MeshGeometry) return wrapper;
    throw new TypeError('Cannot create MeshGeometry: the entity already has a different wrapper');
  }

  get bounds(): Aabb | null {
    const raw = this.raw.bounds;
    return raw === null || raw === undefined ? raw : Aabb.from(raw);
  }

  set bounds(value: Aabb | AabbRaw | null) {
    this.raw.bounds = value instanceof Entity ? value.raw : value;
  }

  get indexCount(): number {
    return getMeshGeometryIndexCount(this.raw);
  }

  get indices(): Uint16Array<ArrayBuffer> | Uint32Array<ArrayBuffer> | null {
    return this.raw.indices;
  }

  set indices(value: Uint16Array<ArrayBuffer> | Uint32Array<ArrayBuffer> | null) {
    this.raw.indices = value;
  }

  get layout(): VertexAttributeLayout {
    return this.raw.layout;
  }

  set layout(value: VertexAttributeLayout) {
    this.raw.layout = value;
  }

  get morphBindPose(): MeshMorphBindPose | null {
    return getMeshGeometryMorphBindPose(this.raw);
  }

  set morphBindPose(bindPose: MeshMorphBindPose | null) {
    setMeshGeometryMorphBindPose(this.raw, bindPose);
  }

  get skinBindPose(): MeshSkinBindPose | null {
    return getMeshGeometrySkinBindPose(this.raw);
  }

  set skinBindPose(bindPose: MeshSkinBindPose | null) {
    setMeshGeometrySkinBindPose(this.raw, bindPose);
  }

  get subsets(): readonly MeshSubset[] {
    return this.raw.subsets;
  }

  set subsets(subsets: readonly Readonly<MeshSubset>[]) {
    setMeshGeometrySubsets(this.raw, subsets);
  }

  get topology(): PrimitiveTopology {
    return this.raw.topology;
  }

  set topology(value: PrimitiveTopology) {
    this.raw.topology = value;
  }

  get triangleCount(): number {
    return getMeshGeometryTriangleCount(this.raw);
  }

  get version(): number {
    return this.raw.version;
  }

  set version(value: number) {
    this.raw.version = value;
  }

  get vertexCount(): number {
    return getMeshGeometryVertexCount(this.raw);
  }

  get vertices(): Float32Array<ArrayBuffer> {
    return this.raw.vertices;
  }

  set vertices(value: Float32Array<ArrayBuffer>) {
    this.raw.vertices = value;
  }

  addSubset(subset: Readonly<MeshSubset>): void {
    addMeshGeometrySubset(this.raw, subset);
  }

  blendMorph(morph: Readonly<MeshMorph>, bindPose: Readonly<MeshMorphBindPose>): void {
    blendMeshGeometryMorph(this.raw, morph, bindPose);
  }

  captureMorphBindPose(): MeshMorphBindPose {
    return captureMeshMorphBindPose(this.raw);
  }

  center(): void {
    centerMeshGeometry(this.raw);
  }

  clone(): MeshGeometry {
    return MeshGeometry.from(cloneMeshGeometry(this.raw));
  }

  cloneForDeformation(): MeshGeometry {
    return MeshGeometry.from(cloneMeshGeometryForDeformation(this.raw));
  }

  cloneMetadata(): MeshGeometry {
    return MeshGeometry.from(cloneMeshGeometryMetadata(this.raw));
  }

  compactVertices(): MeshGeometry {
    return MeshGeometry.from(compactMeshGeometryVertices(this.raw));
  }

  computeBoundingSphere(out: BoundingSphere | BoundingSphereLike): void {
    computeMeshGeometryBoundingSphere(out instanceof Entity ? out.raw : out, this.raw);
  }

  computeBounds(out: Aabb | AabbLike): void {
    computeMeshGeometryBounds(out instanceof Entity ? out.raw : out, this.raw);
  }

  computeFlatNormals(out: MeshGeometry = this): MeshGeometry {
    computeMeshGeometryFlatNormals(out.raw, this.raw);
    return out;
  }

  computeNormals(positionGroups?: Readonly<Uint32Array<ArrayBuffer>> | null, out: MeshGeometry = this): MeshGeometry {
    computeMeshGeometryNormals(out.raw, this.raw, positionGroups);
    return out;
  }

  computePositionGroups(): Uint32Array<ArrayBuffer> {
    return computeMeshGeometryPositionGroups(this.raw);
  }

  computeTangents(positionGroups?: Readonly<Uint32Array<ArrayBuffer>> | null, out: MeshGeometry = this): MeshGeometry {
    computeMeshGeometryTangents(out.raw, this.raw, positionGroups);
    return out;
  }

  computeWireframeIndices(): Uint16Array<ArrayBuffer> | Uint32Array<ArrayBuffer> {
    return computeMeshGeometryWireframeIndices(this.raw);
  }

  convertLayout(targetLayout: Readonly<VertexAttributeLayout>): MeshGeometry {
    return MeshGeometry.from(convertMeshGeometryLayout(this.raw, targetLayout));
  }

  destroyGlData(): void {
    destroyMeshGeometryGlData(this.raw);
  }

  destroyWgpuData(): void {
    destroyMeshGeometryWgpuData(this.raw);
  }

  expandIndices(): MeshGeometry {
    return MeshGeometry.from(expandMeshGeometryIndices(this.raw));
  }

  getSubsetTriangleCount(subsetIndex: number): number {
    return getMeshGeometrySubsetTriangleCount(this.raw, subsetIndex);
  }

  getTriangleSubsetIndex(triangleIndex: number): number {
    return getMeshGeometryTriangleSubsetIndex(this.raw, triangleIndex);
  }

  getTriangleVertexIndices(
    triangleIndex: number,
    out: MeshTriangleVertexIndices | MeshTriangleVertexIndicesRaw,
  ): boolean {
    return getMeshGeometryTriangleVertexIndices(out instanceof Entity ? out.raw : out, this.raw, triangleIndex);
  }

  getVertexColor0(vertexIndex: number, out: { w: number; x: number; y: number; z: number }): boolean {
    return getMeshGeometryVertexColor0(out, this.raw, vertexIndex);
  }

  getVertexJoints0(vertexIndex: number, out: { w: number; x: number; y: number; z: number }): boolean {
    return getMeshGeometryVertexJoints0(out, this.raw, vertexIndex);
  }

  getVertexNormal(vertexIndex: number, out: { x: number; y: number; z: number }): boolean {
    return getMeshGeometryVertexNormal(out, this.raw, vertexIndex);
  }

  getVertexPosition(vertexIndex: number, out: { x: number; y: number; z: number }): boolean {
    return getMeshGeometryVertexPosition(out, this.raw, vertexIndex);
  }

  getVertexTangent(vertexIndex: number, out: { w: number; x: number; y: number; z: number }): boolean {
    return getMeshGeometryVertexTangent(out, this.raw, vertexIndex);
  }

  getVertexUv0(vertexIndex: number, out: { x: number; y: number }): boolean {
    return getMeshGeometryVertexUv0(out, this.raw, vertexIndex);
  }

  getVertexUv1(vertexIndex: number, out: { x: number; y: number }): boolean {
    return getMeshGeometryVertexUv1(out, this.raw, vertexIndex);
  }

  getVertexWeights0(vertexIndex: number, out: { w: number; x: number; y: number; z: number }): boolean {
    return getMeshGeometryVertexWeights0(out, this.raw, vertexIndex);
  }

  hasSkin(): boolean {
    return hasMeshGeometrySkin(this.raw);
  }

  indexVertices(): MeshGeometry {
    return MeshGeometry.from(indexMeshGeometryVertices(this.raw));
  }

  invalidate(): void {
    invalidateMeshGeometry(this.raw);
  }

  offsetUvs(du: number, dv: number): void {
    offsetMeshGeometryUvs(this.raw, du, dv);
  }

  refreshBounds(): void {
    refreshMeshGeometryBounds(this.raw);
  }

  scale(sx: number, sy: number, sz: number): void {
    scaleMeshGeometry(this.raw, sx, sy, sz);
  }

  scaleUvs(su: number, sv: number): void {
    scaleMeshGeometryUvs(this.raw, su, sv);
  }

  setVertexColor0(vertexIndex: number, r: number, g: number, b: number, a: number): boolean {
    return setMeshGeometryVertexColor0(this.raw, vertexIndex, r, g, b, a);
  }

  setVertexJoints0(vertexIndex: number, x: number, y: number, z: number, w: number): boolean {
    return setMeshGeometryVertexJoints0(this.raw, vertexIndex, x, y, z, w);
  }

  setVertexNormal(vertexIndex: number, x: number, y: number, z: number): boolean {
    return setMeshGeometryVertexNormal(this.raw, vertexIndex, x, y, z);
  }

  setVertexPosition(vertexIndex: number, x: number, y: number, z: number): boolean {
    return setMeshGeometryVertexPosition(this.raw, vertexIndex, x, y, z);
  }

  setVertexTangent(vertexIndex: number, x: number, y: number, z: number, w: number): boolean {
    return setMeshGeometryVertexTangent(this.raw, vertexIndex, x, y, z, w);
  }

  setVertexUv0(vertexIndex: number, u: number, v: number): boolean {
    return setMeshGeometryVertexUv0(this.raw, vertexIndex, u, v);
  }

  setVertexUv1(vertexIndex: number, u: number, v: number): boolean {
    return setMeshGeometryVertexUv1(this.raw, vertexIndex, u, v);
  }

  setVertexWeights0(vertexIndex: number, x: number, y: number, z: number, w: number): boolean {
    return setMeshGeometryVertexWeights0(this.raw, vertexIndex, x, y, z, w);
  }

  transform(matrix: Matrix4 | Readonly<Matrix4Like>): boolean {
    return transformMeshGeometry(this.raw, matrix instanceof Entity ? matrix.raw : matrix);
  }

  transformInto(matrix: Matrix4 | Readonly<Matrix4Like>, out: MeshGeometry = this): boolean {
    return transformMeshGeometryInto(out.raw, this.raw, matrix instanceof Entity ? matrix.raw : matrix);
  }

  translate(x: number, y: number, z: number): void {
    translateMeshGeometry(this.raw, x, y, z);
  }

  validate(): boolean {
    return validateMeshGeometry(this.raw);
  }

  weldVertices(): MeshGeometry {
    return MeshGeometry.from(weldMeshGeometryVertices(this.raw));
  }
}
