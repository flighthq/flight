import type { RandomSource as RandomSourceRaw } from '@flighthq/math/contract';
import {
  createRandomSource,
  createRandomSourceFromHash,
  randomBool,
  randomExponential,
  randomGaussian,
  randomGaussianPair,
  randomInt,
  randomPoisson,
  randomRange,
  randomSign,
  randomWeighted,
} from '@flighthq/math/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class RandomSource extends Entity {
  declare readonly raw: RandomSourceRaw;

  constructor(raw: RandomSourceRaw) {
    super(raw);
  }

  /**
   * Create a fast, deterministic pseudo-random generator seeded by an integer.
   *
   * Uses the mulberry32 algorithm: a single 32-bit state, good statistical
   * quality for gameplay/VFX use, and identical output across platforms for a
   * given seed.
   */
  static create(seed: number): RandomSource {
    return new RandomSource(createRandomSource(seed));
  }

  /**
   * Create a `RandomSource` seeded from a deterministic hash of `x` and `y`.
   *
   * Connects the stateless hash layer to the seeded-PRNG layer — each grid
   * cell gets an independent reproducible random stream.
   */
  static createFromHash(x: number, y: number): RandomSource {
    return RandomSource.from(createRandomSourceFromHash(x, y));
  }

  static override from(raw: RandomSourceRaw): RandomSource {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new RandomSource(raw);
    if (wrapper instanceof RandomSource) return wrapper;
    throw new TypeError('Cannot create RandomSource: the entity already has a different wrapper');
  }

  /**
   * Return a random boolean with the given `probability` of being `true`.
   *
   * Values outside `[0, 1]` behave like the nearest endpoint; `0.5` is a fair coin flip.
   */
  bool(probability?: number): boolean {
    return randomBool(this.raw, probability);
  }

  /**
   * Return an exponentially-distributed random number with the given `rate`
   * (lambda > 0, mean = 1/lambda).
   *
   * Uses the inverse CDF method: `-ln(U) / rate` where U is uniform on (0, 1].
   * The result is always non-negative. Throws if `rate` is not finite or not
   * positive.
   */
  exponential(rate?: number): number {
    return randomExponential(this.raw, rate);
  }

  /**
   * Return a normally-distributed random number with the given `mean` and
   * `standardDeviation`, using the Box-Muller transform.
   *
   * Each call consumes two values from `random` and discards one.
   */
  gaussian(mean?: number, standardDeviation?: number): number {
    return randomGaussian(this.raw, mean, standardDeviation);
  }

  /**
   * Return two independent normally-distributed random numbers as `(z0, z1)`
   * sharing the same Box-Muller pair.
   *
   * Prefer this over calling `randomGaussian` twice when both samples are
   * needed — it consumes exactly 2 values from `random` instead of 4.
   */
  gaussianPair(mean?: number, standardDeviation?: number): readonly [number, number] {
    return randomGaussianPair(this.raw, mean, standardDeviation);
  }

  /**
   * Return a random integer in the inclusive range `[min, max]`.
   *
   * Throws if `min` is greater than `max`.
   */
  int(min: number, max: number): number {
    return randomInt(this.raw, min, max);
  }

  /**
   * Return a Poisson-distributed random integer with mean `lambda` (lambda > 0).
   *
   * Uses Knuth's multiplicative algorithm. Accurate and simple for small
   * lambda (lambda <= ~30). Throws if `lambda` is not finite or not positive.
   */
  poisson(lambda?: number): number {
    return randomPoisson(this.raw, lambda);
  }

  /**
   * Return a random float in the half-open range `[min, max)`.
   */
  range(min: number, max: number): number {
    return randomRange(this.raw, min, max);
  }

  /**
   * Return a random sign: either `1` or `-1` with equal probability.
   */
  sign(): number {
    return randomSign(this.raw);
  }

  /**
   * Return a random index from a weight array, selected proportionally to
   * each weight. Weights do not need to sum to 1.
   *
   * Returns `-1` for an empty or all-zero weight array.
   */
  weighted(weights: Readonly<number[]>): number {
    return randomWeighted(this.raw, weights);
  }
}
