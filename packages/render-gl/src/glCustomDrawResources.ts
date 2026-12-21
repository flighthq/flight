import { allocateEntity } from '@flighthq/entity/contract';
import { resolveRenderTargetDescriptor } from '@flighthq/render/contract';
import type { RenderTargetDepth, RenderTargetFormat } from '@flighthq/render/contract';
import type { TextureContainerFormat } from '@flighthq/texture-formats/contract';

// Caller-owned GL objects and the draw commands that use them inside a custom draw: buffers, GLSL
// programs, samplers, textures and their views, and render pipelines. Every command is validated on
// the CPU before it reaches GL, so a refused command changes no GL state, and the custom draw restores
// everything its commands touched when it ends. Objects share their GL names: destroying a program a
// pipeline still holds, or a texture a view still holds, defers the GL deletion until the last holder
// is destroyed.
import type {
  GlCustomAddressMode,
  GlCustomBlendComponent,
  GlCustomBlendFactor,
  GlCustomBlendOperation,
  GlCustomBuffer,
  GlCustomCompareFunction,
  GlCustomCullMode,
  GlCustomDrawBindings,
  GlCustomDrawRange,
  GlCustomDrawRecorder,
  GlCustomFilterMode,
  GlCustomFrontFace,
  GlCustomIndexFormat,
  GlCustomIndexedDrawRange,
  GlCustomPrimitiveTopology,
  GlCustomRenderPipeline,
  GlCustomRenderPipelineDescriptor,
  GlCustomSampler,
  GlCustomSamplerDescriptor,
  GlCustomShaderProgram,
  GlCustomStencilFace,
  GlCustomStencilFaceState,
  GlCustomStencilOperation,
  GlCustomTexture,
  GlCustomTextureCompression,
  GlCustomTextureDescriptor,
  GlCustomTextureDimension,
  GlCustomTextureExplanation,
  GlCustomTextureFormat,
  GlCustomTextureStatus,
  GlCustomTextureView,
  GlCustomVertexFormat,
  GlCustomVertexStepMode,
  GlRenderPass,
  GlRenderState,
  GlTextureRenderTarget,
} from './contract.render-gl-types.ts';
import { getGlCompressedTextureFormat } from './glCompressedTexture.ts';
import { getGlCustomDrawBindings } from './glCustomDrawBindings.ts';
import { GlCustomBufferUsage, GlCustomColorWrite } from './glCustomDrawResourcesTypes.ts';
import { createGlProgram } from './glProgram.ts';
import type { GlCustomDraw } from './glRenderPass.ts';
import { getGlCustomDrawRenderState } from './glRenderPass.ts';
import { getGlRenderStateRuntime } from './glRenderState.ts';
import { initializeGlTextureRenderTarget } from './glRenderTarget.ts';
import type { GlContext } from './types.ts';

// Binds the sampler uniform `name` of a pipeline descriptor's program to texture `unit`. An empty name,
// or a name or unit already appended, returns false. The program is checked for the name when the
// pipeline is created.
export function appendGlCustomRenderPipelineTextureUnit(
  descriptor: GlCustomRenderPipelineDescriptor,
  name: string,
  unit: number,
): boolean {
  if (name.length === 0 || !isUnsigned(unit)) return false;
  if (descriptor.textureUnits.some(([known, knownUnit]) => known === name || knownUnit === unit)) return false;
  descriptor.textureUnits.push([name, unit]);
  return true;
}

// Binds the uniform block `name` of a pipeline descriptor's program to uniform buffer `binding`. An
// empty name or a name already appended returns false. The program is checked for the block when the
// pipeline is created.
export function appendGlCustomRenderPipelineUniformBlock(
  descriptor: GlCustomRenderPipelineDescriptor,
  name: string,
  binding: number,
): boolean {
  if (name.length === 0 || !isUnsigned(binding)) return false;
  if (descriptor.uniformBlocks.some(([known]) => known === name)) return false;
  descriptor.uniformBlocks.push([name, binding]);
  return true;
}

// Appends an attribute at `offset` bytes and `shaderLocation` to the last vertex buffer layout of a
// pipeline descriptor. No vertex buffer layout yet, or an attribute past the stride of a strided
// buffer, returns false.
export function appendGlCustomRenderPipelineVertexAttribute(
  descriptor: GlCustomRenderPipelineDescriptor,
  format: GlCustomVertexFormat,
  offset: number,
  shaderLocation: number,
): boolean {
  const layout = descriptor.vertexBuffers.at(-1);
  if (layout === undefined || !isUnsigned(offset) || !isUnsigned(shaderLocation)) return false;
  if (layout.stride !== 0 && offset + getVertexFormatSize(format) > layout.stride) return false;
  layout.attributes.push({ format, offset, shaderLocation });
  return true;
}

// Appends a vertex buffer layout at the next slot of a pipeline descriptor. Attributes appended after
// it belong to it.
export function appendGlCustomRenderPipelineVertexBuffer(
  descriptor: GlCustomRenderPipelineDescriptor,
  stride: number,
  stepMode: GlCustomVertexStepMode,
): boolean {
  if (!isUnsigned(stride)) return false;
  descriptor.vertexBuffers.push({ attributes: [], stepMode, stride });
  return true;
}

// Copies a `width` x `height` x `depthOrLayers` region from `source` at (`sourceX`, `sourceY`, `sourceZ`)
// of `sourceMip` to `destination` at (`destinationX`, `destinationY`, `destinationZ`) of `destinationMip`.
// Both textures are single-sampled colour textures of the same uncompressed format and both regions lie
// inside their levels; `z` is the layer, cube face or depth slice. GL has no general copy of compressed
// blocks, so a compressed texture is refused, as are a depth or stencil texture and an empty region. The
// framebuffer bindings and scissor test it changes are restored, so it may run between draws or inside
// a pass.
export function copyGlCustomTextureToTexture(
  state: GlRenderState,
  source: GlCustomTexture,
  sourceMip: number,
  sourceX: number,
  sourceY: number,
  sourceZ: number,
  destination: GlCustomTexture,
  destinationMip: number,
  destinationX: number,
  destinationY: number,
  destinationZ: number,
  width: number,
  height: number,
  depthOrLayers: number,
): boolean {
  const gl = state.gl;
  const sourceNative = source.native;
  const destinationNative = destination.native;
  if (source.gl !== gl || destination.gl !== gl || sourceNative === null || destinationNative === null) return false;
  if (source.descriptor.format !== destination.descriptor.format) return false;
  if (getTextureFormatValues(gl, source.descriptor.format) === null) return false;
  const extent = [width, height, depthOrLayers] as const;
  if (!isGlCustomTextureRegionInside(source, sourceMip, [sourceX, sourceY, sourceZ], extent)) return false;
  if (!isGlCustomTextureRegionInside(destination, destinationMip, [destinationX, destinationY, destinationZ], extent)) {
    return false;
  }
  const read = gl.createFramebuffer();
  const draw = gl.createFramebuffer();
  if (read === null || draw === null) return false;
  const previousRead = gl.getParameter(gl.READ_FRAMEBUFFER_BINDING) as WebGLFramebuffer | null;
  const previousDraw = gl.getParameter(gl.DRAW_FRAMEBUFFER_BINDING) as WebGLFramebuffer | null;
  const scissor = gl.isEnabled(gl.SCISSOR_TEST);
  gl.disable(gl.SCISSOR_TEST);
  gl.bindFramebuffer(gl.READ_FRAMEBUFFER, read);
  gl.bindFramebuffer(gl.DRAW_FRAMEBUFFER, draw);
  for (let layer = 0; layer < depthOrLayers; layer++) {
    attachGlCustomTextureLayer(gl, gl.READ_FRAMEBUFFER, sourceNative, source.descriptor, sourceMip, sourceZ + layer);
    attachGlCustomTextureLayer(
      gl,
      gl.DRAW_FRAMEBUFFER,
      destinationNative,
      destination.descriptor,
      destinationMip,
      destinationZ + layer,
    );
    gl.blitFramebuffer(
      sourceX,
      sourceY,
      sourceX + width,
      sourceY + height,
      destinationX,
      destinationY,
      destinationX + width,
      destinationY + height,
      gl.COLOR_BUFFER_BIT,
      gl.NEAREST,
    );
  }
  gl.bindFramebuffer(gl.READ_FRAMEBUFFER, previousRead);
  gl.bindFramebuffer(gl.DRAW_FRAMEBUFFER, previousDraw);
  if (scissor) gl.enable(gl.SCISSOR_TEST);
  gl.deleteFramebuffer(read);
  gl.deleteFramebuffer(draw);
  return true;
}

// Creates a 2D texture for one attachment of a caller-owned render target: a renderable colour format, or
// a depth or stencil format, with one mip level and a sample count of 1 or 4. A single-sampled colour or
// depth texture can also be viewed and sampled; a multisampled one, or stencil8, is stored as a
// renderbuffer that only a render target uses. A block-compressed format, another sample count, an empty
// or oversized extent, or a sample count the context cannot store returns null.
export function createGlAttachmentTexture(
  state: GlRenderState,
  width: number,
  height: number,
  format: GlCustomTextureFormat,
  sampleCount: number,
): GlCustomTexture | null {
  const gl = state.gl;
  const internalFormat = getAttachmentInternalFormat(gl, format);
  if (internalFormat === -1) return null;
  const maxSize = gl.getParameter(gl.MAX_TEXTURE_SIZE) as number;
  const maxSamples = Math.max(1, gl.getParameter(gl.MAX_SAMPLES) as number);
  if (!isUnsigned(width) || !isUnsigned(height) || width === 0 || height === 0) return null;
  if (width > maxSize || height > maxSize) return null;
  if ((sampleCount !== 1 && sampleCount !== 4) || sampleCount > maxSamples) return null;
  const descriptor = createGlCustomTextureDescriptor('2d', format, width, height, 1, 1);
  let texture: GlCustomTexture;
  if (sampleCount > 1 || format === 'stencil8') {
    const renderbuffer = gl.createRenderbuffer();
    if (renderbuffer === null) return null;
    const previous = gl.getParameter(gl.RENDERBUFFER_BINDING) as WebGLRenderbuffer | null;
    gl.bindRenderbuffer(gl.RENDERBUFFER, renderbuffer);
    gl.renderbufferStorageMultisample(
      gl.RENDERBUFFER,
      sampleCount > 1 ? sampleCount : 0,
      internalFormat,
      width,
      height,
    );
    gl.bindRenderbuffer(gl.RENDERBUFFER, previous);
    texture = { descriptor, gl, native: null, renderbuffer, sampleCount };
  } else {
    const native = gl.createTexture();
    if (native === null) return null;
    const previous = gl.getParameter(gl.TEXTURE_BINDING_2D) as WebGLTexture | null;
    gl.bindTexture(gl.TEXTURE_2D, native);
    gl.texStorage2D(gl.TEXTURE_2D, 1, internalFormat, width, height);
    gl.bindTexture(gl.TEXTURE_2D, previous);
    texture = { descriptor, gl, native, renderbuffer: null, sampleCount };
  }
  _holds.set(texture, 1);
  return texture;
}

// Creates a zero-initialized buffer of `size` bytes. `usage` is a non-empty set of GlCustomBufferUsage
// bits; `size` is a positive multiple of 4. WebGL 2 fixes a buffer as an index buffer or not when it is
// first bound, so an index buffer takes no other usage.
export function createGlCustomBuffer(state: GlRenderState, size: number, usage: number): GlCustomBuffer | null {
  const known = GlCustomBufferUsage.VERTEX | GlCustomBufferUsage.INDEX | GlCustomBufferUsage.UNIFORM;
  if (!isUnsigned(usage) || usage === 0 || (usage & ~known) !== 0) return null;
  const index = (usage & GlCustomBufferUsage.INDEX) !== 0;
  if (index && usage !== GlCustomBufferUsage.INDEX) return null;
  if (!isUnsigned(size) || size === 0 || size % 4 !== 0 || size > MAX_I32) return null;
  const gl = state.gl;
  const native = gl.createBuffer();
  if (native === null) return null;
  withGlCustomBufferBound(gl, native, index, (target) => gl.bufferData(target, size, gl.DYNAMIC_DRAW));
  const shadow = index ? new Uint8Array(size) : null;
  const buffer: GlCustomBuffer = { gl, native, shadow, size, usage };
  _holds.set(buffer, 1);
  return buffer;
}

// Creates an empty recorder for the pass `draw` is open on. Later commands are recorded detached from any
// draw, each checked as it is recorded exactly as its immediate command checks it, against the limits of
// `draw`'s context and the extent and stencil of its target; encodeGlCustomDrawRecorder replays them into
// a later custom draw on the same pass. A recorder created from a draw that has ended never replays.
export function createGlCustomDrawRecorder(draw: GlCustomDraw): GlCustomDrawRecorder {
  const gl = draw.gl;
  const state = getGlCustomDrawRenderState(draw);
  const runtime = state === null ? null : getGlRenderStateRuntime(state);
  const recorder: GlCustomDrawRecorder = { gl };
  _recorders.set(recorder, {
    bindings: createGlCustomDrawRecorderBindings(),
    callerStencil: isGlCustomDrawCallerStencil(draw),
    commands: [],
    maxTextureUnits: gl.getParameter(gl.MAX_COMBINED_TEXTURE_IMAGE_UNITS) as number,
    maxUniformBindings: gl.getParameter(gl.MAX_UNIFORM_BUFFER_BINDINGS) as number,
    maxVertexAttributes: gl.getParameter(gl.MAX_VERTEX_ATTRIBS) as number,
    pass: runtime?.currentPass ?? null,
    passSerial: runtime?.currentPassSerial ?? 0,
    targetSize: getGlCustomDrawTargetSize(draw),
    uniformOffsetAlignment: getGlCustomUniformOffsetAlignment(gl),
  });
  return recorder;
}

// Creates the pipeline. Every vertex attribute must lie inside its buffer's stride at an offset aligned
// to its size (up to 4), shader locations must be distinct and under the context's attribute limit,
// and every named uniform block and sampler uniform must exist in the program with a binding under the
// context's limit.
export function createGlCustomRenderPipeline(
  state: GlRenderState,
  descriptor: Readonly<GlCustomRenderPipelineDescriptor>,
): GlCustomRenderPipeline | null {
  const gl = state.gl;
  const program = descriptor.program.native;
  const maxAttributes = gl.getParameter(gl.MAX_VERTEX_ATTRIBS) as number;
  const maxUniformBindings = gl.getParameter(gl.MAX_UNIFORM_BUFFER_BINDINGS) as number;
  const maxUnits = gl.getParameter(gl.MAX_COMBINED_TEXTURE_IMAGE_UNITS) as number;
  const locations: number[] = [];
  for (const layout of descriptor.vertexBuffers) {
    if (layout.stride > MAX_I32) return null;
    for (const attribute of layout.attributes) {
      const size = getVertexFormatSize(attribute.format);
      const end = attribute.offset + size;
      if (layout.stride !== 0 && end > layout.stride) return null;
      if (attribute.offset % Math.min(size, 4) !== 0 || attribute.offset > MAX_I32) return null;
      if (attribute.shaderLocation >= maxAttributes || locations.includes(attribute.shaderLocation)) return null;
      locations.push(attribute.shaderLocation);
    }
  }
  if ((descriptor.colorWriteMask & ~GlCustomColorWrite.ALL) !== 0) return null;
  const blend = descriptor.blend;
  if (blend !== null && (!isBlendComponentValid(blend.color) || !isBlendComponentValid(blend.alpha))) return null;
  const uniformBlockIndices: [number, number][] = [];
  for (const [name, binding] of descriptor.uniformBlocks) {
    const index = gl.getUniformBlockIndex(program, name);
    if (typeof index !== 'number' || index === gl.INVALID_INDEX || binding >= maxUniformBindings) return null;
    if (uniformBlockIndices.some(([known]) => known === index)) return null;
    uniformBlockIndices.push([index, binding]);
  }
  const samplerLocations: [WebGLUniformLocation, number][] = [];
  for (const [name, unit] of descriptor.textureUnits) {
    const location = gl.getUniformLocation(program, name);
    if (location === null || unit >= maxUnits) return null;
    if (samplerLocations.some(([, known]) => known === unit)) return null;
    samplerLocations.push([location, unit]);
  }
  const pipeline: GlCustomRenderPipeline = {
    descriptor: cloneGlCustomRenderPipelineDescriptor(descriptor),
    samplerLocations,
    uniformBlockIndices,
  };
  holdGlCustomObject(descriptor.program);
  return pipeline;
}

