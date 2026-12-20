// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/emulated-virtual-address-subspace.cc, src/base/emulated-virtual-address-subspace.h
// What libv8.so has in another form than src/base/emulated_virtual_address_subspace.rs, or alone.

use super::*;
use crate::include::v8_platform::VirtualAddressSpaceVtable;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmulatedVirtualAddressSubspaceVtable {
    pub destroy: unsafe extern "C" fn(*mut EmulatedVirtualAddressSubspace),
    pub delete: unsafe extern "C" fn(*mut EmulatedVirtualAddressSubspace),
    pub set_random_seed: unsafe extern "C" fn(*mut EmulatedVirtualAddressSubspace, isize),
    pub random_page_address: unsafe extern "C" fn(*mut EmulatedVirtualAddressSubspace) -> usize,
    pub allocate_pages: unsafe extern "C" fn(*mut EmulatedVirtualAddressSubspace, usize, usize, usize, i32) -> usize,
    pub free_pages: unsafe extern "C" fn(*mut EmulatedVirtualAddressSubspace, usize, usize),
    pub set_page_permissions: unsafe extern "C" fn(*mut EmulatedVirtualAddressSubspace, usize, usize, i32) -> bool,
    pub allocate_guard_region: unsafe extern "C" fn(*mut EmulatedVirtualAddressSubspace, usize, usize) -> bool,
    pub free_guard_region: unsafe extern "C" fn(*mut EmulatedVirtualAddressSubspace, usize, usize),
    pub allocate_shared_pages:
        unsafe extern "C" fn(*mut EmulatedVirtualAddressSubspace, usize, usize, i32, u32, usize) -> usize,
    pub free_shared_pages: unsafe extern "C" fn(*mut EmulatedVirtualAddressSubspace, usize, usize),
    pub active_memory_protection_key: unsafe extern "C" fn(*mut EmulatedVirtualAddressSubspace) -> usize,
    pub can_allocate_subspaces: unsafe extern "C" fn(*mut EmulatedVirtualAddressSubspace) -> bool,
    pub allocate_subspace:
        unsafe extern "C" fn(*mut EmulatedVirtualAddressSubspace, usize, usize, usize, i32, usize, usize) -> usize,
    pub recommit_pages: unsafe extern "C" fn(*mut EmulatedVirtualAddressSubspace, usize, usize, i32) -> bool,
    pub discard_system_pages: unsafe extern "C" fn(*mut EmulatedVirtualAddressSubspace, usize, usize) -> bool,
    pub decommit_pages: unsafe extern "C" fn(*mut EmulatedVirtualAddressSubspace, usize, usize) -> bool,
    pub set_name: unsafe extern "C" fn(*mut EmulatedVirtualAddressSubspace, *const string) -> bool,
}

unsafe extern "C" fn emulated_virtual_address_subspace_vtable_destroy(p0: *mut EmulatedVirtualAddressSubspace) {
    EmulatedVirtualAddressSubspace::destroy(p0)
}

