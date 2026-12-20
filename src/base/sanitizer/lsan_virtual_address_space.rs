// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/sanitizer/lsan-virtual-address-space.cc, src/base/sanitizer/lsan-virtual-address-space.h

use crate::include::v8_platform::{PagePermissions, SharedMemoryHandle, VirtualAddressSpace, VirtualAddressSpaceVtable};
use crate::lib::memory::UniquePtrVirtualAddressSpace;
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::string::basic_string;

/// This is a v8::VirtualAddressSpace implementation that decorates provided page
/// allocator object with leak sanitizer notifications when LEAK_SANITIZER is
/// defined.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LsanVirtualAddressSpace {
    pub base: VirtualAddressSpace,
    pub vas: UniquePtrVirtualAddressSpace,
}

impl LsanVirtualAddressSpace {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UniquePtrVirtualAddressSpace::destroy::<(), (), ()>(&raw mut (*this).vas);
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
    pub unsafe fn active_memory_protection_key(this: *mut Self) -> optional<i32> {
        optional::<i32>::from_nullopt_t_nullopt_t(NULLOPT)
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
    pub destroy: unsafe fn(*mut LsanVirtualAddressSpace),
    pub delete: unsafe fn(*mut LsanVirtualAddressSpace),
    pub set_random_seed: unsafe fn(*mut LsanVirtualAddressSpace, isize),
    pub random_page_address: unsafe fn(*mut LsanVirtualAddressSpace) -> usize,
    pub allocate_pages: unsafe fn(*mut LsanVirtualAddressSpace, usize, usize, usize, i32) -> usize,
    pub free_pages: unsafe fn(*mut LsanVirtualAddressSpace, usize, usize),
    pub set_page_permissions: unsafe fn(*mut LsanVirtualAddressSpace, usize, usize, i32) -> bool,
    pub allocate_guard_region: unsafe fn(*mut LsanVirtualAddressSpace, usize, usize) -> bool,
    pub free_guard_region: unsafe fn(*mut LsanVirtualAddressSpace, usize, usize),
    pub allocate_shared_pages: unsafe fn(*mut LsanVirtualAddressSpace, usize, usize, i32, u32, usize) -> usize,
    pub free_shared_pages: unsafe fn(*mut LsanVirtualAddressSpace, usize, usize),
    pub active_memory_protection_key: unsafe fn(*mut LsanVirtualAddressSpace) -> optional<i32>,
    pub can_allocate_subspaces: unsafe fn(*mut LsanVirtualAddressSpace) -> bool,
    pub allocate_subspace:
        unsafe fn(*mut LsanVirtualAddressSpace, usize, usize, usize, i32, usize, usize) -> UniquePtrVirtualAddressSpace,
    pub recommit_pages: unsafe fn(*mut LsanVirtualAddressSpace, usize, usize, i32) -> bool,
    pub discard_system_pages: unsafe fn(*mut LsanVirtualAddressSpace, usize, usize) -> bool,
    pub decommit_pages: unsafe fn(*mut LsanVirtualAddressSpace, usize, usize) -> bool,
    pub set_name: unsafe fn(*mut LsanVirtualAddressSpace, *const basic_string<i8>) -> bool,
}

pub static LSAN_VIRTUAL_ADDRESS_SPACE_VTABLE: rt::Const<(rt::VTable<LsanVirtualAddressSpaceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LsanVirtualAddressSpaceVtable {
            destroy: LsanVirtualAddressSpace::destroy,
            delete: |p0| unsafe {
                LsanVirtualAddressSpace::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_random_seed: LsanVirtualAddressSpace::set_random_seed,
            random_page_address: LsanVirtualAddressSpace::random_page_address,
            allocate_pages: |p0, p1, p2, p3, p4| unsafe {
                LsanVirtualAddressSpace::allocate_pages(p0, p1, p2, p3, PagePermissions::page_permissions(p4))
            },
            free_pages: LsanVirtualAddressSpace::free_pages,
            set_page_permissions: |p0, p1, p2, p3| unsafe {
                LsanVirtualAddressSpace::set_page_permissions(p0, p1, p2, PagePermissions::page_permissions(p3))
            },
            allocate_guard_region: LsanVirtualAddressSpace::allocate_guard_region,
            free_guard_region: LsanVirtualAddressSpace::free_guard_region,
            allocate_shared_pages: |p0, p1, p2, p3, p4, p5| unsafe {
                LsanVirtualAddressSpace::allocate_shared_pages(
                    p0,
                    p1,
                    p2,
                    PagePermissions::page_permissions(p3),
                    rt::same_bytes(p4),
                    p5,
                )
            },
            free_shared_pages: LsanVirtualAddressSpace::free_shared_pages,
            active_memory_protection_key: LsanVirtualAddressSpace::active_memory_protection_key,
            can_allocate_subspaces: LsanVirtualAddressSpace::can_allocate_subspaces,
            allocate_subspace: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                LsanVirtualAddressSpace::allocate_subspace(
                    p0,
                    p1,
                    p2,
                    p3,
                    PagePermissions::page_permissions(p4),
                    rt::same_bytes(p5),
                    rt::same_bytes(p6),
                )
            },
            recommit_pages: |p0, p1, p2, p3| unsafe {
                LsanVirtualAddressSpace::recommit_pages(p0, p1, p2, PagePermissions::page_permissions(p3))
            },
            discard_system_pages: LsanVirtualAddressSpace::discard_system_pages,
            decommit_pages: LsanVirtualAddressSpace::decommit_pages,
            set_name: |p0, p1| unsafe { VirtualAddressSpace::set_name(p0 as *mut VirtualAddressSpace, p1) },
        },
    },));

impl LsanVirtualAddressSpace {
    pub unsafe fn construct(this: *mut Self, mut vas: UniquePtrVirtualAddressSpace) {
        let _vas = rt::guard(&raw mut vas);
        *(this as *mut VirtualAddressSpace) = VirtualAddressSpace::new(
            VirtualAddressSpace::page_size(vas.arrow()),
            VirtualAddressSpace::allocation_granularity(vas.arrow()),
            VirtualAddressSpace::base(vas.arrow()),
            VirtualAddressSpace::size(vas.arrow()),
            VirtualAddressSpace::max_page_permissions(vas.arrow()),
        );
        (*this).base.vptr = &raw const LSAN_VIRTUAL_ADDRESS_SPACE_VTABLE.0.0.slots as *const rt::Table;
        (*this).vas = UniquePtrVirtualAddressSpace::new_move(&raw mut vas);
    }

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
        handle: optional<SharedMemoryHandle>,
    ) -> UniquePtrVirtualAddressSpace {
        let object = (*this).vas.arrow();
        let mut subspace: UniquePtrVirtualAddressSpace = ((**(object as *const *const VirtualAddressSpaceVtable))
            .allocate_subspace)(
            object,
            hint,
            size,
            alignment,
            max_page_permissions as i32,
            rt::same_bytes(key),
            rt::same_bytes(handle),
        );
        let _subspace = rt::guard(&raw mut subspace);
        core::mem::forget(_subspace);
        subspace
    }
}
