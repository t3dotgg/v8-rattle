// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/utils/identity-map.h

use crate::lib::__memory::uninitialized_algorithms::uninitialized_fill_n_usize;
use crate::src::handles::handles::DirectHandle;
use crate::src::heap::heap::Heap;
use crate::src::objects::objects::Object;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::utils::identity_map::{
    IdentityMapBase, IdentityMap_i32_ZoneAllocationPolicy_vtable, IdentityMap_void_ptr_ZoneAllocationPolicy_Iterator_,
    IdentityMap_void_ptr_ZoneAllocationPolicy_vtable, internal_IdentityMap_77165,
};
use crate::src::zone::zone::ZoneAllocationPolicy;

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
impl rt::Destroy for internal_IdentityMap_77165<i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut internal_IdentityMap_77165<i32>) {
        internal_IdentityMap_77165::<i32>::internal_dtor_2be73(this)
    }
}

pub static IdentityMap_i32_ZoneAllocationPolicy_VTABLE: rt::Const<(
    rt::VTable<IdentityMap_i32_ZoneAllocationPolicy_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IdentityMap_i32_ZoneAllocationPolicy_vtable {
        destroy: internal_IdentityMap_77165::<i32>::internal_dtor_2be73,
        delete: |p0| unsafe {
            internal_IdentityMap_77165::<i32>::internal_dtor_2be73(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Iterate: |p0, p1| unsafe { IdentityMapBase::Iterate(p0 as *mut IdentityMapBase, p1) },
        GCEpilogueInSafepoint: |p0, p1| unsafe {
            IdentityMapBase::GCEpilogueInSafepoint(p0 as *mut IdentityMapBase, p1)
        },
        NewPointerArray: internal_IdentityMap_77165::<i32>::internal_NewPointerArray_usize_usize_d2b3c,
        DeletePointerArray: internal_IdentityMap_77165::<i32>::internal_DeletePointerArray_usize_ptr_usize_bfb48,
        _of: std::marker::PhantomData,
    },
},));

pub static IdentityMap_void_ptr_ZoneAllocationPolicy_VTABLE: rt::Const<(
    rt::VTable<IdentityMap_void_ptr_ZoneAllocationPolicy_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IdentityMap_void_ptr_ZoneAllocationPolicy_vtable {
        destroy: internal_IdentityMap_77165::<*mut rt::c_void>::internal_dtor_ef133,
        delete: |p0| unsafe {
            internal_IdentityMap_77165::<*mut rt::c_void>::internal_dtor_ef133(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Iterate: |p0, p1| unsafe { IdentityMapBase::Iterate(p0 as *mut IdentityMapBase, p1) },
        GCEpilogueInSafepoint: |p0, p1| unsafe {
            IdentityMapBase::GCEpilogueInSafepoint(p0 as *mut IdentityMapBase, p1)
        },
        NewPointerArray: internal_IdentityMap_77165::<*mut rt::c_void>::internal_NewPointerArray_usize_usize_7cd3b,
        DeletePointerArray:
            internal_IdentityMap_77165::<*mut rt::c_void>::internal_DeletePointerArray_usize_ptr_usize_f26c8,
        _of: std::marker::PhantomData,
    },
},));

impl internal_IdentityMap_77165<i32> {
    #[inline]
    pub unsafe fn internal_new_Heap_ptr_ZoneAllocationPolicy_a6b14(
        heap: *mut Heap,
        allocator: ZoneAllocationPolicy,
    ) -> Self {
        let mut this = Self { base: IdentityMapBase::new(heap), allocator_: allocator, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const IdentityMap_i32_ZoneAllocationPolicy_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_2be73(this: *mut Self) {
        (*this).base.base.vptr = &raw const IdentityMap_i32_ZoneAllocationPolicy_VTABLE.0.0.slots as *const rt::Table;
        Self::Clear(this);
        IdentityMapBase::dtor(this as *mut IdentityMapBase);
    }

    /// TODO(ishell): consider removing virtual methods in favor of combining
    /// IdentityMapBase and IdentityMap into one class. This would also save
    /// space when sizeof(V) is less than sizeof(uintptr_t).
    #[inline]
    pub unsafe fn internal_NewPointerArray_usize_usize_d2b3c(
        this: *mut Self,
        length: usize,
        value: usize,
    ) -> *mut usize {
        let result = ZoneAllocationPolicy::AllocateArray::<usize>(&raw mut (*this).allocator_, length);
        uninitialized_fill_n_usize::<usize>(result, length, &raw const value);
        result
    }

    #[inline]
    pub unsafe fn internal_DeletePointerArray_usize_ptr_usize_bfb48(this: *mut Self, array: *mut usize, length: usize) {
    }
}

impl internal_IdentityMap_77165<*mut rt::c_void> {
    #[inline]
    pub unsafe fn internal_new_Heap_ptr_ZoneAllocationPolicy_3ab29(
        heap: *mut Heap,
        allocator: ZoneAllocationPolicy,
    ) -> Self {
        let mut this = Self { base: IdentityMapBase::new(heap), allocator_: allocator, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const IdentityMap_void_ptr_ZoneAllocationPolicy_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_ef133(this: *mut Self) {
        (*this).base.base.vptr =
            &raw const IdentityMap_void_ptr_ZoneAllocationPolicy_VTABLE.0.0.slots as *const rt::Table;
        Self::Clear(this);
        IdentityMapBase::dtor(this as *mut IdentityMapBase);
    }

    #[inline]
    pub unsafe fn Delete_DirectHandle_Object(
        this: *mut Self,
        key: DirectHandle<Object>,
        deleted_value: *mut *mut rt::c_void,
    ) -> bool {
        Self::Delete(this, key.internal_op_deref_const_1a7e3(), deleted_value)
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

    #[inline]
    pub unsafe fn internal_NewPointerArray_usize_usize_7cd3b(
        this: *mut Self,
        length: usize,
        value: usize,
    ) -> *mut usize {
        let result = ZoneAllocationPolicy::AllocateArray::<usize>(&raw mut (*this).allocator_, length);
        uninitialized_fill_n_usize::<usize>(result, length, &raw const value);
        result
    }

    #[inline]
    pub unsafe fn internal_DeletePointerArray_usize_ptr_usize_f26c8(this: *mut Self, array: *mut usize, length: usize) {
    }
}

impl IdentityMap_void_ptr_ZoneAllocationPolicy_Iterator_ {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut *mut rt::c_void { (*this).entry() }
}