unsafe extern "C" fn emulated_virtual_address_subspace_vtable_delete(p0: *mut EmulatedVirtualAddressSubspace) {
    EmulatedVirtualAddressSubspace::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn emulated_virtual_address_subspace_vtable_set_random_seed(
    p0: *mut EmulatedVirtualAddressSubspace,
    p1: isize,
) {
    EmulatedVirtualAddressSubspace::set_random_seed(p0, p1)
}

unsafe extern "C" fn emulated_virtual_address_subspace_vtable_random_page_address(
    p0: *mut EmulatedVirtualAddressSubspace,
) -> usize {
    EmulatedVirtualAddressSubspace::random_page_address(p0)
}

unsafe extern "C" fn emulated_virtual_address_subspace_vtable_allocate_pages(
    p0: *mut EmulatedVirtualAddressSubspace,
    p1: usize,
    p2: usize,
    p3: usize,
    p4: i32,
) -> usize {
    EmulatedVirtualAddressSubspace::allocate_pages(p0, p1, p2, p3, PagePermissions::from_raw(p4))
}

unsafe extern "C" fn emulated_virtual_address_subspace_vtable_free_pages(
    p0: *mut EmulatedVirtualAddressSubspace,
    p1: usize,
    p2: usize,
) {
    EmulatedVirtualAddressSubspace::free_pages(p0, p1, p2)
}

unsafe extern "C" fn emulated_virtual_address_subspace_vtable_set_page_permissions(
    p0: *mut EmulatedVirtualAddressSubspace,
    p1: usize,
    p2: usize,
    p3: i32,
) -> bool {
    EmulatedVirtualAddressSubspace::set_page_permissions(p0, p1, p2, PagePermissions::from_raw(p3))
}

unsafe extern "C" fn emulated_virtual_address_subspace_vtable_allocate_guard_region(
    p0: *mut EmulatedVirtualAddressSubspace,
    p1: usize,
    p2: usize,
) -> bool {
    EmulatedVirtualAddressSubspace::allocate_guard_region(p0, p1, p2)
}

unsafe extern "C" fn emulated_virtual_address_subspace_vtable_free_guard_region(
    p0: *mut EmulatedVirtualAddressSubspace,
    p1: usize,
    p2: usize,
) {
    EmulatedVirtualAddressSubspace::free_guard_region(p0, p1, p2)
}

unsafe extern "C" fn emulated_virtual_address_subspace_vtable_allocate_shared_pages(
    p0: *mut EmulatedVirtualAddressSubspace,
    p1: usize,
    p2: usize,
    p3: i32,
    p4: u32,
    p5: usize,
) -> usize {
    EmulatedVirtualAddressSubspace::allocate_shared_pages(
        p0,
        p1,
        p2,
        PagePermissions::from_raw(p3),
        rt::same_bytes(p4),
        p5,
    )
}

unsafe extern "C" fn emulated_virtual_address_subspace_vtable_free_shared_pages(
    p0: *mut EmulatedVirtualAddressSubspace,
    p1: usize,
    p2: usize,
) {
    EmulatedVirtualAddressSubspace::free_shared_pages(p0, p1, p2)
}

unsafe extern "C" fn emulated_virtual_address_subspace_vtable_active_memory_protection_key(
    p0: *mut EmulatedVirtualAddressSubspace,
) -> usize {
    rt::same_bytes(EmulatedVirtualAddressSubspace::active_memory_protection_key(p0))
}

unsafe extern "C" fn emulated_virtual_address_subspace_vtable_can_allocate_subspaces(
    p0: *mut EmulatedVirtualAddressSubspace,
) -> bool {
    EmulatedVirtualAddressSubspace::can_allocate_subspaces(p0)
}

unsafe extern "C" fn emulated_virtual_address_subspace_vtable_allocate_subspace(
    p0: *mut EmulatedVirtualAddressSubspace,
    p1: usize,
    p2: usize,
    p3: usize,
    p4: i32,
    p5: usize,
    p6: usize,
) -> usize {
    rt::same_bytes(EmulatedVirtualAddressSubspace::allocate_subspace(
        p0,
        p1,
        p2,
        p3,
        PagePermissions::from_raw(p4),
        rt::same_bytes(p5),
        rt::same_bytes(p6),
    ))
}

unsafe extern "C" fn emulated_virtual_address_subspace_vtable_recommit_pages(
    p0: *mut EmulatedVirtualAddressSubspace,
    p1: usize,
    p2: usize,
    p3: i32,
) -> bool {
    EmulatedVirtualAddressSubspace::recommit_pages(p0, p1, p2, PagePermissions::from_raw(p3))
}

unsafe extern "C" fn emulated_virtual_address_subspace_vtable_discard_system_pages(
    p0: *mut EmulatedVirtualAddressSubspace,
    p1: usize,
    p2: usize,
) -> bool {
    EmulatedVirtualAddressSubspace::discard_system_pages(p0, p1, p2)
}

unsafe extern "C" fn emulated_virtual_address_subspace_vtable_decommit_pages(
    p0: *mut EmulatedVirtualAddressSubspace,
    p1: usize,
    p2: usize,
) -> bool {
    EmulatedVirtualAddressSubspace::decommit_pages(p0, p1, p2)
}

unsafe extern "C" fn emulated_virtual_address_subspace_vtable_set_name(
    p0: *mut EmulatedVirtualAddressSubspace,
    p1: *const string,
) -> bool {
    VirtualAddressSpace::set_name(p0 as *mut VirtualAddressSpace, p1)
}

pub static EMULATED_VIRTUAL_ADDRESS_SUBSPACE_VTABLE: rt::Const<(rt::VTable<EmulatedVirtualAddressSubspaceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: EmulatedVirtualAddressSubspaceVtable {
            destroy: emulated_virtual_address_subspace_vtable_destroy,
            delete: emulated_virtual_address_subspace_vtable_delete,
            set_random_seed: emulated_virtual_address_subspace_vtable_set_random_seed,
            random_page_address: emulated_virtual_address_subspace_vtable_random_page_address,
            allocate_pages: emulated_virtual_address_subspace_vtable_allocate_pages,
            free_pages: emulated_virtual_address_subspace_vtable_free_pages,
            set_page_permissions: emulated_virtual_address_subspace_vtable_set_page_permissions,
            allocate_guard_region: emulated_virtual_address_subspace_vtable_allocate_guard_region,
            free_guard_region: emulated_virtual_address_subspace_vtable_free_guard_region,
            allocate_shared_pages: emulated_virtual_address_subspace_vtable_allocate_shared_pages,
            free_shared_pages: emulated_virtual_address_subspace_vtable_free_shared_pages,
            active_memory_protection_key: emulated_virtual_address_subspace_vtable_active_memory_protection_key,
            can_allocate_subspaces: emulated_virtual_address_subspace_vtable_can_allocate_subspaces,
            allocate_subspace: emulated_virtual_address_subspace_vtable_allocate_subspace,
            recommit_pages: emulated_virtual_address_subspace_vtable_recommit_pages,
            discard_system_pages: emulated_virtual_address_subspace_vtable_discard_system_pages,
            decommit_pages: emulated_virtual_address_subspace_vtable_decommit_pages,
            set_name: emulated_virtual_address_subspace_vtable_set_name,
        },
    },));

