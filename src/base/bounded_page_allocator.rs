// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/bounded-page-allocator.cc, src/base/bounded-page-allocator.h

use crate::include::v8_platform::{
    PageAllocator, PageAllocator_AllocationHint, PageAllocator_Permission, PageAllocator_vtable,
};
use crate::lib::__memory::unique_ptr::__Cr_unique_ptr_SharedMemory_2ba76;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::logging::{CmpEQImpl_usize_usize, V8_Fatal, base_CmpEQImpl_T_T_424_52daf};
use crate::src::base::macros::{IsAligned_usize_usize, RoundUp_usize};
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::region_allocator::{
    RegionAllocator, RegionAllocator_AllocationStrategy, region_allocator_allocation_strategy,
    region_allocator_region_state,
};

impl BoundedPageAllocator {
    pub unsafe fn ctor(
        this: *mut Self,
        page_allocator: *mut PageAllocator,
        start: usize,
        size: usize,
        allocate_page_size: usize,
        page_initialization_mode: PageInitializationMode,
        page_freeing_mode: PageFreeingMode,
    ) {
        *(this as *mut PageAllocator) = PageAllocator::new();
        (*this).base.vptr = &raw const BoundedPageAllocator_VTABLE.0.0.slots as *const rt::Table;
        Mutex::ctor(&raw mut (*this).mutex_);
        (*this).allocate_page_size_ = allocate_page_size;
        (*this).commit_page_size_ =
            ((**(page_allocator as *const *const PageAllocator_vtable)).CommitPageSize)(page_allocator);
        (*this).page_allocator_ = page_allocator;
        RegionAllocator::ctor(&raw mut (*this).region_allocator_, start, size, (*this).allocate_page_size_);
        (*this).page_initialization_mode_ = page_initialization_mode;
        (*this).page_freeing_mode_ = page_freeing_mode;
        (*this).allocation_status_ = bounded_page_allocator_allocation_status::kSuccess;
    }

    /// These functions are not inlined to avoid https://crbug.com/v8/8275.
    pub unsafe fn begin(this: *const Self) -> usize { RegionAllocator::begin(&raw const (*this).region_allocator_) }

    pub unsafe fn size(this: *const Self) -> usize { RegionAllocator::size(&raw const (*this).region_allocator_) }

    pub unsafe fn AllocatePages(
        this: *mut Self,
        hint: *mut rt::c_void,
        size: usize,
        alignment: usize,
        access: PageAllocator_Permission,
    ) -> *mut rt::c_void {
        Self::AllocatePages_usize(this, size, alignment, access, PageAllocator_AllocationHint::new().WithAddress(hint))
    }

