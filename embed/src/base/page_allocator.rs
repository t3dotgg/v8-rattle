// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/page-allocator.cc, src/base/page-allocator.h
// What libv8.so has in another form than src/base/page_allocator.rs, or alone.

use super::*;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageAllocatorVtable {
    pub destroy: unsafe extern "C" fn(*mut PageAllocator),
    pub delete: unsafe extern "C" fn(*mut PageAllocator),
    pub allocate_page_size: unsafe extern "C" fn(*mut PageAllocator) -> usize,
    pub commit_page_size: unsafe extern "C" fn(*mut PageAllocator) -> usize,
    pub set_random_mmap_seed: unsafe extern "C" fn(*mut PageAllocator, isize),
    pub get_random_mmap_addr: unsafe extern "C" fn(*mut PageAllocator) -> *mut rt::c_void,
    pub allocate_pages: unsafe extern "C" fn(*mut PageAllocator, *mut rt::c_void, usize, usize, u32) -> *mut rt::c_void,
    pub allocate_pages_2:
        unsafe extern "C" fn(*mut PageAllocator, usize, usize, u32, PageAllocatorAllocationHint) -> *mut rt::c_void,
    pub resize_allocation_at: unsafe extern "C" fn(*mut PageAllocator, *mut rt::c_void, usize, usize, u32) -> bool,
    pub free_pages: unsafe extern "C" fn(*mut PageAllocator, *mut rt::c_void, usize) -> bool,
    pub release_pages: unsafe extern "C" fn(*mut PageAllocator, *mut rt::c_void, usize, usize) -> bool,
    pub set_permissions: unsafe extern "C" fn(*mut PageAllocator, *mut rt::c_void, usize, u32) -> bool,
    pub recommit_pages: unsafe extern "C" fn(*mut PageAllocator, *mut rt::c_void, usize, u32) -> bool,
    pub discard_system_pages: unsafe extern "C" fn(*mut PageAllocator, *mut rt::c_void, usize) -> bool,
    pub decommit_pages: unsafe extern "C" fn(*mut PageAllocator, *mut rt::c_void, usize) -> bool,
    pub seal_pages: unsafe extern "C" fn(*mut PageAllocator, *mut rt::c_void, usize) -> bool,
    pub reserve_for_shared_memory_mapping: unsafe extern "C" fn(*mut PageAllocator, *mut rt::c_void, usize) -> bool,
    pub allocate_shared_pages: unsafe extern "C" fn(*mut PageAllocator, usize, *const rt::c_void) -> usize,
    pub can_allocate_shared_pages: unsafe extern "C" fn(*mut PageAllocator) -> bool,
}

unsafe extern "C" fn page_allocator_vtable_destroy(p0: *mut PageAllocator) { PageAllocator::destroy(p0) }

