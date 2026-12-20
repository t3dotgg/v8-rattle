// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/utils/identity-map.cc, src/utils/identity-map.h

use std::marker::PhantomData;
use std::ptr;
use crate::include::v8_callbacks::GCType;
use crate::lib::memory::{Delete, allocator, uninitialized_fill_n};
use crate::lib::utility::{pair, swap_mut};
use crate::lib::vector::{VectorUsizePairUsize, vector};
use crate::src::base::hashing::hash;
use crate::src::base::hashmap::DefaultAllocationPolicy;
use crate::src::base::logging::{check, cmp_ne_impl_usize, v8_fatal};
use crate::src::handles::handles::DirectHandle;
use crate::src::heap::gc_callbacks::GCRootsProvider;
use crate::src::heap::heap::Heap;
use crate::src::objects::objects::Object;
use crate::src::objects::slots::FullObjectSlot;
use crate::src::objects::tagged::TaggedObject;
use crate::src::objects::visitors::{Root, RootVisitor};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::snapshot::references::SerializerReference;
use crate::src::utils::allocation::FreeStoreAllocationPolicy;
use crate::src::zone::zone::ZoneAllocationPolicy;
#[cfg(feature = "dchecks")]
use crate::{src::heap::heap::HeapState};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapFindResult<T> {
    pub entry: *mut T,
    pub already_exists: bool,
}

/// Base class of identity maps contains shared code for all template
/// instantiations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapBase {
    pub base: GCRootsProvider,
    pub hasher: hash<usize>,
    pub heap: *mut Heap,
    /// Set to true on GCs. We need to Rehash() once true.
    pub invalidated: bool,
    pub size: i32,
    pub capacity: i32,
    pub mask: i32,
    pub keys: *mut usize,
    pub values: *mut usize,
    pub is_iterable: bool,
}

impl IdentityMapBase {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).size == 0 }

    #[inline]
    pub unsafe fn size(this: *const Self) -> i32 { (*this).size }

    #[inline]
    pub unsafe fn capacity(this: *const Self) -> i32 { (*this).capacity }

    #[inline]
    pub unsafe fn is_iterable(this: *const Self) -> bool { (*this).is_iterable }

    #[inline]
    pub unsafe fn new(heap: *mut Heap) -> Self {
        let mut this = Self {
            base: GCRootsProvider::new(),
            hasher: rt::room!(hash<usize>),
            heap,
            invalidated: false,
            size: 0,
            capacity: 0,
            mask: 0,
            keys: ptr::null_mut(),
            values: ptr::null_mut(),
            is_iterable: false,
        };
        this.base.vptr = rt::table!(IDENTITY_MAP_BASE_VTABLE);
        this
    }

    #[inline(always)]
    pub unsafe fn new_pointer_array(this: *mut Self, length: usize, value: usize) -> *mut usize {
        ((**(this as *const *const IdentityMapBaseVtable)).new_pointer_array)(this, length, value)
    }

    #[inline(always)]
    pub unsafe fn delete_pointer_array(this: *mut Self, array: *mut usize, length: usize) {
        ((**(this as *const *const IdentityMapBaseVtable)).delete_pointer_array)(this, array, length)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapBaseVtable {
    pub destroy: unsafe fn(*mut IdentityMapBase),
    pub delete: unsafe fn(*mut IdentityMapBase),
    pub iterate: unsafe fn(*mut IdentityMapBase, *mut RootVisitor),
    pub gc_epilogue_in_safepoint: unsafe fn(*mut IdentityMapBase, GCType),
    pub new_pointer_array: unsafe fn(*mut IdentityMapBase, usize, usize) -> *mut usize,
    pub delete_pointer_array: unsafe fn(*mut IdentityMapBase, *mut usize, usize),
}

pub static IDENTITY_MAP_BASE_VTABLE: rt::Const<(rt::VTable<IdentityMapBaseVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: IdentityMapBaseVtable {
        destroy: IdentityMapBase::destroy,
        delete: |p0| unsafe {
            IdentityMapBase::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        iterate: IdentityMapBase::iterate,
        gc_epilogue_in_safepoint: IdentityMapBase::gc_epilogue_in_safepoint,
        new_pointer_array: |p0, p1, p2| rt::pure_virtual(),
        delete_pointer_array: |p0, p1, p2| rt::pure_virtual(),
    },
},));

/// Implements an identity map from object addresses to a given value type {V}.
/// The map is robust w.r.t. garbage collection by synchronization with the
/// supplied {heap}.
///
///  * Keys are treated as strong roots.
///  * The value type {V} must be reinterpret_cast'able to {uintptr_t}
///  * The value type {V} must not be a heap type.
///
/// Note: IdentityMap methods must not be called during the mark-compact phase
/// since rehashing there may lead to incorrect results.
/// Note: When using IdentityMap in concurrent settings, be aware that reads
/// (e.g. `Find`) may trigger lazy rehashing and thus must be treated as write
/// operations wrt synchronization.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMap<V, AllocationPolicy> {
    pub base: GCRootsProvider,
    pub hasher: hash<usize>,
    pub heap: *mut Heap,
    /// Set to true on GCs. We need to Rehash() once true.
    pub invalidated: bool,
    pub size: i32,
    pub capacity: i32,
    pub mask: i32,
    pub keys: *mut usize,
    pub values: *mut usize,
    pub is_iterable: bool,
    pub allocator: AllocationPolicy,
    pub _of: PhantomData<V>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapZoneAllocationPolicy<V> {
    pub base: IdentityMapBase,
    pub allocator: ZoneAllocationPolicy,
    pub _of: PhantomData<V>,
}

pub type IdentityMapDefaultAllocationPolicy = IdentityMap<*mut vector<i32, allocator<i32>>, DefaultAllocationPolicy>;

pub type CanonicalHandlesMap = IdentityMapZoneAllocationPolicy<*mut usize>;