impl EmulatedVirtualAddressSubspace {
    pub unsafe fn destroy(this: *mut Self) {
        ((**((*this).parent_space as *const *const VirtualAddressSpaceVtable)).free_pages)(
            (*this).parent_space,
            VirtualAddressSpace::base(this as *const VirtualAddressSpace),
            (*this).mapped_size,
        );
        RegionAllocator::destroy(&raw mut (*this).region_allocator);
        Mutex::destroy(&raw mut (*this).mutex);
        VirtualAddressSpace::destroy(this as *mut VirtualAddressSpace);
    }

    pub unsafe fn allocate_pages(
        this: *mut Self,
        mut hint: usize,
        size: usize,
        alignment: usize,
        permissions: PagePermissions,
    ) -> usize {
        if hint == VirtualAddressSpace::NO_HINT || Self::mapped_region_contains(this, hint, size) {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
            // Attempt to find a region in the mapped region.
            let address =
                RegionAllocator::allocate_region_usize(&raw mut (*this).region_allocator, hint, size, alignment);
            if address != RegionAllocator::ALLOCATION_FAILURE {
                // Success. Only need to adjust the page permissions.
                if ((**((*this).parent_space as *const *const VirtualAddressSpaceVtable)).set_page_permissions)(
                    (*this).parent_space,
                    address,
                    size,
                    permissions as i32,
                ) {
                    return address;
                }
                // Probably ran out of memory, but still try to allocate in the unmapped
                // space.
                check_eq_3!(
                    size,
                    RegionAllocator::free_region(
                        &raw mut (*this).region_allocator,
                        address,
                        std::ptr::null_mut::<AddressRegion>()
                    ),
                    c"size == region_allocator_.FreeRegion(address)"
                );
            }
        }
        // No luck or hint is outside of the mapped region. Try to allocate pages in
        // the unmapped space using page allocation hints instead.
        if !Self::is_usable_size_for_unmapped_region(this, size) {
            return NULL_ADDRESS;
        }
        for _ in 0..MAX_ATTEMPTS {
            // If an unmapped region exists, it must cover at least 50% of the whole
            // space (unmapped + mapped region). Since we limit the size of allocation
            // to 50% of the unmapped region (see is_usable_size_for_unmapped_region), a
            // random page address has at least a 25% chance of being a usable base. As
            // such, this loop should usually terminate quickly.
            while !Self::unmapped_region_contains(this, hint, size) {
                hint = Self::random_page_address(this);
            }
            hint = round_down_usize(hint, alignment as isize);
            let result: usize = ((**((*this).parent_space as *const *const VirtualAddressSpaceVtable)).allocate_pages)(
                (*this).parent_space,
                hint,
                size,
                alignment,
                permissions as i32,
            );
            if Self::unmapped_region_contains(this, result, size) {
                return result;
            } else if result != 0 {
                ((**((*this).parent_space as *const *const VirtualAddressSpaceVtable)).free_pages)(
                    (*this).parent_space,
                    result,
                    size,
                );
            }
            // Retry at a different address.
            hint = Self::random_page_address(this);
        }
        NULL_ADDRESS
    }
}

