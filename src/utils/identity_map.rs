// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/utils/identity-map.cc, src/utils/identity-map.h

use std::marker::PhantomData;
use std::ptr;
use crate::include::v8_callbacks::GCType;
use crate::lib::memory::{allocator, uninitialized_fill_n};
use crate::lib::utility::{pair, swap_mut};
use crate::lib::vector::{VectorUsizePairUsize, vector};
use crate::src::base::hashing::hash;
use crate::src::base::hashmap::DefaultAllocationPolicy;
use crate::src::base::logging::{check, check_ne, v8_fatal};
use crate::src::handles::handles::{DirectHandle, Handle};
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
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::heap::heap::HeapState};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapFindResult<T> {
    pub entry: Ptr<T>,
    pub already_exists: bool,
}

/// Base class of identity maps contains shared code for all template
/// instantiations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapBase {
    pub base: GCRootsProvider,
    pub hasher: hash<usize>,
    pub heap: Ptr<Heap>,
    /// Set to true on GCs. We need to Rehash() once true.
    pub invalidated: bool,
    pub size: i32,
    pub capacity: i32,
    pub mask: i32,
    pub keys: Ptr<usize>,
    pub values: Ptr<usize>,
    pub is_iterable: bool,
}

rt::derives!(IdentityMapBase, base: GCRootsProvider);

impl IdentityMapBase {
    #[inline]
    pub unsafe fn empty(&self) -> bool { self.size == 0 }

    #[inline]
    pub unsafe fn size(&self) -> i32 { self.size }

    #[inline]
    pub unsafe fn capacity(&self) -> i32 { self.capacity }

    #[inline]
    pub unsafe fn is_iterable(&self) -> bool { self.is_iterable }

    #[inline]
    pub unsafe fn new(heap: Ptr<Heap>) -> Self {
        let mut this = Self {
            base: GCRootsProvider::new(),
            hasher: rt::room!(hash<usize>),
            heap,
            invalidated: false,
            size: 0,
            capacity: 0,
            mask: 0,
            keys: Ptr::null(),
            values: Ptr::null(),
            is_iterable: false,
        };
        this.vptr = Ptr::new(rt::table!(IDENTITY_MAP_BASE_VTABLE));
        this
    }

    #[inline(always)]
    pub unsafe fn new_pointer_array(&self, length: usize, value: usize) -> Ptr<usize> {
        Ptr::new(((*self.p().cast::<Ptr<IdentityMapBaseVtable>>()).new_pointer_array)(self.p().raw(), length, value))
    }

    #[inline(always)]
    pub unsafe fn delete_pointer_array(&self, array: Ptr<usize>, length: usize) {
        ((*self.p().cast::<Ptr<IdentityMapBaseVtable>>()).delete_pointer_array)(self.p().raw(), array.raw(), length)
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
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        iterate: |p0, p1| unsafe { (*p0).iterate(Ptr::new(p1)) },
        gc_epilogue_in_safepoint: |p0, p1| unsafe { (*p0).gc_epilogue_in_safepoint(p1) },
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
    pub heap: Ptr<Heap>,
    /// Set to true on GCs. We need to Rehash() once true.
    pub invalidated: bool,
    pub size: i32,
    pub capacity: i32,
    pub mask: i32,
    pub keys: Ptr<usize>,
    pub values: Ptr<usize>,
    pub is_iterable: bool,
    pub allocator: AllocationPolicy,
    pub _of: PhantomData<V>,
}

rt::derives!([V: Copy, AllocationPolicy: Copy] IdentityMap<V, AllocationPolicy>, base: GCRootsProvider);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapZoneAllocationPolicy<V> {
    pub base: IdentityMapBase,
    pub allocator: ZoneAllocationPolicy,
    pub _of: PhantomData<V>,
}

rt::derives!([V: Copy] IdentityMapZoneAllocationPolicy<V>, base: IdentityMapBase);

pub type IdentityMapDefaultAllocationPolicy = IdentityMap<Ptr<vector<i32, allocator<i32>>>, DefaultAllocationPolicy>;

pub type CanonicalHandlesMap = IdentityMapZoneAllocationPolicy<Ptr<usize>>;

/// Iterator over IdentityMap. The IteratableScope used to create this Iterator
/// must be live for the duration of the iteration.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapIterator<V, AllocationPolicy, T = IdentityMap<V, AllocationPolicy>> {
    pub map: Ptr<T>,
    pub index: i32,
    pub _of: PhantomData<(V, AllocationPolicy)>,
}

impl<V: Copy, AllocationPolicy: Copy> IdentityMapIterator<V, AllocationPolicy> {
    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        self.m().index = self.map.cast::<IdentityMapBase>().next_index(self.index);
        self.p()
    }

    #[inline]
    pub unsafe fn key(self) -> TaggedObject {
        TaggedObject::with_usize(self.map.cast::<IdentityMapBase>().key_at_index(self.index))
    }

    #[inline]
    pub unsafe fn entry(self) -> Ptr<V> { self.map.cast::<IdentityMapBase>().entry_at_index(self.index).cast() }
}