    pub unsafe fn AllocatePages_usize(
        this: *mut Self,
        size: usize,
        alignment: usize,
        access: PageAllocator_Permission,
        hint: PageAllocator_AllocationHint,
    ) -> *mut rt::c_void {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        if size == 0 || size > RegionAllocator::size(&raw const (*this).region_allocator_) {
            (*this).allocation_status_ = bounded_page_allocator_allocation_status::kRanOutOfReservation;
            return std::ptr::null_mut::<rt::c_void>();
        }
        let mut address = RegionAllocator::kAllocationFailure;
        let hint_address = hint.Address() as usize;
        if hint_address != 0
            && IsAligned_usize_usize(hint_address, alignment)
            && RegionAllocator::contains(&raw const (*this).region_allocator_, hint_address, size)
        {
            if RegionAllocator::AllocateRegionAt(
                &raw mut (*this).region_allocator_,
                hint_address,
                size,
                region_allocator_region_state::kAllocated,
            ) {
                address = hint_address;
            }
        }
        let allocation_strategy: RegionAllocator_AllocationStrategy = if hint.MayGrow() {
            region_allocator_allocation_strategy::kLargestFit
        } else {
            region_allocator_allocation_strategy::kFirstFit
        };
        if address == RegionAllocator::kAllocationFailure {
            if alignment <= (*this).allocate_page_size_ {
                // TODO(ishell): Consider using randomized version here.
                address =
                    RegionAllocator::AllocateRegion(&raw mut (*this).region_allocator_, size, allocation_strategy);
            } else {
                address = RegionAllocator::AllocateAlignedRegion(&raw mut (*this).region_allocator_, size, alignment);
            }
        }
        if address == RegionAllocator::kAllocationFailure {
            (*this).allocation_status_ = bounded_page_allocator_allocation_status::kRanOutOfReservation;
            return std::ptr::null_mut::<rt::c_void>();
        }
        let ptr = address as *mut rt::c_void;
        // It's assumed that free regions are in kNoAccess/kNoAccessWillJitLater
        // state.
        if access == PageAllocator::kNoAccess || access == PageAllocator::kNoAccessWillJitLater {
            (*this).allocation_status_ = bounded_page_allocator_allocation_status::kSuccess;
            return ptr;
        }
        if (*this).page_initialization_mode_ == page_initialization_mode::kRecommitOnly {
            if ((**((*this).page_allocator_ as *const *const PageAllocator_vtable)).RecommitPages)(
                (*this).page_allocator_,
                ptr,
                size,
                access,
            ) {
                (*this).allocation_status_ = bounded_page_allocator_allocation_status::kSuccess;
                return ptr;
            }
        } else if ((**((*this).page_allocator_ as *const *const PageAllocator_vtable)).SetPermissions)(
            (*this).page_allocator_,
            ptr,
            size,
            access,
        ) {
            (*this).allocation_status_ = bounded_page_allocator_allocation_status::kSuccess;
            return ptr;
        }
        // This most likely means that we ran out of memory.
        let _cmp = CmpEQImpl_usize_usize(
            RegionAllocator::FreeRegion(
                &raw mut (*this).region_allocator_,
                address,
                std::ptr::null_mut::<AddressRegion>(),
            ),
            size,
        );
        rt::check!(_cmp, V8_Fatal, c"region_allocator_.FreeRegion(address) == size");
        (*this).allocation_status_ = bounded_page_allocator_allocation_status::kFailedToCommit;
        std::ptr::null_mut::<rt::c_void>()
    }

    /// Allocates pages at given address, returns true on success.
    pub unsafe fn AllocatePagesAt(
        this: *mut Self,
        address: usize,
        size: usize,
        access: PageAllocator_Permission,
    ) -> bool {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        if size == 0 || size > RegionAllocator::size(&raw const (*this).region_allocator_) {
            (*this).allocation_status_ = bounded_page_allocator_allocation_status::kHintedAddressTakenOrNotFound;
            return false;
        }
        if !RegionAllocator::AllocateRegionAt(
            &raw mut (*this).region_allocator_,
            address,
            size,
            region_allocator_region_state::kAllocated,
        ) {
            (*this).allocation_status_ = bounded_page_allocator_allocation_status::kHintedAddressTakenOrNotFound;
            return false;
        }
        let ptr = address as *mut rt::c_void;
        if !((**((*this).page_allocator_ as *const *const PageAllocator_vtable)).SetPermissions)(
            (*this).page_allocator_,
            ptr,
            size,
            access,
        ) {
            // This most likely means that we ran out of memory.
            let _cmp = CmpEQImpl_usize_usize(
                RegionAllocator::FreeRegion(
                    &raw mut (*this).region_allocator_,
                    address,
                    std::ptr::null_mut::<AddressRegion>(),
                ),
                size,
            );
            rt::check!(_cmp, V8_Fatal, c"region_allocator_.FreeRegion(address) == size");
            (*this).allocation_status_ = bounded_page_allocator_allocation_status::kFailedToCommit;
            return false;
        }
        (*this).allocation_status_ = bounded_page_allocator_allocation_status::kSuccess;
        true
    }

