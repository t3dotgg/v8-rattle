// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/sanitizer/lsan-page-allocator.cc, src/base/sanitizer/lsan-page-allocator.h
// What libv8.so has in another form than src/base/sanitizer/lsan_page_allocator.rs, or alone.

use super::*;
use crate::include::v8_platform::PageAllocatorVtable;

impl LsanPageAllocator {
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
    pub destroy: unsafe extern "C" fn(*mut LsanPageAllocator),
    pub delete: unsafe extern "C" fn(*mut LsanPageAllocator),
    pub allocate_page_size: unsafe extern "C" fn(*mut LsanPageAllocator) -> usize,
    pub commit_page_size: unsafe extern "C" fn(*mut LsanPageAllocator) -> usize,
    pub set_random_mmap_seed: unsafe extern "C" fn(*mut LsanPageAllocator, isize),
    pub get_random_mmap_addr: unsafe extern "C" fn(*mut LsanPageAllocator) -> *mut rt::c_void,
    pub allocate_pages:
        unsafe extern "C" fn(*mut LsanPageAllocator, *mut rt::c_void, usize, usize, u32) -> *mut rt::c_void,
    pub allocate_pages_2:
        unsafe extern "C" fn(*mut LsanPageAllocator, usize, usize, u32, PageAllocatorAllocationHint) -> *mut rt::c_void,
    pub resize_allocation_at: unsafe extern "C" fn(*mut LsanPageAllocator, *mut rt::c_void, usize, usize, u32) -> bool,
    pub free_pages: unsafe extern "C" fn(*mut LsanPageAllocator, *mut rt::c_void, usize) -> bool,
    pub release_pages: unsafe extern "C" fn(*mut LsanPageAllocator, *mut rt::c_void, usize, usize) -> bool,
    pub set_permissions: unsafe extern "C" fn(*mut LsanPageAllocator, *mut rt::c_void, usize, u32) -> bool,
    pub recommit_pages: unsafe extern "C" fn(*mut LsanPageAllocator, *mut rt::c_void, usize, u32) -> bool,
    pub discard_system_pages: unsafe extern "C" fn(*mut LsanPageAllocator, *mut rt::c_void, usize) -> bool,
    pub decommit_pages: unsafe extern "C" fn(*mut LsanPageAllocator, *mut rt::c_void, usize) -> bool,
    pub seal_pages: unsafe extern "C" fn(*mut LsanPageAllocator, *mut rt::c_void, usize) -> bool,
    pub reserve_for_shared_memory_mapping: unsafe extern "C" fn(*mut LsanPageAllocator, *mut rt::c_void, usize) -> bool,
    pub allocate_shared_pages: unsafe extern "C" fn(*mut LsanPageAllocator, usize, *const rt::c_void) -> usize,
    pub can_allocate_shared_pages: unsafe extern "C" fn(*mut LsanPageAllocator) -> bool,
}

unsafe extern "C" fn lsan_page_allocator_vtable_destroy(p0: *mut LsanPageAllocator) { LsanPageAllocator::destroy(p0) }

