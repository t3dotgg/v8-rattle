// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/virtual-memory.cc, src/heap/cppgc-internal/virtual-memory.h

use crate::include::v8_platform::{PageAllocator, PageAllocator_vtable};
use crate::src::base::macros::RoundUp_usize;

impl VirtualMemory {
    /// Reserves virtual memory containing an area of the given size that is
    /// aligned per |alignment| rounded up to the |page_allocator|'s allocate page
    /// size. The |size| is aligned with |page_allocator|'s commit page size.
    pub unsafe fn ctor_PageAllocator_ptr_usize_usize_void_ptr(
        this: *mut Self,
        page_allocator: *mut PageAllocator,
        size: usize,
        alignment: usize,
        hint: *mut rt::c_void,
    ) {
        (*this).page_allocator_ = page_allocator;
        (*this).start_ = std::ptr::null_mut::<rt::c_void>();
        (*this).size_ = 0;
        let page_size: usize = ((**((*this).page_allocator_ as *const *const PageAllocator_vtable)).AllocatePageSize)(
            (*this).page_allocator_,
        );
        (*this).start_ = ((**(page_allocator as *const *const PageAllocator_vtable)).AllocatePages)(
            page_allocator,
            hint,
            RoundUp_usize(size, page_size as isize),
            RoundUp_usize(alignment, page_size as isize),
            PageAllocator::kNoAccess,
        );
        if !(*this).start_.is_null() {
            (*this).size_ = RoundUp_usize(size, page_size as isize);
        }
    }

    /// Takes already reserved virtual memory.
    pub unsafe fn ctor_PageAllocator_ptr_void_ptr_usize(
        this: *mut Self,
        page_allocator: *mut PageAllocator,
        reserved: *mut rt::c_void,
        size: usize,
    ) {
        (*this).page_allocator_ = page_allocator;
        (*this).start_ = reserved;
        (*this).size_ = size;
    }

    /// Releases the reserved memory, if any, controlled by this VirtualMemory
    /// object.
    pub unsafe fn dtor(this: *mut Self) {
        if Self::IsReserved(this) {
            ((**((*this).page_allocator_ as *const *const PageAllocator_vtable)).FreePages)(
                (*this).page_allocator_,
                (*this).start_,
                (*this).size_,
            );
        }
    }

    pub unsafe fn ctor(this: *mut Self, other: *mut Self) {
        (*this).page_allocator_ = (*other).page_allocator_;
        (*this).start_ = (*other).start_;
        (*this).size_ = (*other).size_;
        Self::Reset(other);
    }

    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        (*this).page_allocator_ = (*other).page_allocator_;
        (*this).start_ = (*other).start_;
        (*this).size_ = (*other).size_;
        Self::Reset(other);
        this
    }

    /// Resets to the default state.
    pub unsafe fn Reset(this: *mut Self) {
        (*this).start_ = std::ptr::null_mut::<rt::c_void>();
        (*this).size_ = 0;
    }
}

/// Represents and controls an area of reserved memory.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VirtualMemory {
    pub page_allocator_: *mut PageAllocator,
    pub start_: *mut rt::c_void,
    pub size_: usize,
}

impl rt::Destroy for VirtualMemory {
    #[inline(always)]
    unsafe fn destroy(this: *mut VirtualMemory) { VirtualMemory::dtor(this) }
}

impl VirtualMemory {
    /// Returns whether the memory has been reserved.
    #[inline]
    pub unsafe fn IsReserved(this: *const Self) -> bool { !(*this).start_.is_null() }

    #[inline]
    pub unsafe fn address(this: *const Self) -> *mut rt::c_void { (*this).start_ }
}