unsafe extern "C" fn page_allocator_vtable_delete(p0: *mut PageAllocator) {
    PageAllocator::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn page_allocator_vtable_allocate_page_size(p0: *mut PageAllocator) -> usize {
    PageAllocator::allocate_page_size(p0)
}

unsafe extern "C" fn page_allocator_vtable_commit_page_size(p0: *mut PageAllocator) -> usize {
    PageAllocator::commit_page_size(p0)
}

unsafe extern "C" fn page_allocator_vtable_set_random_mmap_seed(p0: *mut PageAllocator, p1: isize) {
    PageAllocator::set_random_mmap_seed(p0, p1)
}

unsafe extern "C" fn page_allocator_vtable_get_random_mmap_addr(p0: *mut PageAllocator) -> *mut rt::c_void {
    PageAllocator::get_random_mmap_addr(p0)
}

unsafe extern "C" fn page_allocator_vtable_allocate_pages(
    p0: *mut PageAllocator,
    p1: *mut rt::c_void,
    p2: usize,
    p3: usize,
    p4: u32,
) -> *mut rt::c_void {
    PageAllocator::allocate_pages(p0, p1, p2, p3, PageAllocatorPermission::from_raw(p4))
}

unsafe extern "C" fn page_allocator_vtable_allocate_pages_2(
    p0: *mut PageAllocator,
    p1: usize,
    p2: usize,
    p3: u32,
    p4: PageAllocatorAllocationHint,
) -> *mut rt::c_void {
    v8_platform::PageAllocator::allocate_pages_usize(
        p0 as *mut v8_platform::PageAllocator,
        p1,
        p2,
        PageAllocatorPermission::from_raw(p3),
        p4,
    )
}

unsafe extern "C" fn page_allocator_vtable_resize_allocation_at(
    p0: *mut PageAllocator,
    p1: *mut rt::c_void,
    p2: usize,
    p3: usize,
    p4: u32,
) -> bool {
    v8_platform::PageAllocator::resize_allocation_at(
        p0 as *mut v8_platform::PageAllocator,
        p1,
        p2,
        p3,
        PageAllocatorPermission::from_raw(p4),
    )
}

unsafe extern "C" fn page_allocator_vtable_free_pages(p0: *mut PageAllocator, p1: *mut rt::c_void, p2: usize) -> bool {
    PageAllocator::free_pages(p0, p1, p2)
}

unsafe extern "C" fn page_allocator_vtable_release_pages(
    p0: *mut PageAllocator,
    p1: *mut rt::c_void,
    p2: usize,
    p3: usize,
) -> bool {
    PageAllocator::release_pages(p0, p1, p2, p3)
}

unsafe extern "C" fn page_allocator_vtable_set_permissions(
    p0: *mut PageAllocator,
    p1: *mut rt::c_void,
    p2: usize,
    p3: u32,
) -> bool {
    PageAllocator::set_permissions(p0, p1, p2, PageAllocatorPermission::from_raw(p3))
}

unsafe extern "C" fn page_allocator_vtable_recommit_pages(
    p0: *mut PageAllocator,
    p1: *mut rt::c_void,
    p2: usize,
    p3: u32,
) -> bool {
    PageAllocator::recommit_pages(p0, p1, p2, PageAllocatorPermission::from_raw(p3))
}

unsafe extern "C" fn page_allocator_vtable_discard_system_pages(
    p0: *mut PageAllocator,
    p1: *mut rt::c_void,
    p2: usize,
) -> bool {
    PageAllocator::discard_system_pages(p0, p1, p2)
}

unsafe extern "C" fn page_allocator_vtable_decommit_pages(
    p0: *mut PageAllocator,
    p1: *mut rt::c_void,
    p2: usize,
) -> bool {
    PageAllocator::decommit_pages(p0, p1, p2)
}

unsafe extern "C" fn page_allocator_vtable_seal_pages(p0: *mut PageAllocator, p1: *mut rt::c_void, p2: usize) -> bool {
    PageAllocator::seal_pages(p0, p1, p2)
}

unsafe extern "C" fn page_allocator_vtable_reserve_for_shared_memory_mapping(
    p0: *mut PageAllocator,
    p1: *mut rt::c_void,
    p2: usize,
) -> bool {
    v8_platform::PageAllocator::reserve_for_shared_memory_mapping(p0 as *mut v8_platform::PageAllocator, p1, p2)
}

unsafe extern "C" fn page_allocator_vtable_allocate_shared_pages(
    p0: *mut PageAllocator,
    p1: usize,
    p2: *const rt::c_void,
) -> usize {
    rt::same_bytes(PageAllocator::allocate_shared_pages(p0, p1, p2))
}

unsafe extern "C" fn page_allocator_vtable_can_allocate_shared_pages(p0: *mut PageAllocator) -> bool {
    PageAllocator::can_allocate_shared_pages(p0)
}

pub static PAGE_ALLOCATOR_VTABLE: rt::Const<(rt::VTable<PageAllocatorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PageAllocatorVtable {
        destroy: page_allocator_vtable_destroy,
        delete: page_allocator_vtable_delete,
        allocate_page_size: page_allocator_vtable_allocate_page_size,
        commit_page_size: page_allocator_vtable_commit_page_size,
        set_random_mmap_seed: page_allocator_vtable_set_random_mmap_seed,
        get_random_mmap_addr: page_allocator_vtable_get_random_mmap_addr,
        allocate_pages: page_allocator_vtable_allocate_pages,
        allocate_pages_2: page_allocator_vtable_allocate_pages_2,
        resize_allocation_at: page_allocator_vtable_resize_allocation_at,
        free_pages: page_allocator_vtable_free_pages,
        release_pages: page_allocator_vtable_release_pages,
        set_permissions: page_allocator_vtable_set_permissions,
        recommit_pages: page_allocator_vtable_recommit_pages,
        discard_system_pages: page_allocator_vtable_discard_system_pages,
        decommit_pages: page_allocator_vtable_decommit_pages,
        seal_pages: page_allocator_vtable_seal_pages,
        reserve_for_shared_memory_mapping: page_allocator_vtable_reserve_for_shared_memory_mapping,
        allocate_shared_pages: page_allocator_vtable_allocate_shared_pages,
        can_allocate_shared_pages: page_allocator_vtable_can_allocate_shared_pages,
    },
},));

