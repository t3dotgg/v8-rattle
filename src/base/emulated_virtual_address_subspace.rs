// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/emulated-virtual-address-subspace.cc, src/base/emulated-virtual-address-subspace.h

use crate::include::v8_platform::{PagePermissions, SharedMemoryHandle, VirtualAddressSpace, VirtualAddressSpaceVtable};
use crate::lib::memory::UniquePtrVirtualAddressSpace;
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::string::basic_string;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::logging::{check, check_eq_3, unimplemented};
use crate::src::base::macros::round_down_usize;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::region_allocator::{RegionAllocator, RegionState};
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::base::virtual_address_space::NULL_ADDRESS;

/// *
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
    pub parent_space: *mut VirtualAddressSpace,
    /// Mutex guarding the non-threadsafe RegionAllocator and
    /// RandomNumberGenerator.
    pub mutex: Mutex,
    /// RegionAllocator to manage the page allocation and divide it into further
    /// regions as necessary.
    pub region_allocator: RegionAllocator,
    /// Random number generator for generating random addresses.
    pub rng: RandomNumberGenerator,
}

impl EmulatedVirtualAddressSubspace {
    #[inline]
    pub unsafe fn active_memory_protection_key(this: *mut Self) -> optional<i32> {
        optional::<i32>::from_nullopt_t_nullopt_t(NULLOPT)
    }

    #[inline]
    pub unsafe fn mapped_size(this: *const Self) -> usize { (*this).mapped_size }

    #[inline]
    pub unsafe fn unmapped_size(this: *const Self) -> usize {
        VirtualAddressSpace::size(this as *const VirtualAddressSpace).wrapping_sub((*this).mapped_size)
    }

    #[inline]
    pub unsafe fn mapped_base(this: *const Self) -> usize {
        VirtualAddressSpace::base(this as *const VirtualAddressSpace)
    }

    #[inline]
    pub unsafe fn unmapped_base(this: *const Self) -> usize {
        VirtualAddressSpace::base(this as *const VirtualAddressSpace).wrapping_add((*this).mapped_size)
    }

    #[inline]
    pub unsafe fn contains(
        this: *const Self,
        outer_start: usize,
        outer_size: usize,
        inner_start: usize,
        inner_size: usize,
    ) -> bool {
        inner_start >= outer_start && inner_start.wrapping_add(inner_size) <= outer_start.wrapping_add(outer_size)
    }

    #[inline]
    pub unsafe fn mapped_region_contains(this: *const Self, addr: usize, length: usize) -> bool {
        Self::contains(this, Self::mapped_base(this), Self::mapped_size(this), addr, length)
    }

    #[inline]
    pub unsafe fn unmapped_region_contains(this: *const Self, addr: usize, length: usize) -> bool {
        Self::contains(this, Self::unmapped_base(this), Self::unmapped_size(this), addr, length)
    }

    /// Helper function to define a limit for the size of allocations in the
    /// unmapped region. This limit makes it possible to estimate the expected
    /// runtime of some loops in the Allocate methods.
    #[inline]
    pub unsafe fn is_usable_size_for_unmapped_region(this: *const Self, size: usize) -> bool {
        size <= Self::unmapped_size(this) / 2
    }
}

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
    pub active_memory_protection_key: unsafe fn(*mut EmulatedVirtualAddressSubspace) -> optional<i32>,
    pub can_allocate_subspaces: unsafe fn(*mut EmulatedVirtualAddressSubspace) -> bool,
    pub allocate_subspace: unsafe fn(
        *mut EmulatedVirtualAddressSubspace,
        usize,
        usize,
        usize,
        i32,
        usize,
        usize,
    ) -> UniquePtrVirtualAddressSpace,
    pub recommit_pages: unsafe fn(*mut EmulatedVirtualAddressSubspace, usize, usize, i32) -> bool,
    pub discard_system_pages: unsafe fn(*mut EmulatedVirtualAddressSubspace, usize, usize) -> bool,
    pub decommit_pages: unsafe fn(*mut EmulatedVirtualAddressSubspace, usize, usize) -> bool,
    pub set_name: unsafe fn(*mut EmulatedVirtualAddressSubspace, *const basic_string<i8>) -> bool,
}

impl rt::Destroy for EmulatedVirtualAddressSubspace {
    #[inline(always)]
    unsafe fn destroy(this: *mut EmulatedVirtualAddressSubspace) { EmulatedVirtualAddressSubspace::destroy(this) }
}

