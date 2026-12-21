// Generated from crates/flight-physics3d-abi/src/physics3d_abi_layout.rs by flight-compiler.
// Rust is authoritative; run `npm run generate` after changing it.

/**
 * Wire version for the command stream and backend surface (TS `Physics3DAbiVersion`). Increment
 * when an existing numeric discriminant, field position, or meaning changes. Additive commands may
 * retain the version because every record is length-delimited.
 */
export const Physics3DAbiVersion: number = 1;

/**
 * The bytes `P3DA`, read little-endian (TS `Physics3DAbiCommandMagic`).
 */
export const Physics3DAbiCommandMagic: number = 0x41443350;

export const Physics3DAbiCommandHeaderByteLength: number = 16;

export const Physics3DAbiCommandRecordHeaderByteLength: number = 16;

export const Physics3DAbiCommandHeaderOffset = {
  Magic: 0,
  Version: 4,
  ByteLength: 8,
  CommandCount: 12,
};

export const Physics3DAbiCommandRecordOffset = {
  Kind: 0,
  ByteLength: 4,
  ObjectId: 8,
  RelatedId: 12,
};

export const Physics3DAbiCapability = {
  ContactHooks: 1 << 0,
  PersistentWorlds: 1 << 1,
  Queries: 1 << 2,
  SelectiveReadback: 1 << 3,
};

export const Physics3DAbiCommandKind = {
  SetGravity: 1,
  SetSolverConfig: 2,
  SetBody: 3,
  DestroyBody: 4,
  SetCollider: 5,
  DestroyCollider: 6,
  SetJoint: 7,
  DestroyJoint: 8,
  ApplyForce: 9,
  ApplyForceAtPoint: 10,
  ApplyLinearImpulse: 11,
  ApplyLinearImpulseAtPoint: 12,
  ApplyTorque: 13,
  WakeBody: 14,
};

export const Physics3DAbiShapeKind = {
  Sphere: 1,
  Aabb: 2,
  Box: 3,
  Capsule: 4,
  Cylinder: 5,
  Cone: 6,
  Convex: 7,
  TriangleMesh: 8,
  Heightfield: 9,
};

export const Physics3DAbiJointKind = {
  BallAndSocket: 1,
  Distance: 2,
  Fixed: 3,
  Hinge: 4,
  Slider: 5,
  ConeTwist: 6,
  Generic6Dof: 7,
};

export const Physics3DAbiBodyValueStride: number = 33;

export const Physics3DAbiContactIdStride: number = 4;

export const Physics3DAbiContactValueStride: number = 5;

export const Physics3DAbiContactPointValueStride: number = 10;

export const Physics3DAbiJointValueStride: number = 6;

export const Physics3DAbiQueryValueStride: number = 7;

/**
 * A 3D face-face manifold can carry four points (TS `Physics3DAbiMaxContactPoints`). The bound is
 * an ABI-owned constant so a collision-manifold expansion forces a reviewed contract update.
 */
export const Physics3DAbiMaxContactPoints: number = 4;

export const Physics3DAbiBodyValue = {
  X: 0,
  Y: 1,
  Z: 2,
  OrientationX: 3,
  OrientationY: 4,
  OrientationZ: 5,
  OrientationW: 6,
  VelocityX: 7,
  VelocityY: 8,
  VelocityZ: 9,
  AngularVelocityX: 10,
  AngularVelocityY: 11,
  AngularVelocityZ: 12,
  ForceX: 13,
  ForceY: 14,
  ForceZ: 15,
  TorqueX: 16,
  TorqueY: 17,
  TorqueZ: 18,
  Mass: 19,
  InertiaXX: 20,
  InertiaYY: 21,
  InertiaZZ: 22,
  InertiaXY: 23,
  InertiaXZ: 24,
  InertiaYZ: 25,
  CenterX: 26,
  CenterY: 27,
  CenterZ: 28,
  LinearDamping: 29,
  AngularDamping: 30,
  GravityScale: 31,
  SleepTimer: 32,
};

export const Physics3DAbiContactId = {
  BodyA: 0,
  BodyB: 1,
  ColliderA: 2,
  ColliderB: 3,
};

export const Physics3DAbiContactValue = {
  NormalX: 0,
  NormalY: 1,
  NormalZ: 2,
  Friction: 3,
  Restitution: 4,
};