/// Iterator over IdentityMap. The IteratableScope used to create this Iterator
/// must be live for the duration of the iteration.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapIterator<V, AllocationPolicy, T = IdentityMap<V, AllocationPolicy>> {
    pub map: *mut T,
    pub index: i32,
    pub _of: PhantomData<(V, AllocationPolicy)>,
}

impl<V: Copy, AllocationPolicy: Copy, T: Copy> IdentityMapIterator<V, AllocationPolicy, T> {
    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        (*this).index = IdentityMapBase::next_index((*this).map as *const IdentityMapBase, (*this).index);
        this
    }

    #[inline]
    pub unsafe fn entry(self) -> *mut V {
        IdentityMapBase::entry_at_index(self.map as *const IdentityMapBase, self.index) as *mut V
    }

    #[inline]
    pub unsafe fn ne(self, other: Self) -> bool { self.index != other.index }

    #[inline]
    pub unsafe fn new(map: *mut T, index: i32) -> Self { Self { map, index, _of: PhantomData } }
}

impl<V: Copy, AllocationPolicy: Copy> IdentityMapIterator<V, AllocationPolicy> {
    #[inline]
    pub unsafe fn key(self) -> TaggedObject {
        TaggedObject::with_usize(IdentityMapBase::key_at_index(self.map as *const IdentityMapBase, self.index))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratableScope<V, AllocationPolicy, T = IdentityMap<V, AllocationPolicy>> {
    pub map: *mut T,
    pub _of: PhantomData<(V, AllocationPolicy)>,
}

impl<V: Copy, AllocationPolicy: Copy, T: Copy> IteratableScope<V, AllocationPolicy, T> {
    #[inline]
    pub unsafe fn new(map: *mut T) -> Self {
        let this = Self { map, _of: PhantomData };
        check!(!IdentityMapBase::is_iterable(this.map as *const IdentityMapBase), c"!map_->is_iterable()");
        IdentityMapBase::enable_iteration(this.map as *mut IdentityMapBase);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        check!(IdentityMapBase::is_iterable((*this).map as *const IdentityMapBase), c"map_->is_iterable()");
        IdentityMapBase::disable_iteration((*this).map as *mut IdentityMapBase);
    }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> IdentityMapIterator<V, AllocationPolicy, T> {
        IdentityMapIterator::new((*this).map, IdentityMapBase::next_index((*this).map as *const IdentityMapBase, -1))
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> IdentityMapIterator<V, AllocationPolicy, T> {
        IdentityMapIterator::new((*this).map, IdentityMapBase::capacity((*this).map as *const IdentityMapBase))
    }
}

impl<V: Copy, AllocationPolicy: Copy, T: Copy> rt::Destroy for IteratableScope<V, AllocationPolicy, T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut IteratableScope<V, AllocationPolicy, T>) { IteratableScope::destroy(this) }
}

impl IdentityMap<i32, DefaultAllocationPolicy> {
    #[inline]
    pub unsafe fn new(heap: *mut Heap, allocator: DefaultAllocationPolicy) -> Self {
        let mut this = Self {
            base: rt::room!(GCRootsProvider),
            hasher: rt::room!(hash<usize>),
            heap: ptr::null_mut(),
            invalidated: false,
            size: 0,
            capacity: 0,
            mask: 0,
            keys: ptr::null_mut(),
            values: ptr::null_mut(),
            is_iterable: false,
            allocator: rt::room!(DefaultAllocationPolicy),
            _of: PhantomData,
        };
        *(&raw mut this as *mut IdentityMapBase) = IdentityMapBase::new(heap);
        this.base.vptr = rt::table!(IDENTITY_MAP_I32_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(IDENTITY_MAP_I32_VTABLE);
        Self::clear(this);
        IdentityMapBase::destroy(this as *mut IdentityMapBase);
    }

    /// TODO(ishell): consider removing virtual methods in favor of combining
    /// IdentityMapBase and IdentityMap into one class. This would also save
    /// space when sizeof(V) is less than sizeof(uintptr_t).
    #[inline]
    pub unsafe fn new_pointer_array(this: *mut Self, length: usize, value: usize) -> *mut usize {
        let result = DefaultAllocationPolicy::allocate_array::<usize>(&raw mut (*this).allocator, length);
        uninitialized_fill_n(result, length, &raw const value);
        result
    }

    #[inline]
    pub unsafe fn delete_pointer_array(this: *mut Self, array: *mut usize, length: usize) {
        DefaultAllocationPolicy::delete_array(&raw mut (*this).allocator, array, length);
    }
}

impl IdentityMapDefaultAllocationPolicy {
    #[inline]
    pub unsafe fn new(heap: *mut Heap, allocator: DefaultAllocationPolicy) -> Self {
        let mut this = Self {
            base: rt::room!(GCRootsProvider),
            hasher: rt::room!(hash<usize>),
            heap: ptr::null_mut(),
            invalidated: false,
            size: 0,
            capacity: 0,
            mask: 0,
            keys: ptr::null_mut(),
            values: ptr::null_mut(),
            is_iterable: false,
            allocator: rt::room!(DefaultAllocationPolicy),
            _of: PhantomData,
        };
        *(&raw mut this as *mut IdentityMapBase) = IdentityMapBase::new(heap);
        this.base.vptr = rt::table!(IDENTITY_MAP_I32_VECTOR_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(IDENTITY_MAP_I32_VECTOR_VTABLE);
        Self::clear(this);
        IdentityMapBase::destroy(this as *mut IdentityMapBase);
    }

    #[inline]
    pub unsafe fn new_pointer_array(this: *mut Self, length: usize, value: usize) -> *mut usize {
        let result = DefaultAllocationPolicy::allocate_array::<usize>(&raw mut (*this).allocator, length);
        uninitialized_fill_n(result, length, &raw const value);
        result
    }

    #[inline]
    pub unsafe fn delete_pointer_array(this: *mut Self, array: *mut usize, length: usize) {
        DefaultAllocationPolicy::delete_array(&raw mut (*this).allocator, array, length);
    }
}

impl IdentityMap<u32, FreeStoreAllocationPolicy> {
    #[inline]
    pub unsafe fn new(heap: *mut Heap, allocator: FreeStoreAllocationPolicy) -> Self {
        let mut this = Self {
            base: rt::room!(GCRootsProvider),
            hasher: rt::room!(hash<usize>),
            heap: ptr::null_mut(),
            invalidated: false,
            size: 0,
            capacity: 0,
            mask: 0,
            keys: ptr::null_mut(),
            values: ptr::null_mut(),
            is_iterable: false,
            allocator: rt::room!(FreeStoreAllocationPolicy),
            _of: PhantomData,
        };
        *(&raw mut this as *mut IdentityMapBase) = IdentityMapBase::new(heap);
        this.base.vptr = rt::table!(IDENTITY_MAP_U32_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(IDENTITY_MAP_U32_VTABLE);
        Self::clear(this);
        IdentityMapBase::destroy(this as *mut IdentityMapBase);
    }

    /// Insert the value for the given key. The key must not have previously
    /// existed.
    #[inline]
    pub unsafe fn insert(this: *mut Self, key: DirectHandle<Object>, v: u32) {
        Self::insert_tagged(this, key.deref_object(), v);
    }

    #[inline]
    pub unsafe fn delete(this: *mut Self, key: DirectHandle<Object>, deleted_value: *mut u32) -> bool {
        Self::delete_tagged(this, key.deref_object(), deleted_value)
    }

    #[inline]
    pub unsafe fn new_pointer_array(this: *mut Self, length: usize, value: usize) -> *mut usize {
        let result = FreeStoreAllocationPolicy::allocate_array(&raw mut (*this).allocator, length);
        uninitialized_fill_n(result, length, &raw const value);
        result
    }

    #[inline]
    pub unsafe fn delete_pointer_array(this: *mut Self, array: *mut usize, length: usize) {
        FreeStoreAllocationPolicy::delete_array(&raw mut (*this).allocator, array, length);
    }
}

impl IdentityMapZoneAllocationPolicy<u32> {
    #[inline]
    pub unsafe fn new(heap: *mut Heap, allocator: ZoneAllocationPolicy) -> Self {
        let mut this = Self { base: IdentityMapBase::new(heap), allocator, _of: PhantomData };
        this.base.base.vptr = rt::table!(IDENTITY_MAP_ZONE_ALLOCATION_POLICY_U32_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(IDENTITY_MAP_ZONE_ALLOCATION_POLICY_U32_VTABLE);
        Self::clear(this);
        IdentityMapBase::destroy(this as *mut IdentityMapBase);
    }

    #[inline]
    pub unsafe fn new_pointer_array(this: *mut Self, length: usize, value: usize) -> *mut usize {
        let result = ZoneAllocationPolicy::allocate_array::<usize>(&raw mut (*this).allocator, length);
        uninitialized_fill_n(result, length, &raw const value);
        result
    }

    #[inline]
    pub unsafe fn delete_pointer_array(this: *mut Self, array: *mut usize, length: usize) {}
}

impl CanonicalHandlesMap {
    #[inline]
    pub unsafe fn new(heap: *mut Heap, allocator: ZoneAllocationPolicy) -> Self {
        let mut this = Self { base: IdentityMapBase::new(heap), allocator, _of: PhantomData };
        this.base.base.vptr = rt::table!(IDENTITY_MAP_ZONE_ALLOCATION_POLICY_USIZE_VTABLE);
        this
    }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const CanonicalHandlesMapVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(IDENTITY_MAP_ZONE_ALLOCATION_POLICY_USIZE_VTABLE);
        Self::clear(this);
        IdentityMapBase::destroy(this as *mut IdentityMapBase);
    }