    pub unsafe fn ResizeAllocationAt(
        this: *mut Self,
        address: *mut rt::c_void,
        old_size: usize,
        new_size: usize,
        access: PageAllocator_Permission,
    ) -> bool {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        let address_at = address as usize;
        if new_size < old_size || new_size > RegionAllocator::size(&raw const (*this).region_allocator_) {
            // Shrinking is not supported at the moment.
            return false;
        } else if new_size == old_size {
            // Nothing to do in this case.
            return true;
        }
        let allocated_old_size = RoundUp_usize(old_size, (*this).allocate_page_size_ as isize);
        let allocated_new_size = RoundUp_usize(new_size, (*this).allocate_page_size_ as isize);
        if allocated_old_size < allocated_new_size {
            if !RegionAllocator::TryGrowRegion(&raw mut (*this).region_allocator_, address_at, allocated_new_size) {
                (*this).allocation_status_ = bounded_page_allocator_allocation_status::kHintedAddressTakenOrNotFound;
                return false;
            }
        }
        if !((**((*this).page_allocator_ as *const *const PageAllocator_vtable)).SetPermissions)(
            (*this).page_allocator_,
            address_at.wrapping_add(old_size) as *mut rt::c_void,
            new_size.wrapping_sub(old_size),
            access,
        ) {
            if allocated_old_size < allocated_new_size {
                // This most likely means that we ran out of memory.
                let _cmp = CmpEQImpl_usize_usize(
                    RegionAllocator::TrimRegion(
                        &raw mut (*this).region_allocator_,
                        address_at,
                        allocated_old_size,
                        std::ptr::null_mut::<AddressRegion>(),
                    ),
                    allocated_new_size.wrapping_sub(allocated_old_size),
                );
                rt::check!(_cmp, V8_Fatal, c"region_allocator_.TrimRegion(address_at, allocated_old_size) == allocated_new_size - allocated_old_size");
            }
            (*this).allocation_status_ = bounded_page_allocator_allocation_status::kFailedToCommit;
            return false;
        }
        (*this).allocation_status_ = bounded_page_allocator_allocation_status::kSuccess;
        true
    }

    pub unsafe fn ReserveForSharedMemoryMapping(this: *mut Self, ptr: *mut rt::c_void, size: usize) -> bool {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        if size == 0 || size > RegionAllocator::size(&raw const (*this).region_allocator_) {
            (*this).allocation_status_ = bounded_page_allocator_allocation_status::kHintedAddressTakenOrNotFound;
            return false;
        }
        let address = ptr as usize;
        // Region allocator requires page size rather than commit size so just over-
        // allocate there since any extra space couldn't be used anyway.
        let region_size = RoundUp_usize(size, (*this).allocate_page_size_ as isize);
        if !RegionAllocator::AllocateRegionAt(
            &raw mut (*this).region_allocator_,
            address,
            region_size,
            region_allocator_region_state::kExcluded,
        ) {
            (*this).allocation_status_ = bounded_page_allocator_allocation_status::kHintedAddressTakenOrNotFound;
            return false;
        }
        let success: bool = ((**((*this).page_allocator_ as *const *const PageAllocator_vtable)).SetPermissions)(
            (*this).page_allocator_,
            ptr,
            size,
            PageAllocator::kNoAccess,
        );
        if success {
            (*this).allocation_status_ = bounded_page_allocator_allocation_status::kSuccess;
        } else {
            (*this).allocation_status_ = bounded_page_allocator_allocation_status::kFailedToCommit;
        }
        success
    }