export const Physics3DAbiContactPointValue = {
  X: 0,
  Y: 1,
  Z: 2,
  Depth: 3,
  RelativeAX: 4,
  RelativeAY: 5,
  RelativeAZ: 6,
  RelativeBX: 7,
  RelativeBY: 8,
  RelativeBZ: 9,
};

export const Physics3DAbiJointValue = {
  ForceX: 0,
  ForceY: 1,
  ForceZ: 2,
  TorqueX: 3,
  TorqueY: 4,
  TorqueZ: 5,
};

export const Physics3DAbiQueryValue = {
  Fraction: 0,
  X: 1,
  Y: 2,
  Z: 3,
  NormalX: 4,
  NormalY: 5,
  NormalZ: 6,
};

export const Physics3DAbiCommandByteLength = {
  SetGravity: 40,
  SetSolverConfig: 96,
  SetBody: 288,
  DestroyBody: 16,
  SetColliderMinimum: 72,
  DestroyCollider: 16,
  SetJoint: 272,
  DestroyJoint: 16,
  BodyAction: 64,
  WakeBody: 16,
};

export const Physics3DAbiSetBodyPayloadOffset = {
  Flags: 0,
  Reserved: 4,
  Values: 8,
};

export const Physics3DAbiSetColliderPayloadOffset = {
  Flags: 0,
  CategoryBits: 4,
  MaskBits: 8,
  GroupIndex: 12,
  Density: 16,
  Friction: 24,
  Restitution: 32,
  Shape: 40,
};

export const Physics3DAbiSetJointPayloadOffset = {
  Kind: 0,
  BodyA: 4,
  BodyB: 8,
  Flags: 12,
  CommonValues: 16,
  KindValues: 144,
};

export const Physics3DAbiSetSolverConfigPayloadOffset = {
  Flags: 0,
  Substeps: 4,
  MaxCcdSubsteps: 8,
  MaxCcdRotationSubsteps: 12,
  VelocityIterations: 16,
  PositionIterations: 20,
  Reserved0: 24,
  Reserved1: 28,
  Values: 32,
};

export const Physics3DAbiShapeHeaderByteLength: number = 16;

export const Physics3DAbiShapeHeaderOffset = {
  Kind: 0,
  ScalarCount: 4,
  IntegerCount: 8,
  Version: 12,
  Scalars: 16,
};

export const Physics3DAbiBodyFlag = {
  TypeMask: 0b11,
  FixedRotation: 1 << 2,
  Bullet: 1 << 3,
  Sleeping: 1 << 4,
  SleepEnabled: 1 << 5,
};

export const Physics3DAbiContactFlag = {
  Enabled: 1 << 0,
  Sensor: 1 << 1,
  Touching: 1 << 2,
};

export const Physics3DAbiJointFlag = {
  CollideConnected: 1 << 0,
  Broken: 1 << 1,
};

export const Physics3DAbiBodyType = {
  Dynamic: 0,
  Kinematic: 1,
  Static: 2,
};

/**
 * Returns the value of an exact `Physics3DAbiBodyFlag` key (`TypeMask`, `FixedRotation`, `Bullet`,
 * `Sleeping`, `SleepEnabled`), or `undefined` for an unknown key.
 */
export function physics3DAbiBodyFlag(label: string): number | undefined {
  switch (label) {
    case 'TypeMask':
      return Physics3DAbiBodyFlag.TypeMask;
    case 'FixedRotation':
      return Physics3DAbiBodyFlag.FixedRotation;
    case 'Bullet':
      return Physics3DAbiBodyFlag.Bullet;
    case 'Sleeping':
      return Physics3DAbiBodyFlag.Sleeping;
    case 'SleepEnabled':
      return Physics3DAbiBodyFlag.SleepEnabled;
    default:
      return undefined;
  }
}

/**
 * Returns the value of an exact `Physics3DAbiBodyType` key (`Dynamic`, `Kinematic`, `Static`), or
 * `undefined` for an unknown key.
 */
export function physics3DAbiBodyType(label: string): number | undefined {
  switch (label) {
    case 'Dynamic':
      return Physics3DAbiBodyType.Dynamic;
    case 'Kinematic':
      return Physics3DAbiBodyType.Kinematic;
    case 'Static':
      return Physics3DAbiBodyType.Static;
    default:
      return undefined;
  }
}

