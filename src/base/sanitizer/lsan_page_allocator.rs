// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/sanitizer/lsan-page-allocator.cc, src/base/sanitizer/lsan-page-allocator.h

use crate::include::v8_platform::{
    PageAllocator, PageAllocator_AllocationHint, PageAllocator_Permission, PageAllocator_vtable,
};
use crate::lib::__memory::unique_ptr::__Cr_unique_ptr_SharedMemory_2ba76;
use crate::src::base::logging::V8_Fatal;

impl LsanPageAllocator {
    pub unsafe fn ctor(this: *mut Self, page_allocator: *mut PageAllocator) {
        *(this as *mut PageAllocator) = PageAllocator::new();
        (*this).base.vptr = &raw const LsanPageAllocator_VTABLE.0.0.slots as *const rt::Table;
        (*this).page_allocator_ = page_allocator;
        (*this).allocate_page_size_ = ((**((*this).page_allocator_ as *const *const PageAllocator_vtable))
            .AllocatePageSize)((*this).page_allocator_);
        (*this).commit_page_size_ = ((**((*this).page_allocator_ as *const *const PageAllocator_vtable))
            .CommitPageSize)((*this).page_allocator_);
    }

    pub unsafe fn AllocatePages(
        this: *mut Self,
        hint: *mut rt::c_void,
        size: usize,
        alignment: usize,
        access: PageAllocator_Permission,
    ) -> *mut rt::c_void {
        let result: *mut rt::c_void = ((**((*this).page_allocator_ as *const *const PageAllocator_vtable))
            .AllocatePages)(
            (*this).page_allocator_, hint, size, alignment, access
        );
        result
    }

    pub unsafe fn AllocateSharedPages(
        this: *mut Self,
        size: usize,
        original_address: *const rt::c_void,
    ) -> __Cr_unique_ptr_SharedMemory_2ba76 {
        let mut result: __Cr_unique_ptr_SharedMemory_2ba76 = ((**((*this).page_allocator_
            as *const *const PageAllocator_vtable))
            .AllocateSharedPages)(
            (*this).page_allocator_, size, original_address
        );
        let _result = rt::guard(&raw mut result);
        core::mem::forget(_result);
        result
    }

    pub unsafe fn CanAllocateSharedPages(this: *mut Self) -> bool {
        ((**((*this).page_allocator_ as *const *const PageAllocator_vtable)).CanAllocateSharedPages)(
            (*this).page_allocator_,
        )
    }

    pub unsafe fn FreePages(this: *mut Self, address: *mut rt::c_void, size: usize) -> bool {
        rt::check!(
            ((**((*this).page_allocator_ as *const *const PageAllocator_vtable)).FreePages)(
                (*this).page_allocator_,
                address,
                size
            ),
            V8_Fatal,
            c"page_allocator_->FreePages(address, size)"
        );
        true
    }

    pub unsafe fn ReleasePages(this: *mut Self, address: *mut rt::c_void, size: usize, new_size: usize) -> bool {
        rt::check!(
            ((**((*this).page_allocator_ as *const *const PageAllocator_vtable)).ReleasePages)(
                (*this).page_allocator_,
                address,
                size,
                new_size
            ),
            V8_Fatal,
            c"page_allocator_->ReleasePages(address, size, new_size)"
        );
        true
    }
}

/// This is a v8::PageAllocator implementation that decorates provided page
/// allocator object with leak sanitizer notifications when LEAK_SANITIZER
/// is defined.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LsanPageAllocator {
    pub base: PageAllocator,
    pub page_allocator_: *mut PageAllocator,
    pub allocate_page_size_: usize,
    pub commit_page_size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LsanPageAllocator_vtable {
    pub destroy: unsafe fn(*mut LsanPageAllocator),
    pub delete: unsafe fn(*mut LsanPageAllocator),
    pub AllocatePageSize: unsafe fn(*mut LsanPageAllocator) -> usize,
    pub CommitPageSize: unsafe fn(*mut LsanPageAllocator) -> usize,
    pub SetRandomMmapSeed: unsafe fn(*mut LsanPageAllocator, isize),
    pub GetRandomMmapAddr: unsafe fn(*mut LsanPageAllocator) -> *mut rt::c_void,
    pub AllocatePages:
        unsafe fn(*mut LsanPageAllocator, *mut rt::c_void, usize, usize, PageAllocator_Permission) -> *mut rt::c_void,
    pub AllocatePages_2: unsafe fn(
        *mut LsanPageAllocator,
        usize,
        usize,
        PageAllocator_Permission,
        PageAllocator_AllocationHint,
    ) -> *mut rt::c_void,
    pub ResizeAllocationAt:
        unsafe fn(*mut LsanPageAllocator, *mut rt::c_void, usize, usize, PageAllocator_Permission) -> bool,
    pub FreePages: unsafe fn(*mut LsanPageAllocator, *mut rt::c_void, usize) -> bool,
    pub ReleasePages: unsafe fn(*mut LsanPageAllocator, *mut rt::c_void, usize, usize) -> bool,
    pub SetPermissions: unsafe fn(*mut LsanPageAllocator, *mut rt::c_void, usize, PageAllocator_Permission) -> bool,
    pub RecommitPages: unsafe fn(*mut LsanPageAllocator, *mut rt::c_void, usize, PageAllocator_Permission) -> bool,
    pub DiscardSystemPages: unsafe fn(*mut LsanPageAllocator, *mut rt::c_void, usize) -> bool,
    pub DecommitPages: unsafe fn(*mut LsanPageAllocator, *mut rt::c_void, usize) -> bool,
    pub SealPages: unsafe fn(*mut LsanPageAllocator, *mut rt::c_void, usize) -> bool,
    pub ReserveForSharedMemoryMapping: unsafe fn(*mut LsanPageAllocator, *mut rt::c_void, usize) -> bool,
    pub AllocateSharedPages:
        unsafe fn(*mut LsanPageAllocator, usize, *const rt::c_void) -> __Cr_unique_ptr_SharedMemory_2ba76,
    pub CanAllocateSharedPages: unsafe fn(*mut LsanPageAllocator) -> bool,
}

