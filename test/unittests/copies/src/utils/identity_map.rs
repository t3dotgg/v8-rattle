// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/utils/identity-map.h

use crate::lib::memory::uninitialized_fill_n;
use crate::src::handles::handles::DirectHandle;
use crate::src::heap::heap::Heap;
use crate::src::objects::objects::Object;
use crate::src::objects::tagged::TaggedObject;
use crate::src::utils::identity_map::{
    IdentityMapBase, IdentityMapIterator, IdentityMapVtable, IdentityMapZoneAllocationPolicy,
};
use crate::src::zone::zone::ZoneAllocationPolicy;

impl IdentityMapIterator<*mut rt::c_void, ZoneAllocationPolicy, IdentityMapZoneAllocationPolicy<*mut rt::c_void>> {
    #[inline]
    pub unsafe fn deref(this: *mut Self) -> *mut *mut rt::c_void { (*this).entry() }
}

impl IdentityMapZoneAllocationPolicy<i32> {
    #[inline]
    pub unsafe fn new(heap: *mut Heap, allocator: ZoneAllocationPolicy) -> Self {
        let mut this = Self { base: IdentityMapBase::new(heap), allocator, _of: std::marker::PhantomData };
        this.base.base.vptr = rt::table!(IDENTITY_MAP_ZONE_ALLOCATION_POLICY_I32_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(IDENTITY_MAP_ZONE_ALLOCATION_POLICY_I32_VTABLE);
        Self::clear(this);
        IdentityMapBase::destroy(this as *mut IdentityMapBase);
    }

    /// TODO(ishell): consider removing virtual methods in favor of combining
    /// IdentityMapBase and IdentityMap into one class. This would also save
    /// space when sizeof(V) is less than sizeof(uintptr_t).
    #[inline]
    pub unsafe fn new_pointer_array(this: *mut Self, length: usize, value: usize) -> *mut usize {
        let result = ZoneAllocationPolicy::allocate_array::<usize>(&raw mut (*this).allocator, length);
        uninitialized_fill_n::<usize, usize>(result, length, &raw const value);
        result
    }

    #[inline]
    pub unsafe fn delete_pointer_array(this: *mut Self, array: *mut usize, length: usize) {}
}

impl IdentityMapZoneAllocationPolicy<*mut rt::c_void> {
    #[inline]
    pub unsafe fn new(heap: *mut Heap, allocator: ZoneAllocationPolicy) -> Self {
        let mut this = Self { base: IdentityMapBase::new(heap), allocator, _of: std::marker::PhantomData };
        this.base.base.vptr = rt::table!(IDENTITY_MAP_ZONE_ALLOCATION_POLICY_VOID_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(IDENTITY_MAP_ZONE_ALLOCATION_POLICY_VOID_VTABLE);
        Self::clear(this);
        IdentityMapBase::destroy(this as *mut IdentityMapBase);
    }

    #[inline]
    pub unsafe fn delete_with_key(
        this: *mut Self,
        key: DirectHandle<Object>,
        deleted_value: *mut *mut rt::c_void,
    ) -> bool {
        Self::delete_with_key_tagged(this, key.deref_object(), deleted_value)
    }

    #[inline]
    pub unsafe fn delete_with_key_tagged(
        this: *mut Self,
        key: TaggedObject,
        deleted_value: *mut *mut rt::c_void,
    ) -> bool {
        let mut v: usize = 0;
        let deleted_something = IdentityMapBase::delete_entry(this as *mut IdentityMapBase, key.base.ptr(), &raw mut v);
        if !deleted_value.is_null() && deleted_something {
            *deleted_value = *(&raw mut v as *mut *mut rt::c_void);
        }
        deleted_something
    }

    #[inline]
    pub unsafe fn new_pointer_array(this: *mut Self, length: usize, value: usize) -> *mut usize {
        let result = ZoneAllocationPolicy::allocate_array::<usize>(&raw mut (*this).allocator, length);
        uninitialized_fill_n::<usize, usize>(result, length, &raw const value);
        result
    }

    #[inline]
    pub unsafe fn delete_pointer_array(this: *mut Self, array: *mut usize, length: usize) {}
}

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
impl rt::Destroy for IdentityMapZoneAllocationPolicy<i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut IdentityMapZoneAllocationPolicy<i32>) {
        IdentityMapZoneAllocationPolicy::<i32>::destroy(this)
    }
}

pub static IDENTITY_MAP_ZONE_ALLOCATION_POLICY_I32_VTABLE: rt::Const<(
    rt::VTable<IdentityMapVtable<i32, ZoneAllocationPolicy, IdentityMapZoneAllocationPolicy<i32>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IdentityMapVtable::<i32, ZoneAllocationPolicy, IdentityMapZoneAllocationPolicy<i32>> {
        destroy: IdentityMapZoneAllocationPolicy::<i32>::destroy,
        delete: |p0| unsafe {
            IdentityMapZoneAllocationPolicy::<i32>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        iterate: |p0, p1| unsafe { IdentityMapBase::iterate(p0 as *mut IdentityMapBase, p1) },
        gc_epilogue_in_safepoint: |p0, p1| unsafe {
            IdentityMapBase::gc_epilogue_in_safepoint(p0 as *mut IdentityMapBase, p1)
        },
        new_pointer_array: IdentityMapZoneAllocationPolicy::<i32>::new_pointer_array,
        delete_pointer_array: IdentityMapZoneAllocationPolicy::<i32>::delete_pointer_array,
        _of: std::marker::PhantomData,
    },
},));

pub static IDENTITY_MAP_ZONE_ALLOCATION_POLICY_VOID_VTABLE: rt::Const<(
    rt::VTable<
        IdentityMapVtable<*mut rt::c_void, ZoneAllocationPolicy, IdentityMapZoneAllocationPolicy<*mut rt::c_void>>,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IdentityMapVtable::<*mut rt::c_void, ZoneAllocationPolicy, IdentityMapZoneAllocationPolicy<*mut rt::c_void>> {
        destroy: IdentityMapZoneAllocationPolicy::<*mut rt::c_void>::destroy,
        delete: |p0| unsafe {
            IdentityMapZoneAllocationPolicy::<*mut rt::c_void>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        iterate: |p0, p1| unsafe { IdentityMapBase::iterate(p0 as *mut IdentityMapBase, p1) },
        gc_epilogue_in_safepoint: |p0, p1| unsafe {
            IdentityMapBase::gc_epilogue_in_safepoint(p0 as *mut IdentityMapBase, p1)
        },
        new_pointer_array: IdentityMapZoneAllocationPolicy::<*mut rt::c_void>::new_pointer_array,
        delete_pointer_array: IdentityMapZoneAllocationPolicy::<*mut rt::c_void>::delete_pointer_array,
        _of: std::marker::PhantomData,
    },
},));
