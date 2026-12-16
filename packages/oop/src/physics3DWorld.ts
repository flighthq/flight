import type { CollisionBuiltInShape3D } from '@flighthq/collision/contract';
import type {
  Physics3DCollisionExplanation,
  Physics3DContact as Physics3DContactRaw,
  Physics3DContactEvents,
  Physics3DContactHooks,
  Physics3DJoint as Physics3DJointRaw,
  Physics3DJointEvents,
  Physics3DJointExplanation,
  Physics3DJointKind,
  Physics3DJointSolver,
  Physics3DQueryFilter as Physics3DQueryFilterRaw,
  Physics3DQueryResult as Physics3DQueryResultRaw,
  Physics3DRayResult as Physics3DRayResultRaw,
  Physics3DSequentialImpulseState,
  Physics3DShapeCastResult as Physics3DShapeCastResultRaw,
  Physics3DSolverConfig as Physics3DSolverConfigRaw,
  Physics3DStepExplanation,
  Physics3DWorld as Physics3DWorldRaw,
  RigidBody3D as RigidBody3DRaw,
} from '@flighthq/physics3d/contract';
import {
  addPhysics3DBody,
  addPhysics3DJoint,
  assertPhysics3DWorldNotStepping,
  buildPhysics3DContacts,
  buildPhysics3DSolveIslands,
  createPhysics3DWorld,
  evaluatePhysics3DJointBreakage,
  explainPhysics3DCollision,
  explainPhysics3DJoints,
  explainPhysics3DStep,
  findPhysics3DBody,
  getPhysics3DBroadphaseBodyIndices,
  getPhysics3DJointSolver,
  hasActivePhysics3DBullet,
  hydratePhysics3DWorld,
  integratePhysics3DContinuous,
  isPhysics3DBodyStateValid,
  isPhysics3DColliderStateValid,
  isPhysics3DContactStateValid,
  isPhysics3DGravityValid,
  isPhysics3DJointStateValid,
  isPhysics3DPairJointSuppressed,
  preparePhysics3DContactConstraints,
  queryPhysics3DPoint,
  queryPhysics3DRay,
  queryPhysics3DRayClosest,
  queryPhysics3DRegion,
  queryPhysics3DShapeCast,
  rebuildPhysics3DJointCollisionSuppressions,
  refreshPhysics3DContacts,
  registerBuiltInPhysics3DJointSolvers,
  registerPhysics3DJointSolver,
  removePhysics3DBody,
  solvePhysics3DContactPositions,
  solvePhysics3DContactVelocities,
  stepPhysics3D,
  stepPhysics3DInterval,
  synchronizePhysics3DBroadphase,
  synchronizePhysics3DSweptBroadphase,
  updatePhysics3DSleep,
  warmStartPhysics3DContacts,
} from '@flighthq/physics3d/contract';
import type { SpatialAabb3D, SpatialIndexBackend3D } from '@flighthq/spatial/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import type { Physics3DQueryFilter } from './physics3DQueryFilter.ts';
import type { Physics3DQueryResult } from './physics3DQueryResult.ts';
import type { Physics3DRayResult } from './physics3DRayResult.ts';
import type { Physics3DShapeCastResult } from './physics3DShapeCastResult.ts';
import { Physics3DSolverConfig } from './physics3DSolverConfig.ts';
import { RigidBody3D } from './rigidBody3D.ts';

export class Physics3DWorld extends Entity {
  declare readonly raw: Physics3DWorldRaw;

  constructor(raw: Physics3DWorldRaw = createPhysics3DWorld()) {
    super(raw);
  }

  static create(index?: SpatialIndexBackend3D): Physics3DWorld {
    return new Physics3DWorld(createPhysics3DWorld(index));
  }

  static override from(raw: Physics3DWorldRaw): Physics3DWorld {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Physics3DWorld(raw);
    if (wrapper instanceof Physics3DWorld) return wrapper;
    throw new TypeError('Cannot create Physics3DWorld: the entity already has a different wrapper');
  }

  get bodies(): RigidBody3DRaw[] {
    return this.raw.bodies;
  }

  set bodies(value: RigidBody3DRaw[]) {
    this.raw.bodies = value;
  }

  get bodyByIndex(): Map<number, RigidBody3DRaw> {
    return this.raw.bodyByIndex;
  }

