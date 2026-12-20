// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/virtual-memory.cc, src/heap/cppgc-internal/virtual-memory.h

use std::ptr;
use crate::include::v8_platform::{PageAllocator, PageAllocatorPermission};
use crate::src::base::macros::round_up_usize;
#[cfg(feature = "dchecks")]
use crate::{src::base::macros::is_aligned};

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
    // DCHECK(is_reserved());
    pub unsafe fn address(this: *const Self) -> *mut rt::c_void { (*this).start }
}

impl rt::Destroy for VirtualMemory {
    #[inline(always)]
    unsafe fn destroy(this: *mut VirtualMemory) { VirtualMemory::destroy(this) }
}

impl VirtualMemory {
    #[cfg(not(feature = "libv8.so"))]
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
        (*this).start = ptr::null_mut();
        (*this).size = 0;
        rt::dcheck!(!page_allocator.is_null());
        rt::dcheck!(is_aligned(size, PageAllocator::commit_page_size(page_allocator)));
        let page_size = PageAllocator::allocate_page_size((*this).page_allocator);
        (*this).start = PageAllocator::allocate_pages(
            page_allocator,
            hint,
            round_up_usize(size, page_size as isize),
            round_up_usize(alignment, page_size as isize),
            PageAllocatorPermission::NoAccess,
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
        rt::dcheck!(!page_allocator.is_null());
        rt::dcheck!(is_aligned(size, PageAllocator::commit_page_size(page_allocator)));
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Releases the reserved memory, if any, controlled by this VirtualMemory
    /// object.
    pub unsafe fn destroy(this: *mut Self) {
        if Self::is_reserved(this) {
            PageAllocator::free_pages((*this).page_allocator, (*this).start, (*this).size);
        }
    }

    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        (*this).page_allocator = (*other).page_allocator;
        (*this).start = (*other).start;
        (*this).size = (*other).size;
        Self::reset(other);
    }

    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        rt::dcheck!(!Self::is_reserved(this));
        (*this).page_allocator = (*other).page_allocator;
        (*this).start = (*other).start;
        (*this).size = (*other).size;
        Self::reset(other);
        this
    }

    /// Resets to the default state.
    pub unsafe fn reset(this: *mut Self) {
        (*this).start = ptr::null_mut();
        (*this).size = 0;
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/heap/cppgc_internal/virtual_memory.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
