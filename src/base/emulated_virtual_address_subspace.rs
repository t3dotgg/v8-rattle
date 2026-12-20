// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/emulated-virtual-address-subspace.cc, src/base/emulated-virtual-address-subspace.h

use crate::include::v8_platform::{PagePermissions, SharedMemoryHandle, VirtualAddressSpace, VirtualAddressSpace_vtable};
use crate::lib::__memory::unique_ptr::unique_ptr_VirtualAddressSpace;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::string::basic_string;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::logging::{CmpEQImpl_usize_usize, FatalNoSecurityImpact, V8_Fatal, kUnimplementedCodeMessage};
use crate::src::base::macros::RoundDown_usize;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::region_allocator::{RegionAllocator, region_allocator_region_state};
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::base::virtual_address_space::kNullAddress;

impl EmulatedVirtualAddressSubspace {
    /// Construct an emulated virtual address subspace of the specified total size,
    /// potentially backed by a page allocation from the parent space. The newly
    /// created instance takes ownership of the page allocation (if any) and frees
    /// it during destruction.
    pub unsafe fn ctor(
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
        (*this).base.vptr = &raw const EmulatedVirtualAddressSubspace_VTABLE.0.0.slots as *const rt::Table;
        (*this).mapped_size_ = mapped_size;
        (*this).parent_space_ = parent_space;
        Mutex::ctor(&raw mut (*this).mutex_);
        RegionAllocator::ctor(
            &raw mut (*this).region_allocator_,
            base,
            mapped_size,
            VirtualAddressSpace::page_size((*this).parent_space_),
        );
        RandomNumberGenerator::ctor(&raw mut (*this).rng_);
        // For simplicity, we currently require both the mapped and total size to be
        // a power of two. This simplifies some things later on, for example, random
        // addresses can be generated with a simply bitmask, and will then be inside
        // the unmapped space with a probability >= 50% (mapped size == unmapped
        // size) or never (mapped size == total size).
    }

    pub unsafe fn dtor(this: *mut Self) {
        ((**((*this).parent_space_ as *const *const VirtualAddressSpace_vtable)).FreePages)(
            (*this).parent_space_,
            VirtualAddressSpace::base(this as *const VirtualAddressSpace),
            (*this).mapped_size_,
        );
        RegionAllocator::dtor(&raw mut (*this).region_allocator_);
        Mutex::dtor(&raw mut (*this).mutex_);
        VirtualAddressSpace::dtor(this as *mut VirtualAddressSpace);
    }

