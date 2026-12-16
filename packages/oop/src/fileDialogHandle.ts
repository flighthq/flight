import type { FileDialogHandle as FileDialogHandleRaw, FileDialogHandleOperations } from '@flighthq/dialog/contract';
import { createFileDialogHandle, getFileDialogHandleOperations } from '@flighthq/dialog/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class FileDialogHandle extends Entity {
  declare readonly raw: FileDialogHandleRaw;

  constructor(raw: FileDialogHandleRaw) {
    super(raw);
  }

  static create(
    kind: FileDialogHandleRaw['kind'],
    name: string,
    path: string | null,
    operations?: FileDialogHandleOperations | null,
  ): FileDialogHandle {
    return new FileDialogHandle(createFileDialogHandle(kind, name, path, operations));
  }

  static override from(raw: FileDialogHandleRaw): FileDialogHandle {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof FileDialogHandle
        ? (new Class(raw) as FileDialogHandle)
        : new FileDialogHandle(raw);
    }
    if (wrapper instanceof FileDialogHandle) return wrapper;
    throw new TypeError('Cannot create FileDialogHandle: the entity already has a different wrapper');
  }

  get kind(): 'File' | 'Directory' {
    return this.raw.kind;
  }

  get name(): string {
    return this.raw.name;
  }

  get operations(): Readonly<FileDialogHandleOperations> | null {
    return getFileDialogHandleOperations(this.raw);
  }

  get path(): string | null {
    return this.raw.path;
  }
}
