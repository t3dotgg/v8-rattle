// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/virtual-memory.cc, src/heap/cppgc-internal/virtual-memory.h

use crate::include::v8_platform::{PageAllocator, PageAllocatorPermission};
use crate::src::base::macros::round_up_usize;
use rt::{Place as _, Ptr, Text as _};

/// Represents and controls an area of reserved memory.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VirtualMemory {
    pub page_allocator: Ptr<PageAllocator>,
    pub start: Ptr<rt::c_void>,
    pub size: usize,
}

impl VirtualMemory {
    /// Returns whether the memory has been reserved.
    #[inline]
    pub unsafe fn is_reserved(&self) -> bool { !self.start.is_null() }

    #[inline]
    // DCHECK(is_reserved());
    pub unsafe fn address(&self) -> Ptr<rt::c_void> { self.start }
}

impl rt::Destroy for VirtualMemory {
    #[inline(always)]
    unsafe fn destroy(this: *mut VirtualMemory) { VirtualMemory::destroy(&*this) }
}

impl VirtualMemory {
    #[cfg(not(feature = "libv8.so"))]
    /// Reserves virtual memory containing an area of the given size that is
    /// aligned per |alignment| rounded up to the |page_allocator|'s allocate page
    /// size. The |size| is aligned with |page_allocator|'s commit page size.
    pub unsafe fn construct_with_size(
        &self,
        page_allocator: Ptr<PageAllocator>,
        size: usize,
        alignment: usize,
        hint: Ptr<rt::c_void>,
    ) {
        self.m().page_allocator = page_allocator;
        self.m().start = Ptr::null();
        self.m().size = 0;
        rt::dcheck!(!page_allocator.is_null());
        // DCHECK(is_aligned(size, page_allocator->commit_page_size()));
        let page_size = self.page_allocator.allocate_page_size();
        self.m().start = page_allocator.allocate_pages(
            hint,
            round_up_usize(size, page_size as isize),
            round_up_usize(alignment, page_size as isize),
            PageAllocatorPermission::NoAccess,
        );
        if !self.start.is_null() {
            self.m().size = round_up_usize(size, page_size as isize);
        }
    }

    /// Takes already reserved virtual memory.
    pub unsafe fn construct(&self, page_allocator: Ptr<PageAllocator>, reserved: Ptr<rt::c_void>, size: usize) {
        self.m().page_allocator = page_allocator;
        self.m().start = reserved;
        self.m().size = size;
        rt::dcheck!(!page_allocator.is_null());
        // DCHECK(is_aligned(size, page_allocator->commit_page_size()));
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Releases the reserved memory, if any, controlled by this VirtualMemory
    /// object.
    pub unsafe fn destroy(&self) {
        if self.is_reserved() {
            self.page_allocator.free_pages(self.start, self.size);
        }
    }

    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.m().page_allocator = other.page_allocator;
        self.m().start = other.start;
        self.m().size = other.size;
        other.reset();
    }

    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        rt::dcheck!(!self.is_reserved());
        self.m().page_allocator = other.page_allocator;
        self.m().start = other.start;
        self.m().size = other.size;
        other.reset();
        self.p()
    }

    /// Resets to the default state.
    pub unsafe fn reset(&self) {
        self.m().start = Ptr::null();
        self.m().size = 0;
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/heap/cppgc_internal/virtual_memory.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