    pub unsafe fn SetRandomSeed(this: *mut Self, seed: isize) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        RandomNumberGenerator::SetSeed(&raw mut (*this).rng_, seed);
    }

    pub unsafe fn RandomPageAddress(this: *mut Self) -> usize {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        let addr = VirtualAddressSpace::base(this as *const VirtualAddressSpace).wrapping_add(rt::rem(
            RandomNumberGenerator::NextInt64(&raw mut (*this).rng_) as usize,
            VirtualAddressSpace::size(this as *const VirtualAddressSpace),
        ));
        RoundDown_usize(addr, VirtualAddressSpace::allocation_granularity(this as *const VirtualAddressSpace) as isize)
    }

    pub unsafe fn AllocatePages(
        this: *mut Self,
        mut hint: usize,
        size: usize,
        alignment: usize,
        permissions: PagePermissions,
    ) -> usize {
        if hint == VirtualAddressSpace::kNoHint || Self::MappedRegionContains(this, hint, size) {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
            // Attempt to find a region in the mapped region.
            let address =
                RegionAllocator::AllocateRegion_usize(&raw mut (*this).region_allocator_, hint, size, alignment);
            if address != RegionAllocator::kAllocationFailure {
                // Success. Only need to adjust the page permissions.
                if ((**((*this).parent_space_ as *const *const VirtualAddressSpace_vtable)).SetPagePermissions)(
                    (*this).parent_space_,
                    address,
                    size,
                    permissions,
                ) {
                    return address;
                }
                // Probably ran out of memory, but still try to allocate in the unmapped
                // space.
                let _cmp = CmpEQImpl_usize_usize(
                    size,
                    RegionAllocator::FreeRegion(
                        &raw mut (*this).region_allocator_,
                        address,
                        std::ptr::null_mut::<AddressRegion>(),
                    ),
                );
                rt::check!(_cmp, V8_Fatal, c"size == region_allocator_.FreeRegion(address)");
            }
        }
        // No luck or hint is outside of the mapped region. Try to allocate pages in
        // the unmapped space using page allocation hints instead.
        if !Self::IsUsableSizeForUnmappedRegion(this, size) {
            return kNullAddress;
        }
        for _ in 0..EmulatedVirtualAddressSubspace_AllocatePages_kMaxAttempts {
            // If an unmapped region exists, it must cover at least 50% of the whole
            // space (unmapped + mapped region). Since we limit the size of allocation
            // to 50% of the unmapped region (see IsUsableSizeForUnmappedRegion), a
            // random page address has at least a 25% chance of being a usable base. As
            // such, this loop should usually terminate quickly.
            while !Self::UnmappedRegionContains(this, hint, size) {
                hint = Self::RandomPageAddress(this);
            }
            hint = RoundDown_usize(hint, alignment as isize);
            let result: usize = ((**((*this).parent_space_ as *const *const VirtualAddressSpace_vtable)).AllocatePages)(
                (*this).parent_space_,
                hint,
                size,
                alignment,
                permissions,
            );
            if Self::UnmappedRegionContains(this, result, size) {
                return result;
            } else if result != 0 {
                ((**((*this).parent_space_ as *const *const VirtualAddressSpace_vtable)).FreePages)(
                    (*this).parent_space_,
                    result,
                    size,
                );
            }
            // Retry at a different address.
            hint = Self::RandomPageAddress(this);
        }
        kNullAddress
    }
}

pub const EmulatedVirtualAddressSubspace_AllocatePages_kMaxAttempts: i32 = 10;

impl EmulatedVirtualAddressSubspace {
    pub unsafe fn FreePages(this: *mut Self, address: usize, size: usize) {
        if Self::MappedRegionContains(this, address, size) {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
            let _cmp = CmpEQImpl_usize_usize(
                size,
                RegionAllocator::FreeRegion(
                    &raw mut (*this).region_allocator_,
                    address,
                    std::ptr::null_mut::<AddressRegion>(),
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"size == region_allocator_.FreeRegion(address)");
            rt::check!(
                ((**((*this).parent_space_ as *const *const VirtualAddressSpace_vtable)).DecommitPages)(
                    (*this).parent_space_,
                    address,
                    size
                ),
                V8_Fatal,
                c"parent_space_->DecommitPages(address, size)"
            );
        } else {
            ((**((*this).parent_space_ as *const *const VirtualAddressSpace_vtable)).FreePages)(
                (*this).parent_space_,
                address,
                size,
            );
        }
    }

    pub unsafe fn AllocateSharedPages(
        this: *mut Self,
        mut hint: usize,
        size: usize,
        permissions: PagePermissions,
        handle: SharedMemoryHandle,
        offset: usize,
    ) -> usize {
        // Can only allocate shared pages in the unmapped region.
        if !Self::IsUsableSizeForUnmappedRegion(this, size) {
            return kNullAddress;
        }
        for _ in 0..EmulatedVirtualAddressSubspace_AllocateSharedPages_kMaxAttempts {
            // See AllocatePages() for why this loop usually terminates quickly.
            while !Self::UnmappedRegionContains(this, hint, size) {
                hint = Self::RandomPageAddress(this);
            }
            let region: usize = ((**((*this).parent_space_ as *const *const VirtualAddressSpace_vtable))
                .AllocateSharedPages)(
                (*this).parent_space_, hint, size, permissions, rt::same_bytes(handle), offset
            );
            if Self::UnmappedRegionContains(this, region, size) {
                return region;
            } else if region != 0 {
                ((**((*this).parent_space_ as *const *const VirtualAddressSpace_vtable)).FreeSharedPages)(
                    (*this).parent_space_,
                    region,
                    size,
                );
            }
            hint = Self::RandomPageAddress(this);
        }
        kNullAddress
    }
}

pub const EmulatedVirtualAddressSubspace_AllocateSharedPages_kMaxAttempts: i32 = 10;

impl EmulatedVirtualAddressSubspace {
    pub unsafe fn FreeSharedPages(this: *mut Self, address: usize, size: usize) {
        ((**((*this).parent_space_ as *const *const VirtualAddressSpace_vtable)).FreeSharedPages)(
            (*this).parent_space_,
            address,
            size,
        );
    }