/**
 * Returns the slot index of an exact `Physics3DAbiBodyValue` key (`X` through `SleepTimer`) within a
 * body's value record, or `undefined` for an unknown key.
 */
export function physics3DAbiBodyValue(label: string): number | undefined {
  let index;
  switch (label) {
    case 'X':
      index = Physics3DAbiBodyValue.X;
      break;
    case 'Y':
      index = Physics3DAbiBodyValue.Y;
      break;
    case 'Z':
      index = Physics3DAbiBodyValue.Z;
      break;
    case 'OrientationX':
      index = Physics3DAbiBodyValue.OrientationX;
      break;
    case 'OrientationY':
      index = Physics3DAbiBodyValue.OrientationY;
      break;
    case 'OrientationZ':
      index = Physics3DAbiBodyValue.OrientationZ;
      break;
    case 'OrientationW':
      index = Physics3DAbiBodyValue.OrientationW;
      break;
    case 'VelocityX':
      index = Physics3DAbiBodyValue.VelocityX;
      break;
    case 'VelocityY':
      index = Physics3DAbiBodyValue.VelocityY;
      break;
    case 'VelocityZ':
      index = Physics3DAbiBodyValue.VelocityZ;
      break;
    case 'AngularVelocityX':
      index = Physics3DAbiBodyValue.AngularVelocityX;
      break;
    case 'AngularVelocityY':
      index = Physics3DAbiBodyValue.AngularVelocityY;
      break;
    case 'AngularVelocityZ':
      index = Physics3DAbiBodyValue.AngularVelocityZ;
      break;
    case 'ForceX':
      index = Physics3DAbiBodyValue.ForceX;
      break;
    case 'ForceY':
      index = Physics3DAbiBodyValue.ForceY;
      break;
    case 'ForceZ':
      index = Physics3DAbiBodyValue.ForceZ;
      break;
    case 'TorqueX':
      index = Physics3DAbiBodyValue.TorqueX;
      break;
    case 'TorqueY':
      index = Physics3DAbiBodyValue.TorqueY;
      break;
    case 'TorqueZ':
      index = Physics3DAbiBodyValue.TorqueZ;
      break;
    case 'Mass':
      index = Physics3DAbiBodyValue.Mass;
      break;
    case 'InertiaXX':
      index = Physics3DAbiBodyValue.InertiaXX;
      break;
    case 'InertiaYY':
      index = Physics3DAbiBodyValue.InertiaYY;
      break;
    case 'InertiaZZ':
      index = Physics3DAbiBodyValue.InertiaZZ;
      break;
    case 'InertiaXY':
      index = Physics3DAbiBodyValue.InertiaXY;
      break;
    case 'InertiaXZ':
      index = Physics3DAbiBodyValue.InertiaXZ;
      break;
    case 'InertiaYZ':
      index = Physics3DAbiBodyValue.InertiaYZ;
      break;
    case 'CenterX':
      index = Physics3DAbiBodyValue.CenterX;
      break;
    case 'CenterY':
      index = Physics3DAbiBodyValue.CenterY;
      break;
    case 'CenterZ':
      index = Physics3DAbiBodyValue.CenterZ;
      break;
    case 'LinearDamping':
      index = Physics3DAbiBodyValue.LinearDamping;
      break;
    case 'AngularDamping':
      index = Physics3DAbiBodyValue.AngularDamping;
      break;
    case 'GravityScale':
      index = Physics3DAbiBodyValue.GravityScale;
      break;
    case 'SleepTimer':
      index = Physics3DAbiBodyValue.SleepTimer;
      break;
    default:
      return undefined;
  }
  return index;
}

/**
 * Returns `PHYSICS3D_ABI_BODY_VALUE_STRIDE`.
 */
export function physics3DAbiBodyValueStride(): number {
  return Physics3DAbiBodyValueStride;
}

/**
 * Returns the value of an exact `Physics3DAbiCapability` key (`ContactHooks`, `PersistentWorlds`,
 * `Queries`, `SelectiveReadback`), or `undefined` for an unknown key.
 */
export function physics3DAbiCapability(label: string): number | undefined {
  switch (label) {
    case 'ContactHooks':
      return Physics3DAbiCapability.ContactHooks;
    case 'PersistentWorlds':
      return Physics3DAbiCapability.PersistentWorlds;
    case 'Queries':
      return Physics3DAbiCapability.Queries;
    case 'SelectiveReadback':
      return Physics3DAbiCapability.SelectiveReadback;
    default:
      return undefined;
  }
}