// Creates a pipeline descriptor that runs `program`, with no vertex buffers, uniform blocks or texture
// units, a triangle list, no culling, counter-clockwise front faces, no depth write, an always-passing
// depth test, no blending and every colour channel written.
export function createGlCustomRenderPipelineDescriptor(
  program: GlCustomShaderProgram,
): GlCustomRenderPipelineDescriptor {
  return {
    blend: null,
    colorWriteMask: GlCustomColorWrite.ALL,
    cullMode: 'none',
    depthCompare: 'always',
    depthWrite: false,
    frontFace: 'ccw',
    program,
    stencilBack: { ..._unusedStencilFace },
    stencilFront: { ..._unusedStencilFace },
    stencilReadMask: 0xff,
    stencilWriteMask: 0,
    textureUnits: [],
    topology: 'triangle-list',
    uniformBlocks: [],
    vertexBuffers: [],
  };
}

// Creates a render target whose attachments are caller textures, so a pass begun on it draws into them
// with its own clear values and the caller samples the result or composites it with
// drawGlTextureRenderTargetResult. `color` is a renderable colour texture, `depthStencil` a depth or
// stencil texture, both 2D with one layer, one mip level, the same extent and the same sample count. A
// multisampled target needs `resolve`, a single-sampled colour texture of the same format and extent that
// the target resolves into and samples from; a single-sampled one takes null. The target holds the
// textures until it is destroyed and never deletes them. A texture from another context, a mismatch, or a
// framebuffer the context cannot complete returns null.
export function createGlCustomRenderTarget(
  state: GlRenderState,
  color: GlCustomTexture,
  depthStencil: GlCustomTexture,
  resolve: GlCustomTexture | null,
): GlTextureRenderTarget | null {
  const gl = state.gl;
  const attachments = resolve === null ? [color, depthStencil] : [color, depthStencil, resolve];
  const singleLevel2d = (texture: GlCustomTexture): boolean =>
    texture.gl === gl &&
    texture.descriptor.dimension === '2d' &&
    texture.descriptor.depthOrArrayLayers === 1 &&
    texture.descriptor.mipLevelCount === 1;
  const { format, height, width } = color.descriptor;
  const depthFormat = depthStencil.descriptor.format;
  if (!_depthStencilFormats.has(depthFormat) || getTextureFormatValues(gl, format) === null) return null;
  if (!attachments.every(singleLevel2d) || depthStencil.sampleCount !== color.sampleCount) return null;
  if (depthStencil.descriptor.width !== width || depthStencil.descriptor.height !== height) return null;
  const multisampled = color.sampleCount > 1;
  if (multisampled !== (resolve !== null)) return null;
  if (resolve !== null) {
    const descriptor = resolve.descriptor;
    if (resolve.sampleCount !== 1 || resolve.native === null || descriptor.format !== format) return null;
    if (descriptor.width !== width || descriptor.height !== height) return null;
  }
  const depthAttachment =
    depthFormat === 'stencil8'
      ? gl.STENCIL_ATTACHMENT
      : depthFormat === 'depth24plus-stencil8' || depthFormat === 'depth32float-stencil8'
        ? gl.DEPTH_STENCIL_ATTACHMENT
        : gl.DEPTH_ATTACHMENT;
  const attach = (attachment: number, texture: GlCustomTexture): void => {
    if (texture.native !== null) {
      gl.framebufferTexture2D(gl.FRAMEBUFFER, attachment, gl.TEXTURE_2D, texture.native, 0);
    } else {
      gl.framebufferRenderbuffer(gl.FRAMEBUFFER, attachment, gl.RENDERBUFFER, texture.renderbuffer);
    }
  };
  const runtime = getGlRenderStateRuntime(state);
  const framebuffer = gl.createFramebuffer();
  if (framebuffer === null) return null;
  gl.bindFramebuffer(gl.FRAMEBUFFER, framebuffer);
  attach(gl.COLOR_ATTACHMENT0, color);
  attach(depthAttachment, depthStencil);
  let complete = gl.checkFramebufferStatus(gl.FRAMEBUFFER) === gl.FRAMEBUFFER_COMPLETE;
  let resolveFramebuffer: WebGLFramebuffer | null = null;
  if (complete && resolve !== null) {
    resolveFramebuffer = gl.createFramebuffer();
    if (resolveFramebuffer !== null) {
      gl.bindFramebuffer(gl.FRAMEBUFFER, resolveFramebuffer);
      attach(gl.COLOR_ATTACHMENT0, resolve);
      complete = gl.checkFramebufferStatus(gl.FRAMEBUFFER) === gl.FRAMEBUFFER_COMPLETE;
    }
    complete &&= resolveFramebuffer !== null;
  }
  gl.bindFramebuffer(gl.FRAMEBUFFER, runtime.currentFramebuffer);
  if (!complete) {
    gl.deleteFramebuffer(framebuffer);
    if (resolveFramebuffer !== null) gl.deleteFramebuffer(resolveFramebuffer);
    return null;
  }
  const sampled = (resolve ?? color).native!;
  const renderTargetFormat: RenderTargetFormat =
    format === 'rgba16float' ? 'rgba16f' : format === 'rgba32float' ? 'rgba32f' : 'rgba8';
  const depth: RenderTargetDepth = depthStencil.native !== null ? 'depth-stencil-sampled' : 'depth-stencil';
  const requested = resolveRenderTargetDescriptor({
    colorSpace: 'srgb',
    depth,
    format: renderTargetFormat,
    height,
    sampleCount: color.sampleCount,
    width,
  });
  const storage = {
    colorAttachments: 1,
    colorFormats: [renderTargetFormat],
    colorRenderbuffers: multisampled && color.renderbuffer !== null ? [color.renderbuffer] : [],
    colorSpace: 'srgb' as const,
    depth,
    depthStencilRenderbuffer: depthStencil.renderbuffer,
    depthTexture: depthStencil.native,
    format: renderTargetFormat,
    framebuffer,
    height,
    resolveFramebuffer,
    sampleCount: color.sampleCount,
    textures: [sampled],
    width,
  };
  const target = allocateEntity<GlTextureRenderTarget>();
  (target as unknown as { gl: GlContext }).gl = gl;
  initializeGlTextureRenderTarget(target, requested, storage, sampled);
  target.callerOwned = true;
  for (const texture of attachments) holdGlCustomObject(texture);
  target.callerAttachments = attachments;
  return target;
}

// Creates a sampler. A maximum anisotropy above 1 needs every filter linear and
// EXT_texture_filter_anisotropic, and is clamped to the context's limit. An anisotropy outside 1 to 16, a
// negative or non-finite minimum LOD or a maximum below the minimum is refused; an infinite maximum LOD
// is allowed. Samplers have no LOD bias: sample with an explicit bias in the shader (see
// explainGlCustomSamplerLodBias).
export function createGlCustomSampler(
  state: GlRenderState,
  descriptor: Readonly<GlCustomSamplerDescriptor>,
): GlCustomSampler | null {
  const anisotropy = descriptor.maxAnisotropy;
  if (!Number.isInteger(anisotropy) || anisotropy < 1 || anisotropy > 16) return null;
  const linear =
    descriptor.magFilter === 'linear' && descriptor.minFilter === 'linear' && descriptor.mipmapFilter === 'linear';
  if (anisotropy > 1 && !linear) return null;
  if (!canSetGlCustomSamplerLodClamps(descriptor.lodMinClamp, descriptor.lodMaxClamp)) return null;
  const gl = state.gl;
  let maxAnisotropy = 1;
  if (descriptor.maxAnisotropy > 1) {
    const extension = gl.getExtension('EXT_texture_filter_anisotropic');
    if (extension === null) return null;
    maxAnisotropy = gl.getParameter(extension.MAX_TEXTURE_MAX_ANISOTROPY_EXT) as number;
  }
  const native = gl.createSampler();
  if (native === null) return null;
  gl.samplerParameteri(native, gl.TEXTURE_MAG_FILTER, getFilterValue(gl, descriptor.magFilter));
  gl.samplerParameteri(
    native,
    gl.TEXTURE_MIN_FILTER,
    getMinFilterValue(gl, descriptor.minFilter, descriptor.mipmapFilter),
  );
  gl.samplerParameteri(native, gl.TEXTURE_WRAP_S, getAddressModeValue(gl, descriptor.addressModeU));
  gl.samplerParameteri(native, gl.TEXTURE_WRAP_T, getAddressModeValue(gl, descriptor.addressModeV));
  gl.samplerParameteri(native, gl.TEXTURE_WRAP_R, getAddressModeValue(gl, descriptor.addressModeW));
  if (descriptor.maxAnisotropy > 1) {
    gl.samplerParameterf(native, TEXTURE_MAX_ANISOTROPY_EXT, Math.min(descriptor.maxAnisotropy, maxAnisotropy));
  }
  gl.samplerParameterf(native, gl.TEXTURE_MIN_LOD, descriptor.lodMinClamp);
  gl.samplerParameterf(native, gl.TEXTURE_MAX_LOD, descriptor.lodMaxClamp);
  const sampler: GlCustomSampler = { gl, native };
  _holds.set(sampler, 1);
  return sampler;
}

// Creates a sampler descriptor filtering with `filter` at every stage and addressing every axis with
// `addressMode`, without anisotropy and with mip levels 0 to 32 reachable.
export function createGlCustomSamplerDescriptor(
  filter: GlCustomFilterMode,
  addressMode: GlCustomAddressMode,
): GlCustomSamplerDescriptor {
  return {
    addressModeU: addressMode,
    addressModeV: addressMode,
    addressModeW: addressMode,
    lodMaxClamp: 32,
    lodMinClamp: 0,
    magFilter: filter,
    maxAnisotropy: 1,
    minFilter: filter,
    mipmapFilter: filter,
  };
}

// Compiles and links a GLSL `#version 300 es` program. Returns null when compilation or linking fails;
// ask explainGlCustomShaderProgram for the reason.
export function createGlCustomShaderProgram(
  state: GlRenderState,
  vertexSource: string,
  fragmentSource: string,
): GlCustomShaderProgram | null {
  let native: WebGLProgram;
  try {
    native = createGlProgram(state.gl, vertexSource, fragmentSource, 'custom draw');
  } catch {
    return null;
  }
  const program: GlCustomShaderProgram = { gl: state.gl, native };
  _holds.set(program, 1);
  return program;
}

// Creates a texture with immutable storage for every mip level. A 2D texture has one layer and a cube
// exactly six square ones; the mip count is between 1 and the full chain of the largest extent. A
// block-compressed format needs its compression family on the context, a 2D, 2D array or cube dimension
// and a whole number of blocks on each side; explainGlCustomTexture says which rule a refused
// descriptor breaks.
export function createGlCustomTexture(
  state: GlRenderState,
  descriptor: Readonly<GlCustomTextureDescriptor>,
): GlCustomTexture | null {
  if (explainGlCustomTexture(state, descriptor).status !== 'creatable') return null;
  const gl = state.gl;
  const { depthOrArrayLayers: layers, dimension, height, mipLevelCount, width } = descriptor;
  const internalFormat = getTextureInternalFormat(gl, descriptor.format);
  if (internalFormat === -1) return null;
  const native = gl.createTexture();
  if (native === null) return null;
  const target = getTextureTarget(gl, dimension);
  const previous = gl.getParameter(getTextureBindingQuery(gl, dimension)) as WebGLTexture | null;
  gl.bindTexture(target, native);
  if (dimension === '2d' || dimension === 'cube') {
    gl.texStorage2D(target, mipLevelCount, internalFormat, width, height);
  } else {
    gl.texStorage3D(target, mipLevelCount, internalFormat, width, height, layers);
  }
  gl.bindTexture(target, previous);
  const texture: GlCustomTexture = { descriptor: { ...descriptor }, gl, native, renderbuffer: null, sampleCount: 1 };
  _holds.set(texture, 1);
  return texture;
}

// Creates a texture descriptor. `depthOrArrayLayers` is the layer count of a 2D array, the depth of a
// 3D texture, 6 for a cube and 1 for a 2D texture.
export function createGlCustomTextureDescriptor(
  dimension: GlCustomTextureDimension,
  format: GlCustomTextureFormat,
  width: number,
  height: number,
  depthOrArrayLayers: number,
  mipLevelCount: number,
): GlCustomTextureDescriptor {
  return { depthOrArrayLayers, dimension, format, height, mipLevelCount, width };
}

// Views `mipLevelCount` levels of `texture` from `baseMipLevel`, with every layer. The view holds the
// texture until it is destroyed.
export function createGlCustomTextureView(
  texture: GlCustomTexture,
  baseMipLevel: number,
  mipLevelCount: number,
): GlCustomTextureView | null {
  if (texture.native === null) return null;
  if (!isUnsigned(baseMipLevel) || !isUnsigned(mipLevelCount) || mipLevelCount === 0) return null;
  if (baseMipLevel + mipLevelCount > texture.descriptor.mipLevelCount) return null;
  holdGlCustomObject(texture);
  return { baseMipLevel, mipLevelCount, texture };
}

// Releases the caller's hold on a buffer and deletes its GL buffer.
export function destroyGlCustomBuffer(buffer: GlCustomBuffer): void {
  if (releaseGlCustomObject(buffer)) buffer.gl.deleteBuffer(buffer.native);
}

// Releases the caller's hold on a pipeline and the pipeline's hold on its program.
export function destroyGlCustomRenderPipeline(pipeline: GlCustomRenderPipeline): void {
  if (_destroyedPipelines.has(pipeline)) return;
  _destroyedPipelines.add(pipeline);
  destroyGlCustomShaderProgram(pipeline.descriptor.program);
}

// Releases the caller's hold on a sampler and deletes its GL sampler.
export function destroyGlCustomSampler(sampler: GlCustomSampler): void {
  if (releaseGlCustomObject(sampler)) sampler.gl.deleteSampler(sampler.native);
}

// Releases one hold on a program; GL deletes it once no pipeline still holds it.
export function destroyGlCustomShaderProgram(program: GlCustomShaderProgram): void {
  if (releaseGlCustomObject(program)) program.gl.deleteProgram(program.native);
}

// Releases one hold on a texture; GL deletes it once no view still holds it.
export function destroyGlCustomTexture(texture: GlCustomTexture): void {
  if (!releaseGlCustomObject(texture)) return;
  if (texture.native !== null) texture.gl.deleteTexture(texture.native);
  if (texture.renderbuffer !== null) texture.gl.deleteRenderbuffer(texture.renderbuffer);
}

// Releases a view's hold on its texture.
export function destroyGlCustomTextureView(view: GlCustomTextureView): void {
  if (_destroyedViews.has(view)) return;
  _destroyedViews.add(view);
  destroyGlCustomTexture(view.texture);
}

// Draws `vertexCount` vertices of `instanceCount` instances with the bound pipeline. Every vertex buffer
// the pipeline declares must be bound, and every vertex and instance read must lie inside its buffer.
// Returns false and draws nothing otherwise.
export function drawGlCustom(
  draw: GlCustomDraw,
  vertexCount: number,
  instanceCount: number,
  firstVertex: number,
  firstInstance: number,
): boolean {
  if (getGlCustomDrawRenderState(draw) === null) return false;
  const range: GlCustomDrawRange = { firstInstance, firstVertex, instanceCount, vertexCount };
  const bindings = getGlCustomDrawBindings(draw);
  return canDrawGlCustomRange(bindings, range) && issueGlCustomDraw(draw, range);
}