pub static EMULATED_VIRTUAL_ADDRESS_SUBSPACE_VTABLE: rt::Const<(rt::VTable<EmulatedVirtualAddressSubspaceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: EmulatedVirtualAddressSubspaceVtable {
            destroy: EmulatedVirtualAddressSubspace::destroy,
            delete: |p0| unsafe {
                EmulatedVirtualAddressSubspace::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_random_seed: EmulatedVirtualAddressSubspace::set_random_seed,
            random_page_address: EmulatedVirtualAddressSubspace::random_page_address,
            allocate_pages: |p0, p1, p2, p3, p4| unsafe {
                EmulatedVirtualAddressSubspace::allocate_pages(p0, p1, p2, p3, PagePermissions::page_permissions(p4))
            },
            free_pages: EmulatedVirtualAddressSubspace::free_pages,
            set_page_permissions: |p0, p1, p2, p3| unsafe {
                EmulatedVirtualAddressSubspace::set_page_permissions(p0, p1, p2, PagePermissions::page_permissions(p3))
            },
            allocate_guard_region: EmulatedVirtualAddressSubspace::allocate_guard_region,
            free_guard_region: EmulatedVirtualAddressSubspace::free_guard_region,
            allocate_shared_pages: |p0, p1, p2, p3, p4, p5| unsafe {
                EmulatedVirtualAddressSubspace::allocate_shared_pages(
                    p0,
                    p1,
                    p2,
                    PagePermissions::page_permissions(p3),
                    rt::same_bytes(p4),
                    p5,
                )
            },
            free_shared_pages: EmulatedVirtualAddressSubspace::free_shared_pages,
            active_memory_protection_key: EmulatedVirtualAddressSubspace::active_memory_protection_key,
            can_allocate_subspaces: EmulatedVirtualAddressSubspace::can_allocate_subspaces,
            allocate_subspace: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                EmulatedVirtualAddressSubspace::allocate_subspace(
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
                EmulatedVirtualAddressSubspace::recommit_pages(p0, p1, p2, PagePermissions::page_permissions(p3))
            },
            discard_system_pages: EmulatedVirtualAddressSubspace::discard_system_pages,
            decommit_pages: EmulatedVirtualAddressSubspace::decommit_pages,
            set_name: |p0, p1| unsafe { VirtualAddressSpace::set_name(p0 as *mut VirtualAddressSpace, p1) },
        },
    },));

impl EmulatedVirtualAddressSubspace {
    /// Construct an emulated virtual address subspace of the specified total size,
    /// potentially backed by a page allocation from the parent space. The newly
    /// created instance takes ownership of the page allocation (if any) and frees
    /// it during destruction.
    pub unsafe fn construct(
        this: *mut Self,
        parent_space: *mut VirtualAddressSpace,
        base: usize,
        mapped_size: usize,
        total_size: usize,
    ) {
        *(this as *mut VirtualAddressSpace) = VirtualAddressSpace::new(
            VirtualAddressSpace::page_size(parent_space),
            VirtualAddressSpace::allocation_granularity(parent_space),
            base,
            total_size,
            VirtualAddressSpace::max_page_permissions(parent_space),
        );
        (*this).base.vptr = &raw const EMULATED_VIRTUAL_ADDRESS_SUBSPACE_VTABLE.0.0.slots as *const rt::Table;
        (*this).mapped_size = mapped_size;
        (*this).parent_space = parent_space;
        Mutex::construct(&raw mut (*this).mutex);
        RegionAllocator::construct(
            &raw mut (*this).region_allocator,
            base,
            mapped_size,
            VirtualAddressSpace::page_size((*this).parent_space),
        );
        RandomNumberGenerator::construct(&raw mut (*this).rng);
        // For simplicity, we currently require both the mapped and total size to be
        // a power of two. This simplifies some things later on, for example, random
        // addresses can be generated with a simply bitmask, and will then be inside
        // the unmapped space with a probability >= 50% (mapped size == unmapped
        // size) or never (mapped size == total size).
    }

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

    pub unsafe fn set_random_seed(this: *mut Self, seed: isize) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        RandomNumberGenerator::set_seed(&raw mut (*this).rng, seed);
    }

    pub unsafe fn random_page_address(this: *mut Self) -> usize {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        let addr = VirtualAddressSpace::base(this as *const VirtualAddressSpace).wrapping_add(rt::rem(
            RandomNumberGenerator::next_int64(&raw mut (*this).rng) as usize,
            VirtualAddressSpace::size(this as *const VirtualAddressSpace),
        ));
        round_down_usize(addr, VirtualAddressSpace::allocation_granularity(this as *const VirtualAddressSpace) as isize)
    }

    pub unsafe fn allocate_pages(
        this: *mut Self,
        mut hint: usize,
        size: usize,
        alignment: usize,
        permissions: PagePermissions,
    ) -> usize {
        if hint == VirtualAddressSpace::NO_HINT || Self::mapped_region_contains(this, hint, size) {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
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

pub const MAX_ATTEMPTS: i32 = 10;

impl EmulatedVirtualAddressSubspace {
    pub unsafe fn free_pages(this: *mut Self, address: usize, size: usize) {
        if Self::mapped_region_contains(this, address, size) {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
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

pub const ALLOCATE_SHARED_PAGES_MAX_ATTEMPTS: i32 = 10;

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
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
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
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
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

    pub unsafe fn can_allocate_subspaces(this: *mut Self) -> bool {
        // This is not supported, mostly because it's not (yet) needed in practice.
        false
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
        unimplemented!()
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