impl<V: Copy, AllocationPolicy: Copy, T: Copy> IdentityMapIterator<V, AllocationPolicy, T> {
    #[inline]
    pub unsafe fn ne(self, other: Self) -> bool { self.index != other.index }

    #[inline]
    pub unsafe fn new(map: Ptr<T>, index: i32) -> Self { Self { map, index, _of: PhantomData } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratableScope<V, AllocationPolicy, T = IdentityMap<V, AllocationPolicy>> {
    pub map: Ptr<T>,
    pub _of: PhantomData<(V, AllocationPolicy)>,
}

impl<V: Copy, AllocationPolicy: Copy> IteratableScope<V, AllocationPolicy> {
    #[inline]
    pub unsafe fn new(map: Ptr<IdentityMap<V, AllocationPolicy>>) -> Self {
        let this = Self { map, _of: PhantomData };
        check!(!this.map.cast::<IdentityMapBase>().is_iterable(), c"!map_->is_iterable()");
        this.map.cast::<IdentityMapBase>().enable_iteration();
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        check!(self.map.cast::<IdentityMapBase>().is_iterable(), c"map_->is_iterable()");
        self.map.cast::<IdentityMapBase>().disable_iteration();
    }

    #[inline]
    pub unsafe fn begin(&self) -> IdentityMapIterator<V, AllocationPolicy> {
        IdentityMapIterator::new(self.map, self.map.cast::<IdentityMapBase>().next_index(-1))
    }

    #[inline]
    pub unsafe fn end(&self) -> IdentityMapIterator<V, AllocationPolicy> {
        IdentityMapIterator::new(self.map, self.map.cast::<IdentityMapBase>().capacity())
    }
}

impl rt::Destroy for IteratableScope<i32, DefaultAllocationPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut IteratableScope<i32, DefaultAllocationPolicy>) {
        <IteratableScope<i32, DefaultAllocationPolicy>>::destroy(&*this)
    }
}

impl rt::Destroy for IteratableScope<u32, FreeStoreAllocationPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut IteratableScope<u32, FreeStoreAllocationPolicy>) {
        <IteratableScope<u32, FreeStoreAllocationPolicy>>::destroy(&*this)
    }
}