// Draws every range of `ranges` with the bound state. The bound state is checked once for the batch and
// each range exactly as drawGlCustom checks it; any refused range refuses the whole batch, which then
// draws nothing. `dynamicOffsets` is empty, or holds one offset per bound uniform buffer (in ascending
// binding order) for every range: before range i draws, each uniform buffer is rebound at its own offset
// plus that range's dynamic offset, which keeps the offset alignment and the range inside the buffer.
// After the batch the uniform buffers stay bound at the last range's offsets. An empty batch draws
// nothing and returns true; explainGlCustomDrawBatch names the first refused range.
export function drawGlCustomBatch(
  draw: GlCustomDraw,
  ranges: readonly Readonly<GlCustomDrawRange>[],
  dynamicOffsets: Readonly<ArrayLike<number>>,
): boolean {
  if (explainGlCustomDrawBatch(draw, ranges, dynamicOffsets) !== -1) return false;
  for (let index = 0; index < ranges.length; index++) {
    bindGlCustomDynamicOffsets(draw, dynamicOffsets, index);
    issueGlCustomDraw(draw, ranges[index]);
  }
  return true;
}

// Records a non-indexed draw and returns true when drawGlCustom would accept it against the commands
// recorded so far; otherwise records nothing and returns false.
export function drawGlCustomDrawRecorder(
  recorder: GlCustomDrawRecorder,
  vertexCount: number,
  instanceCount: number,
  firstVertex: number,
  firstInstance: number,
): boolean {
  const recording = _recorders.get(recorder);
  const range: GlCustomDrawRange = { firstInstance, firstVertex, instanceCount, vertexCount };
  if (recording === undefined || !canDrawGlCustomRange(recording.bindings, range)) return false;
  recording.commands.push({ kind: 'draw', ...range });
  return true;
}

// Records a batch of non-indexed draws and returns true when drawGlCustomBatch would accept it against
// the commands recorded so far; otherwise records nothing and returns false. Replay checks the batch again.
export function drawGlCustomDrawRecorderBatch(
  recorder: GlCustomDrawRecorder,
  ranges: readonly Readonly<GlCustomDrawRange>[],
  dynamicOffsets: Readonly<ArrayLike<number>>,
): boolean {
  const recording = _recorders.get(recorder);
  if (recording === undefined) return false;
  const { bindings, uniformOffsetAlignment } = recording;
  const refused = findRefusedGlCustomDrawRange(
    bindings,
    uniformOffsetAlignment,
    ranges.length,
    dynamicOffsets,
    false,
    (index) => canDrawGlCustomRange(bindings, ranges[index]),
  );
  if (refused !== -1) return false;
  recording.commands.push({
    dynamicOffsets: Array.from(dynamicOffsets),
    kind: 'drawBatch',
    ranges: ranges.map((range) => ({ ...range })),
  });
  return true;
}

// Records an indexed draw and returns true when drawGlCustomIndexed would accept it against the commands
// recorded so far and the index buffer's current contents; otherwise records nothing and returns false.
export function drawGlCustomDrawRecorderIndexed(
  recorder: GlCustomDrawRecorder,
  indexCount: number,
  instanceCount: number,
  firstIndex: number,
  baseVertex: number,
  firstInstance: number,
): boolean {
  const recording = _recorders.get(recorder);
  const range: GlCustomIndexedDrawRange = { baseVertex, firstIndex, firstInstance, indexCount, instanceCount };
  if (recording === undefined || !canDrawGlCustomIndexedRange(recording.bindings, range)) return false;
  recording.commands.push({ kind: 'drawIndexed', ...range });
  return true;
}

// Records a batch of indexed draws and returns true when drawGlCustomIndexedBatch would accept it against
// the commands recorded so far and the index buffer's current contents; otherwise records nothing and
// returns false. Replay checks the batch again.
export function drawGlCustomDrawRecorderIndexedBatch(
  recorder: GlCustomDrawRecorder,
  ranges: readonly Readonly<GlCustomIndexedDrawRange>[],
  dynamicOffsets: Readonly<ArrayLike<number>>,
): boolean {
  const recording = _recorders.get(recorder);
  if (recording === undefined) return false;
  const { bindings, uniformOffsetAlignment } = recording;
  const refused = findRefusedGlCustomDrawRange(
    bindings,
    uniformOffsetAlignment,
    ranges.length,
    dynamicOffsets,
    true,
    (index) => canDrawGlCustomIndexedRange(bindings, ranges[index]),
  );
  if (refused !== -1) return false;
  recording.commands.push({
    dynamicOffsets: Array.from(dynamicOffsets),
    kind: 'drawIndexedBatch',
    ranges: ranges.map((range) => ({ ...range })),
  });
  return true;
}

// Draws `indexCount` indices from the bound index buffer, each offset by `baseVertex`, of
// `instanceCount` instances. Every index read must lie inside the index buffer and every vertex it
// selects inside the vertex buffers. Returns false and draws nothing otherwise.
export function drawGlCustomIndexed(
  draw: GlCustomDraw,
  indexCount: number,
  instanceCount: number,
  firstIndex: number,
  baseVertex: number,
  firstInstance: number,
): boolean {
  if (getGlCustomDrawRenderState(draw) === null) return false;
  const range: GlCustomIndexedDrawRange = { baseVertex, firstIndex, firstInstance, indexCount, instanceCount };
  const bindings = getGlCustomDrawBindings(draw);
  return canDrawGlCustomIndexedRange(bindings, range) && issueGlCustomIndexedDraw(draw, range);
}

// Draws every indexed range of `ranges` with the bound state. The bound state is checked once for the
// batch and each range exactly as drawGlCustomIndexed checks it, including the vertices its indices read;
// any refused range refuses the whole batch, which then draws nothing. `dynamicOffsets` follows
// drawGlCustomBatch. An empty batch draws nothing and returns true; explainGlCustomIndexedDrawBatch names
// the first refused range.
export function drawGlCustomIndexedBatch(
  draw: GlCustomDraw,
  ranges: readonly Readonly<GlCustomIndexedDrawRange>[],
  dynamicOffsets: Readonly<ArrayLike<number>>,
): boolean {
  if (explainGlCustomIndexedDrawBatch(draw, ranges, dynamicOffsets) !== -1) return false;
  for (let index = 0; index < ranges.length; index++) {
    bindGlCustomDynamicOffsets(draw, dynamicOffsets, index);
    issueGlCustomIndexedDraw(draw, ranges[index]);
  }
  return true;
}

// Replays the recording into `draw` in order and empties it. `draw` must be open on the pass the recorder
// was created for; otherwise nothing is replayed and the recording is kept. Returns whether every command
// was replayed; one the immediate command now refuses, such as an indexed draw whose index buffer was
// rewritten out of range, is skipped and the rest still run.
export function encodeGlCustomDrawRecorder(draw: GlCustomDraw, recorder: GlCustomDrawRecorder): boolean {
  const recording = _recorders.get(recorder);
  const state = getGlCustomDrawRenderState(draw);
  if (recording === undefined || recording.pass === null || state === null) return false;
  const runtime = getGlRenderStateRuntime(state);
  if (runtime.currentPass !== recording.pass || runtime.currentPassSerial !== recording.passSerial) return false;
  const commands = recording.commands;
  recording.commands = [];
  recording.bindings = createGlCustomDrawRecorderBindings();
  let replayed = true;
  for (const command of commands) replayed = encodeGlCustomDrawCommand(draw, command) && replayed;
  return replayed;
}

// Explains a batch drawGlCustomBatch would refuse: the index of the first refused range, or -1 when the
// batch draws. A refusal of the whole batch (no pipeline, a vertex buffer the pipeline reads left
// unbound, or a dynamic offset count that does not match) names range 0.
export function explainGlCustomDrawBatch(
  draw: GlCustomDraw,
  ranges: readonly Readonly<GlCustomDrawRange>[],
  dynamicOffsets: Readonly<ArrayLike<number>>,
): number {
  if (ranges.length > 0 && getGlCustomDrawRenderState(draw) === null) return 0;
  const bindings = getGlCustomDrawBindings(draw);
  const alignment = getGlCustomUniformOffsetAlignment(draw.gl);
  return findRefusedGlCustomDrawRange(bindings, alignment, ranges.length, dynamicOffsets, false, (index) =>
    canDrawGlCustomRange(bindings, ranges[index]),
  );
}

// Explains a batch drawGlCustomIndexedBatch would refuse: the index of the first refused range, or -1
// when the batch draws. A refusal of the whole batch, including a missing index buffer, names range 0.
export function explainGlCustomIndexedDrawBatch(
  draw: GlCustomDraw,
  ranges: readonly Readonly<GlCustomIndexedDrawRange>[],
  dynamicOffsets: Readonly<ArrayLike<number>>,
): number {
  if (ranges.length > 0 && getGlCustomDrawRenderState(draw) === null) return 0;
  const bindings = getGlCustomDrawBindings(draw);
  const alignment = getGlCustomUniformOffsetAlignment(draw.gl);
  return findRefusedGlCustomDrawRange(bindings, alignment, ranges.length, dynamicOffsets, true, (index) =>
    canDrawGlCustomIndexedRange(bindings, ranges[index]),
  );
}

// Explains whether a sampler accepts `bias`: 'available' for zero, 'unsupported' for any other finite
// value, since samplers have no LOD bias on WebGL 2 or WebGPU (shift the LOD clamps, or sample with an
// explicit bias in the shader), and 'invalid' for a non-finite one.
export function explainGlCustomSamplerLodBias(bias: number): string {
  if (!Number.isFinite(bias)) return 'invalid';
  return bias === 0 ? 'available' : 'unsupported';
}

// Why createGlCustomShaderProgram refuses these sources: the compile or link log, or null when they
// build.
export function explainGlCustomShaderProgram(
  state: GlRenderState,
  vertexSource: string,
  fragmentSource: string,
): string | null {
  try {
    state.gl.deleteProgram(createGlProgram(state.gl, vertexSource, fragmentSource, 'custom draw'));
    return null;
  } catch (error) {
    return error instanceof Error ? error.message : String(error);
  }
}

// Explains whether createGlCustomTexture would create `descriptor` on `state`'s context: the first rule
// it breaks, and the compression family a missing compressed format needs.
export function explainGlCustomTexture(
  state: GlRenderState,
  descriptor: Readonly<GlCustomTextureDescriptor>,
): GlCustomTextureExplanation {
  const explain = (status: GlCustomTextureStatus): GlCustomTextureExplanation => ({
    missingCompression: 'none',
    status,
  });
  const gl = state.gl;
  const maxSize = gl.getParameter(gl.MAX_TEXTURE_SIZE) as number;
  const { depthOrArrayLayers: layers, dimension, height, mipLevelCount, width } = descriptor;
  const validShape =
    dimension === '2d' ? layers === 1 : dimension === 'cube' ? layers === 6 && width === height : layers >= 1;
  if (!isUnsigned(layers) || !validShape || layers > MAX_I32) return explain('invalid-shape');
  if (!isUnsigned(width) || !isUnsigned(height) || width === 0 || height === 0) return explain('invalid-extent');
  if (width > maxSize || height > maxSize) return explain('invalid-extent');
  const largest = dimension === '3d' ? Math.max(width, height, layers) : Math.max(width, height);
  const fullChain = Math.floor(Math.log2(largest)) + 1;
  if (!isUnsigned(mipLevelCount) || mipLevelCount === 0 || mipLevelCount > fullChain) {
    return explain('invalid-mip-level-count');
  }
  if (_depthStencilFormats.has(descriptor.format)) return explain('attachment-only-format');
  const compressed = _compressedTextureFormats.get(descriptor.format);
  if (compressed === undefined) return explain('creatable');
  if (dimension === '3d') return explain('compressed-dimension');
  if (width % compressed.blockWidth !== 0 || height % compressed.blockHeight !== 0) {
    return explain('unaligned-compressed-extent');
  }
  if (getTextureInternalFormat(gl, descriptor.format) === -1) {
    return { missingCompression: compressed.compression, status: 'missing-compression' };
  }
  return explain('creatable');
}

// Renders mip levels 1 and up of every layer from level 0. The texture must have its full chain and a
// filterable, renderable format (rgba32float is neither).
export function generateGlCustomTextureMipmaps(state: GlRenderState, texture: GlCustomTexture): boolean {
  const descriptor = texture.descriptor;
  if (texture.native === null) return false;
  if (descriptor.mipLevelCount === 1) return true;
  const largest =
    descriptor.dimension === '3d'
      ? Math.max(descriptor.width, descriptor.height, descriptor.depthOrArrayLayers)
      : Math.max(descriptor.width, descriptor.height);
  if (
    descriptor.mipLevelCount !== Math.floor(Math.log2(largest)) + 1 ||
    descriptor.format === 'rgba32float' ||
    _compressedTextureFormats.has(descriptor.format)
  ) {
    return false;
  }
  const gl = state.gl;
  const target = getTextureTarget(gl, descriptor.dimension);
  const previous = gl.getParameter(getTextureBindingQuery(gl, descriptor.dimension)) as WebGLTexture | null;
  gl.bindTexture(target, texture.native);
  gl.texParameteri(target, gl.TEXTURE_BASE_LEVEL, 0);
  gl.texParameteri(target, gl.TEXTURE_MAX_LEVEL, descriptor.mipLevelCount - 1);
  gl.generateMipmap(target);
  gl.bindTexture(target, previous);
  return true;
}

// The descriptor a texture was created with.
export function getGlCustomTextureDescriptor(texture: GlCustomTexture): GlCustomTextureDescriptor {
  return { ...texture.descriptor };
}

// The sample count a texture was created with: 1, or 4 for a multisampled attachment texture.
export function getGlCustomTextureSampleCount(texture: GlCustomTexture): number {
  return texture.sampleCount;
}

// Reads a `width` x `height` x `depthOrLayers` region at (`x`, `y`, `z`) of mip level `mipLevel` into
// `out`. Rows are tightly packed in the texture's format exactly as writeGlCustomTexture takes them, so a
// write and a read of the same region round-trip; `z` is the layer, cube face or depth slice. The texture
// is a single-sampled colour texture of an uncompressed format (read a multisampled render target through
// its resolve texture); the region lies inside the level and `out` holds at least the region. The read
// framebuffer binding and pack alignment it changes are restored.
export function readGlCustomTexture(
  state: GlRenderState,
  texture: GlCustomTexture,
  mipLevel: number,
  x: number,
  y: number,
  z: number,
  width: number,
  height: number,
  depthOrLayers: number,
  out: Uint8Array,
): boolean {
  const gl = state.gl;
  const native = texture.native;
  const format = texture.descriptor.format;
  const values = getTextureFormatValues(gl, format);
  if (texture.gl !== gl || native === null || values === null) return false;
  if (!isGlCustomTextureRegionInside(texture, mipLevel, [x, y, z], [width, height, depthOrLayers])) return false;
  const layerSize = width * height * values[3];
  if (out.length < layerSize * depthOrLayers) return false;
  // RGBA with unsigned bytes or floats is the read every WebGL 2 context takes; narrower formats are read
  // through it and packed.
  const float = format === 'rgba16float' || format === 'rgba32float';
  const scratch = float ? new Float32Array(width * height * 4) : new Uint8Array(width * height * 4);
  const framebuffer = gl.createFramebuffer();
  if (framebuffer === null) return false;
  const previous = gl.getParameter(gl.READ_FRAMEBUFFER_BINDING) as WebGLFramebuffer | null;
  const alignment = gl.getParameter(gl.PACK_ALIGNMENT) as number;
  gl.pixelStorei(gl.PACK_ALIGNMENT, 1);
  gl.bindFramebuffer(gl.READ_FRAMEBUFFER, framebuffer);
  for (let layer = 0; layer < depthOrLayers; layer++) {
    attachGlCustomTextureLayer(gl, gl.READ_FRAMEBUFFER, native, texture.descriptor, mipLevel, z + layer);
    gl.readPixels(x, y, width, height, gl.RGBA, float ? gl.FLOAT : gl.UNSIGNED_BYTE, scratch);
    packGlCustomTexels(format, scratch, out.subarray(layer * layerSize, (layer + 1) * layerSize));
  }
  gl.bindFramebuffer(gl.READ_FRAMEBUFFER, previous);
  gl.pixelStorei(gl.PACK_ALIGNMENT, alignment);
  gl.deleteFramebuffer(framebuffer);
  return true;
}