/**
 * Returns the record byte length of an exact `Physics3DAbiCommandByteLength` key (`SetGravity`,
 * `SetSolverConfig`, `SetBody`, `DestroyBody`, `SetColliderMinimum`, `DestroyCollider`, `SetJoint`,
 * `DestroyJoint`, `BodyAction`, `WakeBody`), or `undefined` for an unknown key.
 */
export function physics3DAbiCommandByteLength(label: string): number | undefined {
  let length;
  switch (label) {
    case 'SetGravity':
      length = Physics3DAbiCommandByteLength.SetGravity;
      break;
    case 'SetSolverConfig':
      length = Physics3DAbiCommandByteLength.SetSolverConfig;
      break;
    case 'SetBody':
      length = Physics3DAbiCommandByteLength.SetBody;
      break;
    case 'DestroyBody':
      length = Physics3DAbiCommandByteLength.DestroyBody;
      break;
    case 'SetColliderMinimum':
      length = Physics3DAbiCommandByteLength.SetColliderMinimum;
      break;
    case 'DestroyCollider':
      length = Physics3DAbiCommandByteLength.DestroyCollider;
      break;
    case 'SetJoint':
      length = Physics3DAbiCommandByteLength.SetJoint;
      break;
    case 'DestroyJoint':
      length = Physics3DAbiCommandByteLength.DestroyJoint;
      break;
    case 'BodyAction':
      length = Physics3DAbiCommandByteLength.BodyAction;
      break;
    case 'WakeBody':
      length = Physics3DAbiCommandByteLength.WakeBody;
      break;
    default:
      return undefined;
  }
  return length;
}

/**
 * Returns `PHYSICS3D_ABI_COMMAND_HEADER_BYTE_LENGTH`.
 */
export function physics3DAbiCommandHeaderByteLength(): number {
  return Physics3DAbiCommandHeaderByteLength;
}

/**
 * Returns the byte offset of an exact `Physics3DAbiCommandHeaderOffset` key (`Magic`, `Version`,
 * `ByteLength`, `CommandCount`), or `undefined` for an unknown key.
 */
export function physics3DAbiCommandHeaderOffset(label: string): number | undefined {
  let offset;
  switch (label) {
    case 'Magic':
      offset = Physics3DAbiCommandHeaderOffset.Magic;
      break;
    case 'Version':
      offset = Physics3DAbiCommandHeaderOffset.Version;
      break;
    case 'ByteLength':
      offset = Physics3DAbiCommandHeaderOffset.ByteLength;
      break;
    case 'CommandCount':
      offset = Physics3DAbiCommandHeaderOffset.CommandCount;
      break;
    default:
      return undefined;
  }
  return offset;
}

/**
 * Returns the value of an exact `Physics3DAbiCommandKind` key (`SetGravity` through `WakeBody`),
 * or `undefined` for an unknown key.
 */
export function physics3DAbiCommandKind(label: string): number | undefined {
  switch (label) {
    case 'SetGravity':
      return Physics3DAbiCommandKind.SetGravity;
    case 'SetSolverConfig':
      return Physics3DAbiCommandKind.SetSolverConfig;
    case 'SetBody':
      return Physics3DAbiCommandKind.SetBody;
    case 'DestroyBody':
      return Physics3DAbiCommandKind.DestroyBody;
    case 'SetCollider':
      return Physics3DAbiCommandKind.SetCollider;
    case 'DestroyCollider':
      return Physics3DAbiCommandKind.DestroyCollider;
    case 'SetJoint':
      return Physics3DAbiCommandKind.SetJoint;
    case 'DestroyJoint':
      return Physics3DAbiCommandKind.DestroyJoint;
    case 'ApplyForce':
      return Physics3DAbiCommandKind.ApplyForce;
    case 'ApplyForceAtPoint':
      return Physics3DAbiCommandKind.ApplyForceAtPoint;
    case 'ApplyLinearImpulse':
      return Physics3DAbiCommandKind.ApplyLinearImpulse;
    case 'ApplyLinearImpulseAtPoint':
      return Physics3DAbiCommandKind.ApplyLinearImpulseAtPoint;
    case 'ApplyTorque':
      return Physics3DAbiCommandKind.ApplyTorque;
    case 'WakeBody':
      return Physics3DAbiCommandKind.WakeBody;
    default:
      return undefined;
  }
}

