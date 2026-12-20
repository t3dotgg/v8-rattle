// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/heap-base.cc, src/heap/cppgc-internal/heap-base.h
// What libv8.so has in another form than src/heap/cppgc_internal/heap_base.rs, or alone.

use super::*;
use crate::include::cppgc::platform::{AllocationSamplerVtable, PlatformVtable};
use crate::lib::memory::ConstructWithHeap_2;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckedAllocationSamplerVtable {
    pub destroy: unsafe extern "C" fn(*mut CheckedAllocationSampler),
    pub delete: unsafe extern "C" fn(*mut CheckedAllocationSampler),
    pub get_sample_interval: unsafe extern "C" fn(*const CheckedAllocationSampler) -> usize,
    pub on_allocated: unsafe extern "C" fn(*mut CheckedAllocationSampler, *mut rt::c_void, usize) -> bool,
    pub on_freed: unsafe extern "C" fn(*mut CheckedAllocationSampler, *mut rt::c_void),
    pub on_move: unsafe extern "C" fn(*mut CheckedAllocationSampler, *mut rt::c_void, *mut rt::c_void, usize) -> bool,
}

unsafe extern "C" fn checked_allocation_sampler_vtable_destroy(p0: *mut CheckedAllocationSampler) {
    CheckedAllocationSampler::destroy(p0)
}

unsafe extern "C" fn checked_allocation_sampler_vtable_delete(p0: *mut CheckedAllocationSampler) {
    CheckedAllocationSampler::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn checked_allocation_sampler_vtable_get_sample_interval(
    p0: *const CheckedAllocationSampler,
) -> usize {
    CheckedAllocationSampler::get_sample_interval(p0)
}

unsafe extern "C" fn checked_allocation_sampler_vtable_on_allocated(
    p0: *mut CheckedAllocationSampler,
    p1: *mut rt::c_void,
    p2: usize,
) -> bool {
    CheckedAllocationSampler::on_allocated(p0, p1, p2)
}

unsafe extern "C" fn checked_allocation_sampler_vtable_on_freed(
    p0: *mut CheckedAllocationSampler,
    p1: *mut rt::c_void,
) {
    CheckedAllocationSampler::on_freed(p0, p1)
}

unsafe extern "C" fn checked_allocation_sampler_vtable_on_move(
    p0: *mut CheckedAllocationSampler,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
    p3: usize,
) -> bool {
    CheckedAllocationSampler::on_move(p0, p1, p2, p3)
}

pub static CHECKED_ALLOCATION_SAMPLER_VTABLE: rt::Const<(rt::VTable<CheckedAllocationSamplerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CheckedAllocationSamplerVtable {
            destroy: checked_allocation_sampler_vtable_destroy,
            delete: checked_allocation_sampler_vtable_delete,
            get_sample_interval: checked_allocation_sampler_vtable_get_sample_interval,
            on_allocated: checked_allocation_sampler_vtable_on_allocated,
            on_freed: checked_allocation_sampler_vtable_on_freed,
            on_move: checked_allocation_sampler_vtable_on_move,
        },
    },));

impl CheckedAllocationSampler {
    pub unsafe fn get_sample_interval(this: *const Self) -> usize {
        rt::object!(no_gc = DisallowGarbageCollectionScope::construct(&raw mut (*(*this).heap).base_heap_handle));
        ((**((*this).sampler as *const *const AllocationSamplerVtable)).get_sample_interval)((*this).sampler)
    }

    pub unsafe fn on_allocated(this: *mut Self, address: *mut rt::c_void, size: usize) -> bool {
        rt::object!(no_gc = DisallowGarbageCollectionScope::construct(&raw mut (*(*this).heap).base_heap_handle));
        ((**((*this).sampler as *const *const AllocationSamplerVtable)).on_allocated)((*this).sampler, address, size)
    }

    pub unsafe fn on_freed(this: *mut Self, address: *mut rt::c_void) {
        rt::object!(no_gc = DisallowGarbageCollectionScope::construct(&raw mut (*(*this).heap).base_heap_handle));
        ((**((*this).sampler as *const *const AllocationSamplerVtable)).on_freed)((*this).sampler, address);
    }

    pub unsafe fn on_move(this: *mut Self, from: *mut rt::c_void, to: *mut rt::c_void, size: usize) -> bool {
        rt::object!(no_gc = DisallowGarbageCollectionScope::construct(&raw mut (*(*this).heap).base_heap_handle));
        ((**((*this).sampler as *const *const AllocationSamplerVtable)).on_move)((*this).sampler, from, to, size)
    }
}

impl HeapBase {
    pub unsafe fn page_allocator(this: *const Self) -> *mut PageAllocator {
        let object = (*this).platform.arrow();
        ((**(object as *const *const PlatformVtable)).get_page_allocator)(object)
    }
}

rt::forward!(ClassNameAsHeapObjectNameScope as ConstructWithHeap_2<HeapBase>: construct(this: *mut Self, heap: *mut HeapBase) = Self::construct);