// Sets the colour the constant blend factors read for later draws. Flight sets no blend constant of its
// own, so the draw's end resets it to GL's initial zero. A non-finite channel returns false and sets
// nothing.
export function setGlCustomDrawBlendConstant(
  draw: GlCustomDraw,
  red: number,
  green: number,
  blue: number,
  alpha: number,
): boolean {
  if (getGlCustomDrawRenderState(draw) === null) return false;
  if (!canSetGlCustomBlendConstant(red, green, blue, alpha)) return false;
  draw.gl.blendColor(red, green, blue, alpha);
  getGlCustomDrawBindings(draw).touchedBlendConstant = true;
  return true;
}

// Binds `buffer` from `offset` as the index buffer of later indexed draws. The buffer needs index usage
// and `offset` is aligned to the index size inside the buffer.
export function setGlCustomDrawIndexBuffer(
  draw: GlCustomDraw,
  buffer: GlCustomBuffer,
  format: GlCustomIndexFormat,
  offset: number,
): boolean {
  if (getGlCustomDrawRenderState(draw) === null) return false;
  if (!canBindGlCustomIndexBuffer(draw.gl, buffer, format, offset)) return false;
  getGlCustomDrawBindings(draw).indexBuffer = { buffer, format, offset };
  return true;
}

// Applies `pipeline`'s program and fixed-function state for later draws.
export function setGlCustomDrawPipeline(draw: GlCustomDraw, pipeline: GlCustomRenderPipeline): boolean {
  const gl = draw.gl;
  const descriptor = pipeline.descriptor;
  if (getGlCustomDrawRenderState(draw) === null) return false;
  const callerStencil = isGlCustomDrawCallerStencil(draw);
  if (!canSetGlCustomPipeline(gl, callerStencil, pipeline)) return false;
  const stencil = usesGlCustomStencil(descriptor);
  const program = descriptor.program.native;
  gl.useProgram(program);
  for (const [index, binding] of pipeline.uniformBlockIndices) gl.uniformBlockBinding(program, index, binding);
  for (const [location, unit] of pipeline.samplerLocations) gl.uniform1i(location, unit);
  if (descriptor.cullMode === 'none') {
    gl.disable(gl.CULL_FACE);
  } else {
    gl.enable(gl.CULL_FACE);
    gl.cullFace(descriptor.cullMode === 'front' ? gl.FRONT : gl.BACK);
  }
  gl.frontFace(descriptor.frontFace === 'ccw' ? gl.CCW : gl.CW);
  if (descriptor.depthWrite || descriptor.depthCompare !== 'always') gl.enable(gl.DEPTH_TEST);
  else gl.disable(gl.DEPTH_TEST);
  gl.depthFunc(getCompareValue(gl, descriptor.depthCompare));
  gl.depthMask(descriptor.depthWrite);
  const blend = descriptor.blend;
  if (blend === null) {
    gl.disable(gl.BLEND);
  } else {
    gl.enable(gl.BLEND);
    gl.blendFuncSeparate(
      getBlendFactorValue(gl, blend.color.srcFactor),
      getBlendFactorValue(gl, blend.color.dstFactor),
      getBlendFactorValue(gl, blend.alpha.srcFactor),
      getBlendFactorValue(gl, blend.alpha.dstFactor),
    );
    gl.blendEquationSeparate(
      getBlendOperationValue(gl, blend.color.operation),
      getBlendOperationValue(gl, blend.alpha.operation),
    );
  }
  const mask = descriptor.colorWriteMask;
  gl.colorMask((mask & 1) !== 0, (mask & 2) !== 0, (mask & 4) !== 0, (mask & 8) !== 0);
  const bindings = getGlCustomDrawBindings(draw);
  // In Flight's pass the stencil holds the clip and is left alone; on a caller stencil target a pipeline
  // without a stencil test turns the previous one off.
  if (stencil) applyGlCustomStencil(gl, descriptor, bindings.stencilReference);
  else if (callerStencil) gl.disable(gl.STENCIL_TEST);
  bindings.pipeline = pipeline;
  return true;
}

// Records the colour the constant blend factors read for later draws; see setGlCustomDrawBlendConstant.
export function setGlCustomDrawRecorderBlendConstant(
  recorder: GlCustomDrawRecorder,
  red: number,
  green: number,
  blue: number,
  alpha: number,
): boolean {
  const recording = _recorders.get(recorder);
  if (recording === undefined || !canSetGlCustomBlendConstant(red, green, blue, alpha)) return false;
  recording.commands.push({ alpha, blue, green, kind: 'blendConstant', red });
  return true;
}

// Records `buffer` from `offset` as the index buffer of later indexed draws; see setGlCustomDrawIndexBuffer.
export function setGlCustomDrawRecorderIndexBuffer(
  recorder: GlCustomDrawRecorder,
  buffer: GlCustomBuffer,
  format: GlCustomIndexFormat,
  offset: number,
): boolean {
  const recording = _recorders.get(recorder);
  if (recording === undefined || !canBindGlCustomIndexBuffer(recorder.gl, buffer, format, offset)) return false;
  recording.bindings.indexBuffer = { buffer, format, offset };
  recording.commands.push({ buffer, format, kind: 'indexBuffer', offset });
  return true;
}

// Records `pipeline` for later draws; see setGlCustomDrawPipeline.
export function setGlCustomDrawRecorderPipeline(
  recorder: GlCustomDrawRecorder,
  pipeline: GlCustomRenderPipeline,
): boolean {
  const recording = _recorders.get(recorder);
  if (recording === undefined || !canSetGlCustomPipeline(recorder.gl, recording.callerStencil, pipeline)) {
    return false;
  }
  recording.bindings.pipeline = pipeline;
  recording.commands.push({ kind: 'pipeline', pipeline });
  return true;
}

// Records a scissor rectangle from the target's top-left corner; see setGlCustomDrawScissorRect.
export function setGlCustomDrawRecorderScissorRect(
  recorder: GlCustomDrawRecorder,
  x: number,
  y: number,
  width: number,
  height: number,
): boolean {
  const recording = _recorders.get(recorder);
  const size = recording?.targetSize ?? null;
  if (recording === undefined || size === null || !canSetGlCustomScissorRect(size, x, y, width, height)) {
    return false;
  }
  recording.commands.push({ height, kind: 'scissorRect', width, x, y });
  return true;
}

// Records the stencil reference of later draws; see setGlCustomDrawStencilReference.
export function setGlCustomDrawRecorderStencilReference(recorder: GlCustomDrawRecorder, reference: number): boolean {
  const recording = _recorders.get(recorder);
  if (recording === undefined || !canSetGlCustomStencilReference(recording.callerStencil, reference)) return false;
  recording.commands.push({ kind: 'stencilReference', reference });
  return true;
}

// Records `view` sampled through `sampler` at texture unit `unit`; see setGlCustomDrawTexture.
export function setGlCustomDrawRecorderTexture(
  recorder: GlCustomDrawRecorder,
  unit: number,
  view: GlCustomTextureView,
  sampler: GlCustomSampler,
): boolean {
  const recording = _recorders.get(recorder);
  if (recording === undefined || !canBindGlCustomTexture(recorder.gl, recording.maxTextureUnits, unit, view, sampler)) {
    return false;
  }
  recording.commands.push({ kind: 'texture', sampler, unit, view });
  return true;
}

// Records `size` bytes of `buffer` from `offset` at uniform block binding `binding`; see
// setGlCustomDrawUniformBuffer.
export function setGlCustomDrawRecorderUniformBuffer(
  recorder: GlCustomDrawRecorder,
  binding: number,
  buffer: GlCustomBuffer,
  offset: number,
  size: number,
): boolean {
  const recording = _recorders.get(recorder);
  if (recording === undefined) return false;
  const { maxUniformBindings, uniformOffsetAlignment } = recording;
  if (
    !canBindGlCustomUniformBuffer(
      recorder.gl,
      maxUniformBindings,
      uniformOffsetAlignment,
      binding,
      buffer,
      offset,
      size,
    )
  ) {
    return false;
  }
  recordGlCustomUniformBuffer(recording.bindings, binding, buffer, offset, size);
  recording.commands.push({ binding, buffer, kind: 'uniformBuffer', offset, size });
  return true;
}

// Records `buffer` from `offset` at vertex buffer `slot`; see setGlCustomDrawVertexBuffer.
export function setGlCustomDrawRecorderVertexBuffer(
  recorder: GlCustomDrawRecorder,
  slot: number,
  buffer: GlCustomBuffer,
  offset: number,
): boolean {
  const recording = _recorders.get(recorder);
  if (recording === undefined) return false;
  if (!canBindGlCustomVertexBuffer(recorder.gl, recording.maxVertexAttributes, slot, buffer, offset)) return false;
  recordGlCustomVertexBuffer(recording.bindings, slot, buffer, offset);
  recording.commands.push({ buffer, kind: 'vertexBuffer', offset, slot });
  return true;
}

// Records a viewport from the target's top-left corner with its depth range; see setGlCustomDrawViewport.
export function setGlCustomDrawRecorderViewport(
  recorder: GlCustomDrawRecorder,
  x: number,
  y: number,
  width: number,
  height: number,
  minDepth: number,
  maxDepth: number,
): boolean {
  const recording = _recorders.get(recorder);
  if (recording === undefined || recording.targetSize === null) return false;
  if (!canSetGlCustomViewport(x, y, width, height, minDepth, maxDepth)) return false;
  recording.commands.push({ height, kind: 'viewport', maxDepth, minDepth, width, x, y });
  return true;
}

// Sets a scissor rectangle in physical pixels from the target's top-left corner for later draws. It
// must lie inside the target and replaces the scissor of the clip the draw sits inside.
export function setGlCustomDrawScissorRect(
  draw: GlCustomDraw,
  x: number,
  y: number,
  width: number,
  height: number,
): boolean {
  const size = getGlCustomDrawTargetSize(draw);
  if (size === null || !canSetGlCustomScissorRect(size, x, y, width, height)) return false;
  const gl = draw.gl;
  gl.enable(gl.SCISSOR_TEST);
  gl.scissor(x, size[1] - y - height, width, height);
  return true;
}

// Sets the stencil reference later draws compare against and replace with. Only a draw on a caller-owned
// target with a stencil attachment and no active clip takes one; in Flight's own pass the reference is
// the clip's. A reference above 0xff, or a draw that takes none, returns false and sets nothing.
export function setGlCustomDrawStencilReference(draw: GlCustomDraw, reference: number): boolean {
  if (getGlCustomDrawRenderState(draw) === null) return false;
  if (!canSetGlCustomStencilReference(isGlCustomDrawCallerStencil(draw), reference)) return false;
  const bindings = getGlCustomDrawBindings(draw);
  bindings.stencilReference = reference;
  const pipeline = bindings.pipeline;
  if (pipeline !== null && usesGlCustomStencil(pipeline.descriptor)) {
    applyGlCustomStencil(draw.gl, pipeline.descriptor, reference);
  }
  return true;
}

// Binds `view` sampled through `sampler` at texture unit `unit` for later draws.
export function setGlCustomDrawTexture(
  draw: GlCustomDraw,
  unit: number,
  view: GlCustomTextureView,
  sampler: GlCustomSampler,
): boolean {
  const gl = draw.gl;
  if (getGlCustomDrawRenderState(draw) === null) return false;
  const maxUnits = gl.getParameter(gl.MAX_COMBINED_TEXTURE_IMAGE_UNITS) as number;
  if (!canBindGlCustomTexture(gl, maxUnits, unit, view, sampler)) return false;
  const bindings = getGlCustomDrawBindings(draw);
  const dimension = view.texture.descriptor.dimension;
  const target = getTextureTarget(gl, dimension);
  const active = gl.getParameter(gl.ACTIVE_TEXTURE) as number;
  gl.activeTexture(gl.TEXTURE0 + unit);
  const saved = bindings.savedTextureBindings.some(([known, knownTarget]) => known === unit && knownTarget === target);
  if (dimension !== '2d' && !saved) {
    const previous = gl.getParameter(getTextureBindingQuery(gl, dimension)) as WebGLTexture | null;
    bindings.savedTextureBindings.push([unit, target, previous]);
  }
  gl.bindTexture(target, view.texture.native);
  gl.texParameteri(target, gl.TEXTURE_BASE_LEVEL, view.baseMipLevel);
  gl.texParameteri(target, gl.TEXTURE_MAX_LEVEL, view.baseMipLevel + view.mipLevelCount - 1);
  gl.bindSampler(unit, sampler.native);
  gl.activeTexture(active);
  if (!bindings.touchedSamplerUnits.includes(unit)) bindings.touchedSamplerUnits.push(unit);
  return true;
}

// Binds `size` bytes of `buffer` from `offset` to uniform block binding `binding` for later draws. The
// buffer needs uniform usage; `offset` is a multiple of the context's uniform offset alignment and the
// range lies inside the buffer.
export function setGlCustomDrawUniformBuffer(
  draw: GlCustomDraw,
  binding: number,
  buffer: GlCustomBuffer,
  offset: number,
  size: number,
): boolean {
  const gl = draw.gl;
  if (getGlCustomDrawRenderState(draw) === null) return false;
  const maxBindings = gl.getParameter(gl.MAX_UNIFORM_BUFFER_BINDINGS) as number;
  const alignment = getGlCustomUniformOffsetAlignment(gl);
  if (!canBindGlCustomUniformBuffer(gl, maxBindings, alignment, binding, buffer, offset, size)) return false;
  gl.bindBufferRange(gl.UNIFORM_BUFFER, binding, buffer.native, offset, size);
  const bindings = getGlCustomDrawBindings(draw);
  recordGlCustomUniformBuffer(bindings, binding, buffer, offset, size);
  if (!bindings.touchedUniformBindings.includes(binding)) bindings.touchedUniformBindings.push(binding);
  return true;
}

// Binds `buffer` from `offset` at vertex buffer `slot` for later draws. The buffer needs vertex usage
// and `offset` is a multiple of 4 inside the buffer.
export function setGlCustomDrawVertexBuffer(
  draw: GlCustomDraw,
  slot: number,
  buffer: GlCustomBuffer,
  offset: number,
): boolean {
  const gl = draw.gl;
  if (getGlCustomDrawRenderState(draw) === null) return false;
  const maxSlots = gl.getParameter(gl.MAX_VERTEX_ATTRIBS) as number;
  if (!canBindGlCustomVertexBuffer(gl, maxSlots, slot, buffer, offset)) return false;
  recordGlCustomVertexBuffer(getGlCustomDrawBindings(draw), slot, buffer, offset);
  return true;
}

// Sets the viewport in physical pixels from the target's top-left corner and its depth range for later
// draws. Depths lie in 0..=1 with `minDepth <= maxDepth`.
export function setGlCustomDrawViewport(
  draw: GlCustomDraw,
  x: number,
  y: number,
  width: number,
  height: number,
  minDepth: number,
  maxDepth: number,
): boolean {
  const size = getGlCustomDrawTargetSize(draw);
  if (size === null || !canSetGlCustomViewport(x, y, width, height, minDepth, maxDepth)) return false;
  const gl = draw.gl;
  gl.viewport(Math.round(x), Math.round(size[1] - y - height), Math.round(width), Math.round(height));
  gl.depthRange(minDepth, maxDepth);
  // The draw's end resets a depth range set here to Flight's 0..1.
  getGlCustomDrawBindings(draw).touchedDepthRange = true;
  return true;
}

// Blends a pipeline descriptor's colour channels as `colorOperation(source * colorSrcFactor,
// destination * colorDstFactor)` and its alpha channel likewise. A min or max operation takes 'one' as
// both factors; any other factor with it returns false and leaves the descriptor as it was.
export function setGlCustomRenderPipelineBlend(
  descriptor: GlCustomRenderPipelineDescriptor,
  colorSrcFactor: GlCustomBlendFactor,
  colorDstFactor: GlCustomBlendFactor,
  colorOperation: GlCustomBlendOperation,
  alphaSrcFactor: GlCustomBlendFactor,
  alphaDstFactor: GlCustomBlendFactor,
  alphaOperation: GlCustomBlendOperation,
): boolean {
  const color = { dstFactor: colorDstFactor, operation: colorOperation, srcFactor: colorSrcFactor };
  const alpha = { dstFactor: alphaDstFactor, operation: alphaOperation, srcFactor: alphaSrcFactor };
  if (!isBlendComponentValid(color) || !isBlendComponentValid(alpha)) return false;
  descriptor.blend = { alpha, color };
  return true;
}