/**
 * Returns `PHYSICS3D_ABI_COMMAND_MAGIC`.
 */
export function physics3DAbiCommandMagic(): number {
  return Physics3DAbiCommandMagic >>> 0;
}

/**
 * Returns `PHYSICS3D_ABI_COMMAND_RECORD_HEADER_BYTE_LENGTH`.
 */
export function physics3DAbiCommandRecordHeaderByteLength(): number {
  return Physics3DAbiCommandRecordHeaderByteLength;
}

/**
 * Returns the byte offset of an exact `Physics3DAbiCommandRecordOffset` key (`Kind`, `ByteLength`,
 * `ObjectId`, `RelatedId`), or `undefined` for an unknown key.
 */
export function physics3DAbiCommandRecordOffset(label: string): number | undefined {
  let offset;
  switch (label) {
    case 'Kind':
      offset = Physics3DAbiCommandRecordOffset.Kind;
      break;
    case 'ByteLength':
      offset = Physics3DAbiCommandRecordOffset.ByteLength;
      break;
    case 'ObjectId':
      offset = Physics3DAbiCommandRecordOffset.ObjectId;
      break;
    case 'RelatedId':
      offset = Physics3DAbiCommandRecordOffset.RelatedId;
      break;
    default:
      return undefined;
  }
  return offset;
}

/**
 * Returns the value of an exact `Physics3DAbiContactFlag` key (`Enabled`, `Sensor`, `Touching`),
 * or `undefined` for an unknown key.
 */
export function physics3DAbiContactFlag(label: string): number | undefined {
  switch (label) {
    case 'Enabled':
      return Physics3DAbiContactFlag.Enabled;
    case 'Sensor':
      return Physics3DAbiContactFlag.Sensor;
    case 'Touching':
      return Physics3DAbiContactFlag.Touching;
    default:
      return undefined;
  }
}

/**
 * Returns the slot index of an exact `Physics3DAbiContactId` key (`BodyA`, `BodyB`, `ColliderA`,
 * `ColliderB`) within a contact's id record, or `undefined` for an unknown key.
 */
export function physics3DAbiContactId(label: string): number | undefined {
  let index;
  switch (label) {
    case 'BodyA':
      index = Physics3DAbiContactId.BodyA;
      break;
    case 'BodyB':
      index = Physics3DAbiContactId.BodyB;
      break;
    case 'ColliderA':
      index = Physics3DAbiContactId.ColliderA;
      break;
    case 'ColliderB':
      index = Physics3DAbiContactId.ColliderB;
      break;
    default:
      return undefined;
  }
  return index;
}

/**
 * Returns `PHYSICS3D_ABI_CONTACT_ID_STRIDE`.
 */
export function physics3DAbiContactIdStride(): number {
  return Physics3DAbiContactIdStride;
}

/**
 * Returns the slot index of an exact `Physics3DAbiContactPointValue` key (`X`, `Y`, `Z`, `Depth`,
 * `RelativeAX`, `RelativeAY`, `RelativeAZ`, `RelativeBX`, `RelativeBY`, `RelativeBZ`) within a
 * contact point's value record, or `undefined` for an unknown key.
 */
export function physics3DAbiContactPointValue(label: string): number | undefined {
  let index;
  switch (label) {
    case 'X':
      index = Physics3DAbiContactPointValue.X;
      break;
    case 'Y':
      index = Physics3DAbiContactPointValue.Y;
      break;
    case 'Z':
      index = Physics3DAbiContactPointValue.Z;
      break;
    case 'Depth':
      index = Physics3DAbiContactPointValue.Depth;
      break;
    case 'RelativeAX':
      index = Physics3DAbiContactPointValue.RelativeAX;
      break;
    case 'RelativeAY':
      index = Physics3DAbiContactPointValue.RelativeAY;
      break;
    case 'RelativeAZ':
      index = Physics3DAbiContactPointValue.RelativeAZ;
      break;
    case 'RelativeBX':
      index = Physics3DAbiContactPointValue.RelativeBX;
      break;
    case 'RelativeBY':
      index = Physics3DAbiContactPointValue.RelativeBY;
      break;
    case 'RelativeBZ':
      index = Physics3DAbiContactPointValue.RelativeBZ;
      break;
    default:
      return undefined;
  }
  return index;
}

