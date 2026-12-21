// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/base-space.h

use std::ptr;
use crate::lib::atomic::{__atomic_base, atomic};
use crate::src::common::globals::AllocationSpace;
use crate::src::heap::heap::Heap;
use crate::src::utils::allocation::Malloced;
use rt::{Place as _, Ptr, Text as _};

/// ----------------------------------------------------------------------------
/// BaseSpace is the abstract superclass for all allocation spaces.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseSpace {
    pub vptr: Ptr<rt::Table>,
    pub heap: Ptr<Heap>,
    pub id: AllocationSpace,
    /// Keeps track of committed memory in a space.
    pub committed: atomic<usize, __atomic_base<usize>>,
}

impl BaseSpace {
    #[inline]
    // DCHECK_NOT_NULL(heap);
    pub unsafe fn heap(&self) -> Ptr<Heap> { self.heap }

    #[inline]
    pub unsafe fn identity(&self) -> AllocationSpace { self.id }

    #[inline(always)]
    pub unsafe fn dyn_committed_memory(&self) -> usize {
        ((*self.p().cast::<Ptr<BaseSpaceVtable>>()).committed_memory)(self.p().raw())
    }

    /// Return the total amount committed memory for this space, i.e., allocatable
    /// memory and page headers.
    #[inline]
    pub unsafe fn committed_memory(&self) -> usize { self.committed.to_value() }

    /// Approximate amount of physical memory committed for this space.
    #[inline(always)]
    pub unsafe fn committed_physical_memory(&self) -> usize {
        ((*self.p().cast::<Ptr<BaseSpaceVtable>>()).committed_physical_memory)(self.p().raw())
    }

    /// Returns allocated size.
    #[inline(always)]
    pub unsafe fn size(&self) -> usize { ((*self.p().cast::<Ptr<BaseSpaceVtable>>()).size)(self.p().raw()) }

    #[inline]
    pub unsafe fn new(heap: Ptr<Heap>, id: AllocationSpace) -> Self {
        Self { vptr: Ptr::new(rt::table!(BASE_SPACE_VTABLE)), heap, id, committed: atomic::from_value(0) }
    }

    #[inline]
    pub unsafe fn destroy(&self) {}

    #[inline]
    pub unsafe fn account_committed(&self, bytes: usize) {
        // DCHECK_GE(committed + bytes, committed);
        self.committed.add_assign(bytes);
    }

    #[inline]
    pub unsafe fn account_uncommitted(&self, bytes: usize) {
        // DCHECK_GE(committed, committed - bytes);
        self.committed.sub_assign(bytes);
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
        committed_memory: |p0| unsafe { (*p0).committed_memory() },
        committed_physical_memory: |p0| rt::pure_virtual(),
        size: |p0| rt::pure_virtual(),
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            Malloced::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

rt::derives!(BaseSpace as Malloced);
