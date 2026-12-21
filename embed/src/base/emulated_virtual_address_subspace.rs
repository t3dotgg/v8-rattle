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
        unsafe extern "C" fn(*mut EmulatedVirtualAddressSubspace, usize, usize, usize, i32, usize, usize) -> u64,
    pub recommit_pages: unsafe extern "C" fn(*mut EmulatedVirtualAddressSubspace, usize, usize, i32) -> bool,
    pub discard_system_pages: unsafe extern "C" fn(*mut EmulatedVirtualAddressSubspace, usize, usize) -> bool,
    pub decommit_pages: unsafe extern "C" fn(*mut EmulatedVirtualAddressSubspace, usize, usize) -> bool,
    pub set_name: unsafe extern "C" fn(*mut EmulatedVirtualAddressSubspace, *const string) -> bool,
}

unsafe extern "C" fn emulated_virtual_address_subspace_vtable_destroy(p0: *mut EmulatedVirtualAddressSubspace) {
    (*p0).destroy()
}

unsafe extern "C" fn emulated_virtual_address_subspace_vtable_delete(p0: *mut EmulatedVirtualAddressSubspace) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn emulated_virtual_address_subspace_vtable_set_random_seed(
    p0: *mut EmulatedVirtualAddressSubspace,
    p1: isize,
) {
    (*p0).set_random_seed(p1)
}

unsafe extern "C" fn emulated_virtual_address_subspace_vtable_random_page_address(
    p0: *mut EmulatedVirtualAddressSubspace,
) -> usize {
    (*p0).random_page_address()
}

unsafe extern "C" fn emulated_virtual_address_subspace_vtable_allocate_pages(
    p0: *mut EmulatedVirtualAddressSubspace,
    p1: usize,
    p2: usize,
    p3: usize,
    p4: i32,
) -> usize {
    (*p0).allocate_pages(p1, p2, p3, PagePermissions::from_raw(p4))
}

unsafe extern "C" fn emulated_virtual_address_subspace_vtable_free_pages(
    p0: *mut EmulatedVirtualAddressSubspace,
    p1: usize,
    p2: usize,
) {
    (*p0).free_pages(p1, p2)
}

unsafe extern "C" fn emulated_virtual_address_subspace_vtable_set_page_permissions(
    p0: *mut EmulatedVirtualAddressSubspace,
    p1: usize,
    p2: usize,
    p3: i32,
) -> bool {
    (*p0).set_page_permissions(p1, p2, PagePermissions::from_raw(p3))
}

unsafe extern "C" fn emulated_virtual_address_subspace_vtable_allocate_guard_region(
    p0: *mut EmulatedVirtualAddressSubspace,
    p1: usize,
    p2: usize,
) -> bool {
    (*p0).allocate_guard_region(p1, p2)
}

unsafe extern "C" fn emulated_virtual_address_subspace_vtable_free_guard_region(
    p0: *mut EmulatedVirtualAddressSubspace,
    p1: usize,
    p2: usize,
) {
    (*p0).free_guard_region(p1, p2)
}

unsafe extern "C" fn emulated_virtual_address_subspace_vtable_allocate_shared_pages(
    p0: *mut EmulatedVirtualAddressSubspace,
    p1: usize,
    p2: usize,
    p3: i32,
    p4: u32,
    p5: usize,
) -> usize {
    (*p0).allocate_shared_pages(p1, p2, PagePermissions::from_raw(p3), rt::same_bytes(p4), p5)
}

unsafe extern "C" fn emulated_virtual_address_subspace_vtable_free_shared_pages(
    p0: *mut EmulatedVirtualAddressSubspace,
    p1: usize,
    p2: usize,
) {
    (*p0).free_shared_pages(p1, p2)
}

unsafe extern "C" fn emulated_virtual_address_subspace_vtable_active_memory_protection_key(
    p0: *mut EmulatedVirtualAddressSubspace,
) -> usize {
    rt::same_bytes((*p0).active_memory_protection_key())
}

unsafe extern "C" fn emulated_virtual_address_subspace_vtable_can_allocate_subspaces(
    p0: *mut EmulatedVirtualAddressSubspace,
) -> bool {
    (*p0).can_allocate_subspaces()
}