// Sets the colour channels a pipeline descriptor writes as GlCustomColorWrite bits. Any other bit
// returns false and leaves the descriptor as it was.
export function setGlCustomRenderPipelineColorWriteMask(
  descriptor: GlCustomRenderPipelineDescriptor,
  mask: number,
): boolean {
  if (!isUnsigned(mask) || (mask & ~GlCustomColorWrite.ALL) !== 0) return false;
  descriptor.colorWriteMask = mask;
  return true;
}

// Sets a pipeline descriptor's depth test. Draws share the depth of Flight's pass, so a depth test sees
// what earlier draws in the pass wrote.
export function setGlCustomRenderPipelineDepth(
  descriptor: GlCustomRenderPipelineDescriptor,
  write: boolean,
  compare: GlCustomCompareFunction,
): boolean {
  descriptor.depthCompare = compare;
  descriptor.depthWrite = write;
  return true;
}

// Sets a pipeline descriptor's primitive state.
export function setGlCustomRenderPipelinePrimitive(
  descriptor: GlCustomRenderPipelineDescriptor,
  topology: GlCustomPrimitiveTopology,
  cullMode: GlCustomCullMode,
  frontFace: GlCustomFrontFace,
): boolean {
  descriptor.cullMode = cullMode;
  descriptor.frontFace = frontFace;
  descriptor.topology = topology;
  return true;
}

// Sets the stencil test of a pipeline descriptor's `face`. A pipeline with a stencil test draws only on a
// caller-owned target with a stencil attachment and no active clip; in Flight's own pass the stencil
// holds the clip, and setting such a pipeline is refused.
export function setGlCustomRenderPipelineStencilFace(
  descriptor: GlCustomRenderPipelineDescriptor,
  face: GlCustomStencilFace,
  compare: GlCustomCompareFunction,
  failOperation: GlCustomStencilOperation,
  depthFailOperation: GlCustomStencilOperation,
  passOperation: GlCustomStencilOperation,
): boolean {
  if (face !== 'back') descriptor.stencilFront = { compare, depthFailOperation, failOperation, passOperation };
  if (face !== 'front') descriptor.stencilBack = { compare, depthFailOperation, failOperation, passOperation };
  return true;
}

// Sets the bits of the stored stencil value a pipeline descriptor's test reads and its operations write.
// A mask above 0xff returns false and leaves the descriptor as it was.
export function setGlCustomRenderPipelineStencilMasks(
  descriptor: GlCustomRenderPipelineDescriptor,
  readMask: number,
  writeMask: number,
): boolean {
  if (!isUnsigned(readMask) || !isUnsigned(writeMask) || readMask > 0xff || writeMask > 0xff) return false;
  descriptor.stencilReadMask = readMask;
  descriptor.stencilWriteMask = writeMask;
  return true;
}

// Sets the address mode of each axis.
export function setGlCustomSamplerDescriptorAddressModes(
  descriptor: GlCustomSamplerDescriptor,
  u: GlCustomAddressMode,
  v: GlCustomAddressMode,
  w: GlCustomAddressMode,
): boolean {
  descriptor.addressModeU = u;
  descriptor.addressModeV = v;
  descriptor.addressModeW = w;
  return true;
}

// Sets the magnification, minification and mipmap filters.
export function setGlCustomSamplerDescriptorFilters(
  descriptor: GlCustomSamplerDescriptor,
  magFilter: GlCustomFilterMode,
  minFilter: GlCustomFilterMode,
  mipmapFilter: GlCustomFilterMode,
): boolean {
  descriptor.magFilter = magFilter;
  descriptor.minFilter = minFilter;
  descriptor.mipmapFilter = mipmapFilter;
  return true;
}

// Accepts only a zero LOD bias, which leaves the descriptor as it is. Samplers have no LOD bias on WebGL
// 2 or WebGPU, so any other value returns false; explainGlCustomSamplerLodBias says why.
export function setGlCustomSamplerDescriptorLodBias(_descriptor: GlCustomSamplerDescriptor, bias: number): boolean {
  return bias === 0;
}

// Sets the lowest and highest mip level the sampler reaches. A negative or non-finite minimum, or a
// maximum that is NaN or below the minimum, returns false without a change; an infinite maximum is
// allowed.
export function setGlCustomSamplerDescriptorLodClamps(
  descriptor: GlCustomSamplerDescriptor,
  min: number,
  max: number,
): boolean {
  if (!canSetGlCustomSamplerLodClamps(min, max)) return false;
  descriptor.lodMinClamp = min;
  descriptor.lodMaxClamp = max;
  return true;
}

// Sets the maximum anisotropy, 1 to 16; above 1 the sampler needs every filter linear when it is
// created. Any other value returns false without a change.
export function setGlCustomSamplerDescriptorMaxAnisotropy(
  descriptor: GlCustomSamplerDescriptor,
  maxAnisotropy: number,
): boolean {
  if (!Number.isInteger(maxAnisotropy) || maxAnisotropy < 1 || maxAnisotropy > 16) return false;
  descriptor.maxAnisotropy = maxAnisotropy;
  return true;
}

// Copies `bytes` into `buffer` at `offset`. `offset` and the byte length are multiples of 4 and stay
// inside the buffer; an empty write is refused.
export function writeGlCustomBuffer(
  state: GlRenderState,
  buffer: GlCustomBuffer,
  offset: number,
  bytes: Readonly<Uint8Array>,
): boolean {
  const length = bytes.length;
  if (buffer.gl !== state.gl || length === 0 || !isUnsigned(offset) || offset % 4 !== 0 || length % 4 !== 0)
    return false;
  if (offset + length > buffer.size) return false;
  const gl = state.gl;
  const index = buffer.shadow !== null;
  withGlCustomBufferBound(gl, buffer.native, index, (target) => gl.bufferSubData(target, offset, bytes as Uint8Array));
  buffer.shadow?.set(bytes, offset);
  return true;
}

// Writes a `width` x `height` x `depthOrLayers` region at (`x`, `y`, `z`) of mip level `mipLevel`. Rows
// are tightly packed in the texture's format; `z` is the layer, cube face or depth slice. The region
// must lie inside the level and `bytes` must hold it exactly. A block-compressed texture is written in
// whole blocks: `x`, `y`, `width` and `height` are multiples of the block size, a level whose side is not
// is rounded up to whole blocks, and `bytes` holds the region's blocks row by row.
export function writeGlCustomTexture(
  state: GlRenderState,
  texture: GlCustomTexture,
  mipLevel: number,
  origin: Readonly<[x: number, y: number, z: number]>,
  extent: Readonly<[width: number, height: number, depthOrLayers: number]>,
  bytes: Readonly<Uint8Array>,
): boolean {
  const descriptor = texture.descriptor;
  if (texture.gl !== state.gl || texture.native === null) return false;
  if (!isUnsigned(mipLevel) || mipLevel >= descriptor.mipLevelCount) return false;
  if (!origin.every(isUnsigned) || !extent.every(isUnsigned) || extent.includes(0)) return false;
  const levelWidth = Math.max(1, descriptor.width >> mipLevel);
  const levelHeight = Math.max(1, descriptor.height >> mipLevel);
  const levelDepth =
    descriptor.dimension === '3d'
      ? Math.max(1, descriptor.depthOrArrayLayers >> mipLevel)
      : descriptor.depthOrArrayLayers;
  const [x, y, z] = origin;
  const [width, height, depth] = extent;
  const compressed = _compressedTextureFormats.get(descriptor.format);
  if (compressed !== undefined) {
    return writeGlCustomCompressedTexture(
      state,
      texture,
      mipLevel,
      origin,
      extent,
      [levelWidth, levelHeight, levelDepth],
      compressed,
      bytes,
    );
  }
  if (x + width > levelWidth || y + height > levelHeight || z + depth > levelDepth) return false;
  const values = getTextureFormatValues(state.gl, descriptor.format);
  if (values === null) return false;
  const [, format, type, texelSize] = values;
  const layerSize = width * height * texelSize;
  if (bytes.length !== layerSize * depth) return false;
  const gl = state.gl;
  const target = getTextureTarget(gl, descriptor.dimension);
  const previous = gl.getParameter(getTextureBindingQuery(gl, descriptor.dimension)) as WebGLTexture | null;
  const alignment = gl.getParameter(gl.UNPACK_ALIGNMENT) as number;
  gl.pixelStorei(gl.UNPACK_ALIGNMENT, 1);
  gl.bindTexture(target, texture.native);
  const pixels = bytes as Uint8Array;
  if (descriptor.dimension === '2d') {
    gl.texSubImage2D(target, mipLevel, x, y, width, height, format, type, getTexelView(pixels, descriptor.format));
  } else if (descriptor.dimension === 'cube') {
    for (let face = 0; face < depth; face++) {
      const slice = pixels.subarray(face * layerSize, (face + 1) * layerSize);
      gl.texSubImage2D(
        gl.TEXTURE_CUBE_MAP_POSITIVE_X + z + face,
        mipLevel,
        x,
        y,
        width,
        height,
        format,
        type,
        getTexelView(slice, descriptor.format),
      );
    }
  } else {
    gl.texSubImage3D(
      target,
      mipLevel,
      x,
      y,
      z,
      width,
      height,
      depth,
      format,
      type,
      getTexelView(pixels, descriptor.format),
    );
  }
  gl.bindTexture(target, previous);
  gl.pixelStorei(gl.UNPACK_ALIGNMENT, alignment);
  return true;
}

// Applies a pipeline descriptor's stencil test with `reference`. The custom draw bracket restores Flight's
// stencil state when the draw ends.
function applyGlCustomStencil(
  gl: GlContext,
  descriptor: Readonly<GlCustomRenderPipelineDescriptor>,
  reference: number,
): void {
  gl.enable(gl.STENCIL_TEST);
  for (const [face, state] of [
    [gl.FRONT, descriptor.stencilFront],
    [gl.BACK, descriptor.stencilBack],
  ] as const) {
    gl.stencilFuncSeparate(face, getCompareValue(gl, state.compare), reference, descriptor.stencilReadMask);
    gl.stencilOpSeparate(
      face,
      getStencilOperationValue(gl, state.failOperation),
      getStencilOperationValue(gl, state.depthFailOperation),
      getStencilOperationValue(gl, state.passOperation),
    );
    gl.stencilMaskSeparate(face, descriptor.stencilWriteMask);
  }
}

function areVertexReadsInRange(
  bindings: Readonly<GlCustomDrawBindings>,
  pipeline: GlCustomRenderPipeline,
  vertices: readonly [first: number, last: number],
  lastInstance: number,
): boolean {
  const layouts = pipeline.descriptor.vertexBuffers;
  for (let slot = 0; slot < layouts.length; slot++) {
    const layout = layouts[slot];
    const bound = bindings.vertexBuffers[slot];
    if (bound === null || bound === undefined) return false;
    const last = layout.stepMode === 'vertex' ? vertices[1] : lastInstance;
    let attributeEnd = 0;
    for (const attribute of layout.attributes) {
      attributeEnd = Math.max(attributeEnd, attribute.offset + getVertexFormatSize(attribute.format));
    }
    const end = bound.offset + last * layout.stride + attributeEnd;
    if (end > bound.buffer.size || end > MAX_I32) return false;
  }
  return true;
}

// Attaches one mip level of one layer, cube face or depth slice of a texture as colour attachment 0 of
// the framebuffer bound at `target`.
function attachGlCustomTextureLayer(
  gl: GlContext,
  target: number,
  texture: WebGLTexture,
  descriptor: Readonly<GlCustomTextureDescriptor>,
  mipLevel: number,
  layer: number,
): void {
  if (descriptor.dimension === '2d') {
    gl.framebufferTexture2D(target, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, texture, mipLevel);
  } else if (descriptor.dimension === 'cube') {
    gl.framebufferTexture2D(target, gl.COLOR_ATTACHMENT0, gl.TEXTURE_CUBE_MAP_POSITIVE_X + layer, texture, mipLevel);
  } else {
    gl.framebufferTextureLayer(target, gl.COLOR_ATTACHMENT0, texture, mipLevel, layer);
  }
}

// Rebinds each uniform buffer, in ascending binding order, at its own offset plus range `index`'s
// dynamic offsets. Nothing changes when the batch has no dynamic offsets.
function bindGlCustomDynamicOffsets(
  draw: GlCustomDraw,
  dynamicOffsets: Readonly<ArrayLike<number>>,
  index: number,
): void {
  if (dynamicOffsets.length === 0) return;
  const uniforms = getSortedGlCustomUniformBuffers(getGlCustomDrawBindings(draw));
  const gl = draw.gl;
  uniforms.forEach((uniform, slot) => {
    const offset = uniform.offset + dynamicOffsets[index * uniforms.length + slot];
    gl.bindBufferRange(gl.UNIFORM_BUFFER, uniform.binding, uniform.buffer.native, offset, uniform.size);
  });
}

// The bound vertex buffers are attached to the draw's own vertex array; `baseVertex` and
// `firstInstance` are folded into the attribute offsets, since WebGL 2 has neither.
function bindGlCustomVertexInput(
  gl: GlContext,
  bindings: GlCustomDrawBindings,
  pipeline: GlCustomRenderPipeline,
  baseVertex: number,
  firstInstance: number,
): boolean {
  if (bindings.savedArrayBuffer === undefined) {
    bindings.savedArrayBuffer = gl.getParameter(gl.ARRAY_BUFFER_BINDING) as WebGLBuffer | null;
  }
  if (bindings.vertexArray === null) {
    bindings.vertexArray = gl.createVertexArray();
    if (bindings.vertexArray === null) return false;
  }
  gl.bindVertexArray(bindings.vertexArray);
  const maxAttributes = gl.getParameter(gl.MAX_VERTEX_ATTRIBS) as number;
  for (let location = 0; location < maxAttributes; location++) gl.disableVertexAttribArray(location);
  const layouts = pipeline.descriptor.vertexBuffers;
  for (let slot = 0; slot < layouts.length; slot++) {
    const layout = layouts[slot];
    const bound = bindings.vertexBuffers[slot];
    if (bound === null || bound === undefined) return false;
    const shift = layout.stepMode === 'vertex' ? baseVertex : firstInstance;
    const start = bound.offset + shift * layout.stride;
    if (start < 0) return false;
    gl.bindBuffer(gl.ARRAY_BUFFER, bound.buffer.native);
    for (const attribute of layout.attributes) {
      const [size, type, normalized, integer] = getVertexFormatValues(gl, attribute.format);
      const location = attribute.shaderLocation;
      gl.enableVertexAttribArray(location);
      if (integer) gl.vertexAttribIPointer(location, size, type, layout.stride, start + attribute.offset);
      else gl.vertexAttribPointer(location, size, type, normalized, layout.stride, start + attribute.offset);
      gl.vertexAttribDivisor(location, layout.stepMode === 'instance' ? 1 : 0);
    }
  }
  return true;
}

// Whether a sampler's LOD clamps are valid: a finite, non-negative minimum and a maximum no lower than
// it, which may be infinite.
function canSetGlCustomSamplerLodClamps(min: number, max: number): boolean {
  return Number.isFinite(min) && min >= 0 && !Number.isNaN(max) && max >= min;
}

// Whether a non-indexed range may draw with the bound state, exactly as drawGlCustom checks it.
function canDrawGlCustomRange(bindings: Readonly<GlCustomDrawBindings>, range: Readonly<GlCustomDrawRange>): boolean {
  const { firstInstance, firstVertex, instanceCount, vertexCount } = range;
  const pipeline = bindings.pipeline;
  if (pipeline === null) return false;
  if (!isUnsigned(vertexCount) || !isUnsigned(instanceCount) || !isUnsigned(firstVertex)) return false;
  if (!isUnsigned(firstInstance)) return false;
  if (vertexCount === 0 || instanceCount === 0) return true;
  const lastVertex = firstVertex + vertexCount - 1;
  const lastInstance = firstInstance + instanceCount - 1;
  if (lastVertex > MAX_U32 || lastInstance > MAX_U32 || firstVertex > MAX_I32) return false;
  if (vertexCount > MAX_I32 || instanceCount > MAX_I32) return false;
  return areVertexReadsInRange(bindings, pipeline, [firstVertex, lastVertex], lastInstance);
}

