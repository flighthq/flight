import type {
  GlCustomBlendFactor,
  GlCustomBlendOperation,
  GlCustomBlendState,
  GlCustomCompareFunction,
  GlCustomCullMode,
  GlCustomFrontFace,
  GlCustomPrimitiveTopology,
  GlCustomRenderPipelineDescriptor as GlCustomRenderPipelineDescriptorRaw,
  GlCustomShaderProgram as GlCustomShaderProgramRaw,
  GlCustomStencilFace,
  GlCustomStencilFaceState,
  GlCustomStencilOperation,
  GlCustomVertexBufferLayout,
  GlCustomVertexFormat,
  GlCustomVertexStepMode,
} from '@flighthq/render-gl/contract';
import {
  appendGlCustomRenderPipelineTextureUnit,
  appendGlCustomRenderPipelineUniformBlock,
  appendGlCustomRenderPipelineVertexAttribute,
  appendGlCustomRenderPipelineVertexBuffer,
  createGlCustomRenderPipelineDescriptor,
  setGlCustomRenderPipelineBlend,
  setGlCustomRenderPipelineColorWriteMask,
  setGlCustomRenderPipelineDepth,
  setGlCustomRenderPipelinePrimitive,
  setGlCustomRenderPipelineStencilFace,
  setGlCustomRenderPipelineStencilMasks,
} from '@flighthq/render-gl/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { GlCustomShaderProgram } from './glCustomShaderProgram.ts';

export class GlCustomRenderPipelineDescriptor extends Entity {
  declare readonly raw: GlCustomRenderPipelineDescriptorRaw;

  constructor(raw: GlCustomRenderPipelineDescriptorRaw) {
    super(raw);
  }

  static create(program: GlCustomShaderProgram | GlCustomShaderProgramRaw): GlCustomRenderPipelineDescriptor {
    return new GlCustomRenderPipelineDescriptor(
      createGlCustomRenderPipelineDescriptor(program instanceof Entity ? program.raw : program),
    );
  }

  static override from(raw: GlCustomRenderPipelineDescriptorRaw): GlCustomRenderPipelineDescriptor {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new GlCustomRenderPipelineDescriptor(raw);
    if (wrapper instanceof GlCustomRenderPipelineDescriptor) return wrapper;
    throw new TypeError('Cannot create GlCustomRenderPipelineDescriptor: the entity already has a different wrapper');
  }

  get blend(): GlCustomBlendState | null {
    return this.raw.blend;
  }

  set blend(value: GlCustomBlendState | null) {
    this.raw.blend = value;
  }

  get colorWriteMask(): number {
    return this.raw.colorWriteMask;
  }

  set colorWriteMask(value: number) {
    this.raw.colorWriteMask = value;
  }

  get cullMode(): GlCustomCullMode {
    return this.raw.cullMode;
  }

  set cullMode(value: GlCustomCullMode) {
    this.raw.cullMode = value;
  }

  get depthCompare(): GlCustomCompareFunction {
    return this.raw.depthCompare;
  }

  set depthCompare(value: GlCustomCompareFunction) {
    this.raw.depthCompare = value;
  }

  get depthWrite(): boolean {
    return this.raw.depthWrite;
  }

  set depthWrite(value: boolean) {
    this.raw.depthWrite = value;
  }

  get frontFace(): GlCustomFrontFace {
    return this.raw.frontFace;
  }

  set frontFace(value: GlCustomFrontFace) {
    this.raw.frontFace = value;
  }

  get program(): GlCustomShaderProgram {
    const raw = this.raw.program;
    return GlCustomShaderProgram.from(raw);
  }

  set program(value: GlCustomShaderProgram | GlCustomShaderProgramRaw) {
    this.raw.program = value instanceof Entity ? value.raw : value;
  }

  get stencilBack(): GlCustomStencilFaceState {
    return this.raw.stencilBack;
  }

  set stencilBack(value: GlCustomStencilFaceState) {
    this.raw.stencilBack = value;
  }

