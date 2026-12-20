// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/virtual-memory.cc, src/heap/cppgc-internal/virtual-memory.h

use crate::include::v8_platform::{PageAllocator, PageAllocatorPermission, PageAllocatorVtable};
use crate::src::base::macros::round_up_usize;

/// Represents and controls an area of reserved memory.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VirtualMemory {
    pub page_allocator: *mut PageAllocator,
    pub start: *mut rt::c_void,
    pub size: usize,
}

impl VirtualMemory {
    /// Returns whether the memory has been reserved.
    #[inline]
    pub unsafe fn is_reserved(this: *const Self) -> bool { !(*this).start.is_null() }

    #[inline]
    pub unsafe fn address(this: *const Self) -> *mut rt::c_void { (*this).start }
}

impl rt::Destroy for VirtualMemory {
    #[inline(always)]
    unsafe fn destroy(this: *mut VirtualMemory) { VirtualMemory::destroy(this) }
}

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

    /// Takes already reserved virtual memory.
    pub unsafe fn construct(
        this: *mut Self,
        page_allocator: *mut PageAllocator,
        reserved: *mut rt::c_void,
        size: usize,
    ) {
        (*this).page_allocator = page_allocator;
        (*this).start = reserved;
        (*this).size = size;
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

    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        (*this).page_allocator = (*other).page_allocator;
        (*this).start = (*other).start;
        (*this).size = (*other).size;
        Self::reset(other);
    }

    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        (*this).page_allocator = (*other).page_allocator;
        (*this).start = (*other).start;
        (*this).size = (*other).size;
        Self::reset(other);
        this
    }

    /// Resets to the default state.
    pub unsafe fn reset(this: *mut Self) {
        (*this).start = std::ptr::null_mut::<rt::c_void>();
        (*this).size = 0;
    }
}
