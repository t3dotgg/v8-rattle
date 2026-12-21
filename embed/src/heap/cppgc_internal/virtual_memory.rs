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
        &self,
        page_allocator: Ptr<PageAllocator>,
        size: usize,
        alignment: usize,
        hint: Ptr<rt::c_void>,
    ) {
        self.m().page_allocator = page_allocator;
        self.m().start = Ptr::null();
        self.m().size = 0;
        let page_size: usize =
            ((*self.page_allocator.cast::<Ptr<PageAllocatorVtable>>()).allocate_page_size)(self.page_allocator.raw());
        self.m().start = Ptr::new(((*page_allocator.cast::<Ptr<PageAllocatorVtable>>()).allocate_pages)(
            page_allocator.raw(),
            hint.raw(),
            round_up_usize(size, page_size as isize),
            round_up_usize(alignment, page_size as isize),
            PageAllocatorPermission::NoAccess as u32,
        ));
        if !self.start.is_null() {
            self.m().size = round_up_usize(size, page_size as isize);
        }
    }

    /// Releases the reserved memory, if any, controlled by this VirtualMemory
    /// object.
    pub unsafe fn destroy(&self) {
        if self.is_reserved() {
            ((*self.page_allocator.cast::<Ptr<PageAllocatorVtable>>()).free_pages)(
                self.page_allocator.raw(),
                self.start.raw(),
                self.size,
            );
        }
    }
}