  set bodyByIndex(value: Map<number, RigidBody3DRaw>) {
    this.raw.bodyByIndex = value;
  }

  get broadphaseBodyIndices(): Set<number> {
    return getPhysics3DBroadphaseBodyIndices(this.raw);
  }

  get config(): Physics3DSolverConfig {
    const raw = this.raw.config;
    return Physics3DSolverConfig.from(raw);
  }

  set config(value: Physics3DSolverConfig | Physics3DSolverConfigRaw) {
    this.raw.config = value instanceof Entity ? value.raw : value;
  }

  get contactHooks(): Physics3DContactHooks {
    return this.raw.contactHooks;
  }

  set contactHooks(value: Physics3DContactHooks) {
    this.raw.contactHooks = value;
  }

  get contacts(): Physics3DContactRaw[] {
    return this.raw.contacts;
  }

  set contacts(value: Physics3DContactRaw[]) {
    this.raw.contacts = value;
  }

  get events(): Physics3DContactEvents {
    return this.raw.events;
  }

  set events(value: Physics3DContactEvents) {
    this.raw.events = value;
  }

  get gravityX(): number {
    return this.raw.gravityX;
  }

  set gravityX(value: number) {
    this.raw.gravityX = value;
  }

  get gravityY(): number {
    return this.raw.gravityY;
  }

  set gravityY(value: number) {
    this.raw.gravityY = value;
  }

  get gravityZ(): number {
    return this.raw.gravityZ;
  }

  set gravityZ(value: number) {
    this.raw.gravityZ = value;
  }

  get index(): SpatialIndexBackend3D {
    return this.raw.index;
  }

  set index(value: SpatialIndexBackend3D) {
    this.raw.index = value;
  }

  get islandParents(): Map<number, number> {
    return this.raw.islandParents;
  }

  set islandParents(value: Map<number, number>) {
    this.raw.islandParents = value;
  }

  get islandSleepTimers(): Map<number, number> {
    return this.raw.islandSleepTimers;
  }

  set islandSleepTimers(value: Map<number, number>) {
    this.raw.islandSleepTimers = value;
  }

  get jointCollisionSuppressions(): Map<number, Map<number, number>> {
    return this.raw.jointCollisionSuppressions;
  }

  set jointCollisionSuppressions(value: Map<number, Map<number, number>>) {
    this.raw.jointCollisionSuppressions = value;
  }

  get jointEvents(): Physics3DJointEvents {
    return this.raw.jointEvents;
  }

  set jointEvents(value: Physics3DJointEvents) {
    this.raw.jointEvents = value;
  }

  get joints(): Physics3DJointRaw[] {
    return this.raw.joints;
  }

  set joints(value: Physics3DJointRaw[]) {
    this.raw.joints = value;
  }

  get jointSolvers(): Map<Physics3DJointKind, Physics3DJointSolver> {
    return this.raw.jointSolvers;
  }

  set jointSolvers(value: Map<Physics3DJointKind, Physics3DJointSolver>) {
    this.raw.jointSolvers = value;
  }

  get nextBodyIndex(): number {
    return this.raw.nextBodyIndex;
  }

  set nextBodyIndex(value: number) {
    this.raw.nextBodyIndex = value;
  }

  get previousTimestep(): number {
    return this.raw.previousTimestep;
  }

  set previousTimestep(value: number) {
    this.raw.previousTimestep = value;
  }

  get solveIslandBodyCounts(): number[] {
    return this.raw.solveIslandBodyCounts;
  }

  set solveIslandBodyCounts(value: number[]) {
    this.raw.solveIslandBodyCounts = value;
  }

  get solveIslandBodyIndices(): number[] {
    return this.raw.solveIslandBodyIndices;
  }

  set solveIslandBodyIndices(value: number[]) {
    this.raw.solveIslandBodyIndices = value;
  }

  get solveIslandBodyStarts(): number[] {
    return this.raw.solveIslandBodyStarts;
  }

  set solveIslandBodyStarts(value: number[]) {
    this.raw.solveIslandBodyStarts = value;
  }

  get solveIslandByRoot(): Map<number, number> {
    return this.raw.solveIslandByRoot;
  }

  set solveIslandByRoot(value: Map<number, number>) {
    this.raw.solveIslandByRoot = value;
  }

  get solveIslandContactCounts(): number[] {
    return this.raw.solveIslandContactCounts;
  }