impl IdentityMap<i32, DefaultAllocationPolicy> {
    #[inline]
    pub unsafe fn new(heap: Ptr<Heap>, allocator: DefaultAllocationPolicy) -> Self {
        let mut this = Self {
            base: rt::room!(GCRootsProvider),
            hasher: rt::room!(hash<usize>),
            heap: Ptr::null(),
            invalidated: false,
            size: 0,
            capacity: 0,
            mask: 0,
            keys: Ptr::null(),
            values: Ptr::null(),
            is_iterable: false,
            allocator: rt::room!(DefaultAllocationPolicy),
            _of: PhantomData,
        };
        *this.p().cast::<IdentityMapBase>().m() = IdentityMapBase::new(heap);
        this.vptr = Ptr::new(rt::table!(IDENTITY_MAP_I32_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(IDENTITY_MAP_I32_VTABLE));
        self.clear();
        self.p().cast::<IdentityMapBase>().destroy();
    }
}

impl IdentityMapDefaultAllocationPolicy {
    #[inline]
    pub unsafe fn new(heap: Ptr<Heap>, allocator: DefaultAllocationPolicy) -> Self {
        let mut this = Self {
            base: rt::room!(GCRootsProvider),
            hasher: rt::room!(hash<usize>),
            heap: Ptr::null(),
            invalidated: false,
            size: 0,
            capacity: 0,
            mask: 0,
            keys: Ptr::null(),
            values: Ptr::null(),
            is_iterable: false,
            allocator: rt::room!(DefaultAllocationPolicy),
            _of: PhantomData,
        };
        *this.p().cast::<IdentityMapBase>().m() = IdentityMapBase::new(heap);
        this.vptr = Ptr::new(rt::table!(IDENTITY_MAP_I32_VECTOR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(IDENTITY_MAP_I32_VECTOR_VTABLE));
        self.clear();
        self.p().cast::<IdentityMapBase>().destroy();
    }
}

impl IdentityMap<u32, FreeStoreAllocationPolicy> {
    #[inline]
    pub unsafe fn new(heap: Ptr<Heap>, allocator: FreeStoreAllocationPolicy) -> Self {
        let mut this = Self {
            base: rt::room!(GCRootsProvider),
            hasher: rt::room!(hash<usize>),
            heap: Ptr::null(),
            invalidated: false,
            size: 0,
            capacity: 0,
            mask: 0,
            keys: Ptr::null(),
            values: Ptr::null(),
            is_iterable: false,
            allocator: rt::room!(FreeStoreAllocationPolicy),
            _of: PhantomData,
        };
        *this.p().cast::<IdentityMapBase>().m() = IdentityMapBase::new(heap);
        this.vptr = Ptr::new(rt::table!(IDENTITY_MAP_U32_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(IDENTITY_MAP_U32_VTABLE));
        self.clear();
        self.p().cast::<IdentityMapBase>().destroy();
    }

    /// Insert the value for the given key. The key must not have previously
    /// existed.
    #[inline]
    pub unsafe fn insert(&self, key: DirectHandle<Object, Handle<Object>>, v: u32) {
        self.insert_tagged(key.deref_object(), v);
    }

    #[inline]
    pub unsafe fn delete(&self, key: DirectHandle<Object, Handle<Object>>, deleted_value: Ptr<u32>) -> bool {
        self.delete_tagged(key.deref_object(), deleted_value)
    }

    /// TODO(ishell): consider removing virtual methods in favor of combining
    /// IdentityMapBase and IdentityMap into one class. This would also save
    /// space when sizeof(V) is less than sizeof(uintptr_t).
    #[inline]
    pub unsafe fn new_pointer_array(&self, length: usize, value: usize) -> Ptr<usize> {
        let result = self.allocator.allocate_array(length);
        uninitialized_fill_n(result, length, value.p());
        result
    }

    #[inline]
    pub unsafe fn delete_pointer_array(&self, array: Ptr<usize>, length: usize) {
        self.allocator.delete_array(array, length);
    }
}

impl IdentityMapZoneAllocationPolicy<u32> {
    #[inline]
    pub unsafe fn new(heap: Ptr<Heap>, allocator: ZoneAllocationPolicy) -> Self {
        let mut this = Self { base: IdentityMapBase::new(heap), allocator, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(IDENTITY_MAP_ZONE_ALLOCATION_POLICY_U32_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(IDENTITY_MAP_ZONE_ALLOCATION_POLICY_U32_VTABLE));
        self.clear();
        IdentityMapBase::destroy(self);
    }
}

impl CanonicalHandlesMap {
    #[inline]
    pub unsafe fn new(heap: Ptr<Heap>, allocator: ZoneAllocationPolicy) -> Self {
        let mut this = Self { base: IdentityMapBase::new(heap), allocator, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(IDENTITY_MAP_ZONE_ALLOCATION_POLICY_USIZE_VTABLE));
        this
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<CanonicalHandlesMapVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(IDENTITY_MAP_ZONE_ALLOCATION_POLICY_USIZE_VTABLE));
        self.clear();
        IdentityMapBase::destroy(self);
    }
}

impl IdentityMap<SerializerReference, DefaultAllocationPolicy> {
    #[inline]
    pub unsafe fn new(heap: Ptr<Heap>, allocator: DefaultAllocationPolicy) -> Self {
        let mut this = Self {
            base: rt::room!(GCRootsProvider),
            hasher: rt::room!(hash<usize>),
            heap: Ptr::null(),
            invalidated: false,
            size: 0,
            capacity: 0,
            mask: 0,
            keys: Ptr::null(),
            values: Ptr::null(),
            is_iterable: false,
            allocator: rt::room!(DefaultAllocationPolicy),
            _of: PhantomData,
        };
        *this.p().cast::<IdentityMapBase>().m() = IdentityMapBase::new(heap);
        this.vptr = Ptr::new(rt::table!(IDENTITY_MAP_SERIALIZER_REFERENCE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(IDENTITY_MAP_SERIALIZER_REFERENCE_VTABLE));
        self.clear();
        self.p().cast::<IdentityMapBase>().destroy();
    }
}

impl<V: Copy, AllocationPolicy: Copy> IdentityMap<V, AllocationPolicy> {
    /// Searches this map for the given key using the object's address
    /// as the identity, returning:
    ///    found => a pointer to the storage location for the value, true
    ///    not found => a pointer to a new storage location for the value, false
    #[inline]
    pub unsafe fn find_or_insert(&self, key: DirectHandle<Object, Handle<Object>>) -> IdentityMapFindResult<V> {
        self.find_or_insert_tagged(key.deref_object())
    }

    #[inline]
    pub unsafe fn find_or_insert_tagged(&self, key: TaggedObject) -> IdentityMapFindResult<V> {
        let raw = self.p().cast::<IdentityMapBase>().find_or_insert_entry(key.ptr());
        IdentityMapFindResult::<V> { entry: raw.entry.cast(), already_exists: raw.already_exists }
    }

    /// Searches this map for the given key using the object's address
    /// as the identity, returning:
    ///    found => a pointer to the storage location for the value
    ///    not found => {nullptr}
    #[inline]
    pub unsafe fn find(&self, key: DirectHandle<Object, Handle<Object>>) -> Ptr<V> {
        self.find_tagged(key.deref_object())
    }

    #[inline]
    pub unsafe fn find_tagged(&self, key: TaggedObject) -> Ptr<V> {
        self.p().cast::<IdentityMapBase>().find_entry(key.ptr()).cast()
    }

    #[inline]
    pub unsafe fn insert_tagged(&self, key: TaggedObject, v: V) {
        *self.p().cast::<IdentityMapBase>().insert_entry(key.ptr()).cast::<V>().m() = v;
    }

