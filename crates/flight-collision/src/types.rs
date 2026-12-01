//! flight-compiler: rust-only

use std::any::Any;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use flight_entity::{EntityRuntimeSlot, Ref};

pub(crate) struct DerivedCache(Mutex<Option<Box<dyn Any + Send>>>);

// Shape kind enums

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum CollisionShapeKind2D {
    Circle,
    Capsule,
    Aabb,
    Obb,
    Polygon,
    Segment,
    Point,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum CollisionShapeKind3D {
    Sphere,
    Aabb,
    Box,
    Capsule,
    Cylinder,
    Cone,
    Convex,
    TriangleMesh,
    Heightfield,
}

/// A registered 2D narrow-phase specialization.
pub type CollisionPairTest2D = Arc<
    dyn Fn(&CollisionShape2D, &CollisionShape2D, &mut CollisionManifold2D) -> bool + Send + Sync,
>;

/// A registered 3D narrow-phase specialization.
pub type CollisionPairTest3D = Arc<
    dyn Fn(&CollisionShape3D, &CollisionShape3D, &mut CollisionManifold3D) -> bool + Send + Sync,
>;

/// A registered 2D support mapping.
pub type CollisionSupport2D = Arc<dyn Fn(&CollisionShape2D, f64, f64, &mut [f64; 2]) + Send + Sync>;

/// A registered 3D support mapping.
pub type CollisionSupport3D =
    Arc<dyn Fn(&CollisionShape3D, f64, f64, f64, &mut [f64; 3]) + Send + Sync>;

/// A registered query for the supporting face of a 3D shape.
pub type CollisionFaceQuery3D =
    Arc<dyn Fn(&CollisionShape3D, f64, f64, f64, &mut Vec<f64>) -> usize + Send + Sync>;

/// An optional diagnostic invoked before generic 2D collision dispatch (D9 stored form).
pub type CollisionTestGuard2D = Arc<dyn Fn(&CollisionShape2D, &CollisionShape2D) + Send + Sync>;

/// An optional diagnostic invoked before generic 3D collision dispatch (D9 stored form).
pub type CollisionTestGuard3D = Arc<dyn Fn(&CollisionShape3D, &CollisionShape3D) + Send + Sync>;

/// Caller-owned 2D collision dispatch state. The maps are lookup-only; pair keys use a NUL
/// separator so prefix-related vendor kinds remain distinct.
#[derive(Clone, Default)]
pub struct CollisionRegistry2D {
    pub pair_tests: HashMap<String, CollisionPairTest2D>,
    pub supports: HashMap<String, CollisionSupport2D>,
    pub test_guard: Option<CollisionTestGuard2D>,
}

/// Caller-owned 3D collision dispatch state.
#[derive(Clone, Default)]
pub struct CollisionRegistry3D {
    pub pair_tests: HashMap<String, CollisionPairTest3D>,
    pub supports: HashMap<String, CollisionSupport3D>,
    pub face_queries: HashMap<String, CollisionFaceQuery3D>,
    pub test_guard: Option<CollisionTestGuard3D>,
}

// 2D shape structs

#[derive(Debug, Clone, Copy, PartialEq, Default)]
#[repr(C)]
pub struct CollisionCircle2D {
    pub x: f64,
    pub y: f64,
    pub radius: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
#[repr(C)]
pub struct CollisionAabb2D {
    pub min_x: f64,
    pub min_y: f64,
    pub max_x: f64,
    pub max_y: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
#[repr(C)]
pub struct CollisionObb2D {
    pub x: f64,
    pub y: f64,
    pub half_w: f64,
    pub half_h: f64,
    pub rotation: f64,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct CollisionPolygon2D {
    pub points: Vec<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
#[repr(C)]
pub struct CollisionCapsule2D {
    pub x0: f64,
    pub y0: f64,
    pub x1: f64,
    pub y1: f64,
    pub radius: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
#[repr(C)]
pub struct CollisionSegment2D {
    pub x0: f64,
    pub y0: f64,
    pub x1: f64,
    pub y1: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
#[repr(C)]
pub struct CollisionPoint2D {
    pub x: f64,
    pub y: f64,
}

// 2D shape enum for polymorphic dispatch

#[derive(Debug, Clone, PartialEq)]
pub enum CollisionShape2D {
    Circle(CollisionCircle2D),
    Capsule(CollisionCapsule2D),
    Aabb(CollisionAabb2D),
    Obb(CollisionObb2D),
    Polygon(CollisionPolygon2D),
    Segment(CollisionSegment2D),
    Point(CollisionPoint2D),
}

// 3D shape structs

#[derive(Debug, Clone, Copy, PartialEq, Default)]
#[repr(C)]
pub struct CollisionSphere3D {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub radius: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
#[repr(C)]
pub struct CollisionAabb3D {
    pub min_x: f64,
    pub min_y: f64,
    pub min_z: f64,
    pub max_x: f64,
    pub max_y: f64,
    pub max_z: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
#[repr(C)]
pub struct CollisionBox3D {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub half_x: f64,
    pub half_y: f64,
    pub half_z: f64,
    pub rotation_x: f64,
    pub rotation_y: f64,
    pub rotation_z: f64,
    pub rotation_w: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
#[repr(C)]
pub struct CollisionCapsule3D {
    pub x0: f64,
    pub y0: f64,
    pub z0: f64,
    pub x1: f64,
    pub y1: f64,
    pub z1: f64,
    pub radius: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
#[repr(C)]
pub struct CollisionCylinder3D {
    pub x0: f64,
    pub y0: f64,
    pub z0: f64,
    pub x1: f64,
    pub y1: f64,
    pub z1: f64,
    pub radius: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
#[repr(C)]
pub struct CollisionCone3D {
    pub x0: f64,
    pub y0: f64,
    pub z0: f64,
    pub x1: f64,
    pub y1: f64,
    pub z1: f64,
    pub radius: f64,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct CollisionConvex3D {
    pub points: Vec<f64>,
}

// 3D shape enum for polymorphic dispatch

#[derive(Debug, Clone, PartialEq)]
pub enum CollisionShape3D {
    Sphere(CollisionSphere3D),
    Aabb(CollisionAabb3D),
    Box(CollisionBox3D),
    Capsule(CollisionCapsule3D),
    Cylinder(CollisionCylinder3D),
    Cone(CollisionCone3D),
    Convex(CollisionConvex3D),
}

/// Every built-in descriptor a physics collider may own (TS `CollisionColliderShape3D`,
/// `Collision.ts:483-485`): a built-in convex shape or one of the two static concave descriptors.
/// The static shapes are entities whose private version/BVH caches must stay shared, so the
/// aggregate carries their canonical `Ref` handles and the source's identity and mutation
/// visibility rather than cloning buffers. The union itself is plain data: it is a mixed source
/// union and owns no entity runtime or uid.
#[derive(Clone)]
pub enum CollisionColliderShape3D {
    /// TS `CollisionBuiltInShape3D`: the existing convex support-family enum, by value.
    BuiltIn(CollisionShape3D),
    /// TS `CollisionTriangleMesh3D`, as the actual shared entity handle.
    TriangleMesh(Ref<CollisionTriangleMesh3D>),
    /// TS `CollisionHeightfield3D`, as the actual shared entity handle.
    Heightfield(Ref<CollisionHeightfield3D>),
}

/// Creates an empty authorable convex descriptor; callers fill `points` through the public field.
// flight-lint: allow(conform-extra) D12: Rust and C need an explicit producer for the source discriminated-union member object
// flight-ffi: root-state-seam
pub fn create_collision_convex3d() -> CollisionConvex3D {
    return CollisionConvex3D::default();
}

/// Creates the discriminated-union carrier for an authored AABB descriptor.
// flight-lint: allow(conform-extra) D12: Rust and C need an explicit producer for the source discriminated-union object
// flight-ffi: root-state-seam
pub fn create_collision_shape3d_from_aabb(shape: &CollisionAabb3D) -> CollisionShape3D {
    return CollisionShape3D::Aabb(*shape);
}

/// Creates the discriminated-union carrier for an authored oriented-box descriptor.
// flight-lint: allow(conform-extra) D12: Rust and C need an explicit producer for the source discriminated-union object
// flight-ffi: root-state-seam
pub fn create_collision_shape3d_from_box(shape: &CollisionBox3D) -> CollisionShape3D {
    return CollisionShape3D::Box(*shape);
}

/// Creates the discriminated-union carrier for an authored capsule descriptor.
// flight-lint: allow(conform-extra) D12: Rust and C need an explicit producer for the source discriminated-union object
// flight-ffi: root-state-seam
pub fn create_collision_shape3d_from_capsule(shape: &CollisionCapsule3D) -> CollisionShape3D {
    return CollisionShape3D::Capsule(*shape);
}

/// Creates the discriminated-union carrier for an authored cone descriptor.
// flight-lint: allow(conform-extra) D12: Rust and C need an explicit producer for the source discriminated-union object
// flight-ffi: root-state-seam
pub fn create_collision_shape3d_from_cone(shape: &CollisionCone3D) -> CollisionShape3D {
    return CollisionShape3D::Cone(*shape);
}

/// Creates the discriminated-union carrier for an authored convex-hull descriptor.
// flight-lint: allow(conform-extra) D12: Rust and C need an explicit producer for the source discriminated-union object
// flight-ffi: root-state-seam
pub fn create_collision_shape3d_from_convex(shape: &CollisionConvex3D) -> CollisionShape3D {
    return CollisionShape3D::Convex(shape.clone());
}

/// Creates the discriminated-union carrier for an authored cylinder descriptor.
// flight-lint: allow(conform-extra) D12: Rust and C need an explicit producer for the source discriminated-union object
// flight-ffi: root-state-seam
pub fn create_collision_shape3d_from_cylinder(shape: &CollisionCylinder3D) -> CollisionShape3D {
    return CollisionShape3D::Cylinder(*shape);
}

/// Creates the discriminated-union carrier for an authored sphere descriptor.
// flight-lint: allow(conform-extra) D12: Rust and C need an explicit producer for the source discriminated-union object
// flight-ffi: root-state-seam
pub fn create_collision_shape3d_from_sphere(shape: &CollisionSphere3D) -> CollisionShape3D {
    return CollisionShape3D::Sphere(*shape);
}

// Manifold types

#[derive(Debug, Clone, PartialEq, Default)]
#[repr(C)]
pub struct CollisionManifold2D {
    pub overlapping: bool,
    pub normal_x: f64,
    pub normal_y: f64,
    pub depth: f64,
    runtime: EntityRuntimeSlot,
}

#[derive(Debug, Clone, PartialEq, Default)]
#[repr(C)]
pub struct CollisionManifold3D {
    pub overlapping: bool,
    pub normal_x: f64,
    pub normal_y: f64,
    pub normal_z: f64,
    pub depth: f64,
    runtime: EntityRuntimeSlot,
}

// Contact manifold types

pub const MAX_COLLISION_CONTACT_POINTS_2D: usize = 2;
pub const MAX_COLLISION_CONTACT_POINTS_3D: usize = 4;

#[derive(Debug, Clone, Copy, PartialEq, Default)]
// flight-lint: allow(contract-vocabulary) D1 range declaration: 25-bit feature/triangle indices and versions stay below 2^53, exact in TS numbers
#[repr(C)]
pub struct CollisionContactPoint2D {
    pub x: f64,
    pub y: f64,
    pub depth: f64,
    pub feature_id: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
// flight-lint: allow(contract-vocabulary) D1 range declaration: 25-bit feature/triangle indices and versions stay below 2^53, exact in TS numbers
#[repr(C)]
pub struct CollisionContactPoint3D {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub depth: f64,
    pub feature_id: i64,
}

#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct CollisionContactManifold2D {
    pub overlapping: bool,
    pub normal_x: f64,
    pub normal_y: f64,
    pub depth: f64,
    pub point_count: usize,
    pub points: [CollisionContactPoint2D; MAX_COLLISION_CONTACT_POINTS_2D],
    runtime: EntityRuntimeSlot,
}

#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct CollisionContactManifold3D {
    pub overlapping: bool,
    pub normal_x: f64,
    pub normal_y: f64,
    pub normal_z: f64,
    pub point_count: usize,
    pub points: [CollisionContactPoint3D; MAX_COLLISION_CONTACT_POINTS_3D],
    runtime: EntityRuntimeSlot,
}

// Raycast hit types

#[derive(Debug, Clone, PartialEq, Default)]
#[repr(C)]
pub struct CollisionRaycastHit2D {
    pub fraction: f64,
    pub x: f64,
    pub y: f64,
    pub normal_x: f64,
    pub normal_y: f64,
    runtime: EntityRuntimeSlot,
}

#[derive(Debug, Clone, PartialEq, Default)]
#[repr(C)]
pub struct CollisionRaycastHit3D {
    pub fraction: f64,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub normal_x: f64,
    pub normal_y: f64,
    pub normal_z: f64,
    runtime: EntityRuntimeSlot,
}

// Time of impact types

#[derive(Debug, Clone, PartialEq, Default)]
#[repr(C)]
pub struct CollisionTimeOfImpact2D {
    pub fraction: f64,
    pub x: f64,
    pub y: f64,
    pub normal_x: f64,
    pub normal_y: f64,
    runtime: EntityRuntimeSlot,
}

#[derive(Debug, Clone, PartialEq, Default)]
#[repr(C)]
pub struct CollisionTimeOfImpact3D {
    pub fraction: f64,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub normal_x: f64,
    pub normal_y: f64,
    pub normal_z: f64,
    runtime: EntityRuntimeSlot,
}

// GJK distance type

#[derive(Debug, Clone, PartialEq, Default)]
#[repr(C)]
pub struct CollisionDistance3D {
    pub distance: f64,
    pub direction_x: f64,
    pub direction_y: f64,
    pub direction_z: f64,
    pub point_a_x: f64,
    pub point_a_y: f64,
    pub point_a_z: f64,
    pub point_b_x: f64,
    pub point_b_y: f64,
    pub point_b_z: f64,
    pub overlapping: bool,
    runtime: EntityRuntimeSlot,
}

// Collision test status

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum CollisionTestStatus {
    DegenerateShape,
    NonConvexPolygon,
    Overlapping,
    Separated,
    UnsupportedShapeKind,
}

// Collision test explanation types

#[derive(Debug, Clone, Copy, PartialEq)]
#[repr(C)]
pub struct CollisionTestExplanation2D {
    pub kind: Option<CollisionShapeKind2D>,
    pub overlapping: bool,
    pub shape_index: Option<usize>,
    pub status: CollisionTestStatus,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[repr(C)]
pub struct CollisionTestExplanation3D {
    pub kind: Option<CollisionShapeKind3D>,
    pub overlapping: bool,
    pub shape_index: Option<usize>,
    pub status: CollisionTestStatus,
}

// Triangle mesh and heightfield types

#[derive(Debug, Clone, PartialEq)]
// flight-lint: allow(contract-vocabulary) D1 range declaration: 25-bit feature/triangle indices and versions stay below 2^53, exact in TS numbers
#[repr(C)]
pub struct CollisionTriangleMesh3D {
    pub points: Vec<f64>,
    pub indices: Vec<usize>,
    pub version: i64,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub rotation_x: f64,
    pub rotation_y: f64,
    pub rotation_z: f64,
    pub rotation_w: f64,
    pub(crate) bvh_cache: DerivedCache,
    runtime: EntityRuntimeSlot,
}

#[derive(Debug, Clone, PartialEq)]
// flight-lint: allow(contract-vocabulary) D1 range declaration: 25-bit feature/triangle indices and versions stay below 2^53, exact in TS numbers
#[repr(C)]
pub struct CollisionHeightfield3D {
    pub columns: usize,
    pub rows: usize,
    pub heights: Vec<f64>,
    pub cell_size_x: f64,
    pub cell_size_z: f64,
    pub version: i64,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub rotation_x: f64,
    pub rotation_y: f64,
    pub rotation_z: f64,
    pub rotation_w: f64,
    pub(crate) bvh_cache: DerivedCache,
    runtime: EntityRuntimeSlot,
}

fn create_derived_cache() -> DerivedCache {
    return DerivedCache(Mutex::new(None));
}

// A derived cache is recomputable state, never part of a descriptor's value: any two caches compare equal
// so the owning descriptor's equality depends only on its authored fields.
fn are_derived_caches_equal(_cache: &DerivedCache, _other: &DerivedCache) -> bool {
    return true;
}

fn clear_derived_cache(cache: &DerivedCache) {
    *cache.0.lock().unwrap() = None;
}

// flight-lint: allow(conform-extra) Rust accessor for the TS discriminated-union kind field; TS reads `shape.kind` directly
pub fn get_collision_shape2d_kind(shape: &CollisionShape2D) -> CollisionShapeKind2D {
    return match shape {
        CollisionShape2D::Circle(_) => CollisionShapeKind2D::Circle,
        CollisionShape2D::Capsule(_) => CollisionShapeKind2D::Capsule,
        CollisionShape2D::Aabb(_) => CollisionShapeKind2D::Aabb,
        CollisionShape2D::Obb(_) => CollisionShapeKind2D::Obb,
        CollisionShape2D::Polygon(_) => CollisionShapeKind2D::Polygon,
        CollisionShape2D::Segment(_) => CollisionShapeKind2D::Segment,
        CollisionShape2D::Point(_) => CollisionShapeKind2D::Point,
    };
}

pub(crate) fn get_collision_shape2d_kind_key(shape: &CollisionShape2D) -> &'static str {
    return match shape {
        CollisionShape2D::Circle(_) => "circle",
        CollisionShape2D::Capsule(_) => "capsule",
        CollisionShape2D::Aabb(_) => "aabb",
        CollisionShape2D::Obb(_) => "obb",
        CollisionShape2D::Polygon(_) => "polygon",
        CollisionShape2D::Segment(_) => "segment",
        CollisionShape2D::Point(_) => "point",
    };
}

// flight-lint: allow(conform-extra) Rust accessor for the TS discriminated-union kind field; TS reads `shape.kind` directly
pub fn get_collision_shape3d_kind(shape: &CollisionShape3D) -> CollisionShapeKind3D {
    return match shape {
        CollisionShape3D::Sphere(_) => CollisionShapeKind3D::Sphere,
        CollisionShape3D::Aabb(_) => CollisionShapeKind3D::Aabb,
        CollisionShape3D::Box(_) => CollisionShapeKind3D::Box,
        CollisionShape3D::Capsule(_) => CollisionShapeKind3D::Capsule,
        CollisionShape3D::Cylinder(_) => CollisionShapeKind3D::Cylinder,
        CollisionShape3D::Cone(_) => CollisionShapeKind3D::Cone,
        CollisionShape3D::Convex(_) => CollisionShapeKind3D::Convex,
    };
}

pub(crate) fn get_collision_shape3d_kind_key(shape: &CollisionShape3D) -> &'static str {
    return match shape {
        CollisionShape3D::Sphere(_) => "sphere",
        CollisionShape3D::Aabb(_) => "aabb",
        CollisionShape3D::Box(_) => "box",
        CollisionShape3D::Capsule(_) => "capsule",
        CollisionShape3D::Cylinder(_) => "cylinder",
        CollisionShape3D::Cone(_) => "cone",
        CollisionShape3D::Convex(_) => "convex",
    };
}

// Returns a copy of the cached value when one of type `T` is present.
fn get_derived_cache_value<T: 'static + Send + Clone>(cache: &DerivedCache) -> Option<T> {
    return cache
        .0
        .lock()
        .unwrap()
        .as_ref()
        .and_then(|b| b.downcast_ref::<T>())
        .cloned();
}

/// Returns `MAX_COLLISION_CONTACT_POINTS_3D`.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn max_collision_contact_points_3d() -> usize {
    return MAX_COLLISION_CONTACT_POINTS_3D;
}

fn set_derived_cache_value<T: 'static + Send>(cache: &DerivedCache, value: T) {
    *cache.0.lock().unwrap() = Some(Box::new(value));
}

#[cfg(feature = "object-api")]
impl CollisionShape2D {
    pub fn kind(&self) -> CollisionShapeKind2D {
        return get_collision_shape2d_kind(self);
    }
}

#[cfg(feature = "object-api")]
impl CollisionShape3D {
    pub fn kind(&self) -> CollisionShapeKind3D {
        return get_collision_shape3d_kind(self);
    }
}

impl Default for CollisionContactManifold2D {
    fn default() -> Self {
        Self {
            overlapping: false,
            normal_x: 0.0,
            normal_y: 0.0,
            depth: 0.0,
            point_count: 0,
            points: [CollisionContactPoint2D::default(); MAX_COLLISION_CONTACT_POINTS_2D],
            runtime: EntityRuntimeSlot::default(),
        }
    }
}

impl Default for CollisionContactManifold3D {
    fn default() -> Self {
        Self {
            overlapping: false,
            normal_x: 0.0,
            normal_y: 0.0,
            normal_z: 0.0,
            point_count: 0,
            points: [CollisionContactPoint3D::default(); MAX_COLLISION_CONTACT_POINTS_3D],
            runtime: EntityRuntimeSlot::default(),
        }
    }
}

impl Default for CollisionTestExplanation2D {
    fn default() -> Self {
        Self {
            kind: None,
            overlapping: false,
            shape_index: None,
            status: CollisionTestStatus::Separated,
        }
    }
}

impl Default for CollisionTestExplanation3D {
    fn default() -> Self {
        Self {
            kind: None,
            overlapping: false,
            shape_index: None,
            status: CollisionTestStatus::Separated,
        }
    }
}

impl Default for CollisionTriangleMesh3D {
    fn default() -> Self {
        Self {
            points: Vec::new(),
            indices: Vec::new(),
            version: 0,
            x: 0.0,
            y: 0.0,
            z: 0.0,
            rotation_x: 0.0,
            rotation_y: 0.0,
            rotation_z: 0.0,
            rotation_w: 1.0,
            bvh_cache: DerivedCache::new(),
            runtime: EntityRuntimeSlot::default(),
        }
    }
}

impl Default for CollisionHeightfield3D {
    fn default() -> Self {
        Self {
            columns: 0,
            rows: 0,
            heights: Vec::new(),
            cell_size_x: 1.0,
            cell_size_z: 1.0,
            version: 0,
            x: 0.0,
            y: 0.0,
            z: 0.0,
            rotation_x: 0.0,
            rotation_y: 0.0,
            rotation_z: 0.0,
            rotation_w: 1.0,
            bvh_cache: DerivedCache::new(),
            runtime: EntityRuntimeSlot::default(),
        }
    }
}

impl DerivedCache {
    pub(crate) fn new() -> Self {
        return create_derived_cache();
    }

    pub(crate) fn clear(&self) {
        clear_derived_cache(self);
    }

    pub(crate) fn get<T: 'static + Send + Clone>(&self) -> Option<T> {
        return get_derived_cache_value(self);
    }

    pub(crate) fn set<T: 'static + Send>(&self, value: T) {
        set_derived_cache_value(self, value);
    }
}

impl Clone for DerivedCache {
    fn clone(&self) -> Self {
        return DerivedCache::new();
    }
}

impl std::fmt::Debug for DerivedCache {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        return f.write_str("DerivedCache(..)");
    }
}

impl PartialEq for DerivedCache {
    fn eq(&self, other: &Self) -> bool {
        return are_derived_caches_equal(self, other);
    }
}

flight_entity::impl_entity!(CollisionManifold2D);

flight_entity::impl_entity!(CollisionManifold3D);

flight_entity::impl_entity!(CollisionRaycastHit2D);

flight_entity::impl_entity!(CollisionRaycastHit3D);

flight_entity::impl_entity!(CollisionTimeOfImpact2D);

flight_entity::impl_entity!(CollisionTimeOfImpact3D);

flight_entity::impl_entity!(CollisionDistance3D);

flight_entity::impl_entity!(CollisionContactManifold2D);

flight_entity::impl_entity!(CollisionContactManifold3D);

flight_entity::impl_entity!(CollisionTriangleMesh3D);

flight_entity::impl_entity!(CollisionHeightfield3D);