    pub unsafe fn FreePages(this: *mut Self, raw_address: *mut rt::c_void, size: usize) -> bool {
        if size == 0 || size > RegionAllocator::size(&raw const (*this).region_allocator_) {
            return false;
        }
        // Careful: we are not locked here, do not touch BoundedPageAllocator
        // metadata.
        let mut success = false;
        let address = raw_address as usize;
        // The operations below can be expensive, don't hold the lock while they
        // happen. There is still potentially contention in the kernel, but at least
        // we don't need to hold the V8-side lock.
        if (*this).page_initialization_mode_ == page_initialization_mode::kAllocatedPagesMustBeZeroInitialized {
            // When we are required to return zero-initialized pages, we decommit the
            // pages here, which will cause any wired pages to be removed by the OS.
            success = ((**((*this).page_allocator_ as *const *const PageAllocator_vtable)).DecommitPages)(
                (*this).page_allocator_,
                raw_address,
                size,
            );
            // Since we require zero-initialized pages, we must fail here if we cannot
            // decomitt the range.
            rt::check!(success, V8_Fatal, c"success");
        } else {
            match (*this).page_freeing_mode_ {
                page_freeing_mode::kMakeInaccessible => {
                    success = ((**((*this).page_allocator_ as *const *const PageAllocator_vtable)).SetPermissions)(
                        (*this).page_allocator_,
                        raw_address,
                        size,
                        PageAllocator::kNoAccess,
                    );
                }
                page_freeing_mode::kDiscard => {
                    success = ((**((*this).page_allocator_ as *const *const PageAllocator_vtable)).DiscardSystemPages)(
                        (*this).page_allocator_,
                        raw_address,
                        size,
                    );
                }
                _ => {}
            }
        }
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
        success
    }

    pub unsafe fn ReleasePages(this: *mut Self, raw_address: *mut rt::c_void, size: usize, new_size: usize) -> bool {
        if size == 0 || new_size >= size || size > RegionAllocator::size(&raw const (*this).region_allocator_) {
            return false;
        }
        let address = raw_address as usize;
        // This must be held until the page permissions are updated.
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        // Check if we freed any allocatable pages by this release.
        let allocated_size = RoundUp_usize(size, (*this).allocate_page_size_ as isize);
        let new_allocated_size = RoundUp_usize(new_size, (*this).allocate_page_size_ as isize);
        if new_allocated_size < allocated_size {
            RegionAllocator::TrimRegion(
                &raw mut (*this).region_allocator_,
                address,
                new_allocated_size,
                std::ptr::null_mut::<AddressRegion>(),
            );
        }
        // Keep the region in "used" state just uncommit some pages.
        let free_address = address.wrapping_add(new_size) as *mut rt::c_void;
        let free_size = size.wrapping_sub(new_size);
        if (*this).page_initialization_mode_ == page_initialization_mode::kAllocatedPagesMustBeZeroInitialized {
            // See comment in FreePages().
            return ((**((*this).page_allocator_ as *const *const PageAllocator_vtable)).DecommitPages)(
                (*this).page_allocator_,
                free_address,
                free_size,
            );
        }
        if (*this).page_freeing_mode_ == page_freeing_mode::kMakeInaccessible {
            return ((**((*this).page_allocator_ as *const *const PageAllocator_vtable)).SetPermissions)(
                (*this).page_allocator_,
                free_address,
                free_size,
                PageAllocator::kNoAccess,
            );
        }
        let _cmp = base_CmpEQImpl_T_T_424_52daf((*this).page_freeing_mode_, page_freeing_mode::kDiscard);
        rt::check!(_cmp, V8_Fatal, c"page_freeing_mode_ == PageFreeingMode::kDiscard");
        ((**((*this).page_allocator_ as *const *const PageAllocator_vtable)).DiscardSystemPages)(
            (*this).page_allocator_,
            free_address,
            free_size,
        )
    }

    pub unsafe fn SetPermissions(
        this: *mut Self,
        address: *mut rt::c_void,
        size: usize,
        access: PageAllocator_Permission,
    ) -> bool {
        let success: bool = ((**((*this).page_allocator_ as *const *const PageAllocator_vtable)).SetPermissions)(
            (*this).page_allocator_,
            address,
            size,
            access,
        );
        if !success {
            (*this).allocation_status_ = bounded_page_allocator_allocation_status::kFailedToCommit;
        }
        success
    }

