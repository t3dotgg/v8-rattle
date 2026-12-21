// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/sanitizer/lsan-page-allocator.cc, src/base/sanitizer/lsan-page-allocator.h

use crate::include::v8_platform::{PageAllocator, PageAllocatorPermission, PageAllocatorSharedMemory};
use crate::lib::memory::{default_delete, unique_ptr};
use crate::src::base::logging::check;
use rt::{Place as _, Ptr, Text as _};
use std::ptr;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_platform::PageAllocatorAllocationHint;

/// This is a v8::PageAllocator implementation that decorates provided page
/// allocator object with leak sanitizer notifications when LEAK_SANITIZER
/// is defined.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LsanPageAllocator {
    pub base: PageAllocator,
    pub page_allocator: Ptr<PageAllocator>,
    pub allocate_page_size: usize,
    pub commit_page_size: usize,
}

rt::derives!(LsanPageAllocator, base: PageAllocator);

impl LsanPageAllocator {
    #[inline]
    pub unsafe fn destroy(&self) { PageAllocator::destroy(self); }

    #[inline]
    pub unsafe fn allocate_page_size(&self) -> usize { self.allocate_page_size }

    #[inline]
    pub unsafe fn commit_page_size(&self) -> usize { self.commit_page_size }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn set_random_mmap_seed(&self, seed: isize) { self.page_allocator.set_random_mmap_seed(seed); }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn get_random_mmap_addr(&self) -> Ptr<rt::c_void> { self.page_allocator.get_random_mmap_addr() }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn set_permissions(
        &self,
        address: Ptr<rt::c_void>,
        size: usize,
        access: PageAllocatorPermission,
    ) -> bool {
        self.page_allocator.set_permissions(address, size, access)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn recommit_pages(
        &self,
        address: Ptr<rt::c_void>,
        size: usize,
        access: PageAllocatorPermission,
    ) -> bool {
        self.page_allocator.dyn_recommit_pages(address, size, access)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn discard_system_pages(&self, address: Ptr<rt::c_void>, size: usize) -> bool {
        self.page_allocator.dyn_discard_system_pages(address, size)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn decommit_pages(&self, address: Ptr<rt::c_void>, size: usize) -> bool {
        self.page_allocator.decommit_pages(address, size)
    }
}

#[cfg(not(feature = "libv8.so"))]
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
    pub allocate_shared_pages:
        unsafe fn(
            *mut LsanPageAllocator,
            usize,
            *const rt::c_void,
        ) -> unique_ptr<PageAllocatorSharedMemory, default_delete<PageAllocatorSharedMemory>>,
    pub can_allocate_shared_pages: unsafe fn(*mut LsanPageAllocator) -> bool,
}

#[cfg(not(feature = "libv8.so"))]
pub static LSAN_PAGE_ALLOCATOR_VTABLE: rt::Const<(rt::VTable<LsanPageAllocatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: LsanPageAllocatorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            allocate_page_size: |p0| unsafe { (*p0).allocate_page_size() },
            commit_page_size: |p0| unsafe { (*p0).commit_page_size() },
            set_random_mmap_seed: |p0, p1| unsafe { (*p0).set_random_mmap_seed(p1) },
            get_random_mmap_addr: |p0| unsafe { (*p0).get_random_mmap_addr().raw() },
            allocate_pages: |p0, p1, p2, p3, p4| unsafe {
                (*p0).allocate_pages(Ptr::new(p1), p2, p3, PageAllocatorPermission::from_raw(p4)).raw()
            },
            allocate_pages_2: |p0, p1, p2, p3, p4| unsafe {
                Ptr::new(p0 as *mut PageAllocator)
                    .allocate_pages_usize(p1, p2, PageAllocatorPermission::from_raw(p3), p4)
                    .raw()
            },
            resize_allocation_at: |p0, p1, p2, p3, p4| unsafe {
                Ptr::new(p0 as *mut PageAllocator).resize_allocation_at(
                    Ptr::new(p1),
                    p2,
                    p3,
                    PageAllocatorPermission::from_raw(p4),
                )
            },
            free_pages: |p0, p1, p2| unsafe { (*p0).free_pages(Ptr::new(p1), p2) },
            release_pages: |p0, p1, p2, p3| unsafe { (*p0).release_pages(Ptr::new(p1), p2, p3) },
            set_permissions: |p0, p1, p2, p3| unsafe {
                (*p0).set_permissions(Ptr::new(p1), p2, PageAllocatorPermission::from_raw(p3))
            },
            recommit_pages: |p0, p1, p2, p3| unsafe {
                (*p0).recommit_pages(Ptr::new(p1), p2, PageAllocatorPermission::from_raw(p3))
            },
            discard_system_pages: |p0, p1, p2| unsafe { (*p0).discard_system_pages(Ptr::new(p1), p2) },
            decommit_pages: |p0, p1, p2| unsafe { (*p0).decommit_pages(Ptr::new(p1), p2) },
            seal_pages: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut PageAllocator).seal_pages(Ptr::new(p1), p2) },
            reserve_for_shared_memory_mapping: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut PageAllocator).reserve_for_shared_memory_mapping(Ptr::new(p1), p2)
            },
            allocate_shared_pages: |p0, p1, p2| unsafe { (*p0).allocate_shared_pages(p1, Ptr::new(p2)) },
            can_allocate_shared_pages: |p0| unsafe { (*p0).can_allocate_shared_pages() },
        },
    },));

#[cfg(not(feature = "libv8.so"))]
impl LsanPageAllocator {
    pub unsafe fn construct(&self, page_allocator: Ptr<PageAllocator>) {
        *self.p().cast::<PageAllocator>().m() = PageAllocator::new();
        self.m().vptr = Ptr::new(rt::table!(LSAN_PAGE_ALLOCATOR_VTABLE));
        self.m().page_allocator = page_allocator;
        self.m().allocate_page_size = self.page_allocator.allocate_page_size();
        self.m().commit_page_size = self.page_allocator.commit_page_size();
        rt::dcheck!(!page_allocator.is_null());
    }

    pub unsafe fn allocate_pages(
        &self,
        hint: Ptr<rt::c_void>,
        size: usize,
        alignment: usize,
        access: PageAllocatorPermission,
    ) -> Ptr<rt::c_void> {
        let result = self.page_allocator.allocate_pages(hint, size, alignment, access);
        result
    }

    pub unsafe fn allocate_shared_pages(
        &self,
        size: usize,
        original_address: Ptr<rt::c_void>,
    ) -> unique_ptr<PageAllocatorSharedMemory, default_delete<PageAllocatorSharedMemory>> {
        let mut result = self.page_allocator.dyn_allocate_shared_pages(size, original_address);
        let _result = rt::guard(result.p());
        core::mem::forget(_result);
        result
    }

    pub unsafe fn can_allocate_shared_pages(&self) -> bool { self.page_allocator.dyn_can_allocate_shared_pages() }

    pub unsafe fn free_pages(&self, address: Ptr<rt::c_void>, size: usize) -> bool {
        check!(self.page_allocator.free_pages(address, size), c"page_allocator_->FreePages(address, size)");
        true
    }

    pub unsafe fn release_pages(&self, address: Ptr<rt::c_void>, size: usize, new_size: usize) -> bool {
        check!(
            self.page_allocator.release_pages(address, size, new_size),
            c"page_allocator_->ReleasePages(address, size, new_size)"
        );
        true
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/base/sanitizer/lsan_page_allocator.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