unsafe extern "C" fn emulated_virtual_address_subspace_vtable_allocate_subspace(
    p0: *mut EmulatedVirtualAddressSubspace,
    p1: usize,
    p2: usize,
    p3: usize,
    p4: i32,
    p5: usize,
    p6: usize,
) -> u64 {
    rt::same_bytes((*p0).allocate_subspace(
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
    (*p0).recommit_pages(p1, p2, PagePermissions::from_raw(p3))
}

unsafe extern "C" fn emulated_virtual_address_subspace_vtable_discard_system_pages(
    p0: *mut EmulatedVirtualAddressSubspace,
    p1: usize,
    p2: usize,
) -> bool {
    (*p0).discard_system_pages(p1, p2)
}

unsafe extern "C" fn emulated_virtual_address_subspace_vtable_decommit_pages(
    p0: *mut EmulatedVirtualAddressSubspace,
    p1: usize,
    p2: usize,
) -> bool {
    (*p0).decommit_pages(p1, p2)
}

unsafe extern "C" fn emulated_virtual_address_subspace_vtable_set_name(
    p0: *mut EmulatedVirtualAddressSubspace,
    p1: *const string,
) -> bool {
    Ptr::new(p0 as *mut VirtualAddressSpace).set_name(Ptr::new(p1))
}

pub static EMULATED_VIRTUAL_ADDRESS_SUBSPACE_VTABLE: rt::Const<(rt::VTable<EmulatedVirtualAddressSubspaceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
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
    pub unsafe fn destroy(&self) {
        ((*self.parent_space.cast::<Ptr<VirtualAddressSpaceVtable>>()).free_pages)(
            self.parent_space.raw(),
            self.base(),
            self.mapped_size,
        );
        self.region_allocator.destroy();
        self.mutex.destroy();
        VirtualAddressSpace::destroy(self);
    }

    pub unsafe fn allocate_pages(
        &self,
        mut hint: usize,
        size: usize,
        alignment: usize,
        permissions: PagePermissions,
    ) -> usize {
        if hint == VirtualAddressSpace::NO_HINT || self.mapped_region_contains(hint, size) {
            let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
            // Attempt to find a region in the mapped region.
            let address = self.region_allocator.allocate_region_usize(hint, size, alignment);
            if address != RegionAllocator::ALLOCATION_FAILURE {
                // Success. Only need to adjust the page permissions.
                if ((*self.parent_space.cast::<Ptr<VirtualAddressSpaceVtable>>()).set_page_permissions)(
                    self.parent_space.raw(),
                    address,
                    size,
                    permissions as i32,
                ) {
                    return address;
                }
                // Probably ran out of memory, but still try to allocate in the unmapped
                // space.
                check_eq!(
                    size,
                    self.region_allocator.free_region(address, Ptr::null()),
                    c"size == region_allocator_.FreeRegion(address)"
                );
            }
        }
        // No luck or hint is outside of the mapped region. Try to allocate pages in
        // the unmapped space using page allocation hints instead.
        if !self.is_usable_size_for_unmapped_region(size) {
            return NULL_ADDRESS;
        }
        for _ in 0..MAX_ATTEMPTS {
            // If an unmapped region exists, it must cover at least 50% of the whole
            // space (unmapped + mapped region). Since we limit the size of allocation
            // to 50% of the unmapped region (see is_usable_size_for_unmapped_region), a
            // random page address has at least a 25% chance of being a usable base. As
            // such, this loop should usually terminate quickly.
            while !self.unmapped_region_contains(hint, size) {
                hint = self.random_page_address();
            }
            hint = round_down_usize(hint, alignment as isize);
            let result: usize = ((*self.parent_space.cast::<Ptr<VirtualAddressSpaceVtable>>()).allocate_pages)(
                self.parent_space.raw(),
                hint,
                size,
                alignment,
                permissions as i32,
            );
            if self.unmapped_region_contains(result, size) {
                return result;
            } else if result != 0 {
                ((*self.parent_space.cast::<Ptr<VirtualAddressSpaceVtable>>()).free_pages)(
                    self.parent_space.raw(),
                    result,
                    size,
                );
            }
            // Retry at a different address.
            hint = self.random_page_address();
        }
        NULL_ADDRESS
    }
}

impl EmulatedVirtualAddressSubspace {
    pub unsafe fn free_pages(&self, address: usize, size: usize) {
        if self.mapped_region_contains(address, size) {
            let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
            check_eq!(
                size,
                self.region_allocator.free_region(address, Ptr::null()),
                c"size == region_allocator_.FreeRegion(address)"
            );
            check!(
                ((*self.parent_space.cast::<Ptr<VirtualAddressSpaceVtable>>()).decommit_pages)(
                    self.parent_space.raw(),
                    address,
                    size
                ),
                c"parent_space_->DecommitPages(address, size)"
            );
        } else {
            ((*self.parent_space.cast::<Ptr<VirtualAddressSpaceVtable>>()).free_pages)(
                self.parent_space.raw(),
                address,
                size,
            );
        }
    }

    pub unsafe fn allocate_shared_pages(
        &self,
        mut hint: usize,
        size: usize,
        permissions: PagePermissions,
        handle: SharedMemoryHandle,
        offset: usize,
    ) -> usize {
        // Can only allocate shared pages in the unmapped region.
        if !self.is_usable_size_for_unmapped_region(size) {
            return NULL_ADDRESS;
        }
        for _ in 0..ALLOCATE_SHARED_PAGES_MAX_ATTEMPTS {
            // See allocate_pages() for why this loop usually terminates quickly.
            while !self.unmapped_region_contains(hint, size) {
                hint = self.random_page_address();
            }
            let region: usize = ((*self.parent_space.cast::<Ptr<VirtualAddressSpaceVtable>>()).allocate_shared_pages)(
                self.parent_space.raw(),
                hint,
                size,
                permissions as i32,
                rt::same_bytes(handle),
                offset,
            );
            if self.unmapped_region_contains(region, size) {
                return region;
            } else if region != 0 {
                ((*self.parent_space.cast::<Ptr<VirtualAddressSpaceVtable>>()).free_shared_pages)(
                    self.parent_space.raw(),
                    region,
                    size,
                );
            }
            hint = self.random_page_address();
        }
        NULL_ADDRESS
    }
}

impl EmulatedVirtualAddressSubspace {
    pub unsafe fn free_shared_pages(&self, address: usize, size: usize) {
        ((*self.parent_space.cast::<Ptr<VirtualAddressSpaceVtable>>()).free_shared_pages)(
            self.parent_space.raw(),
            address,
            size,
        );
    }

    pub unsafe fn set_page_permissions(&self, address: usize, size: usize, permissions: PagePermissions) -> bool {
        ((*self.parent_space.cast::<Ptr<VirtualAddressSpaceVtable>>()).set_page_permissions)(
            self.parent_space.raw(),
            address,
            size,
            permissions as i32,
        )
    }

    pub unsafe fn allocate_guard_region(&self, address: usize, size: usize) -> bool {
        if self.mapped_region_contains(address, size) {
            let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
            return self.region_allocator.allocate_region_at(address, size, RegionState::Allocated);
        }
        if !self.unmapped_region_contains(address, size) {
            return false;
        }
        ((*self.parent_space.cast::<Ptr<VirtualAddressSpaceVtable>>()).allocate_guard_region)(
            self.parent_space.raw(),
            address,
            size,
        )
    }

    pub unsafe fn free_guard_region(&self, address: usize, size: usize) {
        if self.mapped_region_contains(address, size) {
            let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
            check_eq!(
                size,
                self.region_allocator.free_region(address, Ptr::null()),
                c"size == region_allocator_.FreeRegion(address)"
            );
        } else {
            ((*self.parent_space.cast::<Ptr<VirtualAddressSpaceVtable>>()).free_guard_region)(
                self.parent_space.raw(),
                address,
                size,
            );
        }
    }

    pub unsafe fn recommit_pages(&self, address: usize, size: usize, permissions: PagePermissions) -> bool {
        ((*self.parent_space.cast::<Ptr<VirtualAddressSpaceVtable>>()).recommit_pages)(
            self.parent_space.raw(),
            address,
            size,
            permissions as i32,
        )
    }

    pub unsafe fn discard_system_pages(&self, address: usize, size: usize) -> bool {
        ((*self.parent_space.cast::<Ptr<VirtualAddressSpaceVtable>>()).discard_system_pages)(
            self.parent_space.raw(),
            address,
            size,
        )
    }

    pub unsafe fn decommit_pages(&self, address: usize, size: usize) -> bool {
        ((*self.parent_space.cast::<Ptr<VirtualAddressSpaceVtable>>()).decommit_pages)(
            self.parent_space.raw(),
            address,
            size,
        )
    }
}
