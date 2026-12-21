// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/heap-base.cc, src/heap/cppgc-internal/heap-base.h
// What libv8.so has in another form than src/heap/cppgc_internal/heap_base.rs, or alone.

use super::*;
use crate::include::cppgc::platform::{AllocationSamplerVtable, PlatformVtable};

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

unsafe extern "C" fn checked_allocation_sampler_vtable_destroy(p0: *mut CheckedAllocationSampler) { (*p0).destroy() }

unsafe extern "C" fn checked_allocation_sampler_vtable_delete(p0: *mut CheckedAllocationSampler) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn checked_allocation_sampler_vtable_get_sample_interval(
    p0: *const CheckedAllocationSampler,
) -> usize {
    (*p0).get_sample_interval()
}

unsafe extern "C" fn checked_allocation_sampler_vtable_on_allocated(
    p0: *mut CheckedAllocationSampler,
    p1: *mut rt::c_void,
    p2: usize,
) -> bool {
    (*p0).on_allocated(Ptr::new(p1), p2)
}

unsafe extern "C" fn checked_allocation_sampler_vtable_on_freed(
    p0: *mut CheckedAllocationSampler,
    p1: *mut rt::c_void,
) {
    (*p0).on_freed(Ptr::new(p1))
}

unsafe extern "C" fn checked_allocation_sampler_vtable_on_move(
    p0: *mut CheckedAllocationSampler,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
    p3: usize,
) -> bool {
    (*p0).on_move(Ptr::new(p1), Ptr::new(p2), p3)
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
    pub unsafe fn get_sample_interval(&self) -> usize {
        rt::object!(no_gc = DisallowGarbageCollectionScope::construct(self.heap.base_heap_handle.p()));
        ((*self.sampler.cast::<Ptr<AllocationSamplerVtable>>()).get_sample_interval)(self.sampler.raw())
    }

    pub unsafe fn on_allocated(&self, address: Ptr<rt::c_void>, size: usize) -> bool {
        rt::object!(no_gc = DisallowGarbageCollectionScope::construct(self.heap.base_heap_handle.p()));
        ((*self.sampler.cast::<Ptr<AllocationSamplerVtable>>()).on_allocated)(self.sampler.raw(), address.raw(), size)
    }

    pub unsafe fn on_freed(&self, address: Ptr<rt::c_void>) {
        rt::object!(no_gc = DisallowGarbageCollectionScope::construct(self.heap.base_heap_handle.p()));
        ((*self.sampler.cast::<Ptr<AllocationSamplerVtable>>()).on_freed)(self.sampler.raw(), address.raw());
    }

    pub unsafe fn on_move(&self, from: Ptr<rt::c_void>, to: Ptr<rt::c_void>, size: usize) -> bool {
        rt::object!(no_gc = DisallowGarbageCollectionScope::construct(self.heap.base_heap_handle.p()));
        ((*self.sampler.cast::<Ptr<AllocationSamplerVtable>>()).on_move)(self.sampler.raw(), from.raw(), to.raw(), size)
    }
}

impl HeapBase {
    pub unsafe fn page_allocator(&self) -> Ptr<PageAllocator> {
        let object = self.platform.arrow();
        Ptr::new(((*object.cast::<Ptr<PlatformVtable>>()).get_page_allocator)(object.raw()))
    }
}
