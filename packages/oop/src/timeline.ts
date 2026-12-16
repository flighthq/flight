import type { Node2D as Node2DRaw } from '@flighthq/scene2d/contract';
import type {
  FrameScript,
  Timeline as TimelineRaw,
  TimelineCueRegistry,
  TimelineLabel,
  TimelinePlayMode,
  TimelineSignals,
  TimelineSource as TimelineSourceRaw,
} from '@flighthq/timeline/contract';
import {
  addTimelineFrameScript,
  clearTimelineFrameScripts,
  createTimeline,
  disposeTimelineSignals,
  enableTimelineSignals,
  findTimelineLabel,
  getTimelineCurrentLabel,
  getTimelineFrameScript,
  getTimelineFrameScriptFrames,
  getTimelineLabels,
  gotoAndPlayTimeline,
  gotoAndStopTimeline,
  nextFrameTimeline,
  playTimeline,
  prevFrameTimeline,
  removeTimelineFrameScript,
  stopTimeline,
  updateTimeline,
} from '@flighthq/timeline/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { Node2D } from './node2D.ts';
import { TimelineSource } from './timelineSource.ts';

export class Timeline extends Entity {
  declare readonly raw: TimelineRaw;

  constructor(raw: TimelineRaw = createTimeline()) {
    super(raw);
  }

  static create(obj?: Partial<TimelineRaw>): Timeline {
    return new Timeline(createTimeline(obj));
  }

  static override from(raw: TimelineRaw): Timeline {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Timeline(raw);
    if (wrapper instanceof Timeline) return wrapper;
    throw new TypeError('Cannot create Timeline: the entity already has a different wrapper');
  }

  get cueRegistry(): TimelineCueRegistry | null {
    return this.raw.cueRegistry;
  }

  set cueRegistry(value: TimelineCueRegistry | null) {
    this.raw.cueRegistry = value;
  }

  get currentFrame(): number {
    return this.raw.currentFrame;
  }

  set currentFrame(value: number) {
    this.raw.currentFrame = value;
  }

  get currentLabel(): TimelineLabel | null {
    return getTimelineCurrentLabel(this.raw);
  }

  get frameScriptFrames(): readonly number[] {
    return getTimelineFrameScriptFrames(this.raw);
  }

  get frameScripts(): Map<number, FrameScript> | null {
    return this.raw.frameScripts;
  }

  set frameScripts(value: Map<number, FrameScript> | null) {
    this.raw.frameScripts = value;
  }

  get isPlaying(): boolean {
    return this.raw.isPlaying;
  }

  set isPlaying(value: boolean) {
    this.raw.isPlaying = value;
  }

  get labels(): readonly TimelineLabel[] {
    return getTimelineLabels(this.raw);
  }

  get lastFrameUpdate(): number {
    return this.raw.lastFrameUpdate;
  }

  set lastFrameUpdate(value: number) {
    this.raw.lastFrameUpdate = value;
  }

  get playMode(): TimelinePlayMode {
    return this.raw.playMode;
  }

  set playMode(value: TimelinePlayMode) {
    this.raw.playMode = value;
  }

  get signals(): TimelineSignals | null {
    return this.raw.signals;
  }

  set signals(value: TimelineSignals | null) {
    this.raw.signals = value;
  }

  get source(): TimelineSource | null {
    const raw = this.raw.source;
    return raw === null || raw === undefined ? raw : TimelineSource.from(raw);
  }

  set source(value: TimelineSource | TimelineSourceRaw | null) {
    this.raw.source = value instanceof Entity ? value.raw : value;
  }

  get target(): Node2D | null {
    const raw = this.raw.target;
    return raw === null || raw === undefined ? raw : Node2D.from(raw);
  }

  set target(value: Node2D | Node2DRaw | null) {
    this.raw.target = value instanceof Entity ? value.raw : value;
  }

  get timeElapsed(): number {
    return this.raw.timeElapsed;
  }

  set timeElapsed(value: number) {
    this.raw.timeElapsed = value;
  }

  addFrameScript(frame: number | string, script: FrameScript): void {
    addTimelineFrameScript(this.raw, frame, script);
  }

  clearFrameScripts(): void {
    clearTimelineFrameScripts(this.raw);
  }

  disposeSignals(): void {
    disposeTimelineSignals(this.raw);
  }

  enableSignals(): TimelineSignals {
    return enableTimelineSignals(this.raw);
  }

  findLabel(name: string): TimelineLabel | null {
    return findTimelineLabel(this.raw, name);
  }

  getFrameScript(frame: number | string): FrameScript | null {
    return getTimelineFrameScript(this.raw, frame);
  }

  gotoAndPlay(frame: number | string): void {
    gotoAndPlayTimeline(this.raw, frame);
  }

  gotoAndStop(frame: number | string): void {
    gotoAndStopTimeline(this.raw, frame);
  }

  nextFrame(): void {
    nextFrameTimeline(this.raw);
  }

  play(): void {
    playTimeline(this.raw);
  }

  prevFrame(): void {
    prevFrameTimeline(this.raw);
  }

  removeFrameScript(frame: number | string): void {
    removeTimelineFrameScript(this.raw, frame);
  }

  stop(): void {
    stopTimeline(this.raw);
  }

  update(deltaTime: number): boolean {
    return updateTimeline(this.raw, deltaTime);
  }
}
