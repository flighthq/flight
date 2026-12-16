import type { CollisionBuiltInShape2D } from '@flighthq/collision/contract';
import type {
  Physics2DCollisionExplanation,
  Physics2DContact as Physics2DContactRaw,
  Physics2DContactEvents,
  Physics2DContactHooks,
  Physics2DJoint as Physics2DJointRaw,
  Physics2DJointEvents,
  Physics2DJointKind,
  Physics2DJointResolutionExplanation,
  Physics2DJointSolver,
  Physics2DQueryFilter as Physics2DQueryFilterRaw,
  Physics2DQueryResult as Physics2DQueryResultRaw,
  Physics2DRayResult as Physics2DRayResultRaw,
  Physics2DShapeCastResult as Physics2DShapeCastResultRaw,
  Physics2DSolverConfig as Physics2DSolverConfigRaw,
  Physics2DStepExplanation,
  Physics2DWorld as Physics2DWorldRaw,
  RigidBody2D as RigidBody2DRaw,
} from '@flighthq/physics2d/contract';
import {
  addPhysics2DBody,
  assertPhysics2DWorldNotStepping,
  buildPhysics2DSolveIslands,
  createPhysics2DWorld,
  explainPhysics2DCollision,
  explainPhysics2DJoints,
  explainPhysics2DStep,
  findPhysics2DBody,
  getPhysics2DJointSolver,
  hydratePhysics2DWorld,
  isPhysics2DBodyStateValid,
  isPhysics2DContactStateValid,
  isPhysics2DGravityValid,
  isPhysics2DJointStateValid,
  isPhysics2DPairJointSuppressed,
  isPhysics2DPreviousTimestepValid,
  queryPhysics2DPoint,
  queryPhysics2DRay,
  queryPhysics2DRayClosest,
  queryPhysics2DRegion,
  queryPhysics2DShapeCast,
  rebuildPhysics2DJointCollisionSuppressions,
  registerBuiltInPhysics2DJointSolvers,
  registerPhysics2DJointSolver,
  removePhysics2DBody,
  setPhysics2DBodyBullet,
  setPhysics2DBodyFixedRotation,
  setPhysics2DBodySleepEnabled,
  setPhysics2DBodyTransform,
  setPhysics2DBodyType,
  solvePhysics2DContactIndicesOnce,
  solvePhysics2DContacts,
  solvePhysics2DContactsOnce,
  stepPhysics2D,
  synchronizePhysics2DBroadphase,
  synchronizePhysics2DSweptBroadphase,
  updatePhysics2DSleep,
  warmStartPhysics2DContactIndices,
  warmStartPhysics2DContacts,
} from '@flighthq/physics2d/contract';
import type { SpatialAabb2D, SpatialIndexBackend2D } from '@flighthq/spatial/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import type { Physics2DQueryFilter } from './physics2DQueryFilter.ts';
import type { Physics2DQueryResult } from './physics2DQueryResult.ts';
import type { Physics2DRayResult } from './physics2DRayResult.ts';
import type { Physics2DShapeCastResult } from './physics2DShapeCastResult.ts';
import { Physics2DSolverConfig } from './physics2DSolverConfig.ts';
import { RigidBody2D } from './rigidBody2D.ts';

export class Physics2DWorld extends Entity {
  declare readonly raw: Physics2DWorldRaw;

  constructor(raw: Physics2DWorldRaw = createPhysics2DWorld()) {
    super(raw);
  }

  static create(gravityX?: number, gravityY?: number, index?: SpatialIndexBackend2D): Physics2DWorld {
    return new Physics2DWorld(createPhysics2DWorld(gravityX, gravityY, index));
  }

  static override from(raw: Physics2DWorldRaw): Physics2DWorld {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Physics2DWorld(raw);
    if (wrapper instanceof Physics2DWorld) return wrapper;
    throw new TypeError('Cannot create Physics2DWorld: the entity already has a different wrapper');
  }

  get bodies(): RigidBody2DRaw[] {
    return this.raw.bodies;
  }

  set bodies(value: RigidBody2DRaw[]) {
    this.raw.bodies = value;
  }

  get bodyByIndex(): Map<number, RigidBody2DRaw> {
    return this.raw.bodyByIndex;
  }

  set bodyByIndex(value: Map<number, RigidBody2DRaw>) {
    this.raw.bodyByIndex = value;
  }

  get config(): Physics2DSolverConfig {
    const raw = this.raw.config;
    return Physics2DSolverConfig.from(raw);
  }

  set config(value: Physics2DSolverConfig | Physics2DSolverConfigRaw) {
    this.raw.config = value instanceof Entity ? value.raw : value;
  }

  get contactHooks(): Physics2DContactHooks {
    return this.raw.contactHooks;
  }

  set contactHooks(value: Physics2DContactHooks) {
    this.raw.contactHooks = value;
  }

  get contacts(): Physics2DContactRaw[] {
    return this.raw.contacts;
  }