    #[inline]
    pub unsafe fn new_pointer_array(this: *mut Self, length: usize, value: usize) -> *mut usize {
        let result = ZoneAllocationPolicy::allocate_array::<usize>(&raw mut (*this).allocator, length);
        uninitialized_fill_n(result, length, &raw const value);
        result
    }

    #[inline]
    pub unsafe fn delete_pointer_array(this: *mut Self, array: *mut usize, length: usize) {}
}

impl IdentityMap<SerializerReference, DefaultAllocationPolicy> {
    #[inline]
    pub unsafe fn new(heap: *mut Heap, allocator: DefaultAllocationPolicy) -> Self {
        let mut this = Self {
            base: rt::room!(GCRootsProvider),
            hasher: rt::room!(hash<usize>),
            heap: ptr::null_mut(),
            invalidated: false,
            size: 0,
            capacity: 0,
            mask: 0,
            keys: ptr::null_mut(),
            values: ptr::null_mut(),
            is_iterable: false,
            allocator: rt::room!(DefaultAllocationPolicy),
            _of: PhantomData,
        };
        *(&raw mut this as *mut IdentityMapBase) = IdentityMapBase::new(heap);
        this.base.vptr = rt::table!(IDENTITY_MAP_SERIALIZER_REFERENCE_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(IDENTITY_MAP_SERIALIZER_REFERENCE_VTABLE);
        Self::clear(this);
        IdentityMapBase::destroy(this as *mut IdentityMapBase);
    }

    #[inline]
    pub unsafe fn new_pointer_array(this: *mut Self, length: usize, value: usize) -> *mut usize {
        let result = DefaultAllocationPolicy::allocate_array::<usize>(&raw mut (*this).allocator, length);
        uninitialized_fill_n(result, length, &raw const value);
        result
    }

    #[inline]
    pub unsafe fn delete_pointer_array(this: *mut Self, array: *mut usize, length: usize) {
        DefaultAllocationPolicy::delete_array(&raw mut (*this).allocator, array, length);
    }
}

impl<V: Copy, AllocationPolicy: Copy> IdentityMap<V, AllocationPolicy> {
    /// Searches this map for the given key using the object's address
    /// as the identity, returning:
    ///    found => a pointer to the storage location for the value, true
    ///    not found => a pointer to a new storage location for the value, false
    #[inline]
    pub unsafe fn find_or_insert(this: *mut Self, key: DirectHandle<Object>) -> IdentityMapFindResult<V> {
        Self::find_or_insert_tagged(this, key.deref_object())
    }

