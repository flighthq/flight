import type {
  AmbientLight as AmbientLightRaw,
  DirectionalLight as DirectionalLightRaw,
  HemisphereLight as HemisphereLightRaw,
  PointLight as PointLightRaw,
  Scene3DLights as Scene3DLightsRaw,
  Scene3DLightsLike,
  SpotLight as SpotLightRaw,
} from '@flighthq/lighting/contract';
import { createScene3DLights } from '@flighthq/lighting/contract';

import { AmbientLight } from './ambientLight.ts';
import { DirectionalLight } from './directionalLight.ts';
import { Entity, getEntityWrapperAs } from './entity.ts';

export class Scene3DLights extends Entity {
  declare readonly raw: Scene3DLightsRaw;

  constructor(raw: Scene3DLightsRaw = createScene3DLights()) {
    super(raw);
  }

  static create(options?: Readonly<Partial<Scene3DLightsLike>>): Scene3DLights {
    return new Scene3DLights(createScene3DLights(options));
  }

  static override from(raw: Scene3DLightsRaw): Scene3DLights {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Scene3DLights(raw);
    if (wrapper instanceof Scene3DLights) return wrapper;
    throw new TypeError('Cannot create Scene3DLights: the entity already has a different wrapper');
  }

  get ambient(): AmbientLight | null {
    const raw = this.raw.ambient;
    return raw === null || raw === undefined ? raw : AmbientLight.from(raw);
  }

  set ambient(value: AmbientLight | AmbientLightRaw | null) {
    this.raw.ambient = value instanceof Entity ? value.raw : value;
  }

  get directional(): DirectionalLight | null {
    const raw = this.raw.directional;
    return raw === null || raw === undefined ? raw : DirectionalLight.from(raw);
  }

  set directional(value: DirectionalLight | DirectionalLightRaw | null) {
    this.raw.directional = value instanceof Entity ? value.raw : value;
  }

  get hemisphere(): readonly Readonly<HemisphereLightRaw>[] | undefined {
    return this.raw.hemisphere;
  }

  set hemisphere(value: readonly Readonly<HemisphereLightRaw>[] | undefined) {
    this.raw.hemisphere = value;
  }

  get point(): readonly Readonly<PointLightRaw>[] | undefined {
    return this.raw.point;
  }

  set point(value: readonly Readonly<PointLightRaw>[] | undefined) {
    this.raw.point = value;
  }

  get spot(): readonly Readonly<SpotLightRaw>[] | undefined {
    return this.raw.spot;
  }

  set spot(value: readonly Readonly<SpotLightRaw>[] | undefined) {
    this.raw.spot = value;
  }
}
