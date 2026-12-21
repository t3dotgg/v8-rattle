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
    pub unsafe fn set_random_mmap_seed(&self, seed: isize) {
        ((*self.page_allocator.cast::<Ptr<PageAllocatorVtable>>()).set_random_mmap_seed)(
            self.page_allocator.raw(),
            seed,
        );
    }

    #[inline]
    pub unsafe fn get_random_mmap_addr(&self) -> Ptr<rt::c_void> {
        Ptr::new(((*self.page_allocator.cast::<Ptr<PageAllocatorVtable>>()).get_random_mmap_addr)(
            self.page_allocator.raw(),
        ))
    }

    #[inline]
    pub unsafe fn set_permissions(
        &self,
        address: Ptr<rt::c_void>,
        size: usize,
        access: PageAllocatorPermission,
    ) -> bool {
        ((*self.page_allocator.cast::<Ptr<PageAllocatorVtable>>()).set_permissions)(
            self.page_allocator.raw(),
            address.raw(),
            size,
            access as u32,
        )
    }

    #[inline]
    pub unsafe fn recommit_pages(
        &self,
        address: Ptr<rt::c_void>,
        size: usize,
        access: PageAllocatorPermission,
    ) -> bool {
        ((*self.page_allocator.cast::<Ptr<PageAllocatorVtable>>()).recommit_pages)(
            self.page_allocator.raw(),
            address.raw(),
            size,
            access as u32,
        )
    }

    #[inline]
    pub unsafe fn discard_system_pages(&self, address: Ptr<rt::c_void>, size: usize) -> bool {
        ((*self.page_allocator.cast::<Ptr<PageAllocatorVtable>>()).discard_system_pages)(
            self.page_allocator.raw(),
            address.raw(),
            size,
        )
    }

    #[inline]
    pub unsafe fn decommit_pages(&self, address: Ptr<rt::c_void>, size: usize) -> bool {
        ((*self.page_allocator.cast::<Ptr<PageAllocatorVtable>>()).decommit_pages)(
            self.page_allocator.raw(),
            address.raw(),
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
        unsafe extern "C" fn(*mut LsanPageAllocator, usize, usize, u32, rt::Words<u64, u64>) -> *mut rt::c_void,
    pub resize_allocation_at: unsafe extern "C" fn(*mut LsanPageAllocator, *mut rt::c_void, usize, usize, u32) -> bool,
    pub free_pages: unsafe extern "C" fn(*mut LsanPageAllocator, *mut rt::c_void, usize) -> bool,
    pub release_pages: unsafe extern "C" fn(*mut LsanPageAllocator, *mut rt::c_void, usize, usize) -> bool,
    pub set_permissions: unsafe extern "C" fn(*mut LsanPageAllocator, *mut rt::c_void, usize, u32) -> bool,
    pub recommit_pages: unsafe extern "C" fn(*mut LsanPageAllocator, *mut rt::c_void, usize, u32) -> bool,
    pub discard_system_pages: unsafe extern "C" fn(*mut LsanPageAllocator, *mut rt::c_void, usize) -> bool,
    pub decommit_pages: unsafe extern "C" fn(*mut LsanPageAllocator, *mut rt::c_void, usize) -> bool,
    pub seal_pages: unsafe extern "C" fn(*mut LsanPageAllocator, *mut rt::c_void, usize) -> bool,
    pub reserve_for_shared_memory_mapping: unsafe extern "C" fn(*mut LsanPageAllocator, *mut rt::c_void, usize) -> bool,
    pub allocate_shared_pages: unsafe extern "C" fn(*mut LsanPageAllocator, usize, *const rt::c_void) -> u64,
    pub can_allocate_shared_pages: unsafe extern "C" fn(*mut LsanPageAllocator) -> bool,
}

unsafe extern "C" fn lsan_page_allocator_vtable_destroy(p0: *mut LsanPageAllocator) { (*p0).destroy() }

unsafe extern "C" fn lsan_page_allocator_vtable_delete(p0: *mut LsanPageAllocator) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn lsan_page_allocator_vtable_allocate_page_size(p0: *mut LsanPageAllocator) -> usize {
    (*p0).allocate_page_size()
}

unsafe extern "C" fn lsan_page_allocator_vtable_commit_page_size(p0: *mut LsanPageAllocator) -> usize {
    (*p0).commit_page_size()
}

unsafe extern "C" fn lsan_page_allocator_vtable_set_random_mmap_seed(p0: *mut LsanPageAllocator, p1: isize) {
    (*p0).set_random_mmap_seed(p1)
}

unsafe extern "C" fn lsan_page_allocator_vtable_get_random_mmap_addr(p0: *mut LsanPageAllocator) -> *mut rt::c_void {
    (*p0).get_random_mmap_addr().raw()
}

unsafe extern "C" fn lsan_page_allocator_vtable_allocate_pages(
    p0: *mut LsanPageAllocator,
    p1: *mut rt::c_void,
    p2: usize,
    p3: usize,
    p4: u32,
) -> *mut rt::c_void {
    (*p0).allocate_pages(Ptr::new(p1), p2, p3, PageAllocatorPermission::from_raw(p4)).raw()
}

unsafe extern "C" fn lsan_page_allocator_vtable_allocate_pages_2(
    p0: *mut LsanPageAllocator,
    p1: usize,
    p2: usize,
    p3: u32,
    p4: rt::Words<u64, u64>,
) -> *mut rt::c_void {
    Ptr::new(p0 as *mut PageAllocator)
        .allocate_pages_usize(p1, p2, PageAllocatorPermission::from_raw(p3), rt::same_bytes(p4))
        .raw()
}

unsafe extern "C" fn lsan_page_allocator_vtable_resize_allocation_at(
    p0: *mut LsanPageAllocator,
    p1: *mut rt::c_void,
    p2: usize,
    p3: usize,
    p4: u32,
) -> bool {
    Ptr::new(p0 as *mut PageAllocator).resize_allocation_at(Ptr::new(p1), p2, p3, PageAllocatorPermission::from_raw(p4))
}

unsafe extern "C" fn lsan_page_allocator_vtable_free_pages(
    p0: *mut LsanPageAllocator,
    p1: *mut rt::c_void,
    p2: usize,
) -> bool {
    (*p0).free_pages(Ptr::new(p1), p2)
}

unsafe extern "C" fn lsan_page_allocator_vtable_release_pages(
    p0: *mut LsanPageAllocator,
    p1: *mut rt::c_void,
    p2: usize,
    p3: usize,
) -> bool {
    (*p0).release_pages(Ptr::new(p1), p2, p3)
}

unsafe extern "C" fn lsan_page_allocator_vtable_set_permissions(
    p0: *mut LsanPageAllocator,
    p1: *mut rt::c_void,
    p2: usize,
    p3: u32,
) -> bool {
    (*p0).set_permissions(Ptr::new(p1), p2, PageAllocatorPermission::from_raw(p3))
}

unsafe extern "C" fn lsan_page_allocator_vtable_recommit_pages(
    p0: *mut LsanPageAllocator,
    p1: *mut rt::c_void,
    p2: usize,
    p3: u32,
) -> bool {
    (*p0).recommit_pages(Ptr::new(p1), p2, PageAllocatorPermission::from_raw(p3))
}

unsafe extern "C" fn lsan_page_allocator_vtable_discard_system_pages(
    p0: *mut LsanPageAllocator,
    p1: *mut rt::c_void,
    p2: usize,
) -> bool {
    (*p0).discard_system_pages(Ptr::new(p1), p2)
}

unsafe extern "C" fn lsan_page_allocator_vtable_decommit_pages(
    p0: *mut LsanPageAllocator,
    p1: *mut rt::c_void,
    p2: usize,
) -> bool {
    (*p0).decommit_pages(Ptr::new(p1), p2)
}

unsafe extern "C" fn lsan_page_allocator_vtable_seal_pages(
    p0: *mut LsanPageAllocator,
    p1: *mut rt::c_void,
    p2: usize,
) -> bool {
    Ptr::new(p0 as *mut PageAllocator).seal_pages(Ptr::new(p1), p2)
}

unsafe extern "C" fn lsan_page_allocator_vtable_reserve_for_shared_memory_mapping(
    p0: *mut LsanPageAllocator,
    p1: *mut rt::c_void,
    p2: usize,
) -> bool {
    Ptr::new(p0 as *mut PageAllocator).reserve_for_shared_memory_mapping(Ptr::new(p1), p2)
}

unsafe extern "C" fn lsan_page_allocator_vtable_allocate_shared_pages(
    p0: *mut LsanPageAllocator,
    p1: usize,
    p2: *const rt::c_void,
) -> u64 {
    rt::same_bytes((*p0).allocate_shared_pages(p1, Ptr::new(p2)))
}

unsafe extern "C" fn lsan_page_allocator_vtable_can_allocate_shared_pages(p0: *mut LsanPageAllocator) -> bool {
    (*p0).can_allocate_shared_pages()
}

pub static LSAN_PAGE_ALLOCATOR_VTABLE: rt::Const<(rt::VTable<LsanPageAllocatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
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
    pub unsafe fn construct(&self, page_allocator: Ptr<PageAllocator>) {
        *self.p().cast::<PageAllocator>().m() = PageAllocator::new();
        self.m().vptr = Ptr::new(rt::table!(LSAN_PAGE_ALLOCATOR_VTABLE));
        self.m().page_allocator = page_allocator;
        self.m().allocate_page_size =
            ((*self.page_allocator.cast::<Ptr<PageAllocatorVtable>>()).allocate_page_size)(self.page_allocator.raw());
        self.m().commit_page_size =
            ((*self.page_allocator.cast::<Ptr<PageAllocatorVtable>>()).commit_page_size)(self.page_allocator.raw());
    }

    pub unsafe fn allocate_pages(
        &self,
        hint: Ptr<rt::c_void>,
        size: usize,
        alignment: usize,
        access: PageAllocatorPermission,
    ) -> Ptr<rt::c_void> {
        let result = Ptr::new(((*self.page_allocator.cast::<Ptr<PageAllocatorVtable>>()).allocate_pages)(
            self.page_allocator.raw(),
            hint.raw(),
            size,
            alignment,
            access as u32,
        ));
        result
    }

    pub unsafe fn allocate_shared_pages(
        &self,
        size: usize,
        original_address: Ptr<rt::c_void>,
    ) -> unique_ptr<PageAllocatorSharedMemory, default_delete<PageAllocatorSharedMemory>> {
        let mut result: unique_ptr<PageAllocatorSharedMemory, default_delete<PageAllocatorSharedMemory>> =
            rt::same_bytes(((*self.page_allocator.cast::<Ptr<PageAllocatorVtable>>()).allocate_shared_pages)(
                self.page_allocator.raw(),
                size,
                original_address.raw(),
            ));
        let _result = rt::guard(result.p());
        core::mem::forget(_result);
        result
    }

    pub unsafe fn can_allocate_shared_pages(&self) -> bool {
        ((*self.page_allocator.cast::<Ptr<PageAllocatorVtable>>()).can_allocate_shared_pages)(self.page_allocator.raw())
    }

    pub unsafe fn free_pages(&self, address: Ptr<rt::c_void>, size: usize) -> bool {
        check!(
            ((*self.page_allocator.cast::<Ptr<PageAllocatorVtable>>()).free_pages)(
                self.page_allocator.raw(),
                address.raw(),
                size
            ),
            c"page_allocator_->FreePages(address, size)"
        );
        true
    }

    pub unsafe fn release_pages(&self, address: Ptr<rt::c_void>, size: usize, new_size: usize) -> bool {
        check!(
            ((*self.page_allocator.cast::<Ptr<PageAllocatorVtable>>()).release_pages)(
                self.page_allocator.raw(),
                address.raw(),
                size,
                new_size
            ),
            c"page_allocator_->ReleasePages(address, size, new_size)"
        );
        true
    }
}