  set solveIslandContactCounts(value: number[]) {
    this.raw.solveIslandContactCounts = value;
  }

  get solveIslandContactIndices(): number[] {
    return this.raw.solveIslandContactIndices;
  }

  set solveIslandContactIndices(value: number[]) {
    this.raw.solveIslandContactIndices = value;
  }

  get solveIslandContactStarts(): number[] {
    return this.raw.solveIslandContactStarts;
  }

  set solveIslandContactStarts(value: number[]) {
    this.raw.solveIslandContactStarts = value;
  }

  get solveIslandCursors(): number[] {
    return this.raw.solveIslandCursors;
  }

  set solveIslandCursors(value: number[]) {
    this.raw.solveIslandCursors = value;
  }

  get solveIslandJointCounts(): number[] {
    return this.raw.solveIslandJointCounts;
  }

  set solveIslandJointCounts(value: number[]) {
    this.raw.solveIslandJointCounts = value;
  }

  get solveIslandJointIndices(): number[] {
    return this.raw.solveIslandJointIndices;
  }

  set solveIslandJointIndices(value: number[]) {
    this.raw.solveIslandJointIndices = value;
  }

  get solveIslandJointStarts(): number[] {
    return this.raw.solveIslandJointStarts;
  }

  set solveIslandJointStarts(value: number[]) {
    this.raw.solveIslandJointStarts = value;
  }

  get solveIslandRoots(): number[] {
    return this.raw.solveIslandRoots;
  }

  set solveIslandRoots(value: number[]) {
    this.raw.solveIslandRoots = value;
  }

  get solver(): Physics3DSequentialImpulseState {
    return this.raw.solver;
  }

  set solver(value: Physics3DSequentialImpulseState) {
    this.raw.solver = value;
  }

  get version(): number {
    return this.raw.version;
  }

  set version(value: number) {
    this.raw.version = value;
  }

  addBody(body: RigidBody3D | RigidBody3DRaw): number {
    return addPhysics3DBody(this.raw, body instanceof Entity ? body.raw : body);
  }

  addJoint<T extends Physics3DJointRaw>(joint: T): void {
    addPhysics3DJoint(this.raw, joint);
  }

  assertNotStepping(): void {
    assertPhysics3DWorldNotStepping(this.raw);
  }

  buildContacts(): void {
    buildPhysics3DContacts(this.raw);
  }

  buildSolveIslands(): void {
    buildPhysics3DSolveIslands(this.raw);
  }

  evaluateJointBreakage(dt: number): void {
    evaluatePhysics3DJointBreakage(this.raw, dt);
  }

  explainCollision(): Physics3DCollisionExplanation {
    return explainPhysics3DCollision(this.raw);
  }

  explainJoints(): Physics3DJointExplanation[] {
    return explainPhysics3DJoints(this.raw);
  }

  explainStep(dt: number): Physics3DStepExplanation {
    return explainPhysics3DStep(this.raw, dt);
  }

  findBody(index: number): RigidBody3D | null {
    const raw = findPhysics3DBody(this.raw, index);
    return raw === null || raw === undefined ? raw : RigidBody3D.from(raw);
  }

  getJointSolver(kind: Physics3DJointKind): Physics3DJointSolver | null {
    return getPhysics3DJointSolver(this.raw, kind);
  }

  hasActiveBullet(): boolean {
    return hasActivePhysics3DBullet(this.raw);
  }

  hydrate(): boolean {
    return hydratePhysics3DWorld(this.raw);
  }

  integrateContinuous(dt: number): void {
    integratePhysics3DContinuous(this.raw, dt);
  }

  isBodyStateValid(): boolean {
    return isPhysics3DBodyStateValid(this.raw);
  }

  isColliderStateValid(): boolean {
    return isPhysics3DColliderStateValid(this.raw);
  }

  isContactStateValid(): boolean {
    return isPhysics3DContactStateValid(this.raw);
  }

  isGravityValid(): boolean {
    return isPhysics3DGravityValid(this.raw);
  }

  isJointStateValid(): boolean {
    return isPhysics3DJointStateValid(this.raw);
  }

  isPairJointSuppressed(bodyA: number, bodyB: number): boolean {
    return isPhysics3DPairJointSuppressed(this.raw, bodyA, bodyB);
  }

