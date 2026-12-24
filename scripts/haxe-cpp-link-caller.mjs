// Writes a Haxe program that calls, through hxcpp, every native facade and every record field accessor
// the generated bindings declare, so `scripts/check-haxe-cpp-link.sh` can compile it to C++ and link
// it against the built flight-ffi library.
//
// A Haxe type-check cannot see a wrong hxcpp carrier: `Dynamic` and `cpp.Star<cpp.Void>` unify with a
// typed pointer, and only the C++ compiler, which converts no `void *` to a typed pointer, rejects the
// call. Every call sits in a branch the program never takes, so nothing runs against null arguments;
// the compile and the link are the check.
//
// Usage: node scripts/haxe-cpp-link-caller.mjs <generated-dir> <out-dir> <ffi-include-dir> <ffi-library-dir>

import { existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

const CALLS_PER_FUNCTION = 200;

export function getArgumentLiteral(type) {
  const ty = getCppType(type).trim();
  if (ty.startsWith('Null<')) return 'null';
  switch (ty) {
    case 'Int':
    case 'UInt':
    case 'haxe.Int64':
      return '0';
    case 'Float':
    case 'Single':
      return '0.0';
    case 'Bool':
      return 'false';
    case 'String':
    case 'Dynamic':
      return 'null';
  }
  if (ty.startsWith('cpp.')) return 'null';
  // An SDK abstract or enum: its own type decides what null means on hxcpp.
  return 'cast null';
}

// The type a parameter has on hxcpp: the `#if cpp` branch of a per-target type, else the type itself.
export function getCppType(type) {
  const match = /#if cpp\s+(.*?)\s+#else\b/.exec(type);
  return match === null ? type : match[1];
}

// The native facades of one generated `flight/<Module>.hx`: each `extern inline function` whose body
// calls a `flight._cpp._fn` extern, with its parameter types.
export function getNativeFacades(source) {
  const facades = [];
  const lines = source.split('\n');
  for (let index = 0; index < lines.length; index++) {
    const declaration = /^extern inline function (\w+)\((.*)\):.+ \{$/.exec(lines[index]);
    if (declaration === null) continue;
    let native = false;
    for (let body = index + 1; body < lines.length && lines[body] !== '}'; body++) {
      if (lines[body].includes('flight._cpp._fn.')) native = true;
    }
    if (!native) continue;
    facades.push({ name: declaration[1], params: splitParameters(declaration[2]).map(getParameterType) });
  }
  return facades;
}

// The header section guards (`#ifdef FLIGHT_...`) the generated bindings name. A host section's
// declarations exist only where its guard is defined, so the C++ build defines exactly the sections the
// bindings were generated for, as a C consumer opting into them does.
export function getSectionGuards(header, generatedSources) {
  const guards = new Set([...header.matchAll(/^#ifdef (FLIGHT_[A-Z0-9_]+)$/gm)].map((match) => match[1]));
  return [...guards].filter((guard) => generatedSources.some((source) => source.includes(guard))).sort();
}

// The field properties of one generated `flight/_cpp/<Record>.hx` whose accessors cross the C surface.
export function getRecordProperties(source) {
  const record = /^abstract (\w+)\(/m.exec(source);
  if (record === null || !source.includes('_Ffi {')) return null;
  const properties = [...source.matchAll(/public var (\w+)\((get|null), (set|null|never)\):/g)].map((match) => ({
    name: match[1],
    get: match[2] === 'get',
    set: match[3] === 'set',
  }));
  return { name: record[1], properties };
}

export function renderCaller(calls, includeDir, libraryDir, guards = []) {
  const chunks = [];
  for (let start = 0; start < calls.length; start += CALLS_PER_FUNCTION) {
    chunks.push(calls.slice(start, start + CALLS_PER_FUNCTION));
  }
  const header = join(includeDir, 'flight_ffi.h');
  const defines = guards.map((guard) => `<compilerflag value='-D${guard}'/>`).join('');
  return `@:buildXml("<files id='haxe'>${defines}<compilerflag value='-I${includeDir}'/><compilerflag value='-include'/><compilerflag value='${header}'/></files><target id='haxe'><lib name='-L${libraryDir}'/><lib name='-lflight_ffi'/><flag value='-Wl,-rpath,${libraryDir}'/></target>")
class CppLinkCaller {
	static function main() {
		// Never taken: the calls are compiled and linked, not run.
		if (Sys.args().length == 7919) {
${chunks.map((_, index) => `\t\t\tcalls${index}();`).join('\n')}
		}
		Sys.println("HXCPP_LINK_OK calls=${calls.length}");
	}
${chunks
  .map(
    (chunk, index) => `
	static function calls${index}():Void {
${chunk.map((call) => `\t\t${call}`).join('\n')}
	}`,
  )
  .join('\n')}
}
`;
}

function getParameterType(param) {
  const colon = param.indexOf(':');
  return colon === -1 ? 'Dynamic' : param.slice(colon + 1).trim();
}

// Splits a parameter list on its top-level commas, outside `<...>` and `#if ... #end`.
function splitParameters(list) {
  const params = [];
  let depth = 0;
  let current = '';
  for (let index = 0; index < list.length; index++) {
    const char = list[index];
    if (list.startsWith('#if', index)) depth++;
    if (list.startsWith('#end', index)) depth--;
    if (char === '<') depth++;
    if (char === '>' && list[index - 1] !== '-') depth--;
    if (char === ',' && depth === 0) {
      params.push(current.trim());
      current = '';
      continue;
    }
    current += char;
  }
  if (current.trim() !== '') params.push(current.trim());
  return params;
}

function main([generatedDir, outDir, includeDir, libraryDir]) {
  if (libraryDir === undefined) {
    console.error('usage: haxe-cpp-link-caller.mjs <generated-dir> <out-dir> <ffi-include-dir> <ffi-library-dir>');
    process.exit(1);
  }
  const flightDir = join(generatedDir, 'flight');
  // A JavaScript-only facade is a compile error on every native target by design.
  const jsOnlyList = join(generatedDir, 'flight-js-only-facades.txt');
  const jsOnly = new Set(existsSync(jsOnlyList) ? readFileSync(jsOnlyList, 'utf8').split('\n').filter(Boolean) : []);
  const calls = [];
  const sources = [];
  let facadeCount = 0;
  for (const file of readdirSync(flightDir)
    .filter((name) => name.endsWith('.hx'))
    .sort()) {
    const module = file.slice(0, -3);
    if (jsOnly.has(`flight.${module}`)) continue;
    const source = readFileSync(join(flightDir, file), 'utf8');
    sources.push(source);
    for (const facade of getNativeFacades(source)) {
      calls.push(`flight.${module}.${facade.name}(${facade.params.map(getArgumentLiteral).join(', ')});`);
      facadeCount++;
    }
  }
  let accessorCount = 0;
  const cppDir = join(flightDir, '_cpp');
  for (const file of readdirSync(cppDir)
    .filter((name) => name.endsWith('.hx'))
    .sort()) {
    const record = getRecordProperties(readFileSync(join(cppDir, file), 'utf8'));
    if (record === null) continue;
    for (const property of record.properties) {
      const local = `flight._cpp.${record.name}`;
      if (property.get) {
        calls.push(`{ var record:${local} = null; var value = record.${property.name}; }`);
        accessorCount++;
      }
      if (property.set) {
        calls.push(`{ var record:${local} = null; record.${property.name} = cast null; }`);
        accessorCount++;
      }
    }
  }
  const guards = getSectionGuards(readFileSync(join(includeDir, 'flight_ffi.h'), 'utf8'), sources);
  mkdirSync(outDir, { recursive: true });
  writeFileSync(join(outDir, 'CppLinkCaller.hx'), renderCaller(calls, includeDir, libraryDir, guards));
  console.log(
    `wrote ${facadeCount} facade calls and ${accessorCount} record accessor calls; sections: ${guards.join(' ') || 'none'}`,
  );
}

if (process.argv[1]?.endsWith('haxe-cpp-link-caller.mjs')) main(process.argv.slice(2));
