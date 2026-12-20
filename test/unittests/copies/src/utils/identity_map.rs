// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/utils/identity-map.h

use crate::include::v8_callbacks::GCType;
use crate::lib::__memory::uninitialized_algorithms::uninitialized_fill_n_usize_ptr_usize_usize;
use crate::src::base::logging::V8_Fatal;
use crate::src::handles::handles::DirectHandle_Object;
use crate::src::heap::heap::Heap;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::objects::visitors::RootVisitor;
use crate::src::utils::identity_map::IdentityMapBase;
use crate::src::zone::zone::ZoneAllocationPolicy;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapFindResult_void_ptr {
    pub entry: *mut *mut rt::c_void,
    pub already_exists: bool,
}

// Implements an identity map from object addresses to a given value type {V}.
// The map is robust w.r.t. garbage collection by synchronization with the
// supplied {heap}.
//
//  * Keys are treated as strong roots.
//  * The value type {V} must be reinterpret_cast'able to {uintptr_t}
//  * The value type {V} must not be a heap type.
//
// Note: IdentityMap methods must not be called during the mark-compact phase
// since rehashing there may lead to incorrect results.
// Note: When using IdentityMap in concurrent settings, be aware that reads
// (e.g. `Find`) may trigger lazy rehashing and thus must be treated as write
// operations wrt synchronization.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMap_i32_ZoneAllocationPolicy {
    pub base: IdentityMapBase,
    pub allocator_: ZoneAllocationPolicy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMap_i32_ZoneAllocationPolicy_vtable {
    pub destroy: unsafe fn(*mut IdentityMap_i32_ZoneAllocationPolicy),
    pub delete: unsafe fn(*mut IdentityMap_i32_ZoneAllocationPolicy),
    pub Iterate: unsafe fn(*mut IdentityMap_i32_ZoneAllocationPolicy, *mut RootVisitor),
    pub GCEpilogueInSafepoint: unsafe fn(*mut IdentityMap_i32_ZoneAllocationPolicy, GCType),
    pub NewPointerArray: unsafe fn(*mut IdentityMap_i32_ZoneAllocationPolicy, usize, usize) -> *mut usize,
    pub DeletePointerArray: unsafe fn(*mut IdentityMap_i32_ZoneAllocationPolicy, *mut usize, usize),
}

impl rt::Destroy for IdentityMap_i32_ZoneAllocationPolicy {
    #[inline(always)]
    unsafe fn destroy(this: *mut IdentityMap_i32_ZoneAllocationPolicy) {
        IdentityMap_i32_ZoneAllocationPolicy::dtor(this)
    }
}

