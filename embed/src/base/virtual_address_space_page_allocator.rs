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
    pub unsafe fn set_random_mmap_seed(&self, seed: isize) {
        ((*self.vas.cast::<Ptr<VirtualAddressSpaceVtable>>()).set_random_seed)(self.vas.raw(), seed);
    }

    #[inline]
    pub unsafe fn get_random_mmap_addr(&self) -> Ptr<rt::c_void> {
        Ptr::new(((*self.vas.cast::<Ptr<VirtualAddressSpaceVtable>>()).random_page_address)(self.vas.raw())
            as *mut rt::c_void)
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
        rt::Words<u64, u64>,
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
        unsafe extern "C" fn(*mut VirtualAddressSpacePageAllocator, usize, *const rt::c_void) -> u64,
    pub can_allocate_shared_pages: unsafe extern "C" fn(*mut VirtualAddressSpacePageAllocator) -> bool,
}

unsafe extern "C" fn virtual_address_space_page_allocator_vtable_destroy(p0: *mut VirtualAddressSpacePageAllocator) {
    (*p0).destroy()
}

unsafe extern "C" fn virtual_address_space_page_allocator_vtable_delete(p0: *mut VirtualAddressSpacePageAllocator) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn virtual_address_space_page_allocator_vtable_allocate_page_size(
    p0: *mut VirtualAddressSpacePageAllocator,
) -> usize {
    (*p0).allocate_page_size()
}

unsafe extern "C" fn virtual_address_space_page_allocator_vtable_commit_page_size(
    p0: *mut VirtualAddressSpacePageAllocator,
) -> usize {
    (*p0).commit_page_size()
}

unsafe extern "C" fn virtual_address_space_page_allocator_vtable_set_random_mmap_seed(
    p0: *mut VirtualAddressSpacePageAllocator,
    p1: isize,
) {
    (*p0).set_random_mmap_seed(p1)
}

unsafe extern "C" fn virtual_address_space_page_allocator_vtable_get_random_mmap_addr(
    p0: *mut VirtualAddressSpacePageAllocator,
) -> *mut rt::c_void {
    (*p0).get_random_mmap_addr().raw()
}

unsafe extern "C" fn virtual_address_space_page_allocator_vtable_allocate_pages(
    p0: *mut VirtualAddressSpacePageAllocator,
    p1: *mut rt::c_void,
    p2: usize,
    p3: usize,
    p4: u32,
) -> *mut rt::c_void {
    (*p0).allocate_pages(Ptr::new(p1), p2, p3, PageAllocatorPermission::from_raw(p4)).raw()
}

unsafe extern "C" fn virtual_address_space_page_allocator_vtable_allocate_pages_2(
    p0: *mut VirtualAddressSpacePageAllocator,
    p1: usize,
    p2: usize,
    p3: u32,
    p4: rt::Words<u64, u64>,
) -> *mut rt::c_void {
    Ptr::new(p0 as *mut PageAllocator)
        .allocate_pages_usize(p1, p2, PageAllocatorPermission::from_raw(p3), rt::same_bytes(p4))
        .raw()
}

unsafe extern "C" fn virtual_address_space_page_allocator_vtable_resize_allocation_at(
    p0: *mut VirtualAddressSpacePageAllocator,
    p1: *mut rt::c_void,
    p2: usize,
    p3: usize,
    p4: u32,
) -> bool {
    Ptr::new(p0 as *mut PageAllocator).resize_allocation_at(Ptr::new(p1), p2, p3, PageAllocatorPermission::from_raw(p4))
}

unsafe extern "C" fn virtual_address_space_page_allocator_vtable_free_pages(
    p0: *mut VirtualAddressSpacePageAllocator,
    p1: *mut rt::c_void,
    p2: usize,
) -> bool {
    (*p0).free_pages(Ptr::new(p1), p2)
}

unsafe extern "C" fn virtual_address_space_page_allocator_vtable_release_pages(
    p0: *mut VirtualAddressSpacePageAllocator,
    p1: *mut rt::c_void,
    p2: usize,
    p3: usize,
) -> bool {
    (*p0).release_pages(Ptr::new(p1), p2, p3)
}

unsafe extern "C" fn virtual_address_space_page_allocator_vtable_set_permissions(
    p0: *mut VirtualAddressSpacePageAllocator,
    p1: *mut rt::c_void,
    p2: usize,
    p3: u32,
) -> bool {
    (*p0).set_permissions(Ptr::new(p1), p2, PageAllocatorPermission::from_raw(p3))
}

unsafe extern "C" fn virtual_address_space_page_allocator_vtable_recommit_pages(
    p0: *mut VirtualAddressSpacePageAllocator,
    p1: *mut rt::c_void,
    p2: usize,
    p3: u32,
) -> bool {
    (*p0).recommit_pages(Ptr::new(p1), p2, PageAllocatorPermission::from_raw(p3))
}

unsafe extern "C" fn virtual_address_space_page_allocator_vtable_discard_system_pages(
    p0: *mut VirtualAddressSpacePageAllocator,
    p1: *mut rt::c_void,
    p2: usize,
) -> bool {
    (*p0).discard_system_pages(Ptr::new(p1), p2)
}

