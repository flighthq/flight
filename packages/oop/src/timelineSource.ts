import type { Node2D as Node2DRaw } from '@flighthq/scene2d/contract';
import type { TimelineCue, TimelineLabel, TimelineSource as TimelineSourceRaw } from '@flighthq/timeline/contract';
import { createTimelineSource } from '@flighthq/timeline/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class TimelineSource extends Entity {
  declare readonly raw: TimelineSourceRaw;

  constructor(raw: TimelineSourceRaw) {
    super(raw);
  }

  static create(obj: {
    totalFrames?: number;
    frameRate?: number | null;
    labels?: readonly TimelineLabel[];
    cues?: readonly TimelineCue[];
    constructFrame?: (target: Node2DRaw, frame: number) => void;
  }): TimelineSource {
    return new TimelineSource(createTimelineSource(obj));
  }

  static override from(raw: TimelineSourceRaw): TimelineSource {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new TimelineSource(raw);
    if (wrapper instanceof TimelineSource) return wrapper;
    throw new TypeError('Cannot create TimelineSource: the entity already has a different wrapper');
  }

  get constructFrame(): TimelineSourceRaw['constructFrame'] {
    return this.raw.constructFrame;
  }

  get cues(): readonly TimelineCue[] {
    return this.raw.cues;
  }

  get frameRate(): number | null {
    return this.raw.frameRate;
  }

  get labels(): readonly TimelineLabel[] {
    return this.raw.labels;
  }

  get totalFrames(): number {
    return this.raw.totalFrames;
  }
}