    pub unsafe fn RecommitPages(
        this: *mut Self,
        address: *mut rt::c_void,
        size: usize,
        access: PageAllocator_Permission,
    ) -> bool {
        let success: bool = ((**((*this).page_allocator_ as *const *const PageAllocator_vtable)).RecommitPages)(
            (*this).page_allocator_,
            address,
            size,
            access,
        );
        if !success {
            (*this).allocation_status_ = bounded_page_allocator_allocation_status::kFailedToCommit;
        }
        success
    }

    pub unsafe fn DiscardSystemPages(this: *mut Self, address: *mut rt::c_void, size: usize) -> bool {
        ((**((*this).page_allocator_ as *const *const PageAllocator_vtable)).DiscardSystemPages)(
            (*this).page_allocator_,
            address,
            size,
        )
    }

    pub unsafe fn DecommitPages(this: *mut Self, address: *mut rt::c_void, size: usize) -> bool {
        ((**((*this).page_allocator_ as *const *const PageAllocator_vtable)).DecommitPages)(
            (*this).page_allocator_,
            address,
            size,
        )
    }

    pub unsafe fn SealPages(this: *mut Self, address: *mut rt::c_void, size: usize) -> bool {
        ((**((*this).page_allocator_ as *const *const PageAllocator_vtable)).SealPages)(
            (*this).page_allocator_,
            address,
            size,
        )
    }