    pub unsafe fn SetPagePermissions(
        this: *mut Self,
        address: usize,
        size: usize,
        permissions: PagePermissions,
    ) -> bool {
        ((**((*this).parent_space_ as *const *const VirtualAddressSpace_vtable)).SetPagePermissions)(
            (*this).parent_space_,
            address,
            size,
            permissions,
        )
    }

    pub unsafe fn AllocateGuardRegion(this: *mut Self, address: usize, size: usize) -> bool {
        if Self::MappedRegionContains(this, address, size) {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
            return RegionAllocator::AllocateRegionAt(
                &raw mut (*this).region_allocator_,
                address,
                size,
                region_allocator_region_state::kAllocated,
            );
        }
        if !Self::UnmappedRegionContains(this, address, size) {
            return false;
        }
        ((**((*this).parent_space_ as *const *const VirtualAddressSpace_vtable)).AllocateGuardRegion)(
            (*this).parent_space_,
            address,
            size,
        )
    }

    pub unsafe fn FreeGuardRegion(this: *mut Self, address: usize, size: usize) {
        if Self::MappedRegionContains(this, address, size) {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
            let _cmp = CmpEQImpl_usize_usize(
                size,
                RegionAllocator::FreeRegion(
                    &raw mut (*this).region_allocator_,
                    address,
                    std::ptr::null_mut::<AddressRegion>(),
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"size == region_allocator_.FreeRegion(address)");
        } else {
            ((**((*this).parent_space_ as *const *const VirtualAddressSpace_vtable)).FreeGuardRegion)(
                (*this).parent_space_,
                address,
                size,
            );
        }
    }

    pub unsafe fn CanAllocateSubspaces(this: *mut Self) -> bool {
        // This is not supported, mostly because it's not (yet) needed in practice.
        false
    }

    pub unsafe fn AllocateSubspace(
        this: *mut Self,
        hint: usize,
        size: usize,
        alignment: usize,
        max_page_permissions: PagePermissions,
        key: __Cr_optional_15d95<i32>,
        handle: __Cr_optional_15d95<SharedMemoryHandle>,
    ) -> unique_ptr_VirtualAddressSpace {
        FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!())
    }

    pub unsafe fn RecommitPages(this: *mut Self, address: usize, size: usize, permissions: PagePermissions) -> bool {
        ((**((*this).parent_space_ as *const *const VirtualAddressSpace_vtable)).RecommitPages)(
            (*this).parent_space_,
            address,
            size,
            permissions,
        )
    }

    pub unsafe fn DiscardSystemPages(this: *mut Self, address: usize, size: usize) -> bool {
        ((**((*this).parent_space_ as *const *const VirtualAddressSpace_vtable)).DiscardSystemPages)(
            (*this).parent_space_,
            address,
            size,
        )
    }