// Whether an indexed range may draw with the bound state, exactly as drawGlCustomIndexed checks it,
// including every vertex its indices select.
function canDrawGlCustomIndexedRange(
  bindings: Readonly<GlCustomDrawBindings>,
  range: Readonly<GlCustomIndexedDrawRange>,
): boolean {
  const { baseVertex, firstIndex, firstInstance, indexCount, instanceCount } = range;
  const pipeline = bindings.pipeline;
  const index = bindings.indexBuffer;
  if (pipeline === null || index === null) return false;
  if (!isUnsigned(indexCount) || !isUnsigned(instanceCount) || !isUnsigned(firstIndex)) return false;
  if (!isUnsigned(firstInstance) || !Number.isInteger(baseVertex) || Math.abs(baseVertex) > MAX_I32) return false;
  if (indexCount === 0 || instanceCount === 0) return true;
  const lastInstance = firstInstance + instanceCount - 1;
  const indexSize = index.format === 'uint16' ? 2 : 4;
  const byteStart = index.offset + firstIndex * indexSize;
  const byteEnd = byteStart + indexCount * indexSize;
  if (lastInstance > MAX_U32 || byteEnd > index.buffer.size || byteEnd > MAX_I32 || instanceCount > MAX_I32) {
    return false;
  }
  const shadow = index.buffer.shadow;
  if (shadow === null) return false;
  const view = new DataView(shadow.buffer, shadow.byteOffset, shadow.byteLength);
  let low = Infinity;
  let high = -Infinity;
  for (let byte = byteStart; byte < byteEnd; byte += indexSize) {
    const value = index.format === 'uint16' ? view.getUint16(byte, true) : view.getUint32(byte, true);
    const vertex = value + baseVertex;
    low = Math.min(low, vertex);
    high = Math.max(high, vertex);
  }
  if (low < 0 || high > MAX_U32) return false;
  return areVertexReadsInRange(bindings, pipeline, [low, high], lastInstance);
}

function cloneGlCustomRenderPipelineDescriptor(
  descriptor: Readonly<GlCustomRenderPipelineDescriptor>,
): GlCustomRenderPipelineDescriptor {
  return {
    ...descriptor,
    blend:
      descriptor.blend === null ? null : { alpha: { ...descriptor.blend.alpha }, color: { ...descriptor.blend.color } },
    stencilBack: { ...descriptor.stencilBack },
    stencilFront: { ...descriptor.stencilFront },
    textureUnits: descriptor.textureUnits.map(([name, unit]) => [name, unit]),
    uniformBlocks: descriptor.uniformBlocks.map(([name, binding]) => [name, binding]),
    vertexBuffers: descriptor.vertexBuffers.map((layout) => ({
      ...layout,
      attributes: layout.attributes.map((attribute) => ({ ...attribute })),
    })),
  };
}

// The IEEE half-precision bits nearest a float, ties to even; out-of-range values become infinity.
function convertFloat32ToFloat16Bits(value: number): number {
  _float32[0] = value;
  const bits = _uint32[0];
  const sign = (bits >>> 16) & 0x8000;
  const exponent = (bits >>> 23) & 0xff;
  const mantissa = bits & 0x7fffff;
  if (exponent === 0xff) return sign | 0x7c00 | (mantissa !== 0 ? 0x200 : 0);
  const halfExponent = exponent - 112;
  if (halfExponent >= 0x1f) return sign | 0x7c00;
  let half: number;
  let remainder: number;
  let halfway: number;
  if (halfExponent <= 0) {
    if (halfExponent < -10) return sign;
    const shift = 14 - halfExponent;
    const significand = mantissa | 0x800000;
    half = significand >>> shift;
    remainder = significand & ((1 << shift) - 1);
    halfway = 1 << (shift - 1);
  } else {
    half = (halfExponent << 10) | (mantissa >>> 13);
    remainder = mantissa & 0x1fff;
    halfway = 0x1000;
  }
  const roundUp = remainder > halfway || (remainder === halfway && (half & 1) === 1);
  return sign | (half + (roundUp ? 1 : 0));
}

// Whether `buffer` can be bound from `offset` as an index buffer of `format` on `gl`.
function canBindGlCustomIndexBuffer(
  gl: GlContext,
  buffer: GlCustomBuffer,
  format: GlCustomIndexFormat,
  offset: number,
): boolean {
  const size = format === 'uint16' ? 2 : 4;
  if (buffer.gl !== gl || (buffer.usage & GlCustomBufferUsage.INDEX) === 0 || !isUnsigned(offset)) return false;
  return offset % size === 0 && offset < buffer.size;
}

// Whether `view` sampled through `sampler` can be bound at texture unit `unit` of `maxUnits` on `gl`.
function canBindGlCustomTexture(
  gl: GlContext,
  maxUnits: number,
  unit: number,
  view: GlCustomTextureView,
  sampler: GlCustomSampler,
): boolean {
  return view.texture.gl === gl && sampler.gl === gl && isUnsigned(unit) && unit < maxUnits;
}

// Whether `size` bytes of `buffer` from `offset` can be bound to uniform block binding `binding` on `gl`.
function canBindGlCustomUniformBuffer(
  gl: GlContext,
  maxBindings: number,
  alignment: number,
  binding: number,
  buffer: GlCustomBuffer,
  offset: number,
  size: number,
): boolean {
  if (buffer.gl !== gl || (buffer.usage & GlCustomBufferUsage.UNIFORM) === 0) return false;
  if (!isUnsigned(binding) || binding >= maxBindings) return false;
  if (!isUnsigned(offset) || !isUnsigned(size) || size === 0 || offset % alignment !== 0) return false;
  return offset + size <= buffer.size;
}

// Whether `buffer` can be bound from `offset` at vertex buffer `slot` of `maxSlots` on `gl`.
function canBindGlCustomVertexBuffer(
  gl: GlContext,
  maxSlots: number,
  slot: number,
  buffer: GlCustomBuffer,
  offset: number,
): boolean {
  if (buffer.gl !== gl || (buffer.usage & GlCustomBufferUsage.VERTEX) === 0) return false;
  if (!isUnsigned(slot) || slot >= maxSlots) return false;
  return isUnsigned(offset) && offset % 4 === 0 && offset < buffer.size;
}

// Whether every channel of a blend constant is finite.
function canSetGlCustomBlendConstant(red: number, green: number, blue: number, alpha: number): boolean {
  return Number.isFinite(red) && Number.isFinite(green) && Number.isFinite(blue) && Number.isFinite(alpha);
}

// Whether `pipeline` can be set on `gl`: one with a stencil test needs a caller stencil target.
function canSetGlCustomPipeline(gl: GlContext, callerStencil: boolean, pipeline: GlCustomRenderPipeline): boolean {
  const descriptor = pipeline.descriptor;
  return descriptor.program.gl === gl && (callerStencil || !usesGlCustomStencil(descriptor));
}

// Whether a scissor rectangle from the target's top-left corner lies inside a target of `size`.
function canSetGlCustomScissorRect(
  size: readonly [width: number, height: number],
  x: number,
  y: number,
  width: number,
  height: number,
): boolean {
  if (!isUnsigned(x) || !isUnsigned(y) || !isUnsigned(width) || !isUnsigned(height)) return false;
  return x + width <= size[0] && y + height <= size[1];
}

// Whether a stencil reference can be set: only on a caller stencil target, and within 8 bits.
function canSetGlCustomStencilReference(callerStencil: boolean, reference: number): boolean {
  return callerStencil && isUnsigned(reference) && reference <= 0xff;
}

// Whether a viewport has a finite positive size and a depth range inside 0..1.
function canSetGlCustomViewport(
  x: number,
  y: number,
  width: number,
  height: number,
  minDepth: number,
  maxDepth: number,
): boolean {
  if (![x, y, width, height, minDepth, maxDepth].every(Number.isFinite)) return false;
  return width > 0 && height > 0 && minDepth >= 0 && maxDepth <= 1 && minDepth <= maxDepth;
}

// The bindings a recorder tracks: the subset its later draws and batches are checked against.
function createGlCustomDrawRecorderBindings(): GlCustomDrawBindings {
  return {
    indexBuffer: null,
    pipeline: null,
    savedArrayBuffer: undefined,
    savedTextureBindings: [],
    stencilReference: 0,
    touchedBlendConstant: false,
    touchedDepthRange: false,
    touchedSamplerUnits: [],
    touchedUniformBindings: [],
    uniformBuffers: [],
    vertexArray: null,
    vertexBuffers: [],
  };
}

// Replays one recorded command through its immediate command.
function encodeGlCustomDrawCommand(draw: GlCustomDraw, command: Readonly<GlCustomDrawCommand>): boolean {
  switch (command.kind) {
    case 'blendConstant':
      return setGlCustomDrawBlendConstant(draw, command.red, command.green, command.blue, command.alpha);
    case 'draw':
      return drawGlCustom(draw, command.vertexCount, command.instanceCount, command.firstVertex, command.firstInstance);
    case 'drawBatch':
      return drawGlCustomBatch(draw, command.ranges, command.dynamicOffsets);
    case 'drawIndexed':
      return drawGlCustomIndexed(
        draw,
        command.indexCount,
        command.instanceCount,
        command.firstIndex,
        command.baseVertex,
        command.firstInstance,
      );
    case 'drawIndexedBatch':
      return drawGlCustomIndexedBatch(draw, command.ranges, command.dynamicOffsets);
    case 'indexBuffer':
      return setGlCustomDrawIndexBuffer(draw, command.buffer, command.format, command.offset);
    case 'pipeline':
      return setGlCustomDrawPipeline(draw, command.pipeline);
    case 'scissorRect':
      return setGlCustomDrawScissorRect(draw, command.x, command.y, command.width, command.height);
    case 'stencilReference':
      return setGlCustomDrawStencilReference(draw, command.reference);
    case 'texture':
      return setGlCustomDrawTexture(draw, command.unit, command.view, command.sampler);
    case 'uniformBuffer':
      return setGlCustomDrawUniformBuffer(draw, command.binding, command.buffer, command.offset, command.size);
    case 'vertexBuffer':
      return setGlCustomDrawVertexBuffer(draw, command.slot, command.buffer, command.offset);
    case 'viewport':
      return setGlCustomDrawViewport(
        draw,
        command.x,
        command.y,
        command.width,
        command.height,
        command.minDepth,
        command.maxDepth,
      );
  }
}

function getGlCustomUniformOffsetAlignment(gl: GlContext): number {
  return Math.max(1, gl.getParameter(gl.UNIFORM_BUFFER_OFFSET_ALIGNMENT) as number);
}

// Binds `buffer` at uniform block binding `binding` in `bindings`, replacing that binding.
function recordGlCustomUniformBuffer(
  bindings: GlCustomDrawBindings,
  binding: number,
  buffer: GlCustomBuffer,
  offset: number,
  size: number,
): void {
  bindings.uniformBuffers = bindings.uniformBuffers.filter((known) => known.binding !== binding);
  bindings.uniformBuffers.push({ binding, buffer, offset, size });
}

// Binds `buffer` from `offset` at vertex buffer `slot` in `bindings`.
function recordGlCustomVertexBuffer(
  bindings: GlCustomDrawBindings,
  slot: number,
  buffer: GlCustomBuffer,
  offset: number,
): void {
  const slots = bindings.vertexBuffers;
  while (slots.length <= slot) slots.push(null);
  slots[slot] = { buffer, offset };
}

// Checks a batch: the bound state once, then each range's dynamic offsets and `canDraw` in order.
// Returns the first refused range, range 0 for a refusal of the whole batch, or -1 when it draws.
function findRefusedGlCustomDrawRange(
  bindings: Readonly<GlCustomDrawBindings>,
  alignment: number,
  count: number,
  dynamicOffsets: Readonly<ArrayLike<number>>,
  indexed: boolean,
  canDraw: (index: number) => boolean,
): number {
  if (count === 0) return -1;
  const uniforms = getSortedGlCustomUniformBuffers(bindings);
  const pipeline = bindings.pipeline;
  const stateBound =
    pipeline !== null &&
    pipeline.descriptor.vertexBuffers.every((_, slot) => (bindings.vertexBuffers[slot] ?? null) !== null) &&
    (!indexed || bindings.indexBuffer !== null);
  if (!stateBound || (dynamicOffsets.length !== 0 && dynamicOffsets.length !== count * uniforms.length)) return 0;
  for (let index = 0; index < count; index++) {
    const offsetsFit =
      dynamicOffsets.length === 0 ||
      uniforms.every((uniform, slot) => {
        const dynamic = dynamicOffsets[index * uniforms.length + slot];
        const offset = uniform.offset + dynamic;
        return (
          isUnsigned(dynamic) &&
          offset % alignment === 0 &&
          offset <= MAX_I32 &&
          offset + uniform.size <= uniform.buffer.size
        );
      });
    if (!offsetsFit || !canDraw(index)) return index;
  }
  return -1;
}

function getAddressModeValue(gl: GlContext, mode: GlCustomAddressMode): number {
  return mode === 'repeat' ? gl.REPEAT : mode === 'mirror-repeat' ? gl.MIRRORED_REPEAT : gl.CLAMP_TO_EDGE;
}

// The GL internal format an attachment texture stores: a renderable colour format, or a depth or stencil
// format; -1 for a block-compressed format.
function getAttachmentInternalFormat(gl: GlContext, format: GlCustomTextureFormat): number {
  const depthStencil = _depthStencilFormats.get(format);
  if (depthStencil !== undefined) return depthStencil(gl);
  return getTextureFormatValues(gl, format)?.[0] ?? -1;
}

function getBlendFactorValue(gl: GlContext, factor: GlCustomBlendFactor): number {
  switch (factor) {
    case 'zero':
      return gl.ZERO;
    case 'one':
      return gl.ONE;
    case 'src':
      return gl.SRC_COLOR;
    case 'one-minus-src':
      return gl.ONE_MINUS_SRC_COLOR;
    case 'src-alpha':
      return gl.SRC_ALPHA;
    case 'one-minus-src-alpha':
      return gl.ONE_MINUS_SRC_ALPHA;
    case 'dst':
      return gl.DST_COLOR;
    case 'one-minus-dst':
      return gl.ONE_MINUS_DST_COLOR;
    case 'dst-alpha':
      return gl.DST_ALPHA;
    case 'one-minus-dst-alpha':
      return gl.ONE_MINUS_DST_ALPHA;
    case 'src-alpha-saturated':
      return gl.SRC_ALPHA_SATURATE;
    case 'constant':
      return gl.CONSTANT_COLOR;
    case 'one-minus-constant':
      return gl.ONE_MINUS_CONSTANT_COLOR;
  }
}

function getBlendOperationValue(gl: GlContext, operation: GlCustomBlendOperation): number {
  switch (operation) {
    case 'add':
      return gl.FUNC_ADD;
    case 'subtract':
      return gl.FUNC_SUBTRACT;
    case 'reverse-subtract':
      return gl.FUNC_REVERSE_SUBTRACT;
    case 'min':
      return gl.MIN;
    case 'max':
      return gl.MAX;
  }
}

function getCompareValue(gl: GlContext, compare: GlCustomCompareFunction): number {
  switch (compare) {
    case 'always':
      return gl.ALWAYS;
    case 'less':
      return gl.LESS;
    case 'less-equal':
      return gl.LEQUAL;
    case 'greater':
      return gl.GREATER;
    case 'greater-equal':
      return gl.GEQUAL;
    case 'equal':
      return gl.EQUAL;
    case 'not-equal':
      return gl.NOTEQUAL;
    case 'never':
      return gl.NEVER;
  }
}

function getFilterValue(gl: GlContext, filter: GlCustomFilterMode): number {
  return filter === 'linear' ? gl.LINEAR : gl.NEAREST;
}

function getGlCustomDrawTargetSize(draw: GlCustomDraw): [width: number, height: number] | null {
  const state = getGlCustomDrawRenderState(draw);
  if (state === null) return null;
  const target = getGlRenderStateRuntime(state).currentRenderTarget;
  return target === null || target === undefined ? null : [target.width, target.height];
}

