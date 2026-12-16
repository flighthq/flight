import type { MovieClip as MovieClipRaw, MovieClipData, MovieClipSignals } from '@flighthq/movieclip/contract';
import {
  MovieClipKind,
  addMovieClipFrameScript,
  createMovieClip,
  disposeMovieClipSignals,
  enableMovieClipSignals,
  getMovieClipCurrentFrame,
  getMovieClipCurrentLabel,
  getMovieClipFrameScript,
  getMovieClipSignals,
  getMovieClipTotalFrames,
  gotoAndPlayMovieClip,
  gotoAndStopMovieClip,
  isMovieClipPlaying,
  nextFrameMovieClip,
  playMovieClip,
  prevFrameMovieClip,
  removeMovieClipFrameScript,
  setMovieClipSource,
  stopMovieClip,
  updateMovieClip,
} from '@flighthq/movieclip/contract';
import type {
  FrameScript,
  Timeline as TimelineRaw,
  TimelineLabel,
  TimelineSource as TimelineSourceRaw,
} from '@flighthq/timeline/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import { Node2D } from './node2D.ts';
import { Timeline } from './timeline.ts';
import type { TimelineSource } from './timelineSource.ts';

export class MovieClip extends Node2D {
  static {
    registerEntityClass(MovieClipKind, MovieClip);
  }

  declare readonly raw: MovieClipRaw;

  constructor(raw: MovieClipRaw = createMovieClip()) {
    super(raw);
  }

  static override create(): MovieClip {
    return new MovieClip(createMovieClip());
  }

  static override from(raw: MovieClipRaw): MovieClip {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof MovieClip
        ? (new Class(raw) as MovieClip)
        : new MovieClip(raw);
    }
    if (wrapper instanceof MovieClip) return wrapper;
    throw new TypeError('Cannot create MovieClip: the entity already has a different wrapper');
  }

  get currentFrame(): number {
    return getMovieClipCurrentFrame(this.raw);
  }

  get currentLabel(): TimelineLabel | null {
    return getMovieClipCurrentLabel(this.raw);
  }

  override get data(): MovieClipData {
    return this.raw.data;
  }

  override set data(value: MovieClipData) {
    this.raw.data = value;
  }

  get signals(): MovieClipSignals | null {
    return getMovieClipSignals(this.raw);
  }

  get timeline(): Timeline | null {
    const raw = this.raw.data.timeline;
    return raw === null || raw === undefined ? raw : Timeline.from(raw);
  }

  set timeline(value: Timeline | TimelineRaw | null) {
    this.raw.data.timeline = value instanceof Entity ? value.raw : value;
  }

  get totalFrames(): number {
    return getMovieClipTotalFrames(this.raw);
  }

  addFrameScript(frame: number | string, script: FrameScript): void {
    addMovieClipFrameScript(this.raw, frame, script);
  }

  disposeSignals(): void {
    disposeMovieClipSignals(this.raw);
  }

  enableSignals(): MovieClipSignals {
    return enableMovieClipSignals(this.raw);
  }

  getFrameScript(frame: number | string): FrameScript | null {
    return getMovieClipFrameScript(this.raw, frame);
  }

  gotoAndPlay(frame: number | string): void {
    gotoAndPlayMovieClip(this.raw, frame);
  }

  gotoAndStop(frame: number | string): void {
    gotoAndStopMovieClip(this.raw, frame);
  }

  isPlaying(): boolean {
    return isMovieClipPlaying(this.raw);
  }

  nextFrame(): void {
    nextFrameMovieClip(this.raw);
  }

  play(): void {
    playMovieClip(this.raw);
  }

  prevFrame(): void {
    prevFrameMovieClip(this.raw);
  }

  removeFrameScript(frame: number | string): void {
    removeMovieClipFrameScript(this.raw, frame);
  }

  setSource(source: TimelineSource | TimelineSourceRaw): void {
    setMovieClipSource(this.raw, source instanceof Entity ? source.raw : source);
  }

  stop(): void {
    stopMovieClip(this.raw);
  }

  update(deltaTime: number): void {
    updateMovieClip(this.raw, deltaTime);
  }
}