    pub unsafe fn AllocationStatusToString(allocation_status: BoundedPageAllocator_AllocationStatus) -> *const i8 {
        match allocation_status {
            bounded_page_allocator_allocation_status::kSuccess => return c"Success".as_ptr(),
            bounded_page_allocator_allocation_status::kFailedToCommit => return c"Failed to commit".as_ptr(),
            bounded_page_allocator_allocation_status::kRanOutOfReservation => {
                return c"Ran out of reservation".as_ptr();
            }
            bounded_page_allocator_allocation_status::kHintedAddressTakenOrNotFound => {
                return c"Hinted address was taken or not found".as_ptr();
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn RecordStats(this: *mut Self) -> BoundedPageAllocator_Stats {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        BoundedPageAllocator_Stats {
            free_size: RegionAllocator::free_size(&raw const (*this).region_allocator_),
            largest_free_region: RegionAllocator::GetLargestFreeRegionSize(&raw const (*this).region_allocator_),
            allocation_status: (*this).allocation_status_,
        }
    }
}

/// Defines the page initialization mode of a BoundedPageAllocator.
pub type PageInitializationMode = i32;
pub mod page_initialization_mode {
    /// The contents of allocated pages must be zero initialized. This causes any
    /// committed pages to be decommitted during FreePages and ReleasePages.
    pub const kAllocatedPagesMustBeZeroInitialized: i32 = 0;
    /// Allocated pages do not have to be be zero initialized and can contain old
    /// data. This is slightly faster as comitted pages are not decommitted
    /// during FreePages and ReleasePages, but only made inaccessible.
    pub const kAllocatedPagesCanBeUninitialized: i32 = 1;
    /// Assume pages are in discarded state and already have the right page
    /// permissions. Using this mode requires PageFreeingMode::kDiscard.
    pub const kRecommitOnly: i32 = 2;
}

/// Defines how BoundedPageAllocator frees pages when FreePages or ReleasePages
/// is requested.
pub type PageFreeingMode = i32;
pub mod page_freeing_mode {
    /// Pages are freed/released by setting permissions to kNoAccess. This is the
    /// preferred mode when current platform/configuration allows any page
    /// permissions reconfiguration.
    pub const kMakeInaccessible: i32 = 0;
    /// Pages are freed/released by using DiscardSystemPages of the underlying
    /// page allocator. This mode should be used for the cases when page permission
    /// reconfiguration is not allowed. In particular, on MacOS on ARM64 ("Apple
    /// M1"/Apple Silicon) it's not allowed to reconfigure RWX pages to anything
    /// else.
    /// This mode is not compatible with kAllocatedPagesMustBeZeroInitialized
    /// page initialization mode.
    pub const kDiscard: i32 = 1;
}

/// This is a v8::PageAllocator implementation that allocates pages within the
/// pre-reserved region of virtual space. This class requires the virtual space
/// to be kept reserved during the lifetime of this object.
/// The main application of bounded page allocator are
///  - V8 heap pointer compression which requires the whole V8 heap to be
///    allocated within a contiguous range of virtual address space,
///  - executable page allocation, which allows to use PC-relative 32-bit code
///    displacement on certain 64-bit platforms.
/// Bounded page allocator uses other page allocator instance for doing actual
/// page allocations.
/// The implementation is thread-safe.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BoundedPageAllocator {
    pub base: PageAllocator,
    pub mutex_: Mutex,
    pub allocate_page_size_: usize,
    pub commit_page_size_: usize,
    pub page_allocator_: *mut PageAllocator,
    pub region_allocator_: RegionAllocator,
    pub page_initialization_mode_: PageInitializationMode,
    pub page_freeing_mode_: PageFreeingMode,
    pub allocation_status_: BoundedPageAllocator_AllocationStatus,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BoundedPageAllocator_vtable {
    pub destroy: unsafe fn(*mut BoundedPageAllocator),
    pub delete: unsafe fn(*mut BoundedPageAllocator),
    pub AllocatePageSize: unsafe fn(*mut BoundedPageAllocator) -> usize,
    pub CommitPageSize: unsafe fn(*mut BoundedPageAllocator) -> usize,
    pub SetRandomMmapSeed: unsafe fn(*mut BoundedPageAllocator, isize),
    pub GetRandomMmapAddr: unsafe fn(*mut BoundedPageAllocator) -> *mut rt::c_void,
    pub AllocatePages: unsafe fn(
        *mut BoundedPageAllocator,
        *mut rt::c_void,
        usize,
        usize,
        PageAllocator_Permission,
    ) -> *mut rt::c_void,
    pub AllocatePages_2: unsafe fn(
        *mut BoundedPageAllocator,
        usize,
        usize,
        PageAllocator_Permission,
        PageAllocator_AllocationHint,
    ) -> *mut rt::c_void,
    pub ResizeAllocationAt:
        unsafe fn(*mut BoundedPageAllocator, *mut rt::c_void, usize, usize, PageAllocator_Permission) -> bool,
    pub FreePages: unsafe fn(*mut BoundedPageAllocator, *mut rt::c_void, usize) -> bool,
    pub ReleasePages: unsafe fn(*mut BoundedPageAllocator, *mut rt::c_void, usize, usize) -> bool,
    pub SetPermissions: unsafe fn(*mut BoundedPageAllocator, *mut rt::c_void, usize, PageAllocator_Permission) -> bool,
    pub RecommitPages: unsafe fn(*mut BoundedPageAllocator, *mut rt::c_void, usize, PageAllocator_Permission) -> bool,
    pub DiscardSystemPages: unsafe fn(*mut BoundedPageAllocator, *mut rt::c_void, usize) -> bool,
    pub DecommitPages: unsafe fn(*mut BoundedPageAllocator, *mut rt::c_void, usize) -> bool,
    pub SealPages: unsafe fn(*mut BoundedPageAllocator, *mut rt::c_void, usize) -> bool,
    pub ReserveForSharedMemoryMapping: unsafe fn(*mut BoundedPageAllocator, *mut rt::c_void, usize) -> bool,
    pub AllocateSharedPages:
        unsafe fn(*mut BoundedPageAllocator, usize, *const rt::c_void) -> __Cr_unique_ptr_SharedMemory_2ba76,
    pub CanAllocateSharedPages: unsafe fn(*mut BoundedPageAllocator) -> bool,
}

impl rt::Destroy for BoundedPageAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut BoundedPageAllocator) { BoundedPageAllocator::dtor(this) }
}

pub static BoundedPageAllocator_VTABLE: rt::Const<(rt::VTable<BoundedPageAllocator_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BoundedPageAllocator_vtable {
            destroy: BoundedPageAllocator::dtor,
            delete: |p0| unsafe {
                BoundedPageAllocator::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            AllocatePageSize: BoundedPageAllocator::AllocatePageSize,
            CommitPageSize: BoundedPageAllocator::CommitPageSize,
            SetRandomMmapSeed: BoundedPageAllocator::SetRandomMmapSeed,
            GetRandomMmapAddr: BoundedPageAllocator::GetRandomMmapAddr,
            AllocatePages: BoundedPageAllocator::AllocatePages,
            AllocatePages_2: BoundedPageAllocator::AllocatePages_usize,
            ResizeAllocationAt: BoundedPageAllocator::ResizeAllocationAt,
            FreePages: BoundedPageAllocator::FreePages,
            ReleasePages: BoundedPageAllocator::ReleasePages,
            SetPermissions: BoundedPageAllocator::SetPermissions,
            RecommitPages: BoundedPageAllocator::RecommitPages,
            DiscardSystemPages: BoundedPageAllocator::DiscardSystemPages,
            DecommitPages: BoundedPageAllocator::DecommitPages,
            SealPages: BoundedPageAllocator::SealPages,
            ReserveForSharedMemoryMapping: BoundedPageAllocator::ReserveForSharedMemoryMapping,
            AllocateSharedPages: |p0, p1, p2| unsafe {
                PageAllocator::AllocateSharedPages(p0 as *mut PageAllocator, p1, p2)
            },
            CanAllocateSharedPages: |p0| unsafe { PageAllocator::CanAllocateSharedPages(p0 as *mut PageAllocator) },
        },
    },));