pub static IdentityMap_i32_ZoneAllocationPolicy_VTABLE: rt::Const<(
    rt::VTable<IdentityMap_i32_ZoneAllocationPolicy_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IdentityMap_i32_ZoneAllocationPolicy_vtable {
        destroy: IdentityMap_i32_ZoneAllocationPolicy::dtor,
        delete: |p0| unsafe {
            IdentityMap_i32_ZoneAllocationPolicy::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Iterate: |p0, p1| unsafe { IdentityMapBase::Iterate(p0 as *mut IdentityMapBase, p1) },
        GCEpilogueInSafepoint: |p0, p1| unsafe {
            IdentityMapBase::GCEpilogueInSafepoint(p0 as *mut IdentityMapBase, p1)
        },
        NewPointerArray: IdentityMap_i32_ZoneAllocationPolicy::NewPointerArray,
        DeletePointerArray: IdentityMap_i32_ZoneAllocationPolicy::DeletePointerArray,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMap_void_ptr_ZoneAllocationPolicy {
    pub base: IdentityMapBase,
    pub allocator_: ZoneAllocationPolicy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMap_void_ptr_ZoneAllocationPolicy_vtable {
    pub destroy: unsafe fn(*mut IdentityMap_void_ptr_ZoneAllocationPolicy),
    pub delete: unsafe fn(*mut IdentityMap_void_ptr_ZoneAllocationPolicy),
    pub Iterate: unsafe fn(*mut IdentityMap_void_ptr_ZoneAllocationPolicy, *mut RootVisitor),
    pub GCEpilogueInSafepoint: unsafe fn(*mut IdentityMap_void_ptr_ZoneAllocationPolicy, GCType),
    pub NewPointerArray: unsafe fn(*mut IdentityMap_void_ptr_ZoneAllocationPolicy, usize, usize) -> *mut usize,
    pub DeletePointerArray: unsafe fn(*mut IdentityMap_void_ptr_ZoneAllocationPolicy, *mut usize, usize),
}

pub static IdentityMap_void_ptr_ZoneAllocationPolicy_VTABLE: rt::Const<(
    rt::VTable<IdentityMap_void_ptr_ZoneAllocationPolicy_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IdentityMap_void_ptr_ZoneAllocationPolicy_vtable {
        destroy: IdentityMap_void_ptr_ZoneAllocationPolicy::dtor,
        delete: |p0| unsafe {
            IdentityMap_void_ptr_ZoneAllocationPolicy::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Iterate: |p0, p1| unsafe { IdentityMapBase::Iterate(p0 as *mut IdentityMapBase, p1) },
        GCEpilogueInSafepoint: |p0, p1| unsafe {
            IdentityMapBase::GCEpilogueInSafepoint(p0 as *mut IdentityMapBase, p1)
        },
        NewPointerArray: IdentityMap_void_ptr_ZoneAllocationPolicy::NewPointerArray,
        DeletePointerArray: IdentityMap_void_ptr_ZoneAllocationPolicy::DeletePointerArray,
    },
},));

impl IdentityMap_i32_ZoneAllocationPolicy {
    #[inline]
    pub unsafe fn new(heap: *mut Heap, allocator: ZoneAllocationPolicy) -> Self {
        let mut this = Self { base: IdentityMapBase::new(heap), allocator_: allocator };
        this.base.base.vptr = &raw const IdentityMap_i32_ZoneAllocationPolicy_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl IdentityMap_void_ptr_ZoneAllocationPolicy {
    #[inline]
    pub unsafe fn new(heap: *mut Heap, allocator: ZoneAllocationPolicy) -> Self {
        let mut this = Self { base: IdentityMapBase::new(heap), allocator_: allocator };
        this.base.base.vptr = &raw const IdentityMap_void_ptr_ZoneAllocationPolicy_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl IdentityMap_i32_ZoneAllocationPolicy {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const IdentityMap_i32_ZoneAllocationPolicy_VTABLE.0.0.slots as *const rt::Table;
        Self::Clear(this);
        IdentityMapBase::dtor(this as *mut IdentityMapBase);
    }
}

impl IdentityMap_void_ptr_ZoneAllocationPolicy {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr =
            &raw const IdentityMap_void_ptr_ZoneAllocationPolicy_VTABLE.0.0.slots as *const rt::Table;
        Self::Clear(this);
        IdentityMapBase::dtor(this as *mut IdentityMapBase);
    }

    // Searches this map for the given key using the object's address
    // as the identity, returning:
    //    found => a pointer to the storage location for the value, true
    //    not found => a pointer to a new storage location for the value, false
    #[inline]
    pub unsafe fn FindOrInsert_DirectHandle_Object(
        this: *mut Self,
        key: DirectHandle_Object,
    ) -> IdentityMapFindResult_void_ptr {
        Self::FindOrInsert(this, key.op_deref())
    }

    #[inline]
    pub unsafe fn FindOrInsert(this: *mut Self, key: Tagged_Object) -> IdentityMapFindResult_void_ptr {
        let raw = IdentityMapBase::FindOrInsertEntry(this as *mut IdentityMapBase, key.base.ptr());
        IdentityMapFindResult_void_ptr { entry: raw.entry as *mut *mut rt::c_void, already_exists: raw.already_exists }
    }

    // Searches this map for the given key using the object's address
    // as the identity, returning:
    //    found => a pointer to the storage location for the value
    //    not found => {nullptr}
    #[inline]
    pub unsafe fn Find_DirectHandle_Object(this: *const Self, key: DirectHandle_Object) -> *mut *mut rt::c_void {
        Self::Find(this, key.op_deref())
    }
}

impl IdentityMap_i32_ZoneAllocationPolicy {
    #[inline]
    pub unsafe fn Find(this: *const Self, key: Tagged_Object) -> *mut i32 {
        IdentityMapBase::FindEntry(this as *const IdentityMapBase, key.base.ptr()) as *mut i32
    }
}

impl IdentityMap_void_ptr_ZoneAllocationPolicy {
    #[inline]
    pub unsafe fn Find(this: *const Self, key: Tagged_Object) -> *mut *mut rt::c_void {
        IdentityMapBase::FindEntry(this as *const IdentityMapBase, key.base.ptr()) as *mut *mut rt::c_void
    }

    // Insert the value for the given key. The key must not have previously
    // existed.
    #[inline]
    pub unsafe fn Insert_DirectHandle_Object(this: *mut Self, key: DirectHandle_Object, v: *mut rt::c_void) {
        Self::Insert(this, key.op_deref(), v);
    }
}

impl IdentityMap_i32_ZoneAllocationPolicy {
    #[inline]
    pub unsafe fn Insert(this: *mut Self, key: Tagged_Object, v: i32) {
        *(IdentityMapBase::InsertEntry(this as *mut IdentityMapBase, key.base.ptr()) as *mut i32) = v;
    }
}

impl IdentityMap_void_ptr_ZoneAllocationPolicy {
    #[inline]
    pub unsafe fn Insert(this: *mut Self, key: Tagged_Object, v: *mut rt::c_void) {
        *(IdentityMapBase::InsertEntry(this as *mut IdentityMapBase, key.base.ptr()) as *mut *mut rt::c_void) = v;
    }

    #[inline]
    pub unsafe fn Delete_DirectHandle_Object(
        this: *mut Self,
        key: DirectHandle_Object,
        deleted_value: *mut *mut rt::c_void,
    ) -> bool {
        Self::Delete(this, key.op_deref(), deleted_value)
    }

    #[inline]
    pub unsafe fn Delete(this: *mut Self, key: Tagged_Object, deleted_value: *mut *mut rt::c_void) -> bool {
        let mut v: usize = 0;
        let deleted_something = IdentityMapBase::DeleteEntry(this as *mut IdentityMapBase, key.base.ptr(), &raw mut v);
        if !deleted_value.is_null() && deleted_something {
            *deleted_value = *(&raw mut v as *mut *mut rt::c_void);
        }
        deleted_something
    }
}

impl IdentityMap_i32_ZoneAllocationPolicy {
    // Removes all elements from the map.
    #[inline]
    pub unsafe fn Clear(this: *mut Self) { IdentityMapBase::Clear(this as *mut IdentityMapBase); }
}

impl IdentityMap_void_ptr_ZoneAllocationPolicy {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) { IdentityMapBase::Clear(this as *mut IdentityMapBase); }
}

// Iterator over IdentityMap. The IteratableScope used to create this Iterator
// must be live for the duration of the iteration.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMap_void_ptr_ZoneAllocationPolicy_Iterator_ {
    pub map_: *mut IdentityMap_void_ptr_ZoneAllocationPolicy,
    pub index_: i32,
}

impl IdentityMap_void_ptr_ZoneAllocationPolicy_Iterator_ {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).index_ = IdentityMapBase::NextIndex((*this).map_ as *const IdentityMapBase, (*this).index_);
        this
    }

    #[inline]
    pub unsafe fn entry(self) -> *mut *mut rt::c_void {
        IdentityMapBase::EntryAtIndex(self.map_ as *const IdentityMapBase, self.index_) as *mut *mut rt::c_void
    }

    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut *mut rt::c_void { (*this).entry() }

    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { self.index_ != other.index_ }

    #[inline]
    pub unsafe fn new(map: *mut IdentityMap_void_ptr_ZoneAllocationPolicy, index: i32) -> Self {
        Self { map_: map, index_: index }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMap_void_ptr_ZoneAllocationPolicy_IteratableScope {
    pub map_: *mut IdentityMap_void_ptr_ZoneAllocationPolicy,
}

impl rt::Destroy for IdentityMap_void_ptr_ZoneAllocationPolicy_IteratableScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut IdentityMap_void_ptr_ZoneAllocationPolicy_IteratableScope) {
        IdentityMap_void_ptr_ZoneAllocationPolicy_IteratableScope::dtor(this)
    }
}

impl IdentityMap_void_ptr_ZoneAllocationPolicy_IteratableScope {
    #[inline]
    pub unsafe fn new(map: *mut IdentityMap_void_ptr_ZoneAllocationPolicy) -> Self {
        let this = Self { map_: map };
        rt::check!(
            !IdentityMapBase::is_iterable(this.map_ as *const IdentityMapBase),
            V8_Fatal,
            c"!map_->is_iterable()"
        );
        IdentityMapBase::EnableIteration(this.map_ as *mut IdentityMapBase);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        rt::check!(
            IdentityMapBase::is_iterable((*this).map_ as *const IdentityMapBase),
            V8_Fatal,
            c"map_->is_iterable()"
        );
        IdentityMapBase::DisableIteration((*this).map_ as *mut IdentityMapBase);
    }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> IdentityMap_void_ptr_ZoneAllocationPolicy_Iterator_ {
        IdentityMap_void_ptr_ZoneAllocationPolicy_Iterator_::new(
            (*this).map_,
            IdentityMapBase::NextIndex((*this).map_ as *const IdentityMapBase, -1),
        )
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> IdentityMap_void_ptr_ZoneAllocationPolicy_Iterator_ {
        IdentityMap_void_ptr_ZoneAllocationPolicy_Iterator_::new(
            (*this).map_,
            IdentityMapBase::capacity((*this).map_ as *const IdentityMapBase),
        )
    }
}

impl IdentityMap_i32_ZoneAllocationPolicy {
    // TODO(ishell): consider removing virtual methods in favor of combining
    // IdentityMapBase and IdentityMap into one class. This would also save
    // space when sizeof(V) is less than sizeof(uintptr_t).
    #[inline]
    pub unsafe fn NewPointerArray(this: *mut Self, length: usize, value: usize) -> *mut usize {
        let result = ZoneAllocationPolicy::internal_AllocateArray_usize_Buffer_usize_359_c6db8(
            &raw mut (*this).allocator_,
            length,
        );
        uninitialized_fill_n_usize_ptr_usize_usize(result, length, &raw const value);
        result
    }
}

impl IdentityMap_void_ptr_ZoneAllocationPolicy {
    #[inline]
    pub unsafe fn NewPointerArray(this: *mut Self, length: usize, value: usize) -> *mut usize {
        let result = ZoneAllocationPolicy::internal_AllocateArray_usize_Buffer_usize_359_b1748(
            &raw mut (*this).allocator_,
            length,
        );
        uninitialized_fill_n_usize_ptr_usize_usize(result, length, &raw const value);
        result
    }
}

impl IdentityMap_i32_ZoneAllocationPolicy {
    #[inline]
    pub unsafe fn DeletePointerArray(this: *mut Self, array: *mut usize, length: usize) {}
}

impl IdentityMap_void_ptr_ZoneAllocationPolicy {
    #[inline]
    pub unsafe fn DeletePointerArray(this: *mut Self, array: *mut usize, length: usize) {}
}
