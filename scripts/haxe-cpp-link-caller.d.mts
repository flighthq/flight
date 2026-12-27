export interface HaxeNativeFacade {
  name: string;
  params: string[];
}

export interface HaxeRecordProperties {
  name: string;
  properties: HaxeRecordProperty[];
}

export interface HaxeRecordProperty {
  get: boolean;
  name: string;
  set: boolean;
}

export function getArgumentLiteral(type: string): string;
export function getCppType(type: string): string;
export function getNativeFacades(source: string): HaxeNativeFacade[];
export function getRecordProperties(source: string): HaxeRecordProperties | null;
export function getSectionGuards(header: string, generatedSources: readonly string[]): string[];
export function renderCaller(
  calls: readonly string[],
  includeDir: string,
  libraryDir: string,
  guards?: readonly string[],
): string;