unsafe extern "C" fn virtual_address_space_page_allocator_vtable_decommit_pages(
    p0: *mut VirtualAddressSpacePageAllocator,
    p1: *mut rt::c_void,
    p2: usize,
) -> bool {
    (*p0).decommit_pages(Ptr::new(p1), p2)
}

unsafe extern "C" fn virtual_address_space_page_allocator_vtable_seal_pages(
    p0: *mut VirtualAddressSpacePageAllocator,
    p1: *mut rt::c_void,
    p2: usize,
) -> bool {
    (*p0).seal_pages(Ptr::new(p1), p2)
}

unsafe extern "C" fn virtual_address_space_page_allocator_vtable_reserve_for_shared_memory_mapping(
    p0: *mut VirtualAddressSpacePageAllocator,
    p1: *mut rt::c_void,
    p2: usize,
) -> bool {
    Ptr::new(p0 as *mut PageAllocator).reserve_for_shared_memory_mapping(Ptr::new(p1), p2)
}

unsafe extern "C" fn virtual_address_space_page_allocator_vtable_allocate_shared_pages(
    p0: *mut VirtualAddressSpacePageAllocator,
    p1: usize,
    p2: *const rt::c_void,
) -> u64 {
    rt::same_bytes(Ptr::new(p0 as *mut PageAllocator).allocate_shared_pages(p1, Ptr::new(p2)))
}

unsafe extern "C" fn virtual_address_space_page_allocator_vtable_can_allocate_shared_pages(
    p0: *mut VirtualAddressSpacePageAllocator,
) -> bool {
    Ptr::new(p0 as *mut PageAllocator).can_allocate_shared_pages()
}

pub static VIRTUAL_ADDRESS_SPACE_PAGE_ALLOCATOR_VTABLE: rt::Const<(
    rt::VTable<VirtualAddressSpacePageAllocatorVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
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
        &self,
        hint: Ptr<rt::c_void>,
        size: usize,
        alignment: usize,
        access: PageAllocatorPermission,
    ) -> Ptr<rt::c_void> {
        Ptr::new(((*self.vas.cast::<Ptr<VirtualAddressSpaceVtable>>()).allocate_pages)(
            self.vas.raw(),
            hint.raw() as usize,
            size,
            alignment,
            convert_page_allocator_permission(access) as i32,
        ) as *mut rt::c_void)
    }

    pub unsafe fn free_pages(&self, ptr: Ptr<rt::c_void>, mut size: usize) -> bool {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        let address = ptr.raw() as usize;
        // Was this allocation resized previously? If so, use the original size.
        let result = self.resized_allocations.find_mut_2(address.p());
        if !eq(result, self.resized_allocations.end_mut()) {
            size = result.second;
            self.resized_allocations.erase(result);
        }
        ((*self.vas.cast::<Ptr<VirtualAddressSpaceVtable>>()).free_pages)(self.vas.raw(), address, size);
        true
    }

    pub unsafe fn release_pages(&self, ptr: Ptr<rt::c_void>, size: usize, new_size: usize) -> bool {
        // The VirtualAddressSpace class doesn't support this method because it can't
        // be properly implemented on top of Windows placeholder mappings (they cannot
        // be partially freed or resized while being allocated). Instead, we emulate
        // this behaviour by decommitting the released pages, which in effect achieves
        // exactly what release_pages would normally do as well. However, we still need
        // to pass the original size to free_pages eventually, so we'll need to keep
        // track of that.
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        // Will fail if the allocation was resized previously, which is desired.
        let address = ptr.raw() as usize;
        self.resized_allocations.insert_move(Ptr::to(&mut pair::with_u1(address, size)));
        check!(
            ((*self.vas.cast::<Ptr<VirtualAddressSpaceVtable>>()).decommit_pages)(
                self.vas.raw(),
                address.wrapping_add(new_size),
                size.wrapping_sub(new_size)
            ),
            c"vas_->DecommitPages(address + new_size, size - new_size)"
        );
        true
    }

    pub unsafe fn set_permissions(
        &self,
        address: Ptr<rt::c_void>,
        size: usize,
        access: PageAllocatorPermission,
    ) -> bool {
        ((*self.vas.cast::<Ptr<VirtualAddressSpaceVtable>>()).set_page_permissions)(
            self.vas.raw(),
            address.raw() as usize,
            size,
            convert_page_allocator_permission(access) as i32,
        )
    }

    pub unsafe fn recommit_pages(
        &self,
        address: Ptr<rt::c_void>,
        size: usize,
        access: PageAllocatorPermission,
    ) -> bool {
        ((*self.vas.cast::<Ptr<VirtualAddressSpaceVtable>>()).recommit_pages)(
            self.vas.raw(),
            address.raw() as usize,
            size,
            convert_page_allocator_permission(access) as i32,
        )
    }

    pub unsafe fn discard_system_pages(&self, address: Ptr<rt::c_void>, size: usize) -> bool {
        ((*self.vas.cast::<Ptr<VirtualAddressSpaceVtable>>()).discard_system_pages)(
            self.vas.raw(),
            address.raw() as usize,
            size,
        )
    }

    pub unsafe fn decommit_pages(&self, address: Ptr<rt::c_void>, size: usize) -> bool {
        ((*self.vas.cast::<Ptr<VirtualAddressSpaceVtable>>()).decommit_pages)(
            self.vas.raw(),
            address.raw() as usize,
            size,
        )
    }
}