    #[inline]
    pub unsafe fn find_or_insert_tagged(this: *mut Self, key: TaggedObject) -> IdentityMapFindResult<V> {
        let raw = IdentityMapBase::find_or_insert_entry(this as *mut IdentityMapBase, key.base.ptr());
        IdentityMapFindResult::<V> { entry: raw.entry as *mut V, already_exists: raw.already_exists }
    }

    /// Searches this map for the given key using the object's address
    /// as the identity, returning:
    ///    found => a pointer to the storage location for the value
    ///    not found => {nullptr}
    #[inline]
    pub unsafe fn find(this: *const Self, key: DirectHandle<Object>) -> *mut V {
        Self::find_tagged(this, key.deref_object())
    }

    #[inline]
    pub unsafe fn find_tagged(this: *const Self, key: TaggedObject) -> *mut V {
        IdentityMapBase::find_entry(this as *const IdentityMapBase, key.base.ptr()) as *mut V
    }

    #[inline]
    pub unsafe fn insert_tagged(this: *mut Self, key: TaggedObject, v: V) {
        *(IdentityMapBase::insert_entry(this as *mut IdentityMapBase, key.base.ptr()) as *mut V) = v;
    }

    #[inline]
    pub unsafe fn delete_tagged(this: *mut Self, key: TaggedObject, deleted_value: *mut V) -> bool {
        let mut v: usize = 0;
        let deleted_something = IdentityMapBase::delete_entry(this as *mut IdentityMapBase, key.base.ptr(), &raw mut v);
        if !deleted_value.is_null() && deleted_something {
            *deleted_value = *(&raw mut v as *mut V);
        }
        deleted_something
    }

    /// Removes all elements from the map.
    #[inline]
    pub unsafe fn clear(this: *mut Self) { IdentityMapBase::clear(this as *mut IdentityMapBase); }
}

impl<V: Copy> IdentityMapZoneAllocationPolicy<V> {
    #[inline]
    pub unsafe fn find_or_insert(this: *mut Self, key: DirectHandle<Object>) -> IdentityMapFindResult<V> {
        Self::find_or_insert_tagged(this, key.deref_object())
    }

    #[inline]
    pub unsafe fn find_or_insert_tagged(this: *mut Self, key: TaggedObject) -> IdentityMapFindResult<V> {
        let raw = IdentityMapBase::find_or_insert_entry(this as *mut IdentityMapBase, key.base.ptr());
        IdentityMapFindResult::<V> { entry: raw.entry as *mut V, already_exists: raw.already_exists }
    }

    #[inline]
    pub unsafe fn find(this: *const Self, key: DirectHandle<Object>) -> *mut V {
        Self::find_tagged(this, key.deref_object())
    }

    #[inline]
    pub unsafe fn find_tagged(this: *const Self, key: TaggedObject) -> *mut V {
        IdentityMapBase::find_entry(this as *const IdentityMapBase, key.base.ptr()) as *mut V
    }

    #[inline]
    pub unsafe fn insert(this: *mut Self, key: DirectHandle<Object>, v: V) {
        Self::insert_tagged(this, key.deref_object(), v);
    }

    #[inline]
    pub unsafe fn insert_tagged(this: *mut Self, key: TaggedObject, v: V) {
        *(IdentityMapBase::insert_entry(this as *mut IdentityMapBase, key.base.ptr()) as *mut V) = v;
    }

