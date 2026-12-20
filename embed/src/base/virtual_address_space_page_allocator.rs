// Copyright 2018 the V8 project authors. All rights reserved.
// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/virtual-address-space-page-allocator.cc, src/base/virtual-address-space-page-allocator.h
// What libv8.so has in another form than src/base/virtual_address_space_page_allocator.rs, or alone.

use super::*;
use crate::include::v8_platform::VirtualAddressSpaceVtable;

impl VirtualAddressSpacePageAllocator {
    #[inline]
    pub unsafe fn set_random_mmap_seed(this: *mut Self, seed: isize) {
        ((**((*this).vas as *const *const VirtualAddressSpaceVtable)).set_random_seed)((*this).vas, seed);
    }

    #[inline]
    pub unsafe fn get_random_mmap_addr(this: *mut Self) -> *mut rt::c_void {
        ((**((*this).vas as *const *const VirtualAddressSpaceVtable)).random_page_address)((*this).vas)
            as *mut rt::c_void
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VirtualAddressSpacePageAllocatorVtable {
    pub destroy: unsafe extern "C" fn(*mut VirtualAddressSpacePageAllocator),
    pub delete: unsafe extern "C" fn(*mut VirtualAddressSpacePageAllocator),
    pub allocate_page_size: unsafe extern "C" fn(*mut VirtualAddressSpacePageAllocator) -> usize,
    pub commit_page_size: unsafe extern "C" fn(*mut VirtualAddressSpacePageAllocator) -> usize,
    pub set_random_mmap_seed: unsafe extern "C" fn(*mut VirtualAddressSpacePageAllocator, isize),
    pub get_random_mmap_addr: unsafe extern "C" fn(*mut VirtualAddressSpacePageAllocator) -> *mut rt::c_void,
    pub allocate_pages: unsafe extern "C" fn(
        *mut VirtualAddressSpacePageAllocator,
        *mut rt::c_void,
        usize,
        usize,
        u32,
    ) -> *mut rt::c_void,
    pub allocate_pages_2: unsafe extern "C" fn(
        *mut VirtualAddressSpacePageAllocator,
        usize,
        usize,
        u32,
        PageAllocatorAllocationHint,
    ) -> *mut rt::c_void,
    pub resize_allocation_at:
        unsafe extern "C" fn(*mut VirtualAddressSpacePageAllocator, *mut rt::c_void, usize, usize, u32) -> bool,
    pub free_pages: unsafe extern "C" fn(*mut VirtualAddressSpacePageAllocator, *mut rt::c_void, usize) -> bool,
    pub release_pages:
        unsafe extern "C" fn(*mut VirtualAddressSpacePageAllocator, *mut rt::c_void, usize, usize) -> bool,
    pub set_permissions:
        unsafe extern "C" fn(*mut VirtualAddressSpacePageAllocator, *mut rt::c_void, usize, u32) -> bool,
    pub recommit_pages:
        unsafe extern "C" fn(*mut VirtualAddressSpacePageAllocator, *mut rt::c_void, usize, u32) -> bool,
    pub discard_system_pages:
        unsafe extern "C" fn(*mut VirtualAddressSpacePageAllocator, *mut rt::c_void, usize) -> bool,
    pub decommit_pages: unsafe extern "C" fn(*mut VirtualAddressSpacePageAllocator, *mut rt::c_void, usize) -> bool,
    pub seal_pages: unsafe extern "C" fn(*mut VirtualAddressSpacePageAllocator, *mut rt::c_void, usize) -> bool,
    pub reserve_for_shared_memory_mapping:
        unsafe extern "C" fn(*mut VirtualAddressSpacePageAllocator, *mut rt::c_void, usize) -> bool,
    pub allocate_shared_pages:
        unsafe extern "C" fn(*mut VirtualAddressSpacePageAllocator, usize, *const rt::c_void) -> usize,
    pub can_allocate_shared_pages: unsafe extern "C" fn(*mut VirtualAddressSpacePageAllocator) -> bool,
}

unsafe extern "C" fn virtual_address_space_page_allocator_vtable_destroy(p0: *mut VirtualAddressSpacePageAllocator) {
    VirtualAddressSpacePageAllocator::destroy(p0)
}

unsafe extern "C" fn virtual_address_space_page_allocator_vtable_delete(p0: *mut VirtualAddressSpacePageAllocator) {
    VirtualAddressSpacePageAllocator::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn virtual_address_space_page_allocator_vtable_allocate_page_size(
    p0: *mut VirtualAddressSpacePageAllocator,
) -> usize {
    VirtualAddressSpacePageAllocator::allocate_page_size(p0)
}

unsafe extern "C" fn virtual_address_space_page_allocator_vtable_commit_page_size(
    p0: *mut VirtualAddressSpacePageAllocator,
) -> usize {
    VirtualAddressSpacePageAllocator::commit_page_size(p0)
}

unsafe extern "C" fn virtual_address_space_page_allocator_vtable_set_random_mmap_seed(
    p0: *mut VirtualAddressSpacePageAllocator,
    p1: isize,
) {
    VirtualAddressSpacePageAllocator::set_random_mmap_seed(p0, p1)
}

unsafe extern "C" fn virtual_address_space_page_allocator_vtable_get_random_mmap_addr(
    p0: *mut VirtualAddressSpacePageAllocator,
) -> *mut rt::c_void {
    VirtualAddressSpacePageAllocator::get_random_mmap_addr(p0)
}

unsafe extern "C" fn virtual_address_space_page_allocator_vtable_allocate_pages(
    p0: *mut VirtualAddressSpacePageAllocator,
    p1: *mut rt::c_void,
    p2: usize,
    p3: usize,
    p4: u32,
) -> *mut rt::c_void {
    VirtualAddressSpacePageAllocator::allocate_pages(p0, p1, p2, p3, PageAllocatorPermission::from_raw(p4))
}

unsafe extern "C" fn virtual_address_space_page_allocator_vtable_allocate_pages_2(
    p0: *mut VirtualAddressSpacePageAllocator,
    p1: usize,
    p2: usize,
    p3: u32,
    p4: PageAllocatorAllocationHint,
) -> *mut rt::c_void {
    PageAllocator::allocate_pages_usize(p0 as *mut PageAllocator, p1, p2, PageAllocatorPermission::from_raw(p3), p4)
}

unsafe extern "C" fn virtual_address_space_page_allocator_vtable_resize_allocation_at(
    p0: *mut VirtualAddressSpacePageAllocator,
    p1: *mut rt::c_void,
    p2: usize,
    p3: usize,
    p4: u32,
) -> bool {
    PageAllocator::resize_allocation_at(p0 as *mut PageAllocator, p1, p2, p3, PageAllocatorPermission::from_raw(p4))
}

unsafe extern "C" fn virtual_address_space_page_allocator_vtable_free_pages(
    p0: *mut VirtualAddressSpacePageAllocator,
    p1: *mut rt::c_void,
    p2: usize,
) -> bool {
    VirtualAddressSpacePageAllocator::free_pages(p0, p1, p2)
}

unsafe extern "C" fn virtual_address_space_page_allocator_vtable_release_pages(
    p0: *mut VirtualAddressSpacePageAllocator,
    p1: *mut rt::c_void,
    p2: usize,
    p3: usize,
) -> bool {
    VirtualAddressSpacePageAllocator::release_pages(p0, p1, p2, p3)
}

unsafe extern "C" fn virtual_address_space_page_allocator_vtable_set_permissions(
    p0: *mut VirtualAddressSpacePageAllocator,
    p1: *mut rt::c_void,
    p2: usize,
    p3: u32,
) -> bool {
    VirtualAddressSpacePageAllocator::set_permissions(p0, p1, p2, PageAllocatorPermission::from_raw(p3))
}

unsafe extern "C" fn virtual_address_space_page_allocator_vtable_recommit_pages(
    p0: *mut VirtualAddressSpacePageAllocator,
    p1: *mut rt::c_void,
    p2: usize,
    p3: u32,
) -> bool {
    VirtualAddressSpacePageAllocator::recommit_pages(p0, p1, p2, PageAllocatorPermission::from_raw(p3))
}

unsafe extern "C" fn virtual_address_space_page_allocator_vtable_discard_system_pages(
    p0: *mut VirtualAddressSpacePageAllocator,
    p1: *mut rt::c_void,
    p2: usize,
) -> bool {
    VirtualAddressSpacePageAllocator::discard_system_pages(p0, p1, p2)
}

unsafe extern "C" fn virtual_address_space_page_allocator_vtable_decommit_pages(
    p0: *mut VirtualAddressSpacePageAllocator,
    p1: *mut rt::c_void,
    p2: usize,
) -> bool {
    VirtualAddressSpacePageAllocator::decommit_pages(p0, p1, p2)
}

unsafe extern "C" fn virtual_address_space_page_allocator_vtable_seal_pages(
    p0: *mut VirtualAddressSpacePageAllocator,
    p1: *mut rt::c_void,
    p2: usize,
) -> bool {
    VirtualAddressSpacePageAllocator::seal_pages(p0, p1, p2)
}

unsafe extern "C" fn virtual_address_space_page_allocator_vtable_reserve_for_shared_memory_mapping(
    p0: *mut VirtualAddressSpacePageAllocator,
    p1: *mut rt::c_void,
    p2: usize,
) -> bool {
    PageAllocator::reserve_for_shared_memory_mapping(p0 as *mut PageAllocator, p1, p2)
}

unsafe extern "C" fn virtual_address_space_page_allocator_vtable_allocate_shared_pages(
    p0: *mut VirtualAddressSpacePageAllocator,
    p1: usize,
    p2: *const rt::c_void,
) -> usize {
    rt::same_bytes(PageAllocator::allocate_shared_pages(p0 as *mut PageAllocator, p1, p2))
}

unsafe extern "C" fn virtual_address_space_page_allocator_vtable_can_allocate_shared_pages(
    p0: *mut VirtualAddressSpacePageAllocator,
) -> bool {
    PageAllocator::can_allocate_shared_pages(p0 as *mut PageAllocator)
}

pub static VIRTUAL_ADDRESS_SPACE_PAGE_ALLOCATOR_VTABLE: rt::Const<(
    rt::VTable<VirtualAddressSpacePageAllocatorVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: VirtualAddressSpacePageAllocatorVtable {
        destroy: virtual_address_space_page_allocator_vtable_destroy,
        delete: virtual_address_space_page_allocator_vtable_delete,
        allocate_page_size: virtual_address_space_page_allocator_vtable_allocate_page_size,
        commit_page_size: virtual_address_space_page_allocator_vtable_commit_page_size,
        set_random_mmap_seed: virtual_address_space_page_allocator_vtable_set_random_mmap_seed,
        get_random_mmap_addr: virtual_address_space_page_allocator_vtable_get_random_mmap_addr,
        allocate_pages: virtual_address_space_page_allocator_vtable_allocate_pages,
        allocate_pages_2: virtual_address_space_page_allocator_vtable_allocate_pages_2,
        resize_allocation_at: virtual_address_space_page_allocator_vtable_resize_allocation_at,
        free_pages: virtual_address_space_page_allocator_vtable_free_pages,
        release_pages: virtual_address_space_page_allocator_vtable_release_pages,
        set_permissions: virtual_address_space_page_allocator_vtable_set_permissions,
        recommit_pages: virtual_address_space_page_allocator_vtable_recommit_pages,
        discard_system_pages: virtual_address_space_page_allocator_vtable_discard_system_pages,
        decommit_pages: virtual_address_space_page_allocator_vtable_decommit_pages,
        seal_pages: virtual_address_space_page_allocator_vtable_seal_pages,
        reserve_for_shared_memory_mapping:
            virtual_address_space_page_allocator_vtable_reserve_for_shared_memory_mapping,
        allocate_shared_pages: virtual_address_space_page_allocator_vtable_allocate_shared_pages,
        can_allocate_shared_pages: virtual_address_space_page_allocator_vtable_can_allocate_shared_pages,
    },
},));

impl VirtualAddressSpacePageAllocator {
    pub unsafe fn allocate_pages(
        this: *mut Self,
        hint: *mut rt::c_void,
        size: usize,
        alignment: usize,
        access: PageAllocatorPermission,
    ) -> *mut rt::c_void {
        ((**((*this).vas as *const *const VirtualAddressSpaceVtable)).allocate_pages)(
            (*this).vas,
            hint as usize,
            size,
            alignment,
            convert_page_allocator_permission(access) as i32,
        ) as *mut rt::c_void
    }