impl EmulatedVirtualAddressSubspace {
    pub unsafe fn free_pages(this: *mut Self, address: usize, size: usize) {
        if Self::mapped_region_contains(this, address, size) {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
            check_eq_3!(
                size,
                RegionAllocator::free_region(
                    &raw mut (*this).region_allocator,
                    address,
                    std::ptr::null_mut::<AddressRegion>()
                ),
                c"size == region_allocator_.FreeRegion(address)"
            );
            check!(
                ((**((*this).parent_space as *const *const VirtualAddressSpaceVtable)).decommit_pages)(
                    (*this).parent_space,
                    address,
                    size
                ),
                c"parent_space_->DecommitPages(address, size)"
            );
        } else {
            ((**((*this).parent_space as *const *const VirtualAddressSpaceVtable)).free_pages)(
                (*this).parent_space,
                address,
                size,
            );
        }
    }

    pub unsafe fn allocate_shared_pages(
        this: *mut Self,
        mut hint: usize,
        size: usize,
        permissions: PagePermissions,
        handle: SharedMemoryHandle,
        offset: usize,
    ) -> usize {
        // Can only allocate shared pages in the unmapped region.
        if !Self::is_usable_size_for_unmapped_region(this, size) {
            return NULL_ADDRESS;
        }
        for _ in 0..ALLOCATE_SHARED_PAGES_MAX_ATTEMPTS {
            // See allocate_pages() for why this loop usually terminates quickly.
            while !Self::unmapped_region_contains(this, hint, size) {
                hint = Self::random_page_address(this);
            }
            let region: usize = ((**((*this).parent_space as *const *const VirtualAddressSpaceVtable))
                .allocate_shared_pages)(
                (*this).parent_space,
                hint,
                size,
                permissions as i32,
                rt::same_bytes(handle),
                offset,
            );
            if Self::unmapped_region_contains(this, region, size) {
                return region;
            } else if region != 0 {
                ((**((*this).parent_space as *const *const VirtualAddressSpaceVtable)).free_shared_pages)(
                    (*this).parent_space,
                    region,
                    size,
                );
            }
            hint = Self::random_page_address(this);
        }
        NULL_ADDRESS
    }
}

impl EmulatedVirtualAddressSubspace {
    pub unsafe fn free_shared_pages(this: *mut Self, address: usize, size: usize) {
        ((**((*this).parent_space as *const *const VirtualAddressSpaceVtable)).free_shared_pages)(
            (*this).parent_space,
            address,
            size,
        );
    }

    pub unsafe fn set_page_permissions(
        this: *mut Self,
        address: usize,
        size: usize,
        permissions: PagePermissions,
    ) -> bool {
        ((**((*this).parent_space as *const *const VirtualAddressSpaceVtable)).set_page_permissions)(
            (*this).parent_space,
            address,
            size,
            permissions as i32,
        )
    }

    pub unsafe fn allocate_guard_region(this: *mut Self, address: usize, size: usize) -> bool {
        if Self::mapped_region_contains(this, address, size) {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
            return RegionAllocator::allocate_region_at(
                &raw mut (*this).region_allocator,
                address,
                size,
                RegionState::Allocated,
            );
        }
        if !Self::unmapped_region_contains(this, address, size) {
            return false;
        }
        ((**((*this).parent_space as *const *const VirtualAddressSpaceVtable)).allocate_guard_region)(
            (*this).parent_space,
            address,
            size,
        )
    }

    pub unsafe fn free_guard_region(this: *mut Self, address: usize, size: usize) {
        if Self::mapped_region_contains(this, address, size) {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
            check_eq_3!(
                size,
                RegionAllocator::free_region(
                    &raw mut (*this).region_allocator,
                    address,
                    std::ptr::null_mut::<AddressRegion>()
                ),
                c"size == region_allocator_.FreeRegion(address)"
            );
        } else {
            ((**((*this).parent_space as *const *const VirtualAddressSpaceVtable)).free_guard_region)(
                (*this).parent_space,
                address,
                size,
            );
        }
    }

    pub unsafe fn recommit_pages(this: *mut Self, address: usize, size: usize, permissions: PagePermissions) -> bool {
        ((**((*this).parent_space as *const *const VirtualAddressSpaceVtable)).recommit_pages)(
            (*this).parent_space,
            address,
            size,
            permissions as i32,
        )
    }

    pub unsafe fn discard_system_pages(this: *mut Self, address: usize, size: usize) -> bool {
        ((**((*this).parent_space as *const *const VirtualAddressSpaceVtable)).discard_system_pages)(
            (*this).parent_space,
            address,
            size,
        )
    }

    pub unsafe fn decommit_pages(this: *mut Self, address: usize, size: usize) -> bool {
        ((**((*this).parent_space as *const *const VirtualAddressSpaceVtable)).decommit_pages)(
            (*this).parent_space,
            address,
            size,
        )
    }
}