    #[inline]
    pub unsafe fn delete_tagged(&self, key: TaggedObject, deleted_value: Ptr<V>) -> bool {
        let mut v: usize = 0;
        let deleted_something = self.p().cast::<IdentityMapBase>().delete_entry(key.ptr(), v.p());
        if !deleted_value.is_null() && deleted_something {
            *deleted_value.m() = *v.p().cast::<V>();
        }
        deleted_something
    }

    /// Removes all elements from the map.
    #[inline]
    pub unsafe fn clear(&self) { self.p().cast::<IdentityMapBase>().clear(); }
}

impl<V: Copy> IdentityMapZoneAllocationPolicy<V> {
    #[inline]
    pub unsafe fn find_or_insert(&self, key: DirectHandle<Object, Handle<Object>>) -> IdentityMapFindResult<V> {
        self.find_or_insert_tagged(key.deref_object())
    }

    #[inline]
    pub unsafe fn find_or_insert_tagged(&self, key: TaggedObject) -> IdentityMapFindResult<V> {
        let raw = self.find_or_insert_entry(key.ptr());
        IdentityMapFindResult::<V> { entry: raw.entry.cast(), already_exists: raw.already_exists }
    }

    #[inline]
    pub unsafe fn find(&self, key: DirectHandle<Object, Handle<Object>>) -> Ptr<V> {
        self.find_tagged(key.deref_object())
    }

    #[inline]
    pub unsafe fn find_tagged(&self, key: TaggedObject) -> Ptr<V> { self.find_entry(key.ptr()).cast() }

    #[inline]
    pub unsafe fn insert(&self, key: DirectHandle<Object, Handle<Object>>, v: V) {
        self.insert_tagged(key.deref_object(), v);
    }

    #[inline]
    pub unsafe fn insert_tagged(&self, key: TaggedObject, v: V) { *self.insert_entry(key.ptr()).cast::<V>().m() = v; }

    #[inline]
    pub unsafe fn clear(&self) { IdentityMapBase::clear(self); }

    #[inline]
    pub unsafe fn new_pointer_array(&self, length: usize, value: usize) -> Ptr<usize> {
        let result = self.allocator.allocate_array::<usize>(length);
        uninitialized_fill_n(result, length, value.p());
        result
    }

    #[inline]
    pub unsafe fn delete_pointer_array(&self, array: Ptr<usize>, length: usize) {}
}

impl<V: Copy> IdentityMap<V, DefaultAllocationPolicy> {
    #[inline]
    pub unsafe fn new_pointer_array(&self, length: usize, value: usize) -> Ptr<usize> {
        let result = self.allocator.allocate_array::<usize>(length);
        uninitialized_fill_n(result, length, value.p());
        result
    }

    #[inline]
    pub unsafe fn delete_pointer_array(&self, array: Ptr<usize>, length: usize) {
        self.allocator.delete_array(array, length);
    }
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
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            iterate: |p0, p1| unsafe { Ptr::new(p0 as *mut IdentityMapBase).iterate(Ptr::new(p1)) },
            gc_epilogue_in_safepoint: |p0, p1| unsafe {
                Ptr::new(p0 as *mut IdentityMapBase).gc_epilogue_in_safepoint(p1)
            },
            new_pointer_array: |p0, p1, p2| unsafe { (*p0).new_pointer_array(p1, p2).raw() },
            delete_pointer_array: |p0, p1, p2| unsafe { (*p0).delete_pointer_array(Ptr::new(p1), p2) },
            _of: PhantomData,
        },
    },));

pub type IdentityMapVtable_2 = IdentityMapVtable<Ptr<vector<i32, allocator<i32>>>, DefaultAllocationPolicy>;

pub static IDENTITY_MAP_I32_VECTOR_VTABLE: rt::Const<(rt::VTable<IdentityMapVtable_2>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: IdentityMapVtable_2 {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            iterate: |p0, p1| unsafe { Ptr::new(p0 as *mut IdentityMapBase).iterate(Ptr::new(p1)) },
            gc_epilogue_in_safepoint: |p0, p1| unsafe {
                Ptr::new(p0 as *mut IdentityMapBase).gc_epilogue_in_safepoint(p1)
            },
            new_pointer_array: |p0, p1, p2| unsafe { (*p0).new_pointer_array(p1, p2).raw() },
            delete_pointer_array: |p0, p1, p2| unsafe { (*p0).delete_pointer_array(Ptr::new(p1), p2) },
            _of: PhantomData,
        },
    },));