pub type BoundedPageAllocator_AllocationStatus = i32;
pub mod bounded_page_allocator_allocation_status {
    pub const kSuccess: i32 = 0;
    pub const kFailedToCommit: i32 = 1;
    pub const kRanOutOfReservation: i32 = 2;
    pub const kHintedAddressTakenOrNotFound: i32 = 3;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BoundedPageAllocator_Stats {
    pub free_size: usize,
    pub largest_free_region: usize,
    pub allocation_status: BoundedPageAllocator_AllocationStatus,
}

impl BoundedPageAllocator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const BoundedPageAllocator_VTABLE.0.0.slots as *const rt::Table;
        RegionAllocator::dtor(&raw mut (*this).region_allocator_);
        Mutex::dtor(&raw mut (*this).mutex_);
        PageAllocator::dtor(this as *mut PageAllocator);
    }

    #[inline]
    pub unsafe fn AllocatePageSize(this: *mut Self) -> usize { (*this).allocate_page_size_ }

    #[inline]
    pub unsafe fn CommitPageSize(this: *mut Self) -> usize { (*this).commit_page_size_ }

    #[inline]
    pub unsafe fn SetRandomMmapSeed(this: *mut Self, seed: isize) {
        ((**((*this).page_allocator_ as *const *const PageAllocator_vtable)).SetRandomMmapSeed)(
            (*this).page_allocator_,
            seed,
        );
    }

    #[inline]
    pub unsafe fn GetRandomMmapAddr(this: *mut Self) -> *mut rt::c_void {
        ((**((*this).page_allocator_ as *const *const PageAllocator_vtable)).GetRandomMmapAddr)((*this).page_allocator_)
    }

    #[inline]
    pub unsafe fn get_last_allocation_status(this: *const Self) -> BoundedPageAllocator_AllocationStatus {
        (*this).allocation_status_
    }
}

#[inline]
pub unsafe fn ToString(status: BoundedPageAllocator_AllocationStatus) -> *const i8 {
    match status {
        bounded_page_allocator_allocation_status::kSuccess => return c"success".as_ptr(),
        bounded_page_allocator_allocation_status::kFailedToCommit => return c"failed to commit".as_ptr(),
        bounded_page_allocator_allocation_status::kRanOutOfReservation => return c"ran out of reservation".as_ptr(),
        bounded_page_allocator_allocation_status::kHintedAddressTakenOrNotFound => {
            return c"hinted address taken or not found".as_ptr();
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}