/**
 * Returns `PHYSICS3D_ABI_CONTACT_POINT_VALUE_STRIDE`.
 */
export function physics3DAbiContactPointValueStride(): number {
  return Physics3DAbiContactPointValueStride;
}

/**
 * Returns the slot index of an exact `Physics3DAbiContactValue` key (`NormalX`, `NormalY`,
 * `NormalZ`, `Friction`, `Restitution`) within a contact's value record, or `undefined` for an unknown
 * key.
 */
export function physics3DAbiContactValue(label: string): number | undefined {
  let index;
  switch (label) {
    case 'NormalX':
      index = Physics3DAbiContactValue.NormalX;
      break;
    case 'NormalY':
      index = Physics3DAbiContactValue.NormalY;
      break;
    case 'NormalZ':
      index = Physics3DAbiContactValue.NormalZ;
      break;
    case 'Friction':
      index = Physics3DAbiContactValue.Friction;
      break;
    case 'Restitution':
      index = Physics3DAbiContactValue.Restitution;
      break;
    default:
      return undefined;
  }
  return index;
}

/**
 * Returns `PHYSICS3D_ABI_CONTACT_VALUE_STRIDE`.
 */
export function physics3DAbiContactValueStride(): number {
  return Physics3DAbiContactValueStride;
}

/**
 * Returns the value of an exact `Physics3DAbiJointFlag` key (`CollideConnected`, `Broken`), or
 * `undefined` for an unknown key.
 */
export function physics3DAbiJointFlag(label: string): number | undefined {
  switch (label) {
    case 'CollideConnected':
      return Physics3DAbiJointFlag.CollideConnected;
    case 'Broken':
      return Physics3DAbiJointFlag.Broken;
    default:
      return undefined;
  }
}

/**
 * Returns the value of an exact `Physics3DAbiJointKind` key (`BallAndSocket`, `Distance`, `Fixed`,
 * `Hinge`, `Slider`, `ConeTwist`, `Generic6Dof`), or `undefined` for an unknown key.
 */
export function physics3DAbiJointKind(label: string): number | undefined {
  switch (label) {
    case 'BallAndSocket':
      return Physics3DAbiJointKind.BallAndSocket;
    case 'Distance':
      return Physics3DAbiJointKind.Distance;
    case 'Fixed':
      return Physics3DAbiJointKind.Fixed;
    case 'Hinge':
      return Physics3DAbiJointKind.Hinge;
    case 'Slider':
      return Physics3DAbiJointKind.Slider;
    case 'ConeTwist':
      return Physics3DAbiJointKind.ConeTwist;
    case 'Generic6Dof':
      return Physics3DAbiJointKind.Generic6Dof;
    default:
      return undefined;
  }
}

/**
 * Returns the slot index of an exact `Physics3DAbiJointValue` key (`ForceX`, `ForceY`, `ForceZ`,
 * `TorqueX`, `TorqueY`, `TorqueZ`) within a joint's value record, or `undefined` for an unknown key.
 */
export function physics3DAbiJointValue(label: string): number | undefined {
  let index;
  switch (label) {
    case 'ForceX':
      index = Physics3DAbiJointValue.ForceX;
      break;
    case 'ForceY':
      index = Physics3DAbiJointValue.ForceY;
      break;
    case 'ForceZ':
      index = Physics3DAbiJointValue.ForceZ;
      break;
    case 'TorqueX':
      index = Physics3DAbiJointValue.TorqueX;
      break;
    case 'TorqueY':
      index = Physics3DAbiJointValue.TorqueY;
      break;
    case 'TorqueZ':
      index = Physics3DAbiJointValue.TorqueZ;
      break;
    default:
      return undefined;
  }
  return index;
}

/**
 * Returns `PHYSICS3D_ABI_JOINT_VALUE_STRIDE`.
 */
export function physics3DAbiJointValueStride(): number {
  return Physics3DAbiJointValueStride;
}

/**
 * Returns `PHYSICS3D_ABI_MAX_CONTACT_POINTS`.
 */
export function physics3DAbiMaxContactPoints(): number {
  return Physics3DAbiMaxContactPoints;
}