unsafe extern "C" fn lsan_page_allocator_vtable_delete(p0: *mut LsanPageAllocator) {
    LsanPageAllocator::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn lsan_page_allocator_vtable_allocate_page_size(p0: *mut LsanPageAllocator) -> usize {
    LsanPageAllocator::allocate_page_size(p0)
}

unsafe extern "C" fn lsan_page_allocator_vtable_commit_page_size(p0: *mut LsanPageAllocator) -> usize {
    LsanPageAllocator::commit_page_size(p0)
}

unsafe extern "C" fn lsan_page_allocator_vtable_set_random_mmap_seed(p0: *mut LsanPageAllocator, p1: isize) {
    LsanPageAllocator::set_random_mmap_seed(p0, p1)
}

unsafe extern "C" fn lsan_page_allocator_vtable_get_random_mmap_addr(p0: *mut LsanPageAllocator) -> *mut rt::c_void {
    LsanPageAllocator::get_random_mmap_addr(p0)
}

unsafe extern "C" fn lsan_page_allocator_vtable_allocate_pages(
    p0: *mut LsanPageAllocator,
    p1: *mut rt::c_void,
    p2: usize,
    p3: usize,
    p4: u32,
) -> *mut rt::c_void {
    LsanPageAllocator::allocate_pages(p0, p1, p2, p3, PageAllocatorPermission::from_raw(p4))
}

unsafe extern "C" fn lsan_page_allocator_vtable_allocate_pages_2(
    p0: *mut LsanPageAllocator,
    p1: usize,
    p2: usize,
    p3: u32,
    p4: PageAllocatorAllocationHint,
) -> *mut rt::c_void {
    PageAllocator::allocate_pages_usize(p0 as *mut PageAllocator, p1, p2, PageAllocatorPermission::from_raw(p3), p4)
}

unsafe extern "C" fn lsan_page_allocator_vtable_resize_allocation_at(
    p0: *mut LsanPageAllocator,
    p1: *mut rt::c_void,
    p2: usize,
    p3: usize,
    p4: u32,
) -> bool {
    PageAllocator::resize_allocation_at(p0 as *mut PageAllocator, p1, p2, p3, PageAllocatorPermission::from_raw(p4))
}

unsafe extern "C" fn lsan_page_allocator_vtable_free_pages(
    p0: *mut LsanPageAllocator,
    p1: *mut rt::c_void,
    p2: usize,
) -> bool {
    LsanPageAllocator::free_pages(p0, p1, p2)
}

unsafe extern "C" fn lsan_page_allocator_vtable_release_pages(
    p0: *mut LsanPageAllocator,
    p1: *mut rt::c_void,
    p2: usize,
    p3: usize,
) -> bool {
    LsanPageAllocator::release_pages(p0, p1, p2, p3)
}

unsafe extern "C" fn lsan_page_allocator_vtable_set_permissions(
    p0: *mut LsanPageAllocator,
    p1: *mut rt::c_void,
    p2: usize,
    p3: u32,
) -> bool {
    LsanPageAllocator::set_permissions(p0, p1, p2, PageAllocatorPermission::from_raw(p3))
}

unsafe extern "C" fn lsan_page_allocator_vtable_recommit_pages(
    p0: *mut LsanPageAllocator,
    p1: *mut rt::c_void,
    p2: usize,
    p3: u32,
) -> bool {
    LsanPageAllocator::recommit_pages(p0, p1, p2, PageAllocatorPermission::from_raw(p3))
}

unsafe extern "C" fn lsan_page_allocator_vtable_discard_system_pages(
    p0: *mut LsanPageAllocator,
    p1: *mut rt::c_void,
    p2: usize,
) -> bool {
    LsanPageAllocator::discard_system_pages(p0, p1, p2)
}

unsafe extern "C" fn lsan_page_allocator_vtable_decommit_pages(
    p0: *mut LsanPageAllocator,
    p1: *mut rt::c_void,
    p2: usize,
) -> bool {
    LsanPageAllocator::decommit_pages(p0, p1, p2)
}

unsafe extern "C" fn lsan_page_allocator_vtable_seal_pages(
    p0: *mut LsanPageAllocator,
    p1: *mut rt::c_void,
    p2: usize,
) -> bool {
    PageAllocator::seal_pages(p0 as *mut PageAllocator, p1, p2)
}

unsafe extern "C" fn lsan_page_allocator_vtable_reserve_for_shared_memory_mapping(
    p0: *mut LsanPageAllocator,
    p1: *mut rt::c_void,
    p2: usize,
) -> bool {
    PageAllocator::reserve_for_shared_memory_mapping(p0 as *mut PageAllocator, p1, p2)
}

unsafe extern "C" fn lsan_page_allocator_vtable_allocate_shared_pages(
    p0: *mut LsanPageAllocator,
    p1: usize,
    p2: *const rt::c_void,
) -> usize {
    rt::same_bytes(LsanPageAllocator::allocate_shared_pages(p0, p1, p2))
}

unsafe extern "C" fn lsan_page_allocator_vtable_can_allocate_shared_pages(p0: *mut LsanPageAllocator) -> bool {
    LsanPageAllocator::can_allocate_shared_pages(p0)
}

pub static LSAN_PAGE_ALLOCATOR_VTABLE: rt::Const<(rt::VTable<LsanPageAllocatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LsanPageAllocatorVtable {
            destroy: lsan_page_allocator_vtable_destroy,
            delete: lsan_page_allocator_vtable_delete,
            allocate_page_size: lsan_page_allocator_vtable_allocate_page_size,
            commit_page_size: lsan_page_allocator_vtable_commit_page_size,
            set_random_mmap_seed: lsan_page_allocator_vtable_set_random_mmap_seed,
            get_random_mmap_addr: lsan_page_allocator_vtable_get_random_mmap_addr,
            allocate_pages: lsan_page_allocator_vtable_allocate_pages,
            allocate_pages_2: lsan_page_allocator_vtable_allocate_pages_2,
            resize_allocation_at: lsan_page_allocator_vtable_resize_allocation_at,
            free_pages: lsan_page_allocator_vtable_free_pages,
            release_pages: lsan_page_allocator_vtable_release_pages,
            set_permissions: lsan_page_allocator_vtable_set_permissions,
            recommit_pages: lsan_page_allocator_vtable_recommit_pages,
            discard_system_pages: lsan_page_allocator_vtable_discard_system_pages,
            decommit_pages: lsan_page_allocator_vtable_decommit_pages,
            seal_pages: lsan_page_allocator_vtable_seal_pages,
            reserve_for_shared_memory_mapping: lsan_page_allocator_vtable_reserve_for_shared_memory_mapping,
            allocate_shared_pages: lsan_page_allocator_vtable_allocate_shared_pages,
            can_allocate_shared_pages: lsan_page_allocator_vtable_can_allocate_shared_pages,
        },
    },));

impl LsanPageAllocator {
    pub unsafe fn construct(this: *mut Self, page_allocator: *mut PageAllocator) {
        *(this as *mut PageAllocator) = PageAllocator::new();
        (*this).base.vptr = rt::table!(LSAN_PAGE_ALLOCATOR_VTABLE);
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
    ) -> unique_ptr<PageAllocatorSharedMemory, default_delete<PageAllocatorSharedMemory>> {
        let mut result: unique_ptr<PageAllocatorSharedMemory, default_delete<PageAllocatorSharedMemory>> =
            rt::same_bytes(((**((*this).page_allocator as *const *const PageAllocatorVtable)).allocate_shared_pages)(
                (*this).page_allocator,
                size,
                original_address,
            ));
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
