// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/page-memory.cc, src/heap/cppgc-internal/page-memory.h
// What libv8.so has in another form than src/heap/cppgc_internal/page_memory.rs, or alone.

use super::*;
use crate::include::v8_platform::PageAllocatorVtable;
use std::ptr;

pub unsafe fn try_unprotect(allocator: Ptr<PageAllocator>, memory_region: Ptr<MemoryRegion>) -> bool {
    // The allocator needs to support committing the overall range.
    check_eq!(
        0,
        rt::rem(
            memory_region.size(),
            ((*allocator.cast::<Ptr<PageAllocatorVtable>>()).commit_page_size)(allocator.raw())
        ),
        c"0u == memory_region.size() % allocator.CommitPageSize()"
    );
    ((*allocator.cast::<Ptr<PageAllocatorVtable>>()).set_permissions)(
        allocator.raw(),
        memory_region.base().raw() as *mut rt::c_void,
        memory_region.size(),
        PageAllocatorPermission::ReadWrite as u32,
    )
}

pub unsafe fn reserve_memory_region(allocator: Ptr<PageAllocator>, allocation_size: usize) -> optional_3<MemoryRegion> {
    let region_memory = Ptr::new(((*allocator.cast::<Ptr<PageAllocatorVtable>>()).allocate_pages)(
        allocator.raw(),
        ptr::null_mut(),
        allocation_size,
        PAGE_SIZE,
        PageAllocatorPermission::NoAccess as u32,
    ));
    if region_memory.is_null() {
        return optional_3::from_nullopt_t(NULLOPT);
    }
    let reserved_region = MemoryRegion::new(region_memory.cast(), allocation_size);
    optional_3::from_value(reserved_region)
}

pub unsafe fn free_memory_region(allocator: Ptr<PageAllocator>, reserved_region: MemoryRegion) {
    // Make sure pages returned to OS are unpoisoned.
    ((*allocator.cast::<Ptr<PageAllocatorVtable>>()).free_pages)(
        allocator.raw(),
        reserved_region.base().raw() as *mut rt::c_void,
        reserved_region.size(),
    );
}

pub unsafe fn create_large_page_memory_region(
    allocator: Ptr<PageAllocator>,
    length: usize,
) -> unique_ptr<PageMemoryRegion, default_delete<PageMemoryRegion>> {
    let region = reserve_memory_region(
        allocator,
        round_up_usize(
            length,
            ((*allocator.cast::<Ptr<PageAllocatorVtable>>()).allocate_page_size)(allocator.raw()) as isize,
        ),
    );
    if !region.to_bool_2() {
        return unique_ptr::new();
    }
    let p = rt::operator_new(size_of::<PageMemoryRegion>()).cast::<PageMemoryRegion>();
    p.construct(allocator, *region.deref_2());
    let mut result = unique_ptr::<PageMemoryRegion, default_delete<PageMemoryRegion>>::with_ptr(p);
    let _result = rt::guard(result.p());
    core::mem::forget(_result);
    result
}