/**
 * Returns the slot index of an exact `Physics3DAbiQueryValue` key (`Fraction`, `X`, `Y`, `Z`,
 * `NormalX`, `NormalY`, `NormalZ`) within a query hit's value record, or `undefined` for an unknown key.
 */
export function physics3DAbiQueryValue(label: string): number | undefined {
  let index;
  switch (label) {
    case 'Fraction':
      index = Physics3DAbiQueryValue.Fraction;
      break;
    case 'X':
      index = Physics3DAbiQueryValue.X;
      break;
    case 'Y':
      index = Physics3DAbiQueryValue.Y;
      break;
    case 'Z':
      index = Physics3DAbiQueryValue.Z;
      break;
    case 'NormalX':
      index = Physics3DAbiQueryValue.NormalX;
      break;
    case 'NormalY':
      index = Physics3DAbiQueryValue.NormalY;
      break;
    case 'NormalZ':
      index = Physics3DAbiQueryValue.NormalZ;
      break;
    default:
      return undefined;
  }
  return index;
}

/**
 * Returns `PHYSICS3D_ABI_QUERY_VALUE_STRIDE`.
 */
export function physics3DAbiQueryValueStride(): number {
  return Physics3DAbiQueryValueStride;
}

/**
 * Returns the byte offset of an exact `Physics3DAbiSetBodyPayloadOffset` key (`Flags`, `Reserved`,
 * `Values`), or `undefined` for an unknown key.
 */
export function physics3DAbiSetBodyPayloadOffset(label: string): number | undefined {
  let offset;
  switch (label) {
    case 'Flags':
      offset = Physics3DAbiSetBodyPayloadOffset.Flags;
      break;
    case 'Reserved':
      offset = Physics3DAbiSetBodyPayloadOffset.Reserved;
      break;
    case 'Values':
      offset = Physics3DAbiSetBodyPayloadOffset.Values;
      break;
    default:
      return undefined;
  }
  return offset;
}

/**
 * Returns the byte offset of an exact `Physics3DAbiSetColliderPayloadOffset` key (`Flags`,
 * `CategoryBits`, `MaskBits`, `GroupIndex`, `Density`, `Friction`, `Restitution`, `Shape`), or
 * `undefined` for an unknown key.
 */
export function physics3DAbiSetColliderPayloadOffset(label: string): number | undefined {
  let offset;
  switch (label) {
    case 'Flags':
      offset = Physics3DAbiSetColliderPayloadOffset.Flags;
      break;
    case 'CategoryBits':
      offset = Physics3DAbiSetColliderPayloadOffset.CategoryBits;
      break;
    case 'MaskBits':
      offset = Physics3DAbiSetColliderPayloadOffset.MaskBits;
      break;
    case 'GroupIndex':
      offset = Physics3DAbiSetColliderPayloadOffset.GroupIndex;
      break;
    case 'Density':
      offset = Physics3DAbiSetColliderPayloadOffset.Density;
      break;
    case 'Friction':
      offset = Physics3DAbiSetColliderPayloadOffset.Friction;
      break;
    case 'Restitution':
      offset = Physics3DAbiSetColliderPayloadOffset.Restitution;
      break;
    case 'Shape':
      offset = Physics3DAbiSetColliderPayloadOffset.Shape;
      break;
    default:
      return undefined;
  }
  return offset;
}

/**
 * Returns the byte offset of an exact `Physics3DAbiSetJointPayloadOffset` key (`Kind`, `BodyA`,
 * `BodyB`, `Flags`, `CommonValues`, `KindValues`), or `undefined` for an unknown key.
 */
export function physics3DAbiSetJointPayloadOffset(label: string): number | undefined {
  let offset;
  switch (label) {
    case 'Kind':
      offset = Physics3DAbiSetJointPayloadOffset.Kind;
      break;
    case 'BodyA':
      offset = Physics3DAbiSetJointPayloadOffset.BodyA;
      break;
    case 'BodyB':
      offset = Physics3DAbiSetJointPayloadOffset.BodyB;
      break;
    case 'Flags':
      offset = Physics3DAbiSetJointPayloadOffset.Flags;
      break;
    case 'CommonValues':
      offset = Physics3DAbiSetJointPayloadOffset.CommonValues;
      break;
    case 'KindValues':
      offset = Physics3DAbiSetJointPayloadOffset.KindValues;
      break;
    default:
      return undefined;
  }
  return offset;
}