    #[inline]
    pub unsafe fn clear(this: *mut Self) { IdentityMapBase::clear(this as *mut IdentityMapBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapVtable<V, AllocationPolicy, T = IdentityMap<V, AllocationPolicy>> {
    pub destroy: unsafe fn(*mut T),
    pub delete: unsafe fn(*mut T),
    pub iterate: unsafe fn(*mut T, *mut RootVisitor),
    pub gc_epilogue_in_safepoint: unsafe fn(*mut T, GCType),
    pub new_pointer_array: unsafe fn(*mut T, usize, usize) -> *mut usize,
    pub delete_pointer_array: unsafe fn(*mut T, *mut usize, usize),
    pub _of: PhantomData<(V, AllocationPolicy)>,
}

pub static IDENTITY_MAP_I32_VTABLE: rt::Const<(rt::VTable<IdentityMapVtable<i32, DefaultAllocationPolicy>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: IdentityMapVtable::<i32, DefaultAllocationPolicy, IdentityMap<i32, DefaultAllocationPolicy>> {
            destroy: IdentityMap::<i32, DefaultAllocationPolicy>::destroy,
            delete: |p0| unsafe {
                IdentityMap::<i32, DefaultAllocationPolicy>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            iterate: |p0, p1| unsafe { IdentityMapBase::iterate(p0 as *mut IdentityMapBase, p1) },
            gc_epilogue_in_safepoint: |p0, p1| unsafe {
                IdentityMapBase::gc_epilogue_in_safepoint(p0 as *mut IdentityMapBase, p1)
            },
            new_pointer_array: IdentityMap::<i32, DefaultAllocationPolicy>::new_pointer_array,
            delete_pointer_array: IdentityMap::<i32, DefaultAllocationPolicy>::delete_pointer_array,
            _of: PhantomData,
        },
    },));

pub type IdentityMapVtable_2 = IdentityMapVtable<*mut vector<i32, allocator<i32>>, DefaultAllocationPolicy>;

pub static IDENTITY_MAP_I32_VECTOR_VTABLE: rt::Const<(rt::VTable<IdentityMapVtable_2>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: IdentityMapVtable_2 {
            destroy: IdentityMapDefaultAllocationPolicy::destroy,
            delete: |p0| unsafe {
                IdentityMapDefaultAllocationPolicy::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            iterate: |p0, p1| unsafe { IdentityMapBase::iterate(p0 as *mut IdentityMapBase, p1) },
            gc_epilogue_in_safepoint: |p0, p1| unsafe {
                IdentityMapBase::gc_epilogue_in_safepoint(p0 as *mut IdentityMapBase, p1)
            },
            new_pointer_array: IdentityMapDefaultAllocationPolicy::new_pointer_array,
            delete_pointer_array: IdentityMapDefaultAllocationPolicy::delete_pointer_array,
            _of: PhantomData,
        },
    },));

pub static IDENTITY_MAP_U32_VTABLE: rt::Const<(rt::VTable<IdentityMapVtable<u32, FreeStoreAllocationPolicy>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: IdentityMapVtable::<u32, FreeStoreAllocationPolicy, IdentityMap<u32, FreeStoreAllocationPolicy>> {
            destroy: IdentityMap::<u32, FreeStoreAllocationPolicy>::destroy,
            delete: |p0| unsafe {
                IdentityMap::<u32, FreeStoreAllocationPolicy>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            iterate: |p0, p1| unsafe { IdentityMapBase::iterate(p0 as *mut IdentityMapBase, p1) },
            gc_epilogue_in_safepoint: |p0, p1| unsafe {
                IdentityMapBase::gc_epilogue_in_safepoint(p0 as *mut IdentityMapBase, p1)
            },
            new_pointer_array: IdentityMap::<u32, FreeStoreAllocationPolicy>::new_pointer_array,
            delete_pointer_array: IdentityMap::<u32, FreeStoreAllocationPolicy>::delete_pointer_array,
            _of: PhantomData,
        },
    },));

pub static IDENTITY_MAP_ZONE_ALLOCATION_POLICY_U32_VTABLE: rt::Const<(
    rt::VTable<IdentityMapVtable<u32, ZoneAllocationPolicy, IdentityMapZoneAllocationPolicy<u32>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: IdentityMapVtable::<u32, ZoneAllocationPolicy, IdentityMapZoneAllocationPolicy<u32>> {
        destroy: IdentityMapZoneAllocationPolicy::<u32>::destroy,
        delete: |p0| unsafe {
            IdentityMapZoneAllocationPolicy::<u32>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        iterate: |p0, p1| unsafe { IdentityMapBase::iterate(p0 as *mut IdentityMapBase, p1) },
        gc_epilogue_in_safepoint: |p0, p1| unsafe {
            IdentityMapBase::gc_epilogue_in_safepoint(p0 as *mut IdentityMapBase, p1)
        },
        new_pointer_array: IdentityMapZoneAllocationPolicy::<u32>::new_pointer_array,
        delete_pointer_array: IdentityMapZoneAllocationPolicy::<u32>::delete_pointer_array,
        _of: PhantomData,
    },
},));

pub type CanonicalHandlesMapVtable = IdentityMapVtable<*mut usize, ZoneAllocationPolicy, CanonicalHandlesMap>;

pub static IDENTITY_MAP_ZONE_ALLOCATION_POLICY_USIZE_VTABLE: rt::Const<(rt::VTable<CanonicalHandlesMapVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CanonicalHandlesMapVtable {
            destroy: CanonicalHandlesMap::destroy,
            delete: |p0| unsafe {
                CanonicalHandlesMap::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            iterate: |p0, p1| unsafe { IdentityMapBase::iterate(p0 as *mut IdentityMapBase, p1) },
            gc_epilogue_in_safepoint: |p0, p1| unsafe {
                IdentityMapBase::gc_epilogue_in_safepoint(p0 as *mut IdentityMapBase, p1)
            },
            new_pointer_array: CanonicalHandlesMap::new_pointer_array,
            delete_pointer_array: CanonicalHandlesMap::delete_pointer_array,
            _of: PhantomData,
        },
    },));

pub static IDENTITY_MAP_SERIALIZER_REFERENCE_VTABLE: rt::Const<(
    rt::VTable<IdentityMapVtable<SerializerReference, DefaultAllocationPolicy>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: IdentityMapVtable::<
        SerializerReference,
        DefaultAllocationPolicy,
        IdentityMap<SerializerReference, DefaultAllocationPolicy>,
    > {
        destroy: IdentityMap::<SerializerReference, DefaultAllocationPolicy>::destroy,
        delete: |p0| unsafe {
            IdentityMap::<SerializerReference, DefaultAllocationPolicy>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        iterate: |p0, p1| unsafe { IdentityMapBase::iterate(p0 as *mut IdentityMapBase, p1) },
        gc_epilogue_in_safepoint: |p0, p1| unsafe {
            IdentityMapBase::gc_epilogue_in_safepoint(p0 as *mut IdentityMapBase, p1)
        },
        new_pointer_array: IdentityMap::<SerializerReference, DefaultAllocationPolicy>::new_pointer_array,
        delete_pointer_array: IdentityMap::<SerializerReference, DefaultAllocationPolicy>::delete_pointer_array,
        _of: PhantomData,
    },
},));

rt::forward!(CanonicalHandlesMap as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

pub const INITIAL_IDENTITY_MAP_SIZE: i32 = 4;

pub const RESIZE_FACTOR: i32 = 2;

impl IdentityMapBase {
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(IDENTITY_MAP_BASE_VTABLE);
        // Clear must be called by the subclass to avoid calling the virtual
        // delete_array function from the destructor.
        rt::dcheck!((*this).keys.is_null());
        GCRootsProvider::destroy(this as *mut GCRootsProvider);
    }

    pub unsafe fn clear(this: *mut Self) {
        if !(*this).keys.is_null() {
            rt::dcheck!(!Self::is_iterable(this));
            Heap::remove_global_gc_roots_provider((*this).heap, this as *mut GCRootsProvider);
            Self::delete_pointer_array(this, (*this).keys, (*this).capacity as usize);
            Self::delete_pointer_array(this, (*this).values, (*this).capacity as usize);
            (*this).keys = ptr::null_mut();
            (*this).values = ptr::null_mut();
            (*this).size = 0;
            (*this).capacity = 0;
            (*this).mask = 0;
        }
    }

    pub unsafe fn enable_iteration(this: *mut Self) {
        check!(!Self::is_iterable(this), c"!is_iterable()");
        (*this).is_iterable = true;
    }

    pub unsafe fn disable_iteration(this: *mut Self) {
        check!(Self::is_iterable(this), c"is_iterable()");
        (*this).is_iterable = false;
    }

    /// Internal implementation should not be called directly by subclasses.
    /// The result is {index, found}. The index is either:
    ///   * The index where the key was found (found=true)
    ///   * The index of the first empty space encountered (found=false)
    ///   * -1 if the table is full and the key was not found (found=false)
    pub unsafe fn scan_keys_for(this: *const Self, address: usize, hash: u32) -> pair<i32, bool> {
        let start = hash as i32 & (*this).mask;
        let not_mapped = ReadOnlyRoots::from_heap((*this).heap).not_mapped_symbol().base.base.base.ptr();
        let mut index = start;
        while index < (*this).capacity {
            if *(*this).keys.offset(index as isize) == address {
                // Found.
                return pair::with_u1(index, true);
            }
            if *(*this).keys.offset(index as isize) == not_mapped {
                // Not found.
                return pair::with_u1(index, false);
            }
            index = index.wrapping_add(1);
        }
        let mut index: i32 = 0;
        while index < start {
            if *(*this).keys.offset(index as isize) == address {
                // Found.
                return pair::with_u1(index, true);
            }
            if *(*this).keys.offset(index as isize) == not_mapped {
                // Not found.
                return pair::with_u1(index, false);
            }
            index = index.wrapping_add(1);
        }
        pair::with_u1(-1, false)
    }

    pub unsafe fn should_grow(this: *const Self) -> bool {
        // Grow the map if we reached >= 80% occupancy.
        (*this).size.wrapping_add((*this).size / 4) >= (*this).capacity
    }

    pub unsafe fn insert_key(this: *mut Self, address: usize, hash: u32) -> pair<i32, bool> {
        rt::dcheck!(!matches!(Heap::gc_state((*this).heap), HeapState::MARK_COMPACT));
        rt::dcheck!(!(*this).invalidated);
        if Self::should_grow(this) {
            Self::resize(this, (*this).capacity.wrapping_mul(RESIZE_FACTOR));
        }
        let not_mapped = ReadOnlyRoots::from_heap((*this).heap).not_mapped_symbol().base.base.base.ptr();
        let start = hash as i32 & (*this).mask;
        // Guaranteed to terminate since size < capacity, there must be at least
        // one empty slot.
        let mut index = start;
        loop {
            if *(*this).keys.offset(index as isize) == address {
                // Found.
                return pair::with_u1(index, true);
            }
            if *(*this).keys.offset(index as isize) == not_mapped {
                // Free entry.
                (*this).size = (*this).size.wrapping_add(1);
                rt::dcheck!((*this).size <= (*this).capacity);
                *(*this).keys.offset(index as isize) = address;
                return pair::with_u1(index, false);
            }
            index = index.wrapping_add(1) & (*this).mask;
            // We should never loop back to the start.
            rt::dcheck!(index != start);
        }
    }

    pub unsafe fn delete_index(this: *mut Self, mut index: i32, deleted_value: *mut usize) -> bool {
        rt::dcheck!(!matches!(Heap::gc_state((*this).heap), HeapState::MARK_COMPACT));
        if !deleted_value.is_null() {
            *deleted_value = *(*this).values.offset(index as isize);
        }
        let not_mapped = ReadOnlyRoots::from_heap((*this).heap).not_mapped_symbol().base.base.base.ptr();
        rt::dcheck!(*(*this).keys.offset(index as isize) != not_mapped);
        *(*this).keys.offset(index as isize) = not_mapped;
        *(*this).values.offset(index as isize) = 0;
        (*this).size = (*this).size.wrapping_sub(1);
        rt::dcheck!((*this).size >= 0);
        if (*this).capacity > INITIAL_IDENTITY_MAP_SIZE
            && (*this).size.wrapping_mul(RESIZE_FACTOR) < (*this).capacity / RESIZE_FACTOR
        {
            Self::resize(this, (*this).capacity / RESIZE_FACTOR);
            // No need to fix collisions as resize reinserts keys.
            return true;
        }
        // Move any collisions to their new correct location.
        let mut next_index = index;
        loop {
            next_index = next_index.wrapping_add(1) & (*this).mask;
            let key = *(*this).keys.offset(next_index as isize);
            if key == not_mapped {
                break;
            }
            let expected_index = Self::hash(this, key) as i32 & (*this).mask;
            if index < next_index {
                if index < expected_index && expected_index <= next_index {
                    continue;
                }
            } else if index < expected_index || expected_index <= next_index {
                continue;
            }
            rt::dcheck!(not_mapped == *(*this).keys.offset(index as isize));
            rt::dcheck!(*(*this).values.offset(index as isize) == 0);
            swap_mut((*this).keys.offset(index as isize), (*this).keys.offset(next_index as isize));
            swap_mut((*this).values.offset(index as isize), (*this).values.offset(next_index as isize));
            index = next_index;
        }
        true
    }

    pub unsafe fn lookup(this: *const Self, key: usize) -> i32 {
        rt::dcheck!(!matches!(Heap::gc_state((*this).heap), HeapState::MARK_COMPACT));
        let hash = Self::hash(this, key);
        let pair { first: mut index, second: mut found } = Self::scan_keys_for(this, key, hash);
        if !found && (*this).invalidated {
            // Miss; rehash if there was a GC, then lookup again.
            Self::rehash(this as *mut Self);
            pair { first: index, second: found } = Self::scan_keys_for(this, key, hash);
        }
        if found { index } else { -1 }
    }

    pub unsafe fn lookup_or_insert(this: *mut Self, key: usize) -> pair<i32, bool> {
        rt::dcheck!(!matches!(Heap::gc_state((*this).heap), HeapState::MARK_COMPACT));
        let hash = Self::hash(this, key);
        // Perform an optimistic lookup.
        let pair { first: mut index, second: mut already_exists } = Self::scan_keys_for(this, key, hash);
        if !already_exists {
            // Miss; rehash if there was a GC, then insert.
            if (*this).invalidated {
                Self::rehash(this);
                index = -1;
            }
            if index < 0 || Self::should_grow(this) {
                pair { first: index, second: already_exists } = Self::insert_key(this, key, hash);
            } else {
                // If rehashing is not necessary, and the table is already big enough,
                // then avoid calling insert_key because it would search the table again
                // and we already found an adequate location to insert the new key.
                (*this).size = (*this).size.wrapping_add(1);
                rt::dcheck!((*this).size <= (*this).capacity);
                // DCHECK_EQ(keys[index], ReadOnlyRoots(heap).not_mapped_symbol().ptr());
                *(*this).keys.offset(index as isize) = key;
            }
        }
        rt::dcheck!(index >= 0);
        pair::with_u1(index, already_exists)
    }

    pub unsafe fn hash(this: *const Self, address: usize) -> u32 {
        let _cmp =
            cmp_ne_impl_usize(address, ReadOnlyRoots::from_heap((*this).heap).not_mapped_symbol().base.base.base.ptr());
        rt::check!(_cmp, v8_fatal, c"address != ReadOnlyRoots(heap_).not_mapped_symbol().ptr()");
        (*this).hasher.call(address) as u32
    }

    /// Searches this map for the given key using the object's address
    /// as the identity, returning:
    ///    found => a pointer to the storage location for the value, true
    ///    not found => a pointer to a new storage location for the value, false
    pub unsafe fn find_or_insert_entry(this: *mut Self, key: usize) -> IdentityMapFindResult<usize> {
        rt::dcheck!(!matches!(Heap::gc_state((*this).heap), HeapState::MARK_COMPACT));
        // Don't allow insertion while iterable.
        rt::check!(!Self::is_iterable(this), v8_fatal, c"!is_iterable()");
        if (*this).capacity == 0 {
            return IdentityMapFindResult::<usize> { entry: Self::insert_entry(this, key), already_exists: false };
        }
        let lookup_result = Self::lookup_or_insert(this, key);
        IdentityMapFindResult::<usize> {
            entry: (*this).values.offset(lookup_result.first as isize),
            already_exists: lookup_result.second,
        }
    }

    /// Searches this map for the given key using the object's address
    /// as the identity, returning:
    ///    found => a pointer to the storage location for the value
    ///    not found => {nullptr}
    pub unsafe fn find_entry(this: *const Self, key: usize) -> *mut usize {
        rt::dcheck!(!matches!(Heap::gc_state((*this).heap), HeapState::MARK_COMPACT));
        // Don't allow find by key while iterable (might rehash).
        check!(!Self::is_iterable(this), c"!is_iterable()");
        if (*this).size == 0 {
            return ptr::null_mut();
        }
        let index = Self::lookup(this, key);
        if index >= 0 { (*this).values.offset(index as isize) } else { ptr::null_mut() }
    }

    /// Inserts the given key using the object's address as the identity, returning
    /// a pointer to the new storage location for the value.
    pub unsafe fn insert_entry(this: *mut Self, key: usize) -> *mut usize {
        rt::dcheck!(!matches!(Heap::gc_state((*this).heap), HeapState::MARK_COMPACT));
        // Don't allow find by key while iterable (might rehash).
        check!(!Self::is_iterable(this), c"!is_iterable()");
        if (*this).capacity == 0 {
            // Allocate the initial storage for keys and values.
            (*this).capacity = INITIAL_IDENTITY_MAP_SIZE;
            (*this).mask = INITIAL_IDENTITY_MAP_SIZE - 1;
            (*this).invalidated = false;
            let not_mapped = ReadOnlyRoots::from_heap((*this).heap).not_mapped_symbol().base.base.base.ptr();
            (*this).keys = Self::new_pointer_array(this, (*this).capacity as usize, not_mapped);
            let mut i: i32 = 0;
            while i < (*this).capacity {
                *(*this).keys.offset(i as isize) = not_mapped;
                i += 1;
            }
            (*this).values = Self::new_pointer_array(this, (*this).capacity as usize, 0);
            // Register with the GC. Appending to Heap because IdentityMap is passed
            // around between threads.
            Heap::add_global_gc_roots_provider((*this).heap, this as *mut GCRootsProvider);
        } else {
            // Rehash if there was a GC, then insert.
            if (*this).invalidated {
                Self::rehash(this);
            }
        }
        let pair { first: index, second: already_exists } = Self::insert_key(this, key, Self::hash(this, key));
        rt::dcheck!(!already_exists);
        (*this).values.offset(index as isize)
    }

    /// Deletes the given key from the map using the object's address as the
    /// identity, returning true iff the key was found (in which case, the value
    /// argument will be set to the deleted entry's value).
    pub unsafe fn delete_entry(this: *mut Self, key: usize, deleted_value: *mut usize) -> bool {
        // Don't allow deletion by key while iterable.
        rt::check!(!Self::is_iterable(this), v8_fatal, c"!is_iterable()");
        if (*this).size == 0 {
            return false;
        }
        let index = Self::lookup(this, key);
        if index < 0 {
            // No entry found.
            return false;
        }
        Self::delete_index(this, index, deleted_value)
    }

    pub unsafe fn key_at_index(this: *const Self, index: i32) -> usize {
        rt::dcheck!(0 <= index);
        rt::dcheck!(index < (*this).capacity);
        // DCHECK_NE(keys[index], ReadOnlyRoots(heap).not_mapped_symbol().ptr());
        // Must be iterable to access by index;
        rt::check!(Self::is_iterable(this), v8_fatal, c"is_iterable()");
        *(*this).keys.offset(index as isize)
    }

    pub unsafe fn entry_at_index(this: *const Self, index: i32) -> *mut usize {
        rt::dcheck!(0 <= index);
        rt::dcheck!(index < (*this).capacity);
        // DCHECK_NE(keys[index], ReadOnlyRoots(heap).not_mapped_symbol().ptr());
        // Must be iterable to access by index;
        rt::check!(Self::is_iterable(this), v8_fatal, c"is_iterable()");
        (*this).values.offset(index as isize)
    }

    pub unsafe fn next_index(this: *const Self, mut index: i32) -> i32 {
        rt::dcheck!(-1 <= index);
        rt::dcheck!(index <= (*this).capacity);
        // Must be iterable to access by index;
        rt::check!(Self::is_iterable(this), v8_fatal, c"is_iterable()");
        let not_mapped = ReadOnlyRoots::from_heap((*this).heap).not_mapped_symbol().base.base.base.ptr();
        index = index.wrapping_add(1);
        while index < (*this).capacity {
            if *(*this).keys.offset(index as isize) != not_mapped {
                return index;
            }
            index += 1;
        }
        (*this).capacity
    }

    pub unsafe fn rehash(this: *mut Self) {
        rt::dcheck!(!matches!(Heap::gc_state((*this).heap), HeapState::MARK_COMPACT));
        // Can't rehash while iterating.
        rt::check!(!Self::is_iterable(this), v8_fatal, c"!is_iterable()");
        // Mark as no longer invalidated.
        (*this).invalidated = false;
        // Assume that most objects won't be moved.
        rt::scoped!(VectorUsizePairUsize, reinsert = VectorUsizePairUsize::new());
        // Search the table looking for keys that wouldn't be found with their
        // current hashcode and evacuate them.
        let mut last_empty: i32 = -1;
        let not_mapped = ReadOnlyRoots::from_heap((*this).heap).not_mapped_symbol().base.base.base.ptr();
        let mut i: i32 = 0;
        while i < (*this).capacity {
            if *(*this).keys.offset(i as isize) == not_mapped {
                last_empty = i;
            } else {
                let pos = Self::hash(this, *(*this).keys.offset(i as isize)) as i32 & (*this).mask;
                if pos <= last_empty || pos > i {
                    // Evacuate an entry that is in the wrong place.
                    VectorUsizePairUsize::push_back(
                        &raw mut reinsert,
                        pair::with_u1(*(*this).keys.offset(i as isize), *(*this).values.offset(i as isize)),
                    );
                    *(*this).keys.offset(i as isize) = not_mapped;
                    *(*this).values.offset(i as isize) = 0;
                    last_empty = i;
                    (*this).size = (*this).size.wrapping_sub(1);
                }
            }
            i += 1;
        }
        // Reinsert all the key/value pairs that were in the wrong place.
        for pair in rt::values(
            VectorUsizePairUsize::begin_mut(&raw mut reinsert).__i,
            VectorUsizePairUsize::end_mut(&raw mut reinsert).__i,
        ) {
            let index = Self::insert_key(this, pair.first, Self::hash(this, pair.first)).first;
            rt::dcheck!(index >= 0);
            *(*this).values.offset(index as isize) = pair.second;
        }
    }

    pub unsafe fn resize(this: *mut Self, new_capacity: i32) {
        rt::dcheck!(!matches!(Heap::gc_state((*this).heap), HeapState::MARK_COMPACT));
        // Can't resize while iterating.
        rt::check!(!Self::is_iterable(this), v8_fatal, c"!is_iterable()");
        // Resize the internal storage and reinsert all the key/value pairs.
        rt::dcheck!(new_capacity > (*this).size);
        let old_capacity = (*this).capacity;
        let old_keys = (*this).keys;
        let old_values = (*this).values;
        (*this).capacity = new_capacity;
        (*this).mask = (*this).capacity.wrapping_sub(1);
        (*this).invalidated = false;
        (*this).size = 0;
        let not_mapped = ReadOnlyRoots::from_heap((*this).heap).not_mapped_symbol().base.base.base.ptr();
        (*this).keys = Self::new_pointer_array(this, (*this).capacity as usize, not_mapped);
        (*this).values = Self::new_pointer_array(this, (*this).capacity as usize, 0);
        for i in 0..old_capacity {
            if *old_keys.offset(i as isize) == not_mapped {
                continue;
            }
            let index =
                Self::insert_key(this, *old_keys.offset(i as isize), Self::hash(this, *old_keys.offset(i as isize)))
                    .first;
            rt::dcheck!(index >= 0);
            *(*this).values.offset(index as isize) = *old_values.offset(i as isize);
        }
        // Delete old storage;
        Self::delete_pointer_array(this, old_keys, old_capacity as usize);
        Self::delete_pointer_array(this, old_values, old_capacity as usize);
    }

    /// GCRootsProvider implementation.
    pub unsafe fn iterate(this: *mut Self, v: *mut RootVisitor) {
        RootVisitor::visit_root_pointers(
            v,
            Root::IdentityMap,
            ptr::null(),
            FullObjectSlot::with_ptr_ptr((*this).keys),
            FullObjectSlot::with_ptr_ptr((*this).keys.offset((*this).capacity as isize)),
        );
    }

    pub unsafe fn gc_epilogue_in_safepoint(this: *mut Self, gc_type: GCType) { (*this).invalidated = true; }
}