pub static IDENTITY_MAP_U32_VTABLE: rt::Const<(rt::VTable<IdentityMapVtable<u32, FreeStoreAllocationPolicy>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: IdentityMapVtable::<u32, FreeStoreAllocationPolicy, IdentityMap<u32, FreeStoreAllocationPolicy>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            iterate: |p0, p1| unsafe { Ptr::new(p0 as *mut IdentityMapBase).iterate(Ptr::new(p1)) },
            gc_epilogue_in_safepoint: |p0, p1| unsafe {
                Ptr::new(p0 as *mut IdentityMapBase).gc_epilogue_in_safepoint(p1)
            },
            new_pointer_array: |p0, p1, p2| unsafe { (*p0).new_pointer_array(p1, p2).raw() },
            delete_pointer_array: |p0, p1, p2| unsafe { (*p0).delete_pointer_array(Ptr::new(p1), p2) },
            _of: PhantomData,
        },
    },));

pub static IDENTITY_MAP_ZONE_ALLOCATION_POLICY_U32_VTABLE: rt::Const<(
    rt::VTable<IdentityMapVtable<u32, ZoneAllocationPolicy, IdentityMapZoneAllocationPolicy<u32>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: IdentityMapVtable::<u32, ZoneAllocationPolicy, IdentityMapZoneAllocationPolicy<u32>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        iterate: |p0, p1| unsafe { Ptr::new(p0 as *mut IdentityMapBase).iterate(Ptr::new(p1)) },
        gc_epilogue_in_safepoint: |p0, p1| unsafe { Ptr::new(p0 as *mut IdentityMapBase).gc_epilogue_in_safepoint(p1) },
        new_pointer_array: |p0, p1, p2| unsafe { (*p0).new_pointer_array(p1, p2).raw() },
        delete_pointer_array: |p0, p1, p2| unsafe { (*p0).delete_pointer_array(Ptr::new(p1), p2) },
        _of: PhantomData,
    },
},));

pub type CanonicalHandlesMapVtable = IdentityMapVtable<Ptr<usize>, ZoneAllocationPolicy, CanonicalHandlesMap>;

pub static IDENTITY_MAP_ZONE_ALLOCATION_POLICY_USIZE_VTABLE: rt::Const<(rt::VTable<CanonicalHandlesMapVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CanonicalHandlesMapVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            iterate: |p0, p1| unsafe { Ptr::new(p0 as *mut IdentityMapBase).iterate(Ptr::new(p1)) },
            gc_epilogue_in_safepoint: |p0, p1| unsafe {
                Ptr::new(p0 as *mut IdentityMapBase).gc_epilogue_in_safepoint(p1)
            },
            new_pointer_array: |p0, p1, p2| unsafe { (*p0).new_pointer_array(p1, p2).raw() },
            delete_pointer_array: |p0, p1, p2| unsafe { (*p0).delete_pointer_array(Ptr::new(p1), p2) },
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
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        iterate: |p0, p1| unsafe { Ptr::new(p0 as *mut IdentityMapBase).iterate(Ptr::new(p1)) },
        gc_epilogue_in_safepoint: |p0, p1| unsafe { Ptr::new(p0 as *mut IdentityMapBase).gc_epilogue_in_safepoint(p1) },
        new_pointer_array: |p0, p1, p2| unsafe { (*p0).new_pointer_array(p1, p2).raw() },
        delete_pointer_array: |p0, p1, p2| unsafe { (*p0).delete_pointer_array(Ptr::new(p1), p2) },
        _of: PhantomData,
    },
},));

pub const INITIAL_IDENTITY_MAP_SIZE: i32 = 4;

pub const RESIZE_FACTOR: i32 = 2;