    pub unsafe fn DecommitPages(this: *mut Self, address: usize, size: usize) -> bool {
        ((**((*this).parent_space_ as *const *const VirtualAddressSpace_vtable)).DecommitPages)(
            (*this).parent_space_,
            address,
            size,
        )
    }
}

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
    pub mapped_size_: usize,
    /// Pointer to the parent space from which the backing pages were allocated.
    /// Must be kept alive by the owner of this instance.
    pub parent_space_: *mut VirtualAddressSpace,
    /// Mutex guarding the non-threadsafe RegionAllocator and
    /// RandomNumberGenerator.
    pub mutex_: Mutex,
    /// RegionAllocator to manage the page allocation and divide it into further
    /// regions as necessary.
    pub region_allocator_: RegionAllocator,
    /// Random number generator for generating random addresses.
    pub rng_: RandomNumberGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmulatedVirtualAddressSubspace_vtable {
    pub destroy: unsafe fn(*mut EmulatedVirtualAddressSubspace),
    pub delete: unsafe fn(*mut EmulatedVirtualAddressSubspace),
    pub SetRandomSeed: unsafe fn(*mut EmulatedVirtualAddressSubspace, isize),
    pub RandomPageAddress: unsafe fn(*mut EmulatedVirtualAddressSubspace) -> usize,
    pub AllocatePages: unsafe fn(*mut EmulatedVirtualAddressSubspace, usize, usize, usize, PagePermissions) -> usize,
    pub FreePages: unsafe fn(*mut EmulatedVirtualAddressSubspace, usize, usize),
    pub SetPagePermissions: unsafe fn(*mut EmulatedVirtualAddressSubspace, usize, usize, PagePermissions) -> bool,
    pub AllocateGuardRegion: unsafe fn(*mut EmulatedVirtualAddressSubspace, usize, usize) -> bool,
    pub FreeGuardRegion: unsafe fn(*mut EmulatedVirtualAddressSubspace, usize, usize),
    pub AllocateSharedPages:
        unsafe fn(*mut EmulatedVirtualAddressSubspace, usize, usize, PagePermissions, u32, usize) -> usize,
    pub FreeSharedPages: unsafe fn(*mut EmulatedVirtualAddressSubspace, usize, usize),
    pub ActiveMemoryProtectionKey: unsafe fn(*mut EmulatedVirtualAddressSubspace) -> __Cr_optional_15d95<i32>,
    pub CanAllocateSubspaces: unsafe fn(*mut EmulatedVirtualAddressSubspace) -> bool,
    pub AllocateSubspace: unsafe fn(
        *mut EmulatedVirtualAddressSubspace,
        usize,
        usize,
        usize,
        PagePermissions,
        usize,
        usize,
    ) -> unique_ptr_VirtualAddressSpace,
    pub RecommitPages: unsafe fn(*mut EmulatedVirtualAddressSubspace, usize, usize, PagePermissions) -> bool,
    pub DiscardSystemPages: unsafe fn(*mut EmulatedVirtualAddressSubspace, usize, usize) -> bool,
    pub DecommitPages: unsafe fn(*mut EmulatedVirtualAddressSubspace, usize, usize) -> bool,
    pub SetName: unsafe fn(*mut EmulatedVirtualAddressSubspace, *const basic_string<i8>) -> bool,
}

impl rt::Destroy for EmulatedVirtualAddressSubspace {
    #[inline(always)]
    unsafe fn destroy(this: *mut EmulatedVirtualAddressSubspace) { EmulatedVirtualAddressSubspace::dtor(this) }
}

pub static EmulatedVirtualAddressSubspace_VTABLE: rt::Const<(rt::VTable<EmulatedVirtualAddressSubspace_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: EmulatedVirtualAddressSubspace_vtable {
            destroy: EmulatedVirtualAddressSubspace::dtor,
            delete: |p0| unsafe {
                EmulatedVirtualAddressSubspace::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetRandomSeed: EmulatedVirtualAddressSubspace::SetRandomSeed,
            RandomPageAddress: EmulatedVirtualAddressSubspace::RandomPageAddress,
            AllocatePages: EmulatedVirtualAddressSubspace::AllocatePages,
            FreePages: EmulatedVirtualAddressSubspace::FreePages,
            SetPagePermissions: EmulatedVirtualAddressSubspace::SetPagePermissions,
            AllocateGuardRegion: EmulatedVirtualAddressSubspace::AllocateGuardRegion,
            FreeGuardRegion: EmulatedVirtualAddressSubspace::FreeGuardRegion,
            AllocateSharedPages: |p0, p1, p2, p3, p4, p5| unsafe {
                EmulatedVirtualAddressSubspace::AllocateSharedPages(p0, p1, p2, p3, rt::same_bytes(p4), p5)
            },
            FreeSharedPages: EmulatedVirtualAddressSubspace::FreeSharedPages,
            ActiveMemoryProtectionKey: EmulatedVirtualAddressSubspace::ActiveMemoryProtectionKey,
            CanAllocateSubspaces: EmulatedVirtualAddressSubspace::CanAllocateSubspaces,
            AllocateSubspace: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                EmulatedVirtualAddressSubspace::AllocateSubspace(
                    p0,
                    p1,
                    p2,
                    p3,
                    p4,
                    rt::same_bytes(p5),
                    rt::same_bytes(p6),
                )
            },
            RecommitPages: EmulatedVirtualAddressSubspace::RecommitPages,
            DiscardSystemPages: EmulatedVirtualAddressSubspace::DiscardSystemPages,
            DecommitPages: EmulatedVirtualAddressSubspace::DecommitPages,
            SetName: |p0, p1| unsafe { VirtualAddressSpace::SetName(p0 as *mut VirtualAddressSpace, p1) },
        },
    },));

