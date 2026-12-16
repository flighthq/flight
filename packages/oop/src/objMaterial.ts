import type { ImportDiagnostic as ImportDiagnosticRaw } from '@flighthq/importdiagnostics/contract';
import type { ObjMaterial as ObjMaterialRaw } from '@flighthq/scene3d-formats/contract';
import { objMaterialToBlinnPhong, objMaterialToStandardPbr } from '@flighthq/scene3d-formats/contract';
import type { Scene3DDocument } from '@flighthq/scene3d/contract';

import { BlinnPhongMaterial } from './blinnPhongMaterial.ts';
import { Entity, getEntityWrapperAs } from './entity.ts';
import { StandardPbrMaterial } from './standardPbrMaterial.ts';

export class ObjMaterial extends Entity {
  declare readonly raw: ObjMaterialRaw;

  constructor(raw: ObjMaterialRaw) {
    super(raw);
  }

  static override from(raw: ObjMaterialRaw): ObjMaterial {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new ObjMaterial(raw);
    if (wrapper instanceof ObjMaterial) return wrapper;
    throw new TypeError('Cannot create ObjMaterial: the entity already has a different wrapper');
  }

  get ambient(): readonly [number, number, number] {
    return this.raw.ambient;
  }

  set ambient(value: readonly [number, number, number]) {
    this.raw.ambient = value;
  }

  get anisotropy(): number | null {
    return this.raw.anisotropy;
  }

  set anisotropy(value: number | null) {
    this.raw.anisotropy = value;
  }

  get anisotropyRotation(): number | null {
    return this.raw.anisotropyRotation;
  }

  set anisotropyRotation(value: number | null) {
    this.raw.anisotropyRotation = value;
  }

  get clearcoat(): number | null {
    return this.raw.clearcoat;
  }

  set clearcoat(value: number | null) {
    this.raw.clearcoat = value;
  }

  get clearcoatRoughness(): number | null {
    return this.raw.clearcoatRoughness;
  }

  set clearcoatRoughness(value: number | null) {
    this.raw.clearcoatRoughness = value;
  }

  get diffuse(): readonly [number, number, number] {
    return this.raw.diffuse;
  }

  set diffuse(value: readonly [number, number, number]) {
    this.raw.diffuse = value;
  }

  get dissolve(): number {
    return this.raw.dissolve;
  }

  set dissolve(value: number) {
    this.raw.dissolve = value;
  }

  get emissive(): readonly [number, number, number] | null {
    return this.raw.emissive;
  }

  set emissive(value: readonly [number, number, number] | null) {
    this.raw.emissive = value;
  }

  get illumination(): number {
    return this.raw.illumination;
  }

  set illumination(value: number) {
    this.raw.illumination = value;
  }

  get mapAmbient(): string | null {
    return this.raw.mapAmbient;
  }

  set mapAmbient(value: string | null) {
    this.raw.mapAmbient = value;
  }

  get mapBump(): string | null {
    return this.raw.mapBump;
  }

  set mapBump(value: string | null) {
    this.raw.mapBump = value;
  }

  get mapDiffuse(): string | null {
    return this.raw.mapDiffuse;
  }

  set mapDiffuse(value: string | null) {
    this.raw.mapDiffuse = value;
  }

  get mapDissolve(): string | null {
    return this.raw.mapDissolve;
  }

  set mapDissolve(value: string | null) {
    this.raw.mapDissolve = value;
  }

  get mapEmissive(): string | null {
    return this.raw.mapEmissive;
  }

  set mapEmissive(value: string | null) {
    this.raw.mapEmissive = value;
  }

  get mapMetallic(): string | null {
    return this.raw.mapMetallic;
  }

  set mapMetallic(value: string | null) {
    this.raw.mapMetallic = value;
  }

  get mapNormal(): string | null {
    return this.raw.mapNormal;
  }

  set mapNormal(value: string | null) {
    this.raw.mapNormal = value;
  }

  get mapRoughness(): string | null {
    return this.raw.mapRoughness;
  }

  set mapRoughness(value: string | null) {
    this.raw.mapRoughness = value;
  }

  get mapSpecular(): string | null {
    return this.raw.mapSpecular;
  }

  set mapSpecular(value: string | null) {
    this.raw.mapSpecular = value;
  }

  get metallic(): number | null {
    return this.raw.metallic;
  }

  set metallic(value: number | null) {
    this.raw.metallic = value;
  }

  get name(): string {
    return this.raw.name;
  }

  set name(value: string) {
    this.raw.name = value;
  }

  get roughness(): number | null {
    return this.raw.roughness;
  }

  set roughness(value: number | null) {
    this.raw.roughness = value;
  }

  get sheen(): number | null {
    return this.raw.sheen;
  }

  set sheen(value: number | null) {
    this.raw.sheen = value;
  }

  get specular(): readonly [number, number, number] {
    return this.raw.specular;
  }

  set specular(value: readonly [number, number, number]) {
    this.raw.specular = value;
  }

  get specularExponent(): number {
    return this.raw.specularExponent;
  }

  set specularExponent(value: number) {
    this.raw.specularExponent = value;
  }

  toBlinnPhong(document: Scene3DDocument, diagnostics: ImportDiagnosticRaw[] | undefined): BlinnPhongMaterial {
    return BlinnPhongMaterial.from(objMaterialToBlinnPhong(this.raw, document, diagnostics));
  }

  toStandardPbr(document: Scene3DDocument, diagnostics: ImportDiagnosticRaw[] | undefined): StandardPbrMaterial {
    return StandardPbrMaterial.from(objMaterialToStandardPbr(this.raw, document, diagnostics));
  }
}
