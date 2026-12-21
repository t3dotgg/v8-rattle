// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/emulated-virtual-address-subspace.cc, src/base/emulated-virtual-address-subspace.h

use std::ptr;
use crate::include::v8_platform::{PagePermissions, SharedMemoryHandle, VirtualAddressSpace};
use crate::lib::memory::{default_delete, unique_ptr};
use crate::lib::optional::{NULLOPT, PlatformSharedMemoryHandle, optional_2};
use crate::lib::string::string;
use crate::src::base::logging::{check, check_eq, unimplemented};
use crate::src::base::macros::round_down_usize;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::region_allocator::{RegionAllocator, RegionState};
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::base::virtual_address_space::NULL_ADDRESS;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::base::bits::is_power_of_two_usize};

/// Emulates a virtual address subspace.
///
/// This class is (optionally) backed by a page allocation and emulates a virtual
/// address space that is potentially larger than that mapping. It generally
/// first attempts to satisfy page allocation requests from its backing mapping,
/// but will also attempt to obtain new page mappings inside the unmapped space
/// through page allocation hints if necessary.
///
/// Caveat: an emulated subspace violates the invariant that page allocations in
/// an address space will never end up inside a child space and so does not
/// provide the same security gurarantees.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmulatedVirtualAddressSubspace {
    pub base: VirtualAddressSpace,
    /// Size of the mapped region located at the beginning of this address space.
    pub mapped_size: usize,
    /// Pointer to the parent space from which the backing pages were allocated.
    /// Must be kept alive by the owner of this instance.
    pub parent_space: Ptr<VirtualAddressSpace>,
    /// Mutex guarding the non-threadsafe RegionAllocator and
    /// RandomNumberGenerator.
    pub mutex: Mutex,
    /// RegionAllocator to manage the page allocation and divide it into further
    /// regions as necessary.
    pub region_allocator: RegionAllocator,
    /// Random number generator for generating random addresses.
    pub rng: RandomNumberGenerator,
}

rt::derives!(EmulatedVirtualAddressSubspace, base: VirtualAddressSpace);

impl EmulatedVirtualAddressSubspace {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<EmulatedVirtualAddressSubspaceVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn active_memory_protection_key(&self) -> optional_2<i32> { optional_2::from_nullopt_t(NULLOPT) }

    #[inline]
    pub unsafe fn mapped_size(&self) -> usize { self.mapped_size }

    #[inline]
    pub unsafe fn unmapped_size(&self) -> usize { self.size().wrapping_sub(self.mapped_size) }

    #[inline]
    pub unsafe fn mapped_base(&self) -> usize { self.base() }

    #[inline]
    pub unsafe fn unmapped_base(&self) -> usize { self.base().wrapping_add(self.mapped_size) }

    #[inline]
    pub unsafe fn contains(
        &self,
        outer_start: usize,
        outer_size: usize,
        inner_start: usize,
        inner_size: usize,
    ) -> bool {
        inner_start >= outer_start && inner_start.wrapping_add(inner_size) <= outer_start.wrapping_add(outer_size)
    }

    #[inline]
    pub unsafe fn mapped_region_contains(&self, addr: usize, length: usize) -> bool {
        self.contains(self.mapped_base(), self.mapped_size(), addr, length)
    }

    #[inline]
    pub unsafe fn unmapped_region_contains(&self, addr: usize, length: usize) -> bool {
        self.contains(self.unmapped_base(), self.unmapped_size(), addr, length)
    }

