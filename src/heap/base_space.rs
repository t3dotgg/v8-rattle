// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/base-space.h

use crate::lib::__atomic::atomic::{__atomic_base_usize_0, __atomic_base_usize_1, atomic_usize};
use crate::src::common::globals::AllocationSpace;
use crate::src::heap::heap::Heap;
use crate::src::utils::allocation::{Malloced, Malloced_TYPE_INFO};

pub static BaseSpace_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(c"N2v88internal9BaseSpaceE", Malloced_TYPE_INFO.p()));

// ----------------------------------------------------------------------------
// BaseSpace is the abstract superclass for all allocation spaces.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseSpace_vtable {
    pub CommittedMemory: unsafe fn(*const BaseSpace) -> usize,
    pub CommittedPhysicalMemory: unsafe fn(*const BaseSpace) -> usize,
    pub Size: unsafe fn(*const BaseSpace) -> usize,
    pub destroy: unsafe fn(*mut BaseSpace),
    pub delete: unsafe fn(*mut BaseSpace),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseSpace {
    pub vptr: *const rt::Table,
    pub heap_: *mut Heap,
    pub id_: AllocationSpace,
    // Keeps track of committed memory in a space.
    pub committed_: atomic_usize,
}

pub static BaseSpace_VTABLE: rt::Const<(rt::VTable<BaseSpace_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: BaseSpace_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: BaseSpace_vtable {
        CommittedMemory: BaseSpace::CommittedMemory,
        CommittedPhysicalMemory: |p0| rt::pure_virtual(),
        Size: |p0| rt::pure_virtual(),
        destroy: BaseSpace::dtor,
        delete: |p0| unsafe {
            BaseSpace::dtor(p0);
            Malloced::op_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl BaseSpace {
    #[inline]
    pub unsafe fn heap(this: *const Self) -> *mut Heap { (*this).heap_ }

    #[inline]
    pub unsafe fn identity(this: *const Self) -> AllocationSpace { (*this).id_ }

    // Return the total amount committed memory for this space, i.e., allocatable
    // memory and page headers.
    #[inline]
    pub unsafe fn CommittedMemory(this: *const Self) -> usize {
        __atomic_base_usize_0::to_usize(&raw const (*this).committed_.base.base)
    }

    #[inline]
    pub unsafe fn new(heap: *mut Heap, id: AllocationSpace) -> Self {
        Self {
            vptr: &raw const BaseSpace_VTABLE.0.0.slots as *const rt::Table,
            heap_: heap,
            id_: id,
            committed_: atomic_usize::new_usize(0),
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    #[inline]
    pub unsafe fn AccountCommitted(this: *mut Self, bytes: usize) {
        __atomic_base_usize_1::op_add_assign(&raw mut (*this).committed_.base, bytes);
    }

    #[inline]
    pub unsafe fn AccountUncommitted(this: *mut Self, bytes: usize) {
        __atomic_base_usize_1::op_sub_assign(&raw mut (*this).committed_.base, bytes);
    }
}