  get stencilFront(): GlCustomStencilFaceState {
    return this.raw.stencilFront;
  }

  set stencilFront(value: GlCustomStencilFaceState) {
    this.raw.stencilFront = value;
  }

  get stencilReadMask(): number {
    return this.raw.stencilReadMask;
  }

  set stencilReadMask(value: number) {
    this.raw.stencilReadMask = value;
  }

  get stencilWriteMask(): number {
    return this.raw.stencilWriteMask;
  }

  set stencilWriteMask(value: number) {
    this.raw.stencilWriteMask = value;
  }

  get textureUnits(): [name: string, unit: number][] {
    return this.raw.textureUnits;
  }

  set textureUnits(value: [name: string, unit: number][]) {
    this.raw.textureUnits = value;
  }

  get topology(): GlCustomPrimitiveTopology {
    return this.raw.topology;
  }

  set topology(value: GlCustomPrimitiveTopology) {
    this.raw.topology = value;
  }

  get uniformBlocks(): [name: string, binding: number][] {
    return this.raw.uniformBlocks;
  }

  set uniformBlocks(value: [name: string, binding: number][]) {
    this.raw.uniformBlocks = value;
  }

  get vertexBuffers(): GlCustomVertexBufferLayout[] {
    return this.raw.vertexBuffers;
  }

  set vertexBuffers(value: GlCustomVertexBufferLayout[]) {
    this.raw.vertexBuffers = value;
  }

  appendTextureUnit(name: string, unit: number): boolean {
    return appendGlCustomRenderPipelineTextureUnit(this.raw, name, unit);
  }

  appendUniformBlock(name: string, binding: number): boolean {
    return appendGlCustomRenderPipelineUniformBlock(this.raw, name, binding);
  }

  appendVertexAttribute(format: GlCustomVertexFormat, offset: number, shaderLocation: number): boolean {
    return appendGlCustomRenderPipelineVertexAttribute(this.raw, format, offset, shaderLocation);
  }

  appendVertexBuffer(stride: number, stepMode: GlCustomVertexStepMode): boolean {
    return appendGlCustomRenderPipelineVertexBuffer(this.raw, stride, stepMode);
  }

  setBlend(
    colorSrcFactor: GlCustomBlendFactor,
    colorDstFactor: GlCustomBlendFactor,
    colorOperation: GlCustomBlendOperation,
    alphaSrcFactor: GlCustomBlendFactor,
    alphaDstFactor: GlCustomBlendFactor,
    alphaOperation: GlCustomBlendOperation,
  ): boolean {
    return setGlCustomRenderPipelineBlend(
      this.raw,
      colorSrcFactor,
      colorDstFactor,
      colorOperation,
      alphaSrcFactor,
      alphaDstFactor,
      alphaOperation,
    );
  }

  setColorWriteMask(mask: number): boolean {
    return setGlCustomRenderPipelineColorWriteMask(this.raw, mask);
  }

  setDepth(write: boolean, compare: GlCustomCompareFunction): boolean {
    return setGlCustomRenderPipelineDepth(this.raw, write, compare);
  }

  setPrimitive(topology: GlCustomPrimitiveTopology, cullMode: GlCustomCullMode, frontFace: GlCustomFrontFace): boolean {
    return setGlCustomRenderPipelinePrimitive(this.raw, topology, cullMode, frontFace);
  }

  setStencilFace(
    face: GlCustomStencilFace,
    compare: GlCustomCompareFunction,
    failOperation: GlCustomStencilOperation,
    depthFailOperation: GlCustomStencilOperation,
    passOperation: GlCustomStencilOperation,
  ): boolean {
    return setGlCustomRenderPipelineStencilFace(
      this.raw,
      face,
      compare,
      failOperation,
      depthFailOperation,
      passOperation,
    );
  }

  setStencilMasks(readMask: number, writeMask: number): boolean {
    return setGlCustomRenderPipelineStencilMasks(this.raw, readMask, writeMask);
  }
}