    pub unsafe fn free_pages(this: *mut Self, ptr: *mut rt::c_void, mut size: usize) -> bool {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        let address = ptr as usize;
        // Was this allocation resized previously? If so, use the original size.
        let result = UnorderedMapUsizeUsize::find_mut(&raw mut (*this).resized_allocations, &raw const address);
        if !eq::<usize, usize>(result, UnorderedMapUsizeUsize::end_mut(&raw mut (*this).resized_allocations)) {
            size = (*result.arrow()).second;
            UnorderedMapUsizeUsize::erase(&raw mut (*this).resized_allocations, result);
        }
        ((**((*this).vas as *const *const VirtualAddressSpaceVtable)).free_pages)((*this).vas, address, size);
        true
    }

    pub unsafe fn release_pages(this: *mut Self, ptr: *mut rt::c_void, size: usize, new_size: usize) -> bool {
        // The VirtualAddressSpace class doesn't support this method because it can't
        // be properly implemented on top of Windows placeholder mappings (they cannot
        // be partially freed or resized while being allocated). Instead, we emulate
        // this behaviour by decommitting the released pages, which in effect achieves
        // exactly what release_pages would normally do as well. However, we still need
        // to pass the original size to free_pages eventually, so we'll need to keep
        // track of that.
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        // Will fail if the allocation was resized previously, which is desired.
        let address = ptr as usize;
        UnorderedMapUsizeUsize::insert_move::<pair<usize, usize>>(
            &raw mut (*this).resized_allocations,
            &mut pair::<usize, usize>::with_u1(address, size),
        );
        check!(
            ((**((*this).vas as *const *const VirtualAddressSpaceVtable)).decommit_pages)(
                (*this).vas,
                address.wrapping_add(new_size),
                size.wrapping_sub(new_size)
            ),
            c"vas_->DecommitPages(address + new_size, size - new_size)"
        );
        true
    }