function getMinFilterValue(gl: GlContext, filter: GlCustomFilterMode, mipmapFilter: GlCustomFilterMode): number {
  if (filter === 'nearest') return mipmapFilter === 'nearest' ? gl.NEAREST_MIPMAP_NEAREST : gl.NEAREST_MIPMAP_LINEAR;
  return mipmapFilter === 'nearest' ? gl.LINEAR_MIPMAP_NEAREST : gl.LINEAR_MIPMAP_LINEAR;
}

// The bound uniform buffers in ascending binding order, the order dynamic offsets follow.
function getSortedGlCustomUniformBuffers(
  bindings: Readonly<GlCustomDrawBindings>,
): GlCustomDrawBindings['uniformBuffers'] {
  return [...bindings.uniformBuffers].sort((left, right) => left.binding - right.binding);
}

function getStencilOperationValue(gl: GlContext, operation: GlCustomStencilOperation): number {
  switch (operation) {
    case 'keep':
      return gl.KEEP;
    case 'zero':
      return gl.ZERO;
    case 'replace':
      return gl.REPLACE;
    case 'invert':
      return gl.INVERT;
    case 'increment-clamp':
      return gl.INCR;
    case 'decrement-clamp':
      return gl.DECR;
    case 'increment-wrap':
      return gl.INCR_WRAP;
    case 'decrement-wrap':
      return gl.DECR_WRAP;
  }
}

// WebGL 2 takes half-float texels as 16-bit words and float texels as 32-bit floats.
function getTexelView(bytes: Uint8Array, format: GlCustomTextureFormat): ArrayBufferView {
  if (format === 'rgba16float') return new Uint16Array(bytes.buffer, bytes.byteOffset, bytes.byteLength / 2);
  if (format === 'rgba32float') return new Float32Array(bytes.buffer, bytes.byteOffset, bytes.byteLength / 4);
  return bytes;
}

function getTextureBindingQuery(gl: GlContext, dimension: GlCustomTextureDimension): number {
  switch (dimension) {
    case '2d':
      return gl.TEXTURE_BINDING_2D;
    case '2d-array':
      return gl.TEXTURE_BINDING_2D_ARRAY;
    case 'cube':
      return gl.TEXTURE_BINDING_CUBE_MAP;
    case '3d':
      return gl.TEXTURE_BINDING_3D;
  }
}

// [internal format, pixel format, pixel type, bytes per texel]
function getTextureFormatValues(
  gl: GlContext,
  format: GlCustomTextureFormat,
): [internalFormat: number, format: number, type: number, texelSize: number] | null {
  switch (format) {
    case 'rgba8unorm':
      return [gl.RGBA8, gl.RGBA, gl.UNSIGNED_BYTE, 4];
    case 'rgba8unorm-srgb':
      return [gl.SRGB8_ALPHA8, gl.RGBA, gl.UNSIGNED_BYTE, 4];
    case 'rgba16float':
      return [gl.RGBA16F, gl.RGBA, gl.HALF_FLOAT, 8];
    case 'rgba32float':
      return [gl.RGBA32F, gl.RGBA, gl.FLOAT, 16];
    case 'r8unorm':
      return [gl.R8, gl.RED, gl.UNSIGNED_BYTE, 1];
    case 'rg8unorm':
      return [gl.RG8, gl.RG, gl.UNSIGNED_BYTE, 2];
    default:
      return null;
  }
}

// The GL internal format of a texture format, or -1 for a block-compressed format whose family the
// context does not report. Reading a compressed format enables its extension.
function getTextureInternalFormat(gl: GlContext, format: GlCustomTextureFormat): number {
  const compressed = _compressedTextureFormats.get(format);
  if (compressed === undefined) return getTextureFormatValues(gl, format)?.[0] ?? -1;
  if (!compressed.astcSrgb) return getGlCompressedTextureFormat(gl, compressed.container);
  // The container formats do not distinguish the sRGB form of an ASTC block, so read it off the
  // extension by the block's dimensions.
  const astc = gl.getExtension('WEBGL_compressed_texture_astc') as Record<string, number> | null;
  const value = astc?.[`COMPRESSED_SRGB8_ALPHA8_ASTC_${compressed.blockWidth}x${compressed.blockHeight}_KHR`];
  return typeof value === 'number' ? value : -1;
}

function getTextureTarget(gl: GlContext, dimension: GlCustomTextureDimension): number {
  switch (dimension) {
    case '2d':
      return gl.TEXTURE_2D;
    case '2d-array':
      return gl.TEXTURE_2D_ARRAY;
    case 'cube':
      return gl.TEXTURE_CUBE_MAP;
    case '3d':
      return gl.TEXTURE_3D;
  }
}

function getTopologyValue(gl: GlContext, topology: GlCustomPrimitiveTopology): number {
  switch (topology) {
    case 'triangle-list':
      return gl.TRIANGLES;
    case 'triangle-strip':
      return gl.TRIANGLE_STRIP;
    case 'line-list':
      return gl.LINES;
    case 'line-strip':
      return gl.LINE_STRIP;
    case 'point-list':
      return gl.POINTS;
  }
}

function getVertexFormatSize(format: GlCustomVertexFormat): number {
  const [count, kind] = VERTEX_FORMATS[format];
  return (
    count * (kind === 'byte' || kind === 'ubyte' ? 1 : kind === 'short' || kind === 'ushort' || kind === 'half' ? 2 : 4)
  );
}

// [component count, component type, normalized, integer]
function getVertexFormatValues(
  gl: GlContext,
  format: GlCustomVertexFormat,
): [size: number, type: number, normalized: boolean, integer: boolean] {
  const [count, kind, normalized, integer] = VERTEX_FORMATS[format];
  const types = {
    byte: gl.BYTE,
    float: gl.FLOAT,
    half: gl.HALF_FLOAT,
    int: gl.INT,
    short: gl.SHORT,
    ubyte: gl.UNSIGNED_BYTE,
    uint: gl.UNSIGNED_INT,
    ushort: gl.UNSIGNED_SHORT,
  };
  return [count, types[kind], normalized, integer];
}

// Binds `native` for one upload and restores every binding it touched. An index buffer binds as the
// element array of the default vertex array, so no vertex array the caller or Flight owns changes;
// any other buffer binds to the copy-write target, which no vertex array records.
function withGlCustomBufferBound(
  gl: GlContext,
  native: WebGLBuffer,
  index: boolean,
  upload: (target: number) => void,
): void {
  if (!index) {
    const previous = gl.getParameter(gl.COPY_WRITE_BUFFER_BINDING) as WebGLBuffer | null;
    gl.bindBuffer(gl.COPY_WRITE_BUFFER, native);
    upload(gl.COPY_WRITE_BUFFER);
    gl.bindBuffer(gl.COPY_WRITE_BUFFER, previous);
    return;
  }
  const previousArray = gl.getParameter(gl.VERTEX_ARRAY_BINDING) as WebGLVertexArrayObject | null;
  gl.bindVertexArray(null);
  const previous = gl.getParameter(gl.ELEMENT_ARRAY_BUFFER_BINDING) as WebGLBuffer | null;
  gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, native);
  upload(gl.ELEMENT_ARRAY_BUFFER);
  gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, previous);
  gl.bindVertexArray(previousArray);
}

function holdGlCustomObject(object: object): void {
  _holds.set(object, (_holds.get(object) ?? 0) + 1);
}

// GL ignores the factors of a min or max operation and WebGPU requires them to be one, so any other
// factor is refused to keep both backends identical.
function isBlendComponentValid(component: Readonly<GlCustomBlendComponent>): boolean {
  if (component.operation !== 'min' && component.operation !== 'max') return true;
  return component.srcFactor === 'one' && component.dstFactor === 'one';
}

// Whether the draw's target takes a caller stencil test: caller-owned, holding stencil, and under no clip.
function isGlCustomDrawCallerStencil(draw: GlCustomDraw): boolean {
  const state = getGlCustomDrawRenderState(draw);
  if (state === null) return false;
  const runtime = getGlRenderStateRuntime(state);
  const target = runtime.currentRenderTarget as Partial<GlTextureRenderTarget> | null | undefined;
  if (target?.callerOwned !== true || (runtime.currentMaskDepth ?? 0) !== 0) return false;
  const depth = target.callerAttachments?.[1]?.descriptor.format;
  return depth === 'stencil8' || depth === 'depth24plus-stencil8' || depth === 'depth32float-stencil8';
}

// Whether a non-empty region lies inside a texture's mip level.
function isGlCustomTextureRegionInside(
  texture: GlCustomTexture,
  mipLevel: number,
  origin: readonly [number, number, number],
  extent: readonly [number, number, number],
): boolean {
  const descriptor = texture.descriptor;
  if (!isUnsigned(mipLevel) || mipLevel >= descriptor.mipLevelCount) return false;
  if (!origin.every(isUnsigned) || !extent.every(isUnsigned) || extent.includes(0)) return false;
  const level = [
    Math.max(1, descriptor.width >> mipLevel),
    Math.max(1, descriptor.height >> mipLevel),
    descriptor.dimension === '3d'
      ? Math.max(1, descriptor.depthOrArrayLayers >> mipLevel)
      : descriptor.depthOrArrayLayers,
  ];
  return origin.every((start, axis) => start + extent[axis] <= level[axis]);
}

// Issues one checked non-indexed draw with the bound state.
function issueGlCustomDraw(draw: GlCustomDraw, range: Readonly<GlCustomDrawRange>): boolean {
  const bindings = getGlCustomDrawBindings(draw);
  const pipeline = bindings.pipeline;
  if (pipeline === null) return false;
  if (range.vertexCount === 0 || range.instanceCount === 0) return true;
  if (!bindGlCustomVertexInput(draw.gl, bindings, pipeline, 0, range.firstInstance)) return false;
  draw.gl.drawArraysInstanced(
    getTopologyValue(draw.gl, pipeline.descriptor.topology),
    range.firstVertex,
    range.vertexCount,
    range.instanceCount,
  );
  return true;
}

// Issues one checked indexed draw with the bound state.
function issueGlCustomIndexedDraw(draw: GlCustomDraw, range: Readonly<GlCustomIndexedDrawRange>): boolean {
  const bindings = getGlCustomDrawBindings(draw);
  const pipeline = bindings.pipeline;
  const index = bindings.indexBuffer;
  if (pipeline === null || index === null) return false;
  if (range.indexCount === 0 || range.instanceCount === 0) return true;
  const gl = draw.gl;
  if (!bindGlCustomVertexInput(gl, bindings, pipeline, range.baseVertex, range.firstInstance)) return false;
  gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, index.buffer.native);
  const indexSize = index.format === 'uint16' ? 2 : 4;
  gl.drawElementsInstanced(
    getTopologyValue(gl, pipeline.descriptor.topology),
    range.indexCount,
    index.format === 'uint16' ? gl.UNSIGNED_SHORT : gl.UNSIGNED_INT,
    index.offset + range.firstIndex * indexSize,
    range.instanceCount,
  );
  return true;
}

function isUnsigned(value: number): boolean {
  return Number.isInteger(value) && value >= 0 && value <= MAX_U32;
}

// Packs texels read as RGBA bytes or RGBA floats into a format's own texel layout.
function packGlCustomTexels(format: GlCustomTextureFormat, read: Uint8Array | Float32Array, out: Uint8Array): void {
  if (format === 'r8unorm' || format === 'rg8unorm') {
    const channels = format === 'r8unorm' ? 1 : 2;
    for (let texel = 0; texel * channels < out.length; texel++) {
      for (let channel = 0; channel < channels; channel++) out[texel * channels + channel] = read[texel * 4 + channel];
    }
  } else if (format === 'rgba16float') {
    const halves = new Uint16Array(out.buffer, out.byteOffset, out.length / 2);
    for (let index = 0; index < halves.length; index++) halves[index] = convertFloat32ToFloat16Bits(read[index]);
  } else {
    out.set(new Uint8Array(read.buffer, read.byteOffset, out.length));
  }
}

// Releases one hold and reports whether it was the last, so the caller deletes the GL name.
function releaseGlCustomObject(object: object): boolean {
  const holds = _holds.get(object);
  if (holds === undefined) return false;
  if (holds > 1) {
    _holds.set(object, holds - 1);
    return false;
  }
  _holds.delete(object);
  return true;
}

type VertexComponentKind = 'byte' | 'float' | 'half' | 'int' | 'short' | 'ubyte' | 'uint' | 'ushort';

const MAX_I32 = 0x7fffffff;
const MAX_U32 = 0xffffffff;
const TEXTURE_MAX_ANISOTROPY_EXT = 0x84fe;
const VERTEX_FORMATS: Record<
  GlCustomVertexFormat,
  readonly [count: number, kind: VertexComponentKind, normalized: boolean, integer: boolean]
> = {
  float16: [1, 'half', false, false],
  float16x2: [2, 'half', false, false],
  float16x4: [4, 'half', false, false],
  float32: [1, 'float', false, false],
  float32x2: [2, 'float', false, false],
  float32x3: [3, 'float', false, false],
  float32x4: [4, 'float', false, false],
  sint16: [1, 'short', false, true],
  sint16x2: [2, 'short', false, true],
  sint16x4: [4, 'short', false, true],
  sint32: [1, 'int', false, true],
  sint32x2: [2, 'int', false, true],
  sint32x3: [3, 'int', false, true],
  sint32x4: [4, 'int', false, true],
  sint8: [1, 'byte', false, true],
  sint8x2: [2, 'byte', false, true],
  sint8x4: [4, 'byte', false, true],
  snorm16: [1, 'short', true, false],
  snorm16x2: [2, 'short', true, false],
  snorm16x4: [4, 'short', true, false],
  snorm8: [1, 'byte', true, false],
  snorm8x2: [2, 'byte', true, false],
  snorm8x4: [4, 'byte', true, false],
  uint16: [1, 'ushort', false, true],
  uint16x2: [2, 'ushort', false, true],
  uint16x4: [4, 'ushort', false, true],
  uint32: [1, 'uint', false, true],
  uint32x2: [2, 'uint', false, true],
  uint32x3: [3, 'uint', false, true],
  uint32x4: [4, 'uint', false, true],
  uint8: [1, 'ubyte', false, true],
  uint8x2: [2, 'ubyte', false, true],
  uint8x4: [4, 'ubyte', false, true],
  unorm16: [1, 'ushort', true, false],
  unorm16x2: [2, 'ushort', true, false],
  unorm16x4: [4, 'ushort', true, false],
  unorm8: [1, 'ubyte', true, false],
  unorm8x2: [2, 'ubyte', true, false],
  unorm8x4: [4, 'ubyte', true, false],
};

// Whether a pipeline descriptor sets a stencil test, rather than the default that uses no stencil.
function usesGlCustomStencil(descriptor: Readonly<GlCustomRenderPipelineDescriptor>): boolean {
  const unused = (state: Readonly<GlCustomStencilFaceState>): boolean =>
    state.compare === 'always' &&
    state.failOperation === 'keep' &&
    state.depthFailOperation === 'keep' &&
    state.passOperation === 'keep';
  return !unused(descriptor.stencilFront) || !unused(descriptor.stencilBack) || descriptor.stencilWriteMask !== 0;
}