/**
 * Returns the byte offset of an exact `Physics3DAbiSetSolverConfigPayloadOffset` key (`Flags`,
 * `Substeps`, `MaxCcdSubsteps`, `MaxCcdRotationSubsteps`, `VelocityIterations`,
 * `PositionIterations`, `Reserved0`, `Reserved1`, `Values`), or `undefined` for an unknown key.
 */
export function physics3DAbiSetSolverConfigPayloadOffset(label: string): number | undefined {
  let offset;
  switch (label) {
    case 'Flags':
      offset = Physics3DAbiSetSolverConfigPayloadOffset.Flags;
      break;
    case 'Substeps':
      offset = Physics3DAbiSetSolverConfigPayloadOffset.Substeps;
      break;
    case 'MaxCcdSubsteps':
      offset = Physics3DAbiSetSolverConfigPayloadOffset.MaxCcdSubsteps;
      break;
    case 'MaxCcdRotationSubsteps':
      offset = Physics3DAbiSetSolverConfigPayloadOffset.MaxCcdRotationSubsteps;
      break;
    case 'VelocityIterations':
      offset = Physics3DAbiSetSolverConfigPayloadOffset.VelocityIterations;
      break;
    case 'PositionIterations':
      offset = Physics3DAbiSetSolverConfigPayloadOffset.PositionIterations;
      break;
    case 'Reserved0':
      offset = Physics3DAbiSetSolverConfigPayloadOffset.Reserved0;
      break;
    case 'Reserved1':
      offset = Physics3DAbiSetSolverConfigPayloadOffset.Reserved1;
      break;
    case 'Values':
      offset = Physics3DAbiSetSolverConfigPayloadOffset.Values;
      break;
    default:
      return undefined;
  }
  return offset;
}

/**
 * Returns `PHYSICS3D_ABI_SHAPE_HEADER_BYTE_LENGTH`.
 */
export function physics3DAbiShapeHeaderByteLength(): number {
  return Physics3DAbiShapeHeaderByteLength;
}

/**
 * Returns the byte offset of an exact `Physics3DAbiShapeHeaderOffset` key (`Kind`, `ScalarCount`,
 * `IntegerCount`, `Version`, `Scalars`), or `undefined` for an unknown key.
 */
export function physics3DAbiShapeHeaderOffset(label: string): number | undefined {
  let offset;
  switch (label) {
    case 'Kind':
      offset = Physics3DAbiShapeHeaderOffset.Kind;
      break;
    case 'ScalarCount':
      offset = Physics3DAbiShapeHeaderOffset.ScalarCount;
      break;
    case 'IntegerCount':
      offset = Physics3DAbiShapeHeaderOffset.IntegerCount;
      break;
    case 'Version':
      offset = Physics3DAbiShapeHeaderOffset.Version;
      break;
    case 'Scalars':
      offset = Physics3DAbiShapeHeaderOffset.Scalars;
      break;
    default:
      return undefined;
  }
  return offset;
}

/**
 * Returns the value of an exact `Physics3DAbiShapeKind` key (`Sphere`, `Aabb`, `Box`, `Capsule`,
 * `Cylinder`, `Cone`, `Convex`, `TriangleMesh`, `Heightfield`), or `undefined` for an unknown key.
 */
export function physics3DAbiShapeKind(label: string): number | undefined {
  switch (label) {
    case 'Sphere':
      return Physics3DAbiShapeKind.Sphere;
    case 'Aabb':
      return Physics3DAbiShapeKind.Aabb;
    case 'Box':
      return Physics3DAbiShapeKind.Box;
    case 'Capsule':
      return Physics3DAbiShapeKind.Capsule;
    case 'Cylinder':
      return Physics3DAbiShapeKind.Cylinder;
    case 'Cone':
      return Physics3DAbiShapeKind.Cone;
    case 'Convex':
      return Physics3DAbiShapeKind.Convex;
    case 'TriangleMesh':
      return Physics3DAbiShapeKind.TriangleMesh;
    case 'Heightfield':
      return Physics3DAbiShapeKind.Heightfield;
    default:
      return undefined;
  }
}

/**
 * Returns `PHYSICS3D_ABI_VERSION`.
 */
export function physics3DAbiVersion(): number {
  return Physics3DAbiVersion >>> 0;
}