    /// Helper function to define a limit for the size of allocations in the
    /// unmapped region. This limit makes it possible to estimate the expected
    /// runtime of some loops in the Allocate methods.
    #[inline]
    pub unsafe fn is_usable_size_for_unmapped_region(&self, size: usize) -> bool { size <= self.unmapped_size() / 2 }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmulatedVirtualAddressSubspaceVtable {
    pub destroy: unsafe fn(*mut EmulatedVirtualAddressSubspace),
    pub delete: unsafe fn(*mut EmulatedVirtualAddressSubspace),
    pub set_random_seed: unsafe fn(*mut EmulatedVirtualAddressSubspace, isize),
    pub random_page_address: unsafe fn(*mut EmulatedVirtualAddressSubspace) -> usize,
    pub allocate_pages: unsafe fn(*mut EmulatedVirtualAddressSubspace, usize, usize, usize, i32) -> usize,
    pub free_pages: unsafe fn(*mut EmulatedVirtualAddressSubspace, usize, usize),
    pub set_page_permissions: unsafe fn(*mut EmulatedVirtualAddressSubspace, usize, usize, i32) -> bool,
    pub allocate_guard_region: unsafe fn(*mut EmulatedVirtualAddressSubspace, usize, usize) -> bool,
    pub free_guard_region: unsafe fn(*mut EmulatedVirtualAddressSubspace, usize, usize),
    pub allocate_shared_pages: unsafe fn(*mut EmulatedVirtualAddressSubspace, usize, usize, i32, u32, usize) -> usize,
    pub free_shared_pages: unsafe fn(*mut EmulatedVirtualAddressSubspace, usize, usize),
    pub active_memory_protection_key: unsafe fn(*mut EmulatedVirtualAddressSubspace) -> optional_2<i32>,
    pub can_allocate_subspaces: unsafe fn(*mut EmulatedVirtualAddressSubspace) -> bool,
    pub allocate_subspace: unsafe fn(
        *mut EmulatedVirtualAddressSubspace,
        usize,
        usize,
        usize,
        i32,
        usize,
        usize,
    ) -> unique_ptr<VirtualAddressSpace, default_delete<VirtualAddressSpace>>,
    pub recommit_pages: unsafe fn(*mut EmulatedVirtualAddressSubspace, usize, usize, i32) -> bool,
    pub discard_system_pages: unsafe fn(*mut EmulatedVirtualAddressSubspace, usize, usize) -> bool,
    pub decommit_pages: unsafe fn(*mut EmulatedVirtualAddressSubspace, usize, usize) -> bool,
    pub set_name: unsafe fn(*mut EmulatedVirtualAddressSubspace, *const string) -> bool,
}

impl rt::Destroy for EmulatedVirtualAddressSubspace {
    #[inline(always)]
    unsafe fn destroy(this: *mut EmulatedVirtualAddressSubspace) { EmulatedVirtualAddressSubspace::destroy(&*this) }
}

#[cfg(not(feature = "libv8.so"))]
pub static EMULATED_VIRTUAL_ADDRESS_SUBSPACE_VTABLE: rt::Const<(rt::VTable<EmulatedVirtualAddressSubspaceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: EmulatedVirtualAddressSubspaceVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_random_seed: |p0, p1| unsafe { (*p0).set_random_seed(p1) },
            random_page_address: |p0| unsafe { (*p0).random_page_address() },
            allocate_pages: |p0, p1, p2, p3, p4| unsafe {
                (*p0).allocate_pages(p1, p2, p3, PagePermissions::from_raw(p4))
            },
            free_pages: |p0, p1, p2| unsafe { (*p0).free_pages(p1, p2) },
            set_page_permissions: |p0, p1, p2, p3| unsafe {
                (*p0).set_page_permissions(p1, p2, PagePermissions::from_raw(p3))
            },
            allocate_guard_region: |p0, p1, p2| unsafe { (*p0).allocate_guard_region(p1, p2) },
            free_guard_region: |p0, p1, p2| unsafe { (*p0).free_guard_region(p1, p2) },
            allocate_shared_pages: |p0, p1, p2, p3, p4, p5| unsafe {
                (*p0).allocate_shared_pages(p1, p2, PagePermissions::from_raw(p3), rt::same_bytes(p4), p5)
            },
            free_shared_pages: |p0, p1, p2| unsafe { (*p0).free_shared_pages(p1, p2) },
            active_memory_protection_key: |p0| unsafe { (*p0).active_memory_protection_key() },
            can_allocate_subspaces: |p0| unsafe { (*p0).can_allocate_subspaces() },
            allocate_subspace: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                (*p0).allocate_subspace(
                    p1,
                    p2,
                    p3,
                    PagePermissions::from_raw(p4),
                    rt::same_bytes(p5),
                    rt::same_bytes(p6),
                )
            },
            recommit_pages: |p0, p1, p2, p3| unsafe { (*p0).recommit_pages(p1, p2, PagePermissions::from_raw(p3)) },
            discard_system_pages: |p0, p1, p2| unsafe { (*p0).discard_system_pages(p1, p2) },
            decommit_pages: |p0, p1, p2| unsafe { (*p0).decommit_pages(p1, p2) },
            set_name: |p0, p1| unsafe { Ptr::new(p0 as *mut VirtualAddressSpace).set_name(Ptr::new(p1)) },
        },
    },));