impl IdentityMapBase {
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(IDENTITY_MAP_BASE_VTABLE));
        // Clear must be called by the subclass to avoid calling the virtual
        // delete_array function from the destructor.
        rt::dcheck!(self.keys.is_null());
        GCRootsProvider::destroy(self);
    }

    pub unsafe fn clear(&self) {
        if !self.keys.is_null() {
            rt::dcheck!(!self.is_iterable());
            self.heap.remove_global_gc_roots_provider(self.p().cast());
            self.delete_pointer_array(self.keys, self.capacity as usize);
            self.delete_pointer_array(self.values, self.capacity as usize);
            self.m().keys = Ptr::null();
            self.m().values = Ptr::null();
            self.m().size = 0;
            self.m().capacity = 0;
            self.m().mask = 0;
        }
    }

    pub unsafe fn enable_iteration(&self) {
        check!(!self.is_iterable(), c"!is_iterable()");
        self.m().is_iterable = true;
    }

    pub unsafe fn disable_iteration(&self) {
        check!(self.is_iterable(), c"is_iterable()");
        self.m().is_iterable = false;
    }

    /// Internal implementation should not be called directly by subclasses.
    /// The result is {index, found}. The index is either:
    ///   * The index where the key was found (found=true)
    ///   * The index of the first empty space encountered (found=false)
    ///   * -1 if the table is full and the key was not found (found=false)
    pub unsafe fn scan_keys_for(&self, address: usize, hash: u32) -> pair<i32, bool> {
        let start = hash as i32 & self.mask;
        let not_mapped = ReadOnlyRoots::from_heap(self.heap).not_mapped_symbol().base.base.base.ptr();
        let mut index = start;
        while index < self.capacity {
            if *self.keys.offset(index as isize) == address {
                // Found.
                return pair::with_u1(index, true);
            }
            if *self.keys.offset(index as isize) == not_mapped {
                // Not found.
                return pair::with_u1(index, false);
            }
            index = index.wrapping_add(1);
        }
        let mut index: i32 = 0;
        while index < start {
            if *self.keys.offset(index as isize) == address {
                // Found.
                return pair::with_u1(index, true);
            }
            if *self.keys.offset(index as isize) == not_mapped {
                // Not found.
                return pair::with_u1(index, false);
            }
            index = index.wrapping_add(1);
        }
        pair::with_u1(-1, false)
    }

    pub unsafe fn should_grow(&self) -> bool {
        // Grow the map if we reached >= 80% occupancy.
        self.size.wrapping_add(self.size / 4) >= self.capacity
    }

    pub unsafe fn insert_key(&self, address: usize, hash: u32) -> pair<i32, bool> {
        rt::dcheck!(!matches!(self.heap.gc_state(), HeapState::MARK_COMPACT));
        rt::dcheck!(!self.invalidated);
        if self.should_grow() {
            self.resize(self.capacity.wrapping_mul(RESIZE_FACTOR));
        }
        let not_mapped = ReadOnlyRoots::from_heap(self.heap).not_mapped_symbol().base.base.base.ptr();
        let start = hash as i32 & self.mask;
        // Guaranteed to terminate since size < capacity, there must be at least
        // one empty slot.
        let mut index = start;
        loop {
            if *self.keys.offset(index as isize) == address {
                // Found.
                return pair::with_u1(index, true);
            }
            if *self.keys.offset(index as isize) == not_mapped {
                // Free entry.
                self.m().size = self.size.wrapping_add(1);
                rt::dcheck!(self.size <= self.capacity);
                *self.keys.offset(index as isize).m() = address;
                return pair::with_u1(index, false);
            }
            index = index.wrapping_add(1) & self.mask;
            // We should never loop back to the start.
            rt::dcheck!(index != start);
        }
    }

    pub unsafe fn delete_index(&self, mut index: i32, deleted_value: Ptr<usize>) -> bool {
        rt::dcheck!(!matches!(self.heap.gc_state(), HeapState::MARK_COMPACT));
        if !deleted_value.is_null() {
            *deleted_value.m() = *self.values.offset(index as isize);
        }
        let not_mapped = ReadOnlyRoots::from_heap(self.heap).not_mapped_symbol().base.base.base.ptr();
        rt::dcheck!(*self.keys.offset(index as isize) != not_mapped);
        *self.keys.offset(index as isize).m() = not_mapped;
        *self.values.offset(index as isize).m() = 0;
        self.m().size = self.size.wrapping_sub(1);
        rt::dcheck!(self.size >= 0);
        if self.capacity > INITIAL_IDENTITY_MAP_SIZE
            && self.size.wrapping_mul(RESIZE_FACTOR) < self.capacity / RESIZE_FACTOR
        {
            self.resize(self.capacity / RESIZE_FACTOR);
            // No need to fix collisions as resize reinserts keys.
            return true;
        }
        // Move any collisions to their new correct location.
        let mut next_index = index;
        loop {
            next_index = next_index.wrapping_add(1) & self.mask;
            let key = *self.keys.offset(next_index as isize);
            if key == not_mapped {
                break;
            }
            let expected_index = self.hash(key) as i32 & self.mask;
            if index < next_index {
                if index < expected_index && expected_index <= next_index {
                    continue;
                }
            } else if index < expected_index || expected_index <= next_index {
                continue;
            }
            rt::dcheck!(not_mapped == *self.keys.offset(index as isize));
            rt::dcheck!(*self.values.offset(index as isize) == 0);
            swap_mut(self.keys.offset(index as isize), self.keys.offset(next_index as isize));
            swap_mut(self.values.offset(index as isize), self.values.offset(next_index as isize));
            index = next_index;
        }
        true
    }

    pub unsafe fn lookup(&self, key: usize) -> i32 {
        rt::dcheck!(!matches!(self.heap.gc_state(), HeapState::MARK_COMPACT));
        let hash = self.hash(key);
        let pair { first: mut index, second: mut found } = self.scan_keys_for(key, hash);
        if !found && self.invalidated {
            // Miss; rehash if there was a GC, then lookup again.
            self.rehash();
            pair { first: index, second: found } = self.scan_keys_for(key, hash);
        }
        if found { index } else { -1 }
    }

    pub unsafe fn lookup_or_insert(&self, key: usize) -> pair<i32, bool> {
        rt::dcheck!(!matches!(self.heap.gc_state(), HeapState::MARK_COMPACT));
        let hash = self.hash(key);
        // Perform an optimistic lookup.
        let pair { first: mut index, second: mut already_exists } = self.scan_keys_for(key, hash);
        if !already_exists {
            // Miss; rehash if there was a GC, then insert.
            if self.invalidated {
                self.rehash();
                index = -1;
            }
            if index < 0 || self.should_grow() {
                pair { first: index, second: already_exists } = self.insert_key(key, hash);
            } else {
                // If rehashing is not necessary, and the table is already big enough,
                // then avoid calling insert_key because it would search the table again
                // and we already found an adequate location to insert the new key.
                self.m().size = self.size.wrapping_add(1);
                rt::dcheck!(self.size <= self.capacity);
                // DCHECK_EQ(keys[index], ReadOnlyRoots(heap).not_mapped_symbol().ptr());
                *self.keys.offset(index as isize).m() = key;
            }
        }
        rt::dcheck!(index >= 0);
        pair::with_u1(index, already_exists)
    }

    pub unsafe fn hash(&self, address: usize) -> u32 {
        check_ne!(
            address,
            ReadOnlyRoots::from_heap(self.heap).not_mapped_symbol().base.base.base.ptr(),
            c"address != ReadOnlyRoots(heap_).not_mapped_symbol().ptr()"
        );
        self.hasher.call(address) as u32
    }

    /// Searches this map for the given key using the object's address
    /// as the identity, returning:
    ///    found => a pointer to the storage location for the value, true
    ///    not found => a pointer to a new storage location for the value, false
    pub unsafe fn find_or_insert_entry(&self, key: usize) -> IdentityMapFindResult<usize> {
        rt::dcheck!(!matches!(self.heap.gc_state(), HeapState::MARK_COMPACT));
        // Don't allow insertion while iterable.
        rt::check!(!self.is_iterable(), v8_fatal, c"!is_iterable()");
        if self.capacity == 0 {
            return IdentityMapFindResult::<usize> { entry: self.insert_entry(key), already_exists: false };
        }
        let lookup_result = self.lookup_or_insert(key);
        IdentityMapFindResult::<usize> {
            entry: self.values.offset(lookup_result.first as isize),
            already_exists: lookup_result.second,
        }
    }

    /// Searches this map for the given key using the object's address
    /// as the identity, returning:
    ///    found => a pointer to the storage location for the value
    ///    not found => {nullptr}
    pub unsafe fn find_entry(&self, key: usize) -> Ptr<usize> {
        rt::dcheck!(!matches!(self.heap.gc_state(), HeapState::MARK_COMPACT));
        // Don't allow find by key while iterable (might rehash).
        check!(!self.is_iterable(), c"!is_iterable()");
        if self.size == 0 {
            return Ptr::null();
        }
        let index = self.lookup(key);
        if index >= 0 { self.values.offset(index as isize) } else { Ptr::null() }
    }

    /// Inserts the given key using the object's address as the identity, returning
    /// a pointer to the new storage location for the value.
    pub unsafe fn insert_entry(&self, key: usize) -> Ptr<usize> {
        rt::dcheck!(!matches!(self.heap.gc_state(), HeapState::MARK_COMPACT));
        // Don't allow find by key while iterable (might rehash).
        check!(!self.is_iterable(), c"!is_iterable()");
        if self.capacity == 0 {
            // Allocate the initial storage for keys and values.
            self.m().capacity = INITIAL_IDENTITY_MAP_SIZE;
            self.m().mask = INITIAL_IDENTITY_MAP_SIZE - 1;
            self.m().invalidated = false;
            let not_mapped = ReadOnlyRoots::from_heap(self.heap).not_mapped_symbol().base.base.base.ptr();
            self.m().keys = self.new_pointer_array(self.capacity as usize, not_mapped);
            let mut i: i32 = 0;
            while i < self.capacity {
                *self.keys.offset(i as isize).m() = not_mapped;
                i += 1;
            }
            self.m().values = self.new_pointer_array(self.capacity as usize, 0);
            // Register with the GC. Appending to Heap because IdentityMap is passed
            // around between threads.
            self.heap.add_global_gc_roots_provider(self.p().cast());
        } else {
            // Rehash if there was a GC, then insert.
            if self.invalidated {
                self.rehash();
            }
        }
        let pair { first: index, second: already_exists } = self.insert_key(key, self.hash(key));
        rt::dcheck!(!already_exists);
        self.values.offset(index as isize)
    }

    /// Deletes the given key from the map using the object's address as the
    /// identity, returning true iff the key was found (in which case, the value
    /// argument will be set to the deleted entry's value).
    pub unsafe fn delete_entry(&self, key: usize, deleted_value: Ptr<usize>) -> bool {
        // Don't allow deletion by key while iterable.
        rt::check!(!self.is_iterable(), v8_fatal, c"!is_iterable()");
        if self.size == 0 {
            return false;
        }
        let index = self.lookup(key);
        if index < 0 {
            // No entry found.
            return false;
        }
        self.delete_index(index, deleted_value)
    }

    pub unsafe fn key_at_index(&self, index: i32) -> usize {
        rt::dcheck!(0 <= index);
        rt::dcheck!(index < self.capacity);
        // DCHECK_NE(keys[index], ReadOnlyRoots(heap).not_mapped_symbol().ptr());
        // Must be iterable to access by index;
        rt::check!(self.is_iterable(), v8_fatal, c"is_iterable()");
        *self.keys.offset(index as isize)
    }

    pub unsafe fn entry_at_index(&self, index: i32) -> Ptr<usize> {
        rt::dcheck!(0 <= index);
        rt::dcheck!(index < self.capacity);
        // DCHECK_NE(keys[index], ReadOnlyRoots(heap).not_mapped_symbol().ptr());
        // Must be iterable to access by index;
        rt::check!(self.is_iterable(), v8_fatal, c"is_iterable()");
        self.values.offset(index as isize)
    }

    pub unsafe fn next_index(&self, mut index: i32) -> i32 {
        rt::dcheck!(-1 <= index);
        rt::dcheck!(index <= self.capacity);
        // Must be iterable to access by index;
        rt::check!(self.is_iterable(), v8_fatal, c"is_iterable()");
        let not_mapped = ReadOnlyRoots::from_heap(self.heap).not_mapped_symbol().base.base.base.ptr();
        index = index.wrapping_add(1);
        while index < self.capacity {
            if *self.keys.offset(index as isize) != not_mapped {
                return index;
            }
            index += 1;
        }
        self.capacity
    }

    pub unsafe fn rehash(&self) {
        rt::dcheck!(!matches!(self.heap.gc_state(), HeapState::MARK_COMPACT));
        // Can't rehash while iterating.
        rt::check!(!self.is_iterable(), v8_fatal, c"!is_iterable()");
        // Mark as no longer invalidated.
        self.m().invalidated = false;
        // Assume that most objects won't be moved.
        rt::scoped!(VectorUsizePairUsize, reinsert = VectorUsizePairUsize::new());
        // Search the table looking for keys that wouldn't be found with their
        // current hashcode and evacuate them.
        let mut last_empty: i32 = -1;
        let not_mapped = ReadOnlyRoots::from_heap(self.heap).not_mapped_symbol().base.base.base.ptr();
        let mut i: i32 = 0;
        while i < self.capacity {
            if *self.keys.offset(i as isize) == not_mapped {
                last_empty = i;
            } else {
                let pos = self.hash(*self.keys.offset(i as isize)) as i32 & self.mask;
                if pos <= last_empty || pos > i {
                    // Evacuate an entry that is in the wrong place.
                    reinsert
                        .push_back_move(pair::with_u1(*self.keys.offset(i as isize), *self.values.offset(i as isize)));
                    *self.keys.offset(i as isize).m() = not_mapped;
                    *self.values.offset(i as isize).m() = 0;
                    last_empty = i;
                    self.m().size = self.size.wrapping_sub(1);
                }
            }
            i += 1;
        }
        // Reinsert all the key/value pairs that were in the wrong place.
        for pair in rt::values(reinsert.begin_mut().__i, reinsert.end_mut().__i) {
            let index = self.insert_key(pair.first, self.hash(pair.first)).first;
            rt::dcheck!(index >= 0);
            *self.values.offset(index as isize).m() = pair.second;
        }
    }

    pub unsafe fn resize(&self, new_capacity: i32) {
        rt::dcheck!(!matches!(self.heap.gc_state(), HeapState::MARK_COMPACT));
        // Can't resize while iterating.
        rt::check!(!self.is_iterable(), v8_fatal, c"!is_iterable()");
        // Resize the internal storage and reinsert all the key/value pairs.
        rt::dcheck!(new_capacity > self.size);
        let old_capacity = self.capacity;
        let old_keys = self.keys;
        let old_values = self.values;
        self.m().capacity = new_capacity;
        self.m().mask = self.capacity.wrapping_sub(1);
        self.m().invalidated = false;
        self.m().size = 0;
        let not_mapped = ReadOnlyRoots::from_heap(self.heap).not_mapped_symbol().base.base.base.ptr();
        self.m().keys = self.new_pointer_array(self.capacity as usize, not_mapped);
        self.m().values = self.new_pointer_array(self.capacity as usize, 0);
        for i in 0..old_capacity {
            if *old_keys.offset(i as isize) == not_mapped {
                continue;
            }
            let index = self.insert_key(*old_keys.offset(i as isize), self.hash(*old_keys.offset(i as isize))).first;
            rt::dcheck!(index >= 0);
            *self.values.offset(index as isize).m() = *old_values.offset(i as isize);
        }
        // Delete old storage;
        self.delete_pointer_array(old_keys, old_capacity as usize);
        self.delete_pointer_array(old_values, old_capacity as usize);
    }

    /// GCRootsProvider implementation.
    pub unsafe fn iterate(&self, v: Ptr<RootVisitor>) {
        v.visit_root_pointers(
            Root::IdentityMap,
            Ptr::null(),
            FullObjectSlot::with_ptr_ptr(self.keys),
            FullObjectSlot::with_ptr_ptr(self.keys.offset(self.capacity as isize)),
        );
    }

    pub unsafe fn gc_epilogue_in_safepoint(&self, gc_type: GCType) { self.m().invalidated = true; }
}