    pub unsafe fn set_permissions(
        this: *mut Self,
        address: *mut rt::c_void,
        size: usize,
        access: PageAllocatorPermission,
    ) -> bool {
        ((**((*this).vas as *const *const VirtualAddressSpaceVtable)).set_page_permissions)(
            (*this).vas,
            address as usize,
            size,
            convert_page_allocator_permission(access) as i32,
        )
    }

    pub unsafe fn recommit_pages(
        this: *mut Self,
        address: *mut rt::c_void,
        size: usize,
        access: PageAllocatorPermission,
    ) -> bool {
        ((**((*this).vas as *const *const VirtualAddressSpaceVtable)).recommit_pages)(
            (*this).vas,
            address as usize,
            size,
            convert_page_allocator_permission(access) as i32,
        )
    }

    pub unsafe fn discard_system_pages(this: *mut Self, address: *mut rt::c_void, size: usize) -> bool {
        ((**((*this).vas as *const *const VirtualAddressSpaceVtable)).discard_system_pages)(
            (*this).vas,
            address as usize,
            size,
        )
    }

    pub unsafe fn decommit_pages(this: *mut Self, address: *mut rt::c_void, size: usize) -> bool {
        ((**((*this).vas as *const *const VirtualAddressSpaceVtable)).decommit_pages)(
            (*this).vas,
            address as usize,
            size,
        )
    }
}
