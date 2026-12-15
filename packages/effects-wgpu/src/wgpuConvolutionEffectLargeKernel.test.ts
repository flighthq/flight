import {
  applyConvolutionEffectLargeKernelToWgpu,
  MAX_CONVOLUTION_EFFECT_WGPU_LARGE_KERNEL_SIZE,
  registerWgpuConvolutionEffectLargeKernel,
  wgpuConvolutionEffectLargeKernelRunner,
} from './wgpuConvolutionEffectLargeKernel.ts';

const target = { height: 4, width: 4 } as never;

describe('applyConvolutionEffectLargeKernelToWgpu', () => {
  it('accepts kernels up to 15×15 and refuses larger ones before touching the device', () => {
    expect(MAX_CONVOLUTION_EFFECT_WGPU_LARGE_KERNEL_SIZE).toBe(225);
    expect(() =>
      applyConvolutionEffectLargeKernelToWgpu({} as never, target, target, {
        matrix: new Array(256).fill(0),
        matrixX: 16,
        matrixY: 16,
      } as never),
    ).toThrow('15×15');
  });
});

describe('registerWgpuConvolutionEffectLargeKernel', () => {
  it('is a separately importable registration primitive', () => {
    expect(registerWgpuConvolutionEffectLargeKernel).toBeTypeOf('function');
  });
});

describe('wgpuConvolutionEffectLargeKernelRunner', () => {
  it('is a function', () => {
    expect(typeof wgpuConvolutionEffectLargeKernelRunner).toBe('function');
  });
});