  prepareContactConstraints(): void {
    preparePhysics3DContactConstraints(this.raw);
  }

  queryPoint(
    x: number,
    y: number,
    z: number,
    out: Physics3DQueryResult | Physics3DQueryResultRaw,
    filter?: Physics3DQueryFilter | Readonly<Physics3DQueryFilterRaw>,
  ): void {
    queryPhysics3DPoint(
      this.raw,
      x,
      y,
      z,
      out instanceof Entity ? out.raw : out,
      filter instanceof Entity ? filter.raw : filter,
    );
  }

  queryRay(
    originX: number,
    originY: number,
    originZ: number,
    directionX: number,
    directionY: number,
    directionZ: number,
    out: Physics3DRayResult | Physics3DRayResultRaw,
    maxFraction?: number,
    filter?: Physics3DQueryFilter | Readonly<Physics3DQueryFilterRaw>,
  ): void {
    queryPhysics3DRay(
      this.raw,
      originX,
      originY,
      originZ,
      directionX,
      directionY,
      directionZ,
      out instanceof Entity ? out.raw : out,
      maxFraction,
      filter instanceof Entity ? filter.raw : filter,
    );
  }

  queryRayClosest(
    originX: number,
    originY: number,
    originZ: number,
    directionX: number,
    directionY: number,
    directionZ: number,
    out: Physics3DRayResult | Physics3DRayResultRaw,
    maxFraction?: number,
    filter?: Physics3DQueryFilter | Readonly<Physics3DQueryFilterRaw>,
  ): void {
    queryPhysics3DRayClosest(
      this.raw,
      originX,
      originY,
      originZ,
      directionX,
      directionY,
      directionZ,
      out instanceof Entity ? out.raw : out,
      maxFraction,
      filter instanceof Entity ? filter.raw : filter,
    );
  }

  queryRegion(
    region: Readonly<SpatialAabb3D>,
    out: Physics3DQueryResult | Physics3DQueryResultRaw,
    filter?: Physics3DQueryFilter | Readonly<Physics3DQueryFilterRaw>,
  ): void {
    queryPhysics3DRegion(
      this.raw,
      region,
      out instanceof Entity ? out.raw : out,
      filter instanceof Entity ? filter.raw : filter,
    );
  }

  queryShapeCast(
    shape: Readonly<CollisionBuiltInShape3D>,
    dx: number,
    dy: number,
    dz: number,
    out: Physics3DShapeCastResult | Physics3DShapeCastResultRaw,
    maxFraction?: number,
    filter?: Physics3DQueryFilter | Readonly<Physics3DQueryFilterRaw>,
  ): void {
    queryPhysics3DShapeCast(
      this.raw,
      shape,
      dx,
      dy,
      dz,
      out instanceof Entity ? out.raw : out,
      maxFraction,
      filter instanceof Entity ? filter.raw : filter,
    );
  }

  rebuildJointCollisionSuppressions(): void {
    rebuildPhysics3DJointCollisionSuppressions(this.raw);
  }

  refreshContacts(): void {
    refreshPhysics3DContacts(this.raw);
  }

  registerBuiltInJointSolvers(): void {
    registerBuiltInPhysics3DJointSolvers(this.raw);
  }

  registerJointSolver(kind: Physics3DJointKind, solver: Physics3DJointSolver): void {
    registerPhysics3DJointSolver(this.raw, kind, solver);
  }

  removeBody(body: RigidBody3D | RigidBody3DRaw): boolean {
    return removePhysics3DBody(this.raw, body instanceof Entity ? body.raw : body);
  }

  solveContactPositions(): number {
    return solvePhysics3DContactPositions(this.raw);
  }

  solveContactVelocities(): void {
    solvePhysics3DContactVelocities(this.raw);
  }

  step(dt: number): void {
    stepPhysics3D(this.raw, dt);
  }

  stepInterval(dt: number): void {
    stepPhysics3DInterval(this.raw, dt);
  }

  synchronizeBroadphase(): void {
    synchronizePhysics3DBroadphase(this.raw);
  }

  synchronizeSweptBroadphase(dt: number): void {
    synchronizePhysics3DSweptBroadphase(this.raw, dt);
  }

  updateSleep(dt: number): void {
    updatePhysics3DSleep(this.raw, dt);
  }

  warmStartContacts(): void {
    warmStartPhysics3DContacts(this.raw);
  }
}
