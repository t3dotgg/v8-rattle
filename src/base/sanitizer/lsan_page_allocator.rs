// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/sanitizer/lsan-page-allocator.cc, src/base/sanitizer/lsan-page-allocator.h

use crate::include::v8_platform::{
    PageAllocator, PageAllocatorAllocationHint, PageAllocatorPermission, PageAllocatorVtable,
};
use crate::lib::memory::UniquePtrSharedMemory;
use crate::src::base::logging::check;

/// This is a v8::PageAllocator implementation that decorates provided page
/// allocator object with leak sanitizer notifications when LEAK_SANITIZER
/// is defined.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LsanPageAllocator {
    pub base: PageAllocator,
    pub page_allocator: *mut PageAllocator,
    pub allocate_page_size: usize,
    pub commit_page_size: usize,
}

impl LsanPageAllocator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { PageAllocator::destroy(this as *mut PageAllocator); }

    #[inline]
    pub unsafe fn allocate_page_size(this: *mut Self) -> usize { (*this).allocate_page_size }

    #[inline]
    pub unsafe fn commit_page_size(this: *mut Self) -> usize { (*this).commit_page_size }

    #[inline]
    pub unsafe fn set_random_mmap_seed(this: *mut Self, seed: isize) {
        ((**((*this).page_allocator as *const *const PageAllocatorVtable)).set_random_mmap_seed)(
            (*this).page_allocator,
            seed,
        );
    }

    #[inline]
    pub unsafe fn get_random_mmap_addr(this: *mut Self) -> *mut rt::c_void {
        ((**((*this).page_allocator as *const *const PageAllocatorVtable)).get_random_mmap_addr)((*this).page_allocator)
    }

    #[inline]
    pub unsafe fn set_permissions(
        this: *mut Self,
        address: *mut rt::c_void,
        size: usize,
        access: PageAllocatorPermission,
    ) -> bool {
        ((**((*this).page_allocator as *const *const PageAllocatorVtable)).set_permissions)(
            (*this).page_allocator,
            address,
            size,
            access as u32,
        )
    }

    #[inline]
    pub unsafe fn recommit_pages(
        this: *mut Self,
        address: *mut rt::c_void,
        size: usize,
        access: PageAllocatorPermission,
    ) -> bool {
        ((**((*this).page_allocator as *const *const PageAllocatorVtable)).recommit_pages)(
            (*this).page_allocator,
            address,
            size,
            access as u32,
        )
    }

    #[inline]
    pub unsafe fn discard_system_pages(this: *mut Self, address: *mut rt::c_void, size: usize) -> bool {
        ((**((*this).page_allocator as *const *const PageAllocatorVtable)).discard_system_pages)(
            (*this).page_allocator,
            address,
            size,
        )
    }

    #[inline]
    pub unsafe fn decommit_pages(this: *mut Self, address: *mut rt::c_void, size: usize) -> bool {
        ((**((*this).page_allocator as *const *const PageAllocatorVtable)).decommit_pages)(
            (*this).page_allocator,
            address,
            size,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LsanPageAllocatorVtable {
    pub destroy: unsafe fn(*mut LsanPageAllocator),
    pub delete: unsafe fn(*mut LsanPageAllocator),
    pub allocate_page_size: unsafe fn(*mut LsanPageAllocator) -> usize,
    pub commit_page_size: unsafe fn(*mut LsanPageAllocator) -> usize,
    pub set_random_mmap_seed: unsafe fn(*mut LsanPageAllocator, isize),
    pub get_random_mmap_addr: unsafe fn(*mut LsanPageAllocator) -> *mut rt::c_void,
    pub allocate_pages: unsafe fn(*mut LsanPageAllocator, *mut rt::c_void, usize, usize, u32) -> *mut rt::c_void,
    pub allocate_pages_2:
        unsafe fn(*mut LsanPageAllocator, usize, usize, u32, PageAllocatorAllocationHint) -> *mut rt::c_void,
    pub resize_allocation_at: unsafe fn(*mut LsanPageAllocator, *mut rt::c_void, usize, usize, u32) -> bool,
    pub free_pages: unsafe fn(*mut LsanPageAllocator, *mut rt::c_void, usize) -> bool,
    pub release_pages: unsafe fn(*mut LsanPageAllocator, *mut rt::c_void, usize, usize) -> bool,
    pub set_permissions: unsafe fn(*mut LsanPageAllocator, *mut rt::c_void, usize, u32) -> bool,
    pub recommit_pages: unsafe fn(*mut LsanPageAllocator, *mut rt::c_void, usize, u32) -> bool,
    pub discard_system_pages: unsafe fn(*mut LsanPageAllocator, *mut rt::c_void, usize) -> bool,
    pub decommit_pages: unsafe fn(*mut LsanPageAllocator, *mut rt::c_void, usize) -> bool,
    pub seal_pages: unsafe fn(*mut LsanPageAllocator, *mut rt::c_void, usize) -> bool,
    pub reserve_for_shared_memory_mapping: unsafe fn(*mut LsanPageAllocator, *mut rt::c_void, usize) -> bool,
    pub allocate_shared_pages: unsafe fn(*mut LsanPageAllocator, usize, *const rt::c_void) -> UniquePtrSharedMemory,
    pub can_allocate_shared_pages: unsafe fn(*mut LsanPageAllocator) -> bool,
}

pub static LSAN_PAGE_ALLOCATOR_VTABLE: rt::Const<(rt::VTable<LsanPageAllocatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LsanPageAllocatorVtable {
            destroy: LsanPageAllocator::destroy,
            delete: |p0| unsafe {
                LsanPageAllocator::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            allocate_page_size: LsanPageAllocator::allocate_page_size,
            commit_page_size: LsanPageAllocator::commit_page_size,
            set_random_mmap_seed: LsanPageAllocator::set_random_mmap_seed,
            get_random_mmap_addr: LsanPageAllocator::get_random_mmap_addr,
            allocate_pages: |p0, p1, p2, p3, p4| unsafe {
                LsanPageAllocator::allocate_pages(p0, p1, p2, p3, PageAllocatorPermission::permission(p4))
            },
            allocate_pages_2: |p0, p1, p2, p3, p4| unsafe {
                PageAllocator::allocate_pages(
                    p0 as *mut PageAllocator,
                    p1,
                    p2,
                    PageAllocatorPermission::permission(p3),
                    p4,
                )
            },
            resize_allocation_at: |p0, p1, p2, p3, p4| unsafe {
                PageAllocator::resize_allocation_at(
                    p0 as *mut PageAllocator,
                    p1,
                    p2,
                    p3,
                    PageAllocatorPermission::permission(p4),
                )
            },
            free_pages: LsanPageAllocator::free_pages,
            release_pages: LsanPageAllocator::release_pages,
            set_permissions: |p0, p1, p2, p3| unsafe {
                LsanPageAllocator::set_permissions(p0, p1, p2, PageAllocatorPermission::permission(p3))
            },
            recommit_pages: |p0, p1, p2, p3| unsafe {
                LsanPageAllocator::recommit_pages(p0, p1, p2, PageAllocatorPermission::permission(p3))
            },
            discard_system_pages: LsanPageAllocator::discard_system_pages,
            decommit_pages: LsanPageAllocator::decommit_pages,
            seal_pages: |p0, p1, p2| unsafe { PageAllocator::seal_pages(p0 as *mut PageAllocator, p1, p2) },
            reserve_for_shared_memory_mapping: |p0, p1, p2| unsafe {
                PageAllocator::reserve_for_shared_memory_mapping(p0 as *mut PageAllocator, p1, p2)
            },
            allocate_shared_pages: LsanPageAllocator::allocate_shared_pages,
            can_allocate_shared_pages: LsanPageAllocator::can_allocate_shared_pages,
        },
    },));

impl LsanPageAllocator {
    pub unsafe fn construct(this: *mut Self, page_allocator: *mut PageAllocator) {
        *(this as *mut PageAllocator) = PageAllocator::new();
        (*this).base.vptr = &raw const LSAN_PAGE_ALLOCATOR_VTABLE.0.0.slots as *const rt::Table;
        (*this).page_allocator = page_allocator;
        (*this).allocate_page_size = ((**((*this).page_allocator as *const *const PageAllocatorVtable))
            .allocate_page_size)((*this).page_allocator);
        (*this).commit_page_size = ((**((*this).page_allocator as *const *const PageAllocatorVtable)).commit_page_size)(
            (*this).page_allocator,
        );
    }

    pub unsafe fn allocate_pages(
        this: *mut Self,
        hint: *mut rt::c_void,
        size: usize,
        alignment: usize,
        access: PageAllocatorPermission,
    ) -> *mut rt::c_void {
        let result: *mut rt::c_void = ((**((*this).page_allocator as *const *const PageAllocatorVtable))
            .allocate_pages)(
            (*this).page_allocator, hint, size, alignment, access as u32
        );
        result
    }

    pub unsafe fn allocate_shared_pages(
        this: *mut Self,
        size: usize,
        original_address: *const rt::c_void,
    ) -> UniquePtrSharedMemory {
        let mut result: UniquePtrSharedMemory = ((**((*this).page_allocator as *const *const PageAllocatorVtable))
            .allocate_shared_pages)(
            (*this).page_allocator, size, original_address
        );
        let _result = rt::guard(&raw mut result);
        core::mem::forget(_result);
        result
    }

    pub unsafe fn can_allocate_shared_pages(this: *mut Self) -> bool {
        ((**((*this).page_allocator as *const *const PageAllocatorVtable)).can_allocate_shared_pages)(
            (*this).page_allocator,
        )
    }

    pub unsafe fn free_pages(this: *mut Self, address: *mut rt::c_void, size: usize) -> bool {
        check!(
            ((**((*this).page_allocator as *const *const PageAllocatorVtable)).free_pages)(
                (*this).page_allocator,
                address,
                size
            ),
            c"page_allocator_->FreePages(address, size)"
        );
        true
    }

    pub unsafe fn release_pages(this: *mut Self, address: *mut rt::c_void, size: usize, new_size: usize) -> bool {
        check!(
            ((**((*this).page_allocator as *const *const PageAllocatorVtable)).release_pages)(
                (*this).page_allocator,
                address,
                size,
                new_size
            ),
            c"page_allocator_->ReleasePages(address, size, new_size)"
        );
        true
    }
}
