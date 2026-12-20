// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/base-space.h

use std::ptr;
use crate::lib::atomic::{AtomicBaseTrue, __atomic_base, __cxx_atomic_base_impl, atomic};
use crate::src::common::globals::AllocationSpace;
use crate::src::heap::heap::Heap;
use crate::src::utils::allocation::Malloced;

/// ----------------------------------------------------------------------------
/// BaseSpace is the abstract superclass for all allocation spaces.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseSpace {
    pub vptr: *const rt::Table,
    pub heap: *mut Heap,
    pub id: AllocationSpace,
    /// Keeps track of committed memory in a space.
    pub committed: atomic<usize, AtomicBaseTrue<usize>>,
}

impl BaseSpace {
    #[inline]
    // DCHECK_NOT_NULL(heap);
    pub unsafe fn heap(this: *const Self) -> *mut Heap { (*this).heap }

    #[inline]
    pub unsafe fn identity(this: *const Self) -> AllocationSpace { (*this).id }

    #[inline(always)]
    pub unsafe fn dyn_committed_memory(this: *const Self) -> usize {
        ((**(this as *const *const BaseSpaceVtable)).committed_memory)(this)
    }

    /// Return the total amount committed memory for this space, i.e., allocatable
    /// memory and page headers.
    #[inline]
    pub unsafe fn committed_memory(this: *const Self) -> usize {
        __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::to_usize(&raw const (*this).committed.base.base)
    }

    /// Approximate amount of physical memory committed for this space.
    #[inline(always)]
    pub unsafe fn committed_physical_memory(this: *const Self) -> usize {
        ((**(this as *const *const BaseSpaceVtable)).committed_physical_memory)(this)
    }

    /// Returns allocated size.
    #[inline(always)]
    pub unsafe fn size(this: *const Self) -> usize { ((**(this as *const *const BaseSpaceVtable)).size)(this) }

    #[inline]
    pub unsafe fn new(heap: *mut Heap, id: AllocationSpace) -> Self {
        Self { vptr: rt::table!(BASE_SPACE_VTABLE), heap, id, committed: atomic::from_value(0) }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn account_committed(this: *mut Self, bytes: usize) {
        rt::dcheck!(
            __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::to_usize(&raw const (*this).committed.base.base)
                .wrapping_add(bytes)
                >= __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::to_usize(
                    &raw const (*this).committed.base.base
                )
        );
        AtomicBaseTrue::<usize>::add_assign(&raw mut (*this).committed.base, bytes);
    }

    #[inline]
    pub unsafe fn account_uncommitted(this: *mut Self, bytes: usize) {
        rt::dcheck!(
            __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::to_usize(&raw const (*this).committed.base.base)
                >= __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::to_usize(
                    &raw const (*this).committed.base.base
                )
                .wrapping_sub(bytes)
        );
        AtomicBaseTrue::<usize>::sub_assign(&raw mut (*this).committed.base, bytes);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseSpaceVtable {
    pub committed_memory: unsafe fn(*const BaseSpace) -> usize,
    pub committed_physical_memory: unsafe fn(*const BaseSpace) -> usize,
    pub size: unsafe fn(*const BaseSpace) -> usize,
    pub destroy: unsafe fn(*mut BaseSpace),
    pub delete: unsafe fn(*mut BaseSpace),
}

pub static BASE_SPACE_VTABLE: rt::Const<(rt::VTable<BaseSpaceVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BaseSpaceVtable {
        committed_memory: BaseSpace::committed_memory,
        committed_physical_memory: |p0| rt::pure_virtual(),
        size: |p0| rt::pure_virtual(),
        destroy: BaseSpace::destroy,
        delete: |p0| unsafe {
            BaseSpace::destroy(p0);
            Malloced::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));