pub static LsanPageAllocator_VTABLE: rt::Const<(rt::VTable<LsanPageAllocator_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LsanPageAllocator_vtable {
            destroy: LsanPageAllocator::dtor,
            delete: |p0| unsafe {
                LsanPageAllocator::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            AllocatePageSize: LsanPageAllocator::AllocatePageSize,
            CommitPageSize: LsanPageAllocator::CommitPageSize,
            SetRandomMmapSeed: LsanPageAllocator::SetRandomMmapSeed,
            GetRandomMmapAddr: LsanPageAllocator::GetRandomMmapAddr,
            AllocatePages: LsanPageAllocator::AllocatePages,
            AllocatePages_2: |p0, p1, p2, p3, p4| unsafe {
                PageAllocator::AllocatePages(p0 as *mut PageAllocator, p1, p2, p3, p4)
            },
            ResizeAllocationAt: |p0, p1, p2, p3, p4| unsafe {
                PageAllocator::ResizeAllocationAt(p0 as *mut PageAllocator, p1, p2, p3, p4)
            },
            FreePages: LsanPageAllocator::FreePages,
            ReleasePages: LsanPageAllocator::ReleasePages,
            SetPermissions: LsanPageAllocator::SetPermissions,
            RecommitPages: LsanPageAllocator::RecommitPages,
            DiscardSystemPages: LsanPageAllocator::DiscardSystemPages,
            DecommitPages: LsanPageAllocator::DecommitPages,
            SealPages: |p0, p1, p2| unsafe { PageAllocator::SealPages(p0 as *mut PageAllocator, p1, p2) },
            ReserveForSharedMemoryMapping: |p0, p1, p2| unsafe {
                PageAllocator::ReserveForSharedMemoryMapping(p0 as *mut PageAllocator, p1, p2)
            },
            AllocateSharedPages: LsanPageAllocator::AllocateSharedPages,
            CanAllocateSharedPages: LsanPageAllocator::CanAllocateSharedPages,
        },
    },));

impl LsanPageAllocator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { PageAllocator::dtor(this as *mut PageAllocator); }

    #[inline]
    pub unsafe fn AllocatePageSize(this: *mut Self) -> usize { (*this).allocate_page_size_ }

    #[inline]
    pub unsafe fn CommitPageSize(this: *mut Self) -> usize { (*this).commit_page_size_ }

    #[inline]
    pub unsafe fn SetRandomMmapSeed(this: *mut Self, seed: isize) {
        ((**((*this).page_allocator_ as *const *const PageAllocator_vtable)).SetRandomMmapSeed)(
            (*this).page_allocator_,
            seed,
        );
    }

    #[inline]
    pub unsafe fn GetRandomMmapAddr(this: *mut Self) -> *mut rt::c_void {
        ((**((*this).page_allocator_ as *const *const PageAllocator_vtable)).GetRandomMmapAddr)((*this).page_allocator_)
    }

    #[inline]
    pub unsafe fn SetPermissions(
        this: *mut Self,
        address: *mut rt::c_void,
        size: usize,
        access: PageAllocator_Permission,
    ) -> bool {
        ((**((*this).page_allocator_ as *const *const PageAllocator_vtable)).SetPermissions)(
            (*this).page_allocator_,
            address,
            size,
            access,
        )
    }

    #[inline]
    pub unsafe fn RecommitPages(
        this: *mut Self,
        address: *mut rt::c_void,
        size: usize,
        access: PageAllocator_Permission,
    ) -> bool {
        ((**((*this).page_allocator_ as *const *const PageAllocator_vtable)).RecommitPages)(
            (*this).page_allocator_,
            address,
            size,
            access,
        )
    }

    #[inline]
    pub unsafe fn DiscardSystemPages(this: *mut Self, address: *mut rt::c_void, size: usize) -> bool {
        ((**((*this).page_allocator_ as *const *const PageAllocator_vtable)).DiscardSystemPages)(
            (*this).page_allocator_,
            address,
            size,
        )
    }

    #[inline]
    pub unsafe fn DecommitPages(this: *mut Self, address: *mut rt::c_void, size: usize) -> bool {
        ((**((*this).page_allocator_ as *const *const PageAllocator_vtable)).DecommitPages)(
            (*this).page_allocator_,
            address,
            size,
        )
    }
}
