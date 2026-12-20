// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/page-memory.cc, src/heap/cppgc-internal/page-memory.h
// What libv8.so has in another form than src/heap/cppgc_internal/page_memory.rs, or alone.

use super::*;
use crate::include::v8_platform::PageAllocatorVtable;

pub unsafe fn try_unprotect(allocator: *mut PageAllocator, memory_region: *const MemoryRegion) -> bool {
    // The allocator needs to support committing the overall range.
    let _cmp = cmp_eq_impl_u32(
        0,
        rt::rem(
            (*memory_region).size(),
            ((**(allocator as *const *const PageAllocatorVtable)).commit_page_size)(allocator),
        ),
    );
    rt::check!(_cmp, v8_fatal, c"0u == memory_region.size() % allocator.CommitPageSize()");
    ((**(allocator as *const *const PageAllocatorVtable)).set_permissions)(
        allocator,
        (*memory_region).base() as *mut rt::c_void,
        (*memory_region).size(),
        PageAllocatorPermission::ReadWrite as u32,
    )
}

pub unsafe fn reserve_memory_region(allocator: *mut PageAllocator, allocation_size: usize) -> optional<MemoryRegion> {
    let region_memory: *mut rt::c_void = ((**(allocator as *const *const PageAllocatorVtable)).allocate_pages)(
        allocator,
        std::ptr::null_mut::<rt::c_void>(),
        allocation_size,
        PAGE_SIZE,
        PageAllocatorPermission::NoAccess as u32,
    );
    if region_memory.is_null() {
        return optional::from_nullopt_t(NULLOPT);
    }
    let reserved_region = MemoryRegion::new(region_memory as *mut u8, allocation_size);
    optional::from_v(reserved_region)
}

pub unsafe fn free_memory_region(allocator: *mut PageAllocator, reserved_region: MemoryRegion) {
    // Make sure pages returned to OS are unpoisoned.
    ((**(allocator as *const *const PageAllocatorVtable)).free_pages)(
        allocator,
        reserved_region.base() as *mut rt::c_void,
        reserved_region.size(),
    );
}

pub unsafe fn create_large_page_memory_region(
    allocator: *mut PageAllocator,
    length: usize,
) -> unique_ptr<PageMemoryRegion, default_delete<PageMemoryRegion>> {
    let region = reserve_memory_region(
        allocator,
        round_up_usize(
            length,
            ((**(allocator as *const *const PageAllocatorVtable)).allocate_page_size)(allocator) as isize,
        ),
    );
    if !optional::<MemoryRegion>::to_bool_2(&raw const region) {
        return unique_ptr::new();
    }
    let p = rt::operator_new(size_of::<PageMemoryRegion>()) as *mut PageMemoryRegion;
    PageMemoryRegion::construct(p, allocator, *optional::<MemoryRegion>::deref_2(&raw const region));
    let mut result = unique_ptr::<PageMemoryRegion, default_delete<PageMemoryRegion>>::with_p(p);
    let _result = rt::guard(&raw mut result);
    core::mem::forget(_result);
    result
}