impl EmulatedVirtualAddressSubspace {
    /// Construct an emulated virtual address subspace of the specified total size,
    /// potentially backed by a page allocation from the parent space. The newly
    /// created instance takes ownership of the page allocation (if any) and frees
    /// it during destruction.
    pub unsafe fn construct(
        &self,
        parent_space: Ptr<VirtualAddressSpace>,
        base: usize,
        mapped_size: usize,
        total_size: usize,
    ) {
        *self.p().cast::<VirtualAddressSpace>().m() = VirtualAddressSpace::new(
            parent_space.page_size(),
            parent_space.allocation_granularity(),
            base,
            total_size,
            parent_space.max_page_permissions(),
        );
        self.m().vptr = Ptr::new(rt::table!(EMULATED_VIRTUAL_ADDRESS_SUBSPACE_VTABLE));
        self.m().mapped_size = mapped_size;
        self.m().parent_space = parent_space;
        self.mutex.construct();
        self.region_allocator.construct(base, mapped_size, self.parent_space.page_size());
        self.rng.construct();
        // For simplicity, we currently require both the mapped and total size to be
        // a power of two. This simplifies some things later on, for example, random
        // addresses can be generated with a simply bitmask, and will then be inside
        // the unmapped space with a probability >= 50% (mapped size == unmapped
        // size) or never (mapped size == total size).
        rt::dcheck!(is_power_of_two_usize(mapped_size));
        rt::dcheck!(is_power_of_two_usize(total_size));
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn destroy(&self) {
        self.parent_space.free_pages(self.base(), self.mapped_size);
        self.region_allocator.destroy();
        self.mutex.destroy();
        VirtualAddressSpace::destroy(self);
    }

    pub unsafe fn set_random_seed(&self, seed: isize) {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        self.rng.set_seed(seed);
    }

    pub unsafe fn random_page_address(&self) -> usize {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        let addr = self.base().wrapping_add(rt::rem(self.rng.next_int64() as usize, self.size()));
        round_down_usize(addr, self.allocation_granularity() as isize)
    }

    #[cfg(not(feature = "libv8.so"))]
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
                if self.parent_space.set_page_permissions(address, size, permissions) {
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
            rt::dcheck!(self.unmapped_size() >= self.mapped_size());
            while !self.unmapped_region_contains(hint, size) {
                hint = self.random_page_address();
            }
            hint = round_down_usize(hint, alignment as isize);
            let result = self.parent_space.allocate_pages(hint, size, alignment, permissions);
            if self.unmapped_region_contains(result, size) {
                return result;
            } else if result != 0 {
                self.parent_space.free_pages(result, size);
            }
            // Retry at a different address.
            hint = self.random_page_address();
        }
        NULL_ADDRESS
    }
}

pub const MAX_ATTEMPTS: i32 = 10;

#[cfg(not(feature = "libv8.so"))]
impl EmulatedVirtualAddressSubspace {
    pub unsafe fn free_pages(&self, address: usize, size: usize) {
        if self.mapped_region_contains(address, size) {
            let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
            check_eq!(
                size,
                self.region_allocator.free_region(address, Ptr::null()),
                c"size == region_allocator_.FreeRegion(address)"
            );
            check!(self.parent_space.decommit_pages(address, size), c"parent_space_->DecommitPages(address, size)");
        } else {
            rt::dcheck!(self.unmapped_region_contains(address, size));
            self.parent_space.free_pages(address, size);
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
            rt::dcheck!(self.unmapped_size() >= self.mapped_size());
            while !self.unmapped_region_contains(hint, size) {
                hint = self.random_page_address();
            }
            let region = self.parent_space.allocate_shared_pages(hint, size, permissions, handle, offset);
            if self.unmapped_region_contains(region, size) {
                return region;
            } else if region != 0 {
                self.parent_space.free_shared_pages(region, size);
            }
            hint = self.random_page_address();
        }
        NULL_ADDRESS
    }
}

pub const ALLOCATE_SHARED_PAGES_MAX_ATTEMPTS: i32 = 10;

impl EmulatedVirtualAddressSubspace {
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn free_shared_pages(&self, address: usize, size: usize) {
        rt::dcheck!(self.unmapped_region_contains(address, size));
        self.parent_space.free_shared_pages(address, size);
    }

    // DCHECK(Contains(address, size));
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn set_page_permissions(&self, address: usize, size: usize, permissions: PagePermissions) -> bool {
        self.parent_space.set_page_permissions(address, size, permissions)
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn allocate_guard_region(&self, address: usize, size: usize) -> bool {
        if self.mapped_region_contains(address, size) {
            let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
            return self.region_allocator.allocate_region_at(address, size, RegionState::Allocated);
        }
        if !self.unmapped_region_contains(address, size) {
            return false;
        }
        self.parent_space.allocate_guard_region(address, size)
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn free_guard_region(&self, address: usize, size: usize) {
        if self.mapped_region_contains(address, size) {
            let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
            check_eq!(
                size,
                self.region_allocator.free_region(address, Ptr::null()),
                c"size == region_allocator_.FreeRegion(address)"
            );
        } else {
            rt::dcheck!(self.unmapped_region_contains(address, size));
            self.parent_space.free_guard_region(address, size);
        }
    }

    pub unsafe fn can_allocate_subspaces(&self) -> bool {
        // This is not supported, mostly because it's not (yet) needed in practice.
        false
    }

    pub unsafe fn allocate_subspace(
        &self,
        hint: usize,
        size: usize,
        alignment: usize,
        max_page_permissions: PagePermissions,
        key: optional_2<i32>,
        handle: PlatformSharedMemoryHandle,
    ) -> unique_ptr<VirtualAddressSpace, default_delete<VirtualAddressSpace>> {
        unimplemented!()
    }

    // DCHECK(Contains(address, size));
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn recommit_pages(&self, address: usize, size: usize, permissions: PagePermissions) -> bool {
        self.parent_space.recommit_pages(address, size, permissions)
    }

    // DCHECK(Contains(address, size));
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn discard_system_pages(&self, address: usize, size: usize) -> bool {
        self.parent_space.dyn_discard_system_pages(address, size)
    }

    // DCHECK(Contains(address, size));
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn decommit_pages(&self, address: usize, size: usize) -> bool {
        self.parent_space.decommit_pages(address, size)
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/base/emulated_virtual_address_subspace.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