impl SharedMemoryMapping {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(SHARED_MEMORY_MAPPING_VTABLE);
        ((**((*this).page_allocator as *const *const PageAllocatorVtable)).free_pages)(
            (*this).page_allocator,
            (*this).ptr,
            (*this).size,
        );
        PageAllocatorSharedMemoryMapping::destroy(this as *mut PageAllocatorSharedMemoryMapping);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedMemoryMappingVtable {
    pub destroy: unsafe extern "C" fn(*mut SharedMemoryMapping),
    pub delete: unsafe extern "C" fn(*mut SharedMemoryMapping),
    pub get_memory: unsafe extern "C" fn(*const SharedMemoryMapping) -> *mut rt::c_void,
}

unsafe extern "C" fn shared_memory_mapping_vtable_destroy(p0: *mut SharedMemoryMapping) {
    SharedMemoryMapping::destroy(p0)
}

unsafe extern "C" fn shared_memory_mapping_vtable_delete(p0: *mut SharedMemoryMapping) {
    SharedMemoryMapping::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn shared_memory_mapping_vtable_get_memory(p0: *const SharedMemoryMapping) -> *mut rt::c_void {
    SharedMemoryMapping::get_memory(p0)
}

pub static SHARED_MEMORY_MAPPING_VTABLE: rt::Const<(rt::VTable<SharedMemoryMappingVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedMemoryMappingVtable {
            destroy: shared_memory_mapping_vtable_destroy,
            delete: shared_memory_mapping_vtable_delete,
            get_memory: shared_memory_mapping_vtable_get_memory,
        },
    },));

impl SharedMemory {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(SHARED_MEMORY_VTABLE);
        ((**((*this).allocator as *const *const PageAllocatorVtable)).free_pages)(
            (*this).allocator,
            (*this).ptr,
            (*this).size,
        );
        PageAllocatorSharedMemory::destroy(this as *mut PageAllocatorSharedMemory);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedMemoryVtable {
    pub destroy: unsafe extern "C" fn(*mut SharedMemory),
    pub delete: unsafe extern "C" fn(*mut SharedMemory),
    pub remap_to: unsafe extern "C" fn(*const SharedMemory, *mut rt::c_void) -> usize,
    pub get_memory: unsafe extern "C" fn(*const SharedMemory) -> *mut rt::c_void,
    pub get_size: unsafe extern "C" fn(*const SharedMemory) -> usize,
}

unsafe extern "C" fn shared_memory_vtable_destroy(p0: *mut SharedMemory) { SharedMemory::destroy(p0) }

unsafe extern "C" fn shared_memory_vtable_delete(p0: *mut SharedMemory) {
    SharedMemory::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn shared_memory_vtable_remap_to(p0: *const SharedMemory, p1: *mut rt::c_void) -> usize {
    rt::same_bytes(SharedMemory::remap_to(p0, p1))
}

unsafe extern "C" fn shared_memory_vtable_get_memory(p0: *const SharedMemory) -> *mut rt::c_void {
    SharedMemory::get_memory(p0)
}

unsafe extern "C" fn shared_memory_vtable_get_size(p0: *const SharedMemory) -> usize { SharedMemory::get_size(p0) }

pub static SHARED_MEMORY_VTABLE: rt::Const<(rt::VTable<SharedMemoryVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedMemoryVtable {
        destroy: shared_memory_vtable_destroy,
        delete: shared_memory_vtable_delete,
        remap_to: shared_memory_vtable_remap_to,
        get_memory: shared_memory_vtable_get_memory,
        get_size: shared_memory_vtable_get_size,
    },
},));