// Writes whole blocks of a block-compressed texture; see writeGlCustomTexture.
function writeGlCustomCompressedTexture(
  state: GlRenderState,
  texture: GlCustomTexture,
  mipLevel: number,
  origin: Readonly<[x: number, y: number, z: number]>,
  extent: Readonly<[width: number, height: number, depthOrLayers: number]>,
  level: Readonly<[width: number, height: number, depth: number]>,
  compressed: Readonly<GlCustomCompressedTextureFormat>,
  bytes: Readonly<Uint8Array>,
): boolean {
  const descriptor = texture.descriptor;
  const { blockHeight, blockSize, blockWidth } = compressed;
  const [levelWidth, levelHeight, levelDepth] = level;
  const [x, y, z] = origin;
  const [width, height, depth] = extent;
  const paddedWidth = Math.ceil(levelWidth / blockWidth) * blockWidth;
  const paddedHeight = Math.ceil(levelHeight / blockHeight) * blockHeight;
  if (x % blockWidth !== 0 || width % blockWidth !== 0 || y % blockHeight !== 0 || height % blockHeight !== 0) {
    return false;
  }
  if (x + width > paddedWidth || y + height > paddedHeight || z + depth > levelDepth) return false;
  const layerSize = (width / blockWidth) * (height / blockHeight) * blockSize;
  if (bytes.length !== layerSize * depth) return false;
  const gl = state.gl;
  const internalFormat = getTextureInternalFormat(gl, descriptor.format);
  if (internalFormat === -1) return false;
  const target = getTextureTarget(gl, descriptor.dimension);
  // GL takes the written size clipped to the level, so a region ending in a partial block names the
  // level's edge.
  const glWidth = Math.min(width, levelWidth - x);
  const glHeight = Math.min(height, levelHeight - y);
  const previous = gl.getParameter(getTextureBindingQuery(gl, descriptor.dimension)) as WebGLTexture | null;
  gl.bindTexture(target, texture.native);
  const blocks = bytes as Uint8Array;
  if (descriptor.dimension === '2d') {
    gl.compressedTexSubImage2D(target, mipLevel, x, y, glWidth, glHeight, internalFormat, blocks);
  } else if (descriptor.dimension === 'cube') {
    for (let face = 0; face < depth; face++) {
      gl.compressedTexSubImage2D(
        gl.TEXTURE_CUBE_MAP_POSITIVE_X + z + face,
        mipLevel,
        x,
        y,
        glWidth,
        glHeight,
        internalFormat,
        blocks.subarray(face * layerSize, (face + 1) * layerSize),
      );
    }
  } else {
    gl.compressedTexSubImage3D(target, mipLevel, x, y, z, glWidth, glHeight, depth, internalFormat, blocks);
  }
  gl.bindTexture(target, previous);
  return true;
}

const _destroyedPipelines = new WeakSet<GlCustomRenderPipeline>();
const _destroyedViews = new WeakSet<GlCustomTextureView>();
const _holds = new WeakMap<object, number>();

// A block-compressed texture format: the texture container format it uploads as (and whether it is the
// sRGB form of an ASTC block, which container formats do not distinguish), its block size in texels and
// bytes, and the compression family it needs.
interface GlCustomCompressedTextureFormat {
  readonly astcSrgb: boolean;
  readonly blockHeight: number;
  readonly blockSize: number;
  readonly blockWidth: number;
  readonly compression: GlCustomTextureCompression;
  readonly container: TextureContainerFormat;
}

const _compressedTextureFormats: ReadonlyMap<GlCustomTextureFormat, GlCustomCompressedTextureFormat> = new Map<
  GlCustomTextureFormat,
  GlCustomCompressedTextureFormat
>([
  [
    'bc1-rgba-unorm',
    { astcSrgb: false, blockHeight: 4, blockSize: 8, blockWidth: 4, compression: 's3tc', container: 'bc1' },
  ],
  [
    'bc1-rgba-unorm-srgb',
    { astcSrgb: false, blockHeight: 4, blockSize: 8, blockWidth: 4, compression: 's3tc', container: 'bc1Srgb' },
  ],
  [
    'bc2-rgba-unorm',
    { astcSrgb: false, blockHeight: 4, blockSize: 16, blockWidth: 4, compression: 's3tc', container: 'bc2' },
  ],
  [
    'bc2-rgba-unorm-srgb',
    { astcSrgb: false, blockHeight: 4, blockSize: 16, blockWidth: 4, compression: 's3tc', container: 'bc2Srgb' },
  ],
  [
    'bc3-rgba-unorm',
    { astcSrgb: false, blockHeight: 4, blockSize: 16, blockWidth: 4, compression: 's3tc', container: 'bc3' },
  ],
  [
    'bc3-rgba-unorm-srgb',
    { astcSrgb: false, blockHeight: 4, blockSize: 16, blockWidth: 4, compression: 's3tc', container: 'bc3Srgb' },
  ],
  [
    'bc4-r-unorm',
    { astcSrgb: false, blockHeight: 4, blockSize: 8, blockWidth: 4, compression: 'rgtc', container: 'bc4' },
  ],
  [
    'bc4-r-snorm',
    { astcSrgb: false, blockHeight: 4, blockSize: 8, blockWidth: 4, compression: 'rgtc', container: 'bc4Snorm' },
  ],
  [
    'bc5-rg-unorm',
    { astcSrgb: false, blockHeight: 4, blockSize: 16, blockWidth: 4, compression: 'rgtc', container: 'bc5' },
  ],
  [
    'bc5-rg-snorm',
    { astcSrgb: false, blockHeight: 4, blockSize: 16, blockWidth: 4, compression: 'rgtc', container: 'bc5Snorm' },
  ],
  [
    'bc6h-rgb-ufloat',
    { astcSrgb: false, blockHeight: 4, blockSize: 16, blockWidth: 4, compression: 'bptc', container: 'bc6hUfloat' },
  ],
  [
    'bc6h-rgb-float',
    { astcSrgb: false, blockHeight: 4, blockSize: 16, blockWidth: 4, compression: 'bptc', container: 'bc6hSfloat' },
  ],
  [
    'bc7-rgba-unorm',
    { astcSrgb: false, blockHeight: 4, blockSize: 16, blockWidth: 4, compression: 'bptc', container: 'bc7' },
  ],
  [
    'bc7-rgba-unorm-srgb',
    { astcSrgb: false, blockHeight: 4, blockSize: 16, blockWidth: 4, compression: 'bptc', container: 'bc7Srgb' },
  ],
  [
    'etc2-rgb8unorm',
    { astcSrgb: false, blockHeight: 4, blockSize: 8, blockWidth: 4, compression: 'etc', container: 'etc2Rgb' },
  ],
  [
    'etc2-rgb8unorm-srgb',
    { astcSrgb: false, blockHeight: 4, blockSize: 8, blockWidth: 4, compression: 'etc', container: 'etc2RgbSrgb' },
  ],
  [
    'etc2-rgb8a1unorm',
    { astcSrgb: false, blockHeight: 4, blockSize: 8, blockWidth: 4, compression: 'etc', container: 'etc2RgbA1' },
  ],
  [
    'etc2-rgb8a1unorm-srgb',
    { astcSrgb: false, blockHeight: 4, blockSize: 8, blockWidth: 4, compression: 'etc', container: 'etc2RgbA1Srgb' },
  ],
  [
    'etc2-rgba8unorm',
    { astcSrgb: false, blockHeight: 4, blockSize: 16, blockWidth: 4, compression: 'etc', container: 'etc2Rgba' },
  ],
  [
    'etc2-rgba8unorm-srgb',
    { astcSrgb: false, blockHeight: 4, blockSize: 16, blockWidth: 4, compression: 'etc', container: 'etc2RgbaSrgb' },
  ],
  [
    'eac-r11unorm',
    { astcSrgb: false, blockHeight: 4, blockSize: 8, blockWidth: 4, compression: 'etc', container: 'eacR11' },
  ],
  [
    'eac-r11snorm',
    { astcSrgb: false, blockHeight: 4, blockSize: 8, blockWidth: 4, compression: 'etc', container: 'eacR11Snorm' },
  ],
  [
    'eac-rg11unorm',
    { astcSrgb: false, blockHeight: 4, blockSize: 16, blockWidth: 4, compression: 'etc', container: 'eacRg11' },
  ],
  [
    'eac-rg11snorm',
    { astcSrgb: false, blockHeight: 4, blockSize: 16, blockWidth: 4, compression: 'etc', container: 'eacRg11Snorm' },
  ],
  [
    'astc-4x4-unorm',
    { astcSrgb: false, blockHeight: 4, blockSize: 16, blockWidth: 4, compression: 'astc', container: 'astc4x4' },
  ],
  [
    'astc-4x4-unorm-srgb',
    { astcSrgb: true, blockHeight: 4, blockSize: 16, blockWidth: 4, compression: 'astc', container: 'astc4x4' },
  ],
  [
    'astc-5x4-unorm',
    { astcSrgb: false, blockHeight: 4, blockSize: 16, blockWidth: 5, compression: 'astc', container: 'astc5x4' },
  ],
  [
    'astc-5x4-unorm-srgb',
    { astcSrgb: true, blockHeight: 4, blockSize: 16, blockWidth: 5, compression: 'astc', container: 'astc5x4' },
  ],
  [
    'astc-5x5-unorm',
    { astcSrgb: false, blockHeight: 5, blockSize: 16, blockWidth: 5, compression: 'astc', container: 'astc5x5' },
  ],
  [
    'astc-5x5-unorm-srgb',
    { astcSrgb: true, blockHeight: 5, blockSize: 16, blockWidth: 5, compression: 'astc', container: 'astc5x5' },
  ],
  [
    'astc-6x5-unorm',
    { astcSrgb: false, blockHeight: 5, blockSize: 16, blockWidth: 6, compression: 'astc', container: 'astc6x5' },
  ],
  [
    'astc-6x5-unorm-srgb',
    { astcSrgb: true, blockHeight: 5, blockSize: 16, blockWidth: 6, compression: 'astc', container: 'astc6x5' },
  ],
  [
    'astc-6x6-unorm',
    { astcSrgb: false, blockHeight: 6, blockSize: 16, blockWidth: 6, compression: 'astc', container: 'astc6x6' },
  ],
  [
    'astc-6x6-unorm-srgb',
    { astcSrgb: true, blockHeight: 6, blockSize: 16, blockWidth: 6, compression: 'astc', container: 'astc6x6' },
  ],
  [
    'astc-8x5-unorm',
    { astcSrgb: false, blockHeight: 5, blockSize: 16, blockWidth: 8, compression: 'astc', container: 'astc8x5' },
  ],
  [
    'astc-8x5-unorm-srgb',
    { astcSrgb: true, blockHeight: 5, blockSize: 16, blockWidth: 8, compression: 'astc', container: 'astc8x5' },
  ],
  [
    'astc-8x6-unorm',
    { astcSrgb: false, blockHeight: 6, blockSize: 16, blockWidth: 8, compression: 'astc', container: 'astc8x6' },
  ],
  [
    'astc-8x6-unorm-srgb',
    { astcSrgb: true, blockHeight: 6, blockSize: 16, blockWidth: 8, compression: 'astc', container: 'astc8x6' },
  ],
  [
    'astc-8x8-unorm',
    { astcSrgb: false, blockHeight: 8, blockSize: 16, blockWidth: 8, compression: 'astc', container: 'astc8x8' },
  ],
  [
    'astc-8x8-unorm-srgb',
    { astcSrgb: true, blockHeight: 8, blockSize: 16, blockWidth: 8, compression: 'astc', container: 'astc8x8' },
  ],
  [
    'astc-10x5-unorm',
    { astcSrgb: false, blockHeight: 5, blockSize: 16, blockWidth: 10, compression: 'astc', container: 'astc10x5' },
  ],
  [
    'astc-10x5-unorm-srgb',
    { astcSrgb: true, blockHeight: 5, blockSize: 16, blockWidth: 10, compression: 'astc', container: 'astc10x5' },
  ],
  [
    'astc-10x6-unorm',
    { astcSrgb: false, blockHeight: 6, blockSize: 16, blockWidth: 10, compression: 'astc', container: 'astc10x6' },
  ],
  [
    'astc-10x6-unorm-srgb',
    { astcSrgb: true, blockHeight: 6, blockSize: 16, blockWidth: 10, compression: 'astc', container: 'astc10x6' },
  ],
  [
    'astc-10x8-unorm',
    { astcSrgb: false, blockHeight: 8, blockSize: 16, blockWidth: 10, compression: 'astc', container: 'astc10x8' },
  ],
  [
    'astc-10x8-unorm-srgb',
    { astcSrgb: true, blockHeight: 8, blockSize: 16, blockWidth: 10, compression: 'astc', container: 'astc10x8' },
  ],
  [
    'astc-10x10-unorm',
    { astcSrgb: false, blockHeight: 10, blockSize: 16, blockWidth: 10, compression: 'astc', container: 'astc10x10' },
  ],
  [
    'astc-10x10-unorm-srgb',
    { astcSrgb: true, blockHeight: 10, blockSize: 16, blockWidth: 10, compression: 'astc', container: 'astc10x10' },
  ],
  [
    'astc-12x10-unorm',
    { astcSrgb: false, blockHeight: 10, blockSize: 16, blockWidth: 12, compression: 'astc', container: 'astc12x10' },
  ],
  [
    'astc-12x10-unorm-srgb',
    { astcSrgb: true, blockHeight: 10, blockSize: 16, blockWidth: 12, compression: 'astc', container: 'astc12x10' },
  ],
  [
    'astc-12x12-unorm',
    { astcSrgb: false, blockHeight: 12, blockSize: 16, blockWidth: 12, compression: 'astc', container: 'astc12x12' },
  ],
  [
    'astc-12x12-unorm-srgb',
    { astcSrgb: true, blockHeight: 12, blockSize: 16, blockWidth: 12, compression: 'astc', container: 'astc12x12' },
  ],
]);

// The depth and stencil formats, which only attachment textures take, and their GL internal formats.
const _depthStencilFormats: ReadonlyMap<GlCustomTextureFormat, (gl: GlContext) => number> = new Map<
  GlCustomTextureFormat,
  (gl: GlContext) => number
>([
  ['depth16unorm', (gl) => gl.DEPTH_COMPONENT16],
  ['depth24plus', (gl) => gl.DEPTH_COMPONENT24],
  ['depth24plus-stencil8', (gl) => gl.DEPTH24_STENCIL8],
  ['depth32float', (gl) => gl.DEPTH_COMPONENT32F],
  ['depth32float-stencil8', (gl) => gl.DEPTH32F_STENCIL8],
  ['stencil8', (gl) => gl.STENCIL_INDEX8],
]);

// The stencil face state of a pipeline that uses no stencil.
const _unusedStencilFace: Readonly<GlCustomStencilFaceState> = {
  compare: 'always',
  depthFailOperation: 'keep',
  failOperation: 'keep',
  passOperation: 'keep',
};

// Scratch views for reading a float's bits.
const _float32 = new Float32Array(1);
const _uint32 = new Uint32Array(_float32.buffer);

// One command a recorder holds, replayed through its immediate command.
type GlCustomDrawCommand =
  | { kind: 'blendConstant'; alpha: number; blue: number; green: number; red: number }
  | ({ kind: 'draw' } & GlCustomDrawRange)
  | { kind: 'drawBatch'; dynamicOffsets: number[]; ranges: GlCustomDrawRange[] }
  | ({ kind: 'drawIndexed' } & GlCustomIndexedDrawRange)
  | { kind: 'drawIndexedBatch'; dynamicOffsets: number[]; ranges: GlCustomIndexedDrawRange[] }
  | { kind: 'indexBuffer'; buffer: GlCustomBuffer; format: GlCustomIndexFormat; offset: number }
  | { kind: 'pipeline'; pipeline: GlCustomRenderPipeline }
  | { kind: 'scissorRect'; height: number; width: number; x: number; y: number }
  | { kind: 'stencilReference'; reference: number }
  | { kind: 'texture'; sampler: GlCustomSampler; unit: number; view: GlCustomTextureView }
  | { kind: 'uniformBuffer'; binding: number; buffer: GlCustomBuffer; offset: number; size: number }
  | { kind: 'vertexBuffer'; buffer: GlCustomBuffer; offset: number; slot: number }
  | {
      kind: 'viewport';
      height: number;
      maxDepth: number;
      minDepth: number;
      width: number;
      x: number;
      y: number;
    };

// A recorder's recording, and the pass, limits and target its commands are checked against.
type GlCustomDrawRecording = {
  bindings: GlCustomDrawBindings;
  readonly callerStencil: boolean;
  commands: GlCustomDrawCommand[];
  readonly maxTextureUnits: number;
  readonly maxUniformBindings: number;
  readonly maxVertexAttributes: number;
  // The pass and its context serial at creation: a pooled pass handle reused by a later pass is refused.
  readonly pass: GlRenderPass | null;
  readonly passSerial: number;
  readonly targetSize: readonly [width: number, height: number] | null;
  readonly uniformOffsetAlignment: number;
};

const _recorders = new WeakMap<GlCustomDrawRecorder, GlCustomDrawRecording>();