  set contacts(value: Physics2DContactRaw[]) {
    this.raw.contacts = value;
  }

  get events(): Physics2DContactEvents {
    return this.raw.events;
  }

  set events(value: Physics2DContactEvents) {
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

  get index(): SpatialIndexBackend2D {
    return this.raw.index;
  }

  set index(value: SpatialIndexBackend2D) {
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

  get jointEvents(): Physics2DJointEvents {
    return this.raw.jointEvents;
  }

  set jointEvents(value: Physics2DJointEvents) {
    this.raw.jointEvents = value;
  }

  get joints(): Physics2DJointRaw[] {
    return this.raw.joints;
  }

  set joints(value: Physics2DJointRaw[]) {
    this.raw.joints = value;
  }

  get jointSolvers(): Map<Physics2DJointKind, Physics2DJointSolver> {
    return this.raw.jointSolvers;
  }

  set jointSolvers(value: Map<Physics2DJointKind, Physics2DJointSolver>) {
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

  get version(): number {
    return this.raw.version;
  }

  set version(value: number) {
    this.raw.version = value;
  }

  addBody(body: RigidBody2D | RigidBody2DRaw): void {
    addPhysics2DBody(this.raw, body instanceof Entity ? body.raw : body);
  }

  assertNotStepping(): void {
    assertPhysics2DWorldNotStepping(this.raw);
  }

  /** Rebuilds deterministic contiguous lists for the awake solve islands.
   *
   *  The sleep reduction already owns the union-find graph, so solving consumes that same graph rather
   *  than discovering connectivity a second way. Roots are admitted in body order, and bodies,
   *  contacts, and joints retain their canonical world-list order inside each root. Disconnected islands
   *  therefore cannot perturb one another's iteration order, and sleeping constraints cost no solver
   *  scans. Every array and map is world-owned high-water workspace and is cleared/refilled in place. */
  buildSolveIslands(): void {
    buildPhysics2DSolveIslands(this.raw);
  }

  explainCollision(): Physics2DCollisionExplanation {
    return explainPhysics2DCollision(this.raw);
  }

  explainJoints(): Physics2DJointResolutionExplanation {
    return explainPhysics2DJoints(this.raw);
  }

  explainStep(dt: number): Physics2DStepExplanation {
    return explainPhysics2DStep(this.raw, dt);
  }

  findBody(index: number): RigidBody2D | null {
    const raw = findPhysics2DBody(this.raw, index);
    return raw === null || raw === undefined ? raw : RigidBody2D.from(raw);
  }

  getJointSolver(kind: Physics2DJointKind): Physics2DJointSolver | null {
    return getPhysics2DJointSolver(this.raw, kind);
  }

  hydrate(): boolean {
    return hydratePhysics2DWorld(this.raw);
  }

  isBodyStateValid(): boolean {
    return isPhysics2DBodyStateValid(this.raw);
  }

  isContactStateValid(): boolean {
    return isPhysics2DContactStateValid(this.raw);
  }

  isGravityValid(): boolean {
    return isPhysics2DGravityValid(this.raw);
  }

  isJointStateValid(): boolean {
    return isPhysics2DJointStateValid(this.raw);
  }

  isPairJointSuppressed(bodyA: number, bodyB: number): boolean {
    return isPhysics2DPairJointSuppressed(this.raw, bodyA, bodyB);
  }

  isPreviousTimestepValid(): boolean {
    return isPhysics2DPreviousTimestepValid(this.raw);
  }

  queryPoint(
    x: number,
    y: number,
    out: Physics2DQueryResult | Physics2DQueryResultRaw,
    filter?: Physics2DQueryFilter | Readonly<Physics2DQueryFilterRaw>,
  ): void {
    queryPhysics2DPoint(
      this.raw,
      x,
      y,
      out instanceof Entity ? out.raw : out,
      filter instanceof Entity ? filter.raw : filter,
    );
  }

  queryRay(
    originX: number,
    originY: number,
    directionX: number,
    directionY: number,
    out: Physics2DRayResult | Physics2DRayResultRaw,
    maxFraction?: number,
    filter?: Physics2DQueryFilter | Readonly<Physics2DQueryFilterRaw>,
  ): void {
    queryPhysics2DRay(
      this.raw,
      originX,
      originY,
      directionX,
      directionY,
      out instanceof Entity ? out.raw : out,
      maxFraction,
      filter instanceof Entity ? filter.raw : filter,
    );
  }

  queryRayClosest(
    originX: number,
    originY: number,
    directionX: number,
    directionY: number,
    out: Physics2DRayResult | Physics2DRayResultRaw,
    maxFraction?: number,
    filter?: Physics2DQueryFilter | Readonly<Physics2DQueryFilterRaw>,
  ): void {
    queryPhysics2DRayClosest(
      this.raw,
      originX,
      originY,
      directionX,
      directionY,
      out instanceof Entity ? out.raw : out,
      maxFraction,
      filter instanceof Entity ? filter.raw : filter,
    );
  }

  queryRegion(
    region: Readonly<SpatialAabb2D>,
    out: Physics2DQueryResult | Physics2DQueryResultRaw,
    filter?: Physics2DQueryFilter | Readonly<Physics2DQueryFilterRaw>,
  ): void {
    queryPhysics2DRegion(
      this.raw,
      region,
      out instanceof Entity ? out.raw : out,
      filter instanceof Entity ? filter.raw : filter,
    );
  }

  queryShapeCast(
    shape: Readonly<CollisionBuiltInShape2D>,
    dx: number,
    dy: number,
    out: Physics2DShapeCastResult | Physics2DShapeCastResultRaw,
    maxFraction?: number,
    filter?: Physics2DQueryFilter | Readonly<Physics2DQueryFilterRaw>,
  ): void {
    queryPhysics2DShapeCast(
      this.raw,
      shape,
      dx,
      dy,
      out instanceof Entity ? out.raw : out,
      maxFraction,
      filter instanceof Entity ? filter.raw : filter,
    );
  }

  rebuildJointCollisionSuppressions(): void {
    rebuildPhysics2DJointCollisionSuppressions(this.raw);
  }

  registerBuiltInJointSolvers(): void {
    registerBuiltInPhysics2DJointSolvers(this.raw);
  }

  registerJointSolver(kind: Physics2DJointKind, solver: Physics2DJointSolver): void {
    registerPhysics2DJointSolver(this.raw, kind, solver);
  }

  removeBody(body: RigidBody2D | Readonly<RigidBody2DRaw>): boolean {
    return removePhysics2DBody(this.raw, body instanceof Entity ? body.raw : body);
  }

  setBodyBullet(body: RigidBody2D | RigidBody2DRaw, bullet: boolean): boolean {
    return setPhysics2DBodyBullet(this.raw, body instanceof Entity ? body.raw : body, bullet);
  }

  setBodyFixedRotation(body: RigidBody2D | RigidBody2DRaw, fixedRotation: boolean): boolean {
    return setPhysics2DBodyFixedRotation(this.raw, body instanceof Entity ? body.raw : body, fixedRotation);
  }

  setBodySleepEnabled(body: RigidBody2D | RigidBody2DRaw, sleepEnabled: boolean): boolean {
    return setPhysics2DBodySleepEnabled(this.raw, body instanceof Entity ? body.raw : body, sleepEnabled);
  }

  setBodyTransform(body: RigidBody2D | RigidBody2DRaw, x: number, y: number, angle: number): boolean {
    return setPhysics2DBodyTransform(this.raw, body instanceof Entity ? body.raw : body, x, y, angle);
  }

  setBodyType(body: RigidBody2D | RigidBody2DRaw, type: RigidBody2DRaw['type']): boolean {
    return setPhysics2DBodyType(this.raw, body instanceof Entity ? body.raw : body, type);
  }

  solveContactIndicesOnce(indices: number[], start: number, count: number): void {
    solvePhysics2DContactIndicesOnce(this.raw, indices, start, count);
  }

  solveContacts(): void {
    solvePhysics2DContacts(this.raw);
  }

  solveContactsOnce(): void {
    solvePhysics2DContactsOnce(this.raw);
  }

  step(dt: number): void {
    stepPhysics2D(this.raw, dt);
  }

  synchronizeBroadphase(): void {
    synchronizePhysics2DBroadphase(this.raw);
  }

  synchronizeSweptBroadphase(dt: number): void {
    synchronizePhysics2DSweptBroadphase(this.raw, dt);
  }

  /** Advances every body's sleep state for one step, and returns whether any body is awake.
   *
   *  Sleep is decided per ISLAND, not per body. Two dynamic bodies are in the same island when a contact
   *  or a joint connects them, transitively — so a stack, a chain of links, and a pile all settle or wake
   *  as one unit. Deciding per body instead produces the visible failure this exists to prevent: a crate
   *  that has stopped moving falls asleep while the crate it rests on is still sliding out from under it,
   *  and the sleeper hangs in the air until something happens to wake it.
   *
   *  Static bodies are excluded entirely. They never move, so they are neither awake nor asleep, and
   *  crucially they do NOT join islands: every dynamic body resting on the same ground would otherwise be
   *  transitively connected into one world-sized island that can only sleep when the last object in the
   *  level stops moving.
   *
   *  An island sleeps only once EVERY member has been continuously below both thresholds for
   *  `timeToSleep`. Any member exceeding a threshold resets its own timer, and because the island's timer
   *  is the minimum across its members, one moving body keeps the whole island awake. */
  updateSleep(dt: number): void {
    updatePhysics2DSleep(this.raw, dt);
  }

  warmStartContactIndices(indices: number[], start: number, count: number): void {
    warmStartPhysics2DContactIndices(this.raw, indices, start, count);
  }

  warmStartContacts(): void {
    warmStartPhysics2DContacts(this.raw);
  }
}