impl EmulatedVirtualAddressSubspace {
    #[inline]
    pub unsafe fn ActiveMemoryProtectionKey(this: *mut Self) -> __Cr_optional_15d95<i32> {
        __Cr_optional_15d95::<i32>::__Cr_new_nullopt_t_f52e7(nullopt)
    }

    #[inline]
    pub unsafe fn mapped_size(this: *const Self) -> usize { (*this).mapped_size_ }

    #[inline]
    pub unsafe fn unmapped_size(this: *const Self) -> usize {
        VirtualAddressSpace::size(this as *const VirtualAddressSpace).wrapping_sub((*this).mapped_size_)
    }

    #[inline]
    pub unsafe fn mapped_base(this: *const Self) -> usize {
        VirtualAddressSpace::base(this as *const VirtualAddressSpace)
    }

    #[inline]
    pub unsafe fn unmapped_base(this: *const Self) -> usize {
        VirtualAddressSpace::base(this as *const VirtualAddressSpace).wrapping_add((*this).mapped_size_)
    }

    #[inline]
    pub unsafe fn Contains(
        this: *const Self,
        outer_start: usize,
        outer_size: usize,
        inner_start: usize,
        inner_size: usize,
    ) -> bool {
        inner_start >= outer_start && inner_start.wrapping_add(inner_size) <= outer_start.wrapping_add(outer_size)
    }

    #[inline]
    pub unsafe fn MappedRegionContains(this: *const Self, addr: usize, length: usize) -> bool {
        Self::Contains(this, Self::mapped_base(this), Self::mapped_size(this), addr, length)
    }

    #[inline]
    pub unsafe fn UnmappedRegionContains(this: *const Self, addr: usize, length: usize) -> bool {
        Self::Contains(this, Self::unmapped_base(this), Self::unmapped_size(this), addr, length)
    }

    /// Helper function to define a limit for the size of allocations in the
    /// unmapped region. This limit makes it possible to estimate the expected
    /// runtime of some loops in the Allocate methods.
    #[inline]
    pub unsafe fn IsUsableSizeForUnmappedRegion(this: *const Self, size: usize) -> bool {
        size <= Self::unmapped_size(this) / 2
    }
}
