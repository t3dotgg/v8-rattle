// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/sanitizer/lsan-virtual-address-space.cc, src/base/sanitizer/lsan-virtual-address-space.h
// What libv8.so has in another form than src/base/sanitizer/lsan_virtual_address_space.rs, or alone.

use super::*;
use crate::include::v8_platform::VirtualAddressSpaceVtable;

impl LsanVirtualAddressSpace {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<VirtualAddressSpace, default_delete<VirtualAddressSpace>>::destroy_virtual_address_space(
            &raw mut (*this).vas,
        );
        VirtualAddressSpace::destroy(this as *mut VirtualAddressSpace);
    }

    #[inline]
    pub unsafe fn set_random_seed(this: *mut Self, seed: isize) {
        let object = (*this).vas.arrow();
        ((**(object as *const *const VirtualAddressSpaceVtable)).set_random_seed)(object, seed);
    }

    #[inline]
    pub unsafe fn random_page_address(this: *mut Self) -> usize {
        let object = (*this).vas.arrow();
        ((**(object as *const *const VirtualAddressSpaceVtable)).random_page_address)(object)
    }

    #[inline]
    pub unsafe fn set_page_permissions(
        this: *mut Self,
        address: usize,
        size: usize,
        permissions: PagePermissions,
    ) -> bool {
        let object = (*this).vas.arrow();
        ((**(object as *const *const VirtualAddressSpaceVtable)).set_page_permissions)(
            object,
            address,
            size,
            permissions as i32,
        )
    }

    #[inline]
    pub unsafe fn recommit_pages(this: *mut Self, address: usize, size: usize, permissions: PagePermissions) -> bool {
        let object = (*this).vas.arrow();
        ((**(object as *const *const VirtualAddressSpaceVtable)).recommit_pages)(
            object,
            address,
            size,
            permissions as i32,
        )
    }

    #[inline]
    pub unsafe fn allocate_guard_region(this: *mut Self, address: usize, size: usize) -> bool {
        let object = (*this).vas.arrow();
        ((**(object as *const *const VirtualAddressSpaceVtable)).allocate_guard_region)(object, address, size)
    }

    #[inline]
    pub unsafe fn free_guard_region(this: *mut Self, address: usize, size: usize) {
        let object = (*this).vas.arrow();
        ((**(object as *const *const VirtualAddressSpaceVtable)).free_guard_region)(object, address, size);
    }

    #[inline]
    pub unsafe fn can_allocate_subspaces(this: *mut Self) -> bool {
        let object = (*this).vas.arrow();
        ((**(object as *const *const VirtualAddressSpaceVtable)).can_allocate_subspaces)(object)
    }

    #[inline]
    pub unsafe fn discard_system_pages(this: *mut Self, address: usize, size: usize) -> bool {
        let object = (*this).vas.arrow();
        ((**(object as *const *const VirtualAddressSpaceVtable)).discard_system_pages)(object, address, size)
    }

    #[inline]
    pub unsafe fn decommit_pages(this: *mut Self, address: usize, size: usize) -> bool {
        let object = (*this).vas.arrow();
        ((**(object as *const *const VirtualAddressSpaceVtable)).decommit_pages)(object, address, size)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LsanVirtualAddressSpaceVtable {
    pub destroy: unsafe extern "C" fn(*mut LsanVirtualAddressSpace),
    pub delete: unsafe extern "C" fn(*mut LsanVirtualAddressSpace),
    pub set_random_seed: unsafe extern "C" fn(*mut LsanVirtualAddressSpace, isize),
    pub random_page_address: unsafe extern "C" fn(*mut LsanVirtualAddressSpace) -> usize,
    pub allocate_pages: unsafe extern "C" fn(*mut LsanVirtualAddressSpace, usize, usize, usize, i32) -> usize,
    pub free_pages: unsafe extern "C" fn(*mut LsanVirtualAddressSpace, usize, usize),
    pub set_page_permissions: unsafe extern "C" fn(*mut LsanVirtualAddressSpace, usize, usize, i32) -> bool,
    pub allocate_guard_region: unsafe extern "C" fn(*mut LsanVirtualAddressSpace, usize, usize) -> bool,
    pub free_guard_region: unsafe extern "C" fn(*mut LsanVirtualAddressSpace, usize, usize),
    pub allocate_shared_pages:
        unsafe extern "C" fn(*mut LsanVirtualAddressSpace, usize, usize, i32, u32, usize) -> usize,
    pub free_shared_pages: unsafe extern "C" fn(*mut LsanVirtualAddressSpace, usize, usize),
    pub active_memory_protection_key: unsafe extern "C" fn(*mut LsanVirtualAddressSpace) -> usize,
    pub can_allocate_subspaces: unsafe extern "C" fn(*mut LsanVirtualAddressSpace) -> bool,
    pub allocate_subspace:
        unsafe extern "C" fn(*mut LsanVirtualAddressSpace, usize, usize, usize, i32, usize, usize) -> usize,
    pub recommit_pages: unsafe extern "C" fn(*mut LsanVirtualAddressSpace, usize, usize, i32) -> bool,
    pub discard_system_pages: unsafe extern "C" fn(*mut LsanVirtualAddressSpace, usize, usize) -> bool,
    pub decommit_pages: unsafe extern "C" fn(*mut LsanVirtualAddressSpace, usize, usize) -> bool,
    pub set_name: unsafe extern "C" fn(*mut LsanVirtualAddressSpace, *const string) -> bool,
}

unsafe extern "C" fn lsan_virtual_address_space_vtable_destroy(p0: *mut LsanVirtualAddressSpace) {
    LsanVirtualAddressSpace::destroy(p0)
}

unsafe extern "C" fn lsan_virtual_address_space_vtable_delete(p0: *mut LsanVirtualAddressSpace) {
    LsanVirtualAddressSpace::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn lsan_virtual_address_space_vtable_set_random_seed(p0: *mut LsanVirtualAddressSpace, p1: isize) {
    LsanVirtualAddressSpace::set_random_seed(p0, p1)
}

unsafe extern "C" fn lsan_virtual_address_space_vtable_random_page_address(p0: *mut LsanVirtualAddressSpace) -> usize {
    LsanVirtualAddressSpace::random_page_address(p0)
}

unsafe extern "C" fn lsan_virtual_address_space_vtable_allocate_pages(
    p0: *mut LsanVirtualAddressSpace,
    p1: usize,
    p2: usize,
    p3: usize,
    p4: i32,
) -> usize {
    LsanVirtualAddressSpace::allocate_pages(p0, p1, p2, p3, PagePermissions::from_raw(p4))
}

unsafe extern "C" fn lsan_virtual_address_space_vtable_free_pages(
    p0: *mut LsanVirtualAddressSpace,
    p1: usize,
    p2: usize,
) {
    LsanVirtualAddressSpace::free_pages(p0, p1, p2)
}

unsafe extern "C" fn lsan_virtual_address_space_vtable_set_page_permissions(
    p0: *mut LsanVirtualAddressSpace,
    p1: usize,
    p2: usize,
    p3: i32,
) -> bool {
    LsanVirtualAddressSpace::set_page_permissions(p0, p1, p2, PagePermissions::from_raw(p3))
}

unsafe extern "C" fn lsan_virtual_address_space_vtable_allocate_guard_region(
    p0: *mut LsanVirtualAddressSpace,
    p1: usize,
    p2: usize,
) -> bool {
    LsanVirtualAddressSpace::allocate_guard_region(p0, p1, p2)
}

unsafe extern "C" fn lsan_virtual_address_space_vtable_free_guard_region(
    p0: *mut LsanVirtualAddressSpace,
    p1: usize,
    p2: usize,
) {
    LsanVirtualAddressSpace::free_guard_region(p0, p1, p2)
}

unsafe extern "C" fn lsan_virtual_address_space_vtable_allocate_shared_pages(
    p0: *mut LsanVirtualAddressSpace,
    p1: usize,
    p2: usize,
    p3: i32,
    p4: u32,
    p5: usize,
) -> usize {
    LsanVirtualAddressSpace::allocate_shared_pages(p0, p1, p2, PagePermissions::from_raw(p3), rt::same_bytes(p4), p5)
}

unsafe extern "C" fn lsan_virtual_address_space_vtable_free_shared_pages(
    p0: *mut LsanVirtualAddressSpace,
    p1: usize,
    p2: usize,
) {
    LsanVirtualAddressSpace::free_shared_pages(p0, p1, p2)
}

unsafe extern "C" fn lsan_virtual_address_space_vtable_active_memory_protection_key(
    p0: *mut LsanVirtualAddressSpace,
) -> usize {
    rt::same_bytes(LsanVirtualAddressSpace::active_memory_protection_key(p0))
}

unsafe extern "C" fn lsan_virtual_address_space_vtable_can_allocate_subspaces(
    p0: *mut LsanVirtualAddressSpace,
) -> bool {
    LsanVirtualAddressSpace::can_allocate_subspaces(p0)
}

unsafe extern "C" fn lsan_virtual_address_space_vtable_allocate_subspace(
    p0: *mut LsanVirtualAddressSpace,
    p1: usize,
    p2: usize,
    p3: usize,
    p4: i32,
    p5: usize,
    p6: usize,
) -> usize {
    rt::same_bytes(LsanVirtualAddressSpace::allocate_subspace(
        p0,
        p1,
        p2,
        p3,
        PagePermissions::from_raw(p4),
        rt::same_bytes(p5),
        rt::same_bytes(p6),
    ))
}

unsafe extern "C" fn lsan_virtual_address_space_vtable_recommit_pages(
    p0: *mut LsanVirtualAddressSpace,
    p1: usize,
    p2: usize,
    p3: i32,
) -> bool {
    LsanVirtualAddressSpace::recommit_pages(p0, p1, p2, PagePermissions::from_raw(p3))
}

unsafe extern "C" fn lsan_virtual_address_space_vtable_discard_system_pages(
    p0: *mut LsanVirtualAddressSpace,
    p1: usize,
    p2: usize,
) -> bool {
    LsanVirtualAddressSpace::discard_system_pages(p0, p1, p2)
}

unsafe extern "C" fn lsan_virtual_address_space_vtable_decommit_pages(
    p0: *mut LsanVirtualAddressSpace,
    p1: usize,
    p2: usize,
) -> bool {
    LsanVirtualAddressSpace::decommit_pages(p0, p1, p2)
}

unsafe extern "C" fn lsan_virtual_address_space_vtable_set_name(
    p0: *mut LsanVirtualAddressSpace,
    p1: *const string,
) -> bool {
    VirtualAddressSpace::set_name(p0 as *mut VirtualAddressSpace, p1)
}

pub static LSAN_VIRTUAL_ADDRESS_SPACE_VTABLE: rt::Const<(rt::VTable<LsanVirtualAddressSpaceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LsanVirtualAddressSpaceVtable {
            destroy: lsan_virtual_address_space_vtable_destroy,
            delete: lsan_virtual_address_space_vtable_delete,
            set_random_seed: lsan_virtual_address_space_vtable_set_random_seed,
            random_page_address: lsan_virtual_address_space_vtable_random_page_address,
            allocate_pages: lsan_virtual_address_space_vtable_allocate_pages,
            free_pages: lsan_virtual_address_space_vtable_free_pages,
            set_page_permissions: lsan_virtual_address_space_vtable_set_page_permissions,
            allocate_guard_region: lsan_virtual_address_space_vtable_allocate_guard_region,
            free_guard_region: lsan_virtual_address_space_vtable_free_guard_region,
            allocate_shared_pages: lsan_virtual_address_space_vtable_allocate_shared_pages,
            free_shared_pages: lsan_virtual_address_space_vtable_free_shared_pages,
            active_memory_protection_key: lsan_virtual_address_space_vtable_active_memory_protection_key,
            can_allocate_subspaces: lsan_virtual_address_space_vtable_can_allocate_subspaces,
            allocate_subspace: lsan_virtual_address_space_vtable_allocate_subspace,
            recommit_pages: lsan_virtual_address_space_vtable_recommit_pages,
            discard_system_pages: lsan_virtual_address_space_vtable_discard_system_pages,
            decommit_pages: lsan_virtual_address_space_vtable_decommit_pages,
            set_name: lsan_virtual_address_space_vtable_set_name,
        },
    },));

