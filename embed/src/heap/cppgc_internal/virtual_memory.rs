// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/virtual-memory.cc, src/heap/cppgc-internal/virtual-memory.h
// What libv8.so has in another form than src/heap/cppgc_internal/virtual_memory.rs, or alone.

use super::*;
use crate::include::v8_platform::PageAllocatorVtable;

impl VirtualMemory {
    /// Reserves virtual memory containing an area of the given size that is
    /// aligned per |alignment| rounded up to the |page_allocator|'s allocate page
    /// size. The |size| is aligned with |page_allocator|'s commit page size.
    pub unsafe fn construct_with_size(
        this: *mut Self,
        page_allocator: *mut PageAllocator,
        size: usize,
        alignment: usize,
        hint: *mut rt::c_void,
    ) {
        (*this).page_allocator = page_allocator;
        (*this).start = std::ptr::null_mut::<rt::c_void>();
        (*this).size = 0;
        let page_size: usize = ((**((*this).page_allocator as *const *const PageAllocatorVtable)).allocate_page_size)(
            (*this).page_allocator,
        );
        (*this).start = ((**(page_allocator as *const *const PageAllocatorVtable)).allocate_pages)(
            page_allocator,
            hint,
            round_up_usize(size, page_size as isize),
            round_up_usize(alignment, page_size as isize),
            PageAllocatorPermission::NoAccess as u32,
        );
        if !(*this).start.is_null() {
            (*this).size = round_up_usize(size, page_size as isize);
        }
    }

    /// Releases the reserved memory, if any, controlled by this VirtualMemory
    /// object.
    pub unsafe fn destroy(this: *mut Self) {
        if Self::is_reserved(this) {
            ((**((*this).page_allocator as *const *const PageAllocatorVtable)).free_pages)(
                (*this).page_allocator,
                (*this).start,
                (*this).size,
            );
        }
    }
}
