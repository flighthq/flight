import { AMF_NESTING_LIMIT } from './internal.ts';
import type { AmfMember, AmfValue } from './types.ts';

// The object or array an AMF0 `Reference` with `index` names, within the scope rooted at `root`: the value
// decodeAmf0Value returned, or the value an AMF0 encode starts from. Objects and arrays are counted in the
// order they are written, each before its members; a `Switch` starts its own AMF3 scope and is not
// entered. Returns null when the scope holds fewer values.
export function getAmf0ReferenceTarget(root: Readonly<AmfValue>, index: number): Readonly<AmfValue> | null {
  return findAmfReferenceTarget(root, { remaining: index }, false, 0);
}

// The complex value an AMF3 `Reference` with `index` names, within the scope rooted at `root`: the value
// decodeAmf3Value returned, or the value a `Switch` holds. Arrays, objects, dates, XML documents, XML,
// byte arrays, vectors and dictionaries are counted in the order they are written, each before its
// members. Returns null when the scope holds fewer values.
export function getAmf3ReferenceTarget(root: Readonly<AmfValue>, index: number): Readonly<AmfValue> | null {
  return findAmfReferenceTarget(root, { remaining: index }, true, 0);
}

interface AmfReferenceWalk {
  remaining: number;
}

function findAmfMemberTarget(
  members: readonly Readonly<AmfMember>[],
  walk: AmfReferenceWalk,
  isAmf3: boolean,
  depth: number,
): Readonly<AmfValue> | null {
  for (const member of members) {
    const target = findAmfReferenceTarget(member.value, walk, isAmf3, depth);
    if (target !== null) return target;
  }
  return null;
}

// A pre-order walk that counts each value the scope's reference table holds, returning the one that
// brings `remaining` to zero.
function findAmfReferenceTarget(
  value: Readonly<AmfValue>,
  walk: AmfReferenceWalk,
  isAmf3: boolean,
  depth: number,
): Readonly<AmfValue> | null {
  if (depth > AMF_NESTING_LIMIT || !isAmfReferenceTableValue(value, isAmf3)) return null;
  if (walk.remaining === 0) return value;
  walk.remaining -= 1;
  const next = depth + 1;
  switch (value.kind) {
    case 'Array':
      return (
        findAmfMemberTarget(value.value.associative, walk, isAmf3, next) ??
        findAmfValueTarget(value.value.dense, walk, isAmf3, next)
      );
    case 'Object':
      return (
        findAmfMemberTarget(value.value.sealedMembers, walk, isAmf3, next) ??
        findAmfMemberTarget(value.value.dynamicMembers, walk, isAmf3, next)
      );
    case 'ObjectVector':
      return findAmfValueTarget(value.value.values, walk, isAmf3, next);
    case 'Dictionary':
      for (const entry of value.value.entries) {
        const target =
          findAmfReferenceTarget(entry.key, walk, isAmf3, next) ??
          findAmfReferenceTarget(entry.value, walk, isAmf3, next);
        if (target !== null) return target;
      }
      return null;
    default:
      return null;
  }
}

function findAmfValueTarget(
  values: readonly Readonly<AmfValue>[],
  walk: AmfReferenceWalk,
  isAmf3: boolean,
  depth: number,
): Readonly<AmfValue> | null {
  for (const item of values) {
    const target = findAmfReferenceTarget(item, walk, isAmf3, depth);
    if (target !== null) return target;
  }
  return null;
}

// Whether the value takes a reference-table entry: objects and arrays in AMF0, and in AMF3 also dates,
// XML, byte arrays, vectors and dictionaries.
function isAmfReferenceTableValue(value: Readonly<AmfValue>, isAmf3: boolean): boolean {
  switch (value.kind) {
    case 'Array':
    case 'Object':
      return true;
    case 'Date':
    case 'XmlDocument':
    case 'Xml':
    case 'ByteArray':
    case 'IntVector':
    case 'UintVector':
    case 'DoubleVector':
    case 'ObjectVector':
    case 'Dictionary':
      return isAmf3;
    default:
      return false;
  }
}