impl LsanVirtualAddressSpace {
    pub unsafe fn allocate_pages(
        this: *mut Self,
        hint: usize,
        size: usize,
        alignment: usize,
        permissions: PagePermissions,
    ) -> usize {
        let object = (*this).vas.arrow();
        let result: usize = ((**(object as *const *const VirtualAddressSpaceVtable)).allocate_pages)(
            object,
            hint,
            size,
            alignment,
            permissions as i32,
        );
        result
    }

    pub unsafe fn free_pages(this: *mut Self, address: usize, size: usize) {
        let object = (*this).vas.arrow();
        ((**(object as *const *const VirtualAddressSpaceVtable)).free_pages)(object, address, size);
    }

    pub unsafe fn allocate_shared_pages(
        this: *mut Self,
        hint: usize,
        size: usize,
        permissions: PagePermissions,
        handle: SharedMemoryHandle,
        offset: usize,
    ) -> usize {
        let object = (*this).vas.arrow();
        let result: usize = ((**(object as *const *const VirtualAddressSpaceVtable)).allocate_shared_pages)(
            object,
            hint,
            size,
            permissions as i32,
            rt::same_bytes(handle),
            offset,
        );
        result
    }

    pub unsafe fn free_shared_pages(this: *mut Self, address: usize, size: usize) {
        let object = (*this).vas.arrow();
        ((**(object as *const *const VirtualAddressSpaceVtable)).free_shared_pages)(object, address, size);
    }

    pub unsafe fn allocate_subspace(
        this: *mut Self,
        hint: usize,
        size: usize,
        alignment: usize,
        max_page_permissions: PagePermissions,
        key: optional<i32>,
        handle: PlatformSharedMemoryHandle,
    ) -> unique_ptr<VirtualAddressSpace, default_delete<VirtualAddressSpace>> {
        let object = (*this).vas.arrow();
        let mut subspace: unique_ptr<VirtualAddressSpace, default_delete<VirtualAddressSpace>> =
            rt::same_bytes(((**(object as *const *const VirtualAddressSpaceVtable)).allocate_subspace)(
                object,
                hint,
                size,
                alignment,
                max_page_permissions as i32,
                rt::same_bytes(key),
                rt::same_bytes(handle),
            ));
        let _subspace = rt::guard(&raw mut subspace);
        core::mem::forget(_subspace);
        subspace
    }
}
