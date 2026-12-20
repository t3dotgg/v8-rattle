// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/bounded-page-allocator.cc, src/base/bounded-page-allocator.h

use crate::include::v8_platform::{PageAllocator, PageAllocatorAllocationHint, PageAllocatorPermission};
use crate::src::base::logging::{check, check_eq_3, cmp_eq_impl_page_freeing_mode, v8_fatal};
use crate::src::base::macros::{is_aligned, round_up_usize};
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::region_allocator::{AllocationStrategy, RegionAllocator, RegionState};
use std::ptr;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_platform::PageAllocatorSharedMemory;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::{Delete, default_delete, unique_ptr};

/// Defines the page initialization mode of a BoundedPageAllocator.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PageInitializationMode {
    /// The contents of allocated pages must be zero initialized. This causes any
    /// committed pages to be decommitted during free_pages and release_pages.
    AllocatedPagesMustBeZeroInitialized,
    /// Allocated pages do not have to be be zero initialized and can contain old
    /// data. This is slightly faster as comitted pages are not decommitted
    /// during free_pages and release_pages, but only made inaccessible.
    AllocatedPagesCanBeUninitialized,
    /// Assume pages are in discarded state and already have the right page
    /// permissions. Using this mode requires PageFreeingMode::Discard.
    RecommitOnly,
}

/// Defines how BoundedPageAllocator frees pages when free_pages or release_pages
/// is requested.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PageFreeingMode {
    /// Pages are freed/released by setting permissions to NoAccess. This is the
    /// preferred mode when current platform/configuration allows any page
    /// permissions reconfiguration.
    MakeInaccessible,
    /// Pages are freed/released by using discard_system_pages of the underlying
    /// page allocator. This mode should be used for the cases when page permission
    /// reconfiguration is not allowed. In particular, on MacOS on ARM64 ("Apple
    /// M1"/Apple Silicon) it's not allowed to reconfigure RWX pages to anything
    /// else.
    /// This mode is not compatible with AllocatedPagesMustBeZeroInitialized
    /// page initialization mode.
    Discard,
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
    pub mutex: Mutex,
    pub allocate_page_size: usize,
    pub commit_page_size: usize,
    pub page_allocator: *mut PageAllocator,
    pub region_allocator: RegionAllocator,
    pub page_initialization_mode: PageInitializationMode,
    pub page_freeing_mode: PageFreeingMode,
    pub allocation_status: BoundedPageAllocatorAllocationStatus,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BoundedPageAllocatorAllocationStatus {
    Success,
    FailedToCommit,
    RanOutOfReservation,
    HintedAddressTakenOrNotFound,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BoundedPageAllocatorStats {
    pub free_size: usize,
    pub largest_free_region: usize,
    pub allocation_status: BoundedPageAllocatorAllocationStatus,
}

impl BoundedPageAllocator {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const BoundedPageAllocatorVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(BOUNDED_PAGE_ALLOCATOR_VTABLE);
        RegionAllocator::destroy(&raw mut (*this).region_allocator);
        Mutex::destroy(&raw mut (*this).mutex);
        PageAllocator::destroy(this as *mut PageAllocator);
    }

    #[inline]
    pub unsafe fn allocate_page_size(this: *mut Self) -> usize { (*this).allocate_page_size }

    #[inline]
    pub unsafe fn commit_page_size(this: *mut Self) -> usize { (*this).commit_page_size }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn set_random_mmap_seed(this: *mut Self, seed: isize) {
        PageAllocator::set_random_mmap_seed((*this).page_allocator, seed);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn get_random_mmap_addr(this: *mut Self) -> *mut rt::c_void {
        PageAllocator::get_random_mmap_addr((*this).page_allocator)
    }

    #[inline]
    pub unsafe fn get_last_allocation_status(this: *const Self) -> BoundedPageAllocatorAllocationStatus {
        (*this).allocation_status
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BoundedPageAllocatorVtable {
    pub destroy: unsafe fn(*mut BoundedPageAllocator),
    pub delete: unsafe fn(*mut BoundedPageAllocator),
    pub allocate_page_size: unsafe fn(*mut BoundedPageAllocator) -> usize,
    pub commit_page_size: unsafe fn(*mut BoundedPageAllocator) -> usize,
    pub set_random_mmap_seed: unsafe fn(*mut BoundedPageAllocator, isize),
    pub get_random_mmap_addr: unsafe fn(*mut BoundedPageAllocator) -> *mut rt::c_void,
    pub allocate_pages: unsafe fn(*mut BoundedPageAllocator, *mut rt::c_void, usize, usize, u32) -> *mut rt::c_void,
    pub allocate_pages_2:
        unsafe fn(*mut BoundedPageAllocator, usize, usize, u32, PageAllocatorAllocationHint) -> *mut rt::c_void,
    pub resize_allocation_at: unsafe fn(*mut BoundedPageAllocator, *mut rt::c_void, usize, usize, u32) -> bool,
    pub free_pages: unsafe fn(*mut BoundedPageAllocator, *mut rt::c_void, usize) -> bool,
    pub release_pages: unsafe fn(*mut BoundedPageAllocator, *mut rt::c_void, usize, usize) -> bool,
    pub set_permissions: unsafe fn(*mut BoundedPageAllocator, *mut rt::c_void, usize, u32) -> bool,
    pub recommit_pages: unsafe fn(*mut BoundedPageAllocator, *mut rt::c_void, usize, u32) -> bool,
    pub discard_system_pages: unsafe fn(*mut BoundedPageAllocator, *mut rt::c_void, usize) -> bool,
    pub decommit_pages: unsafe fn(*mut BoundedPageAllocator, *mut rt::c_void, usize) -> bool,
    pub seal_pages: unsafe fn(*mut BoundedPageAllocator, *mut rt::c_void, usize) -> bool,
    pub reserve_for_shared_memory_mapping: unsafe fn(*mut BoundedPageAllocator, *mut rt::c_void, usize) -> bool,
    pub allocate_shared_pages:
        unsafe fn(
            *mut BoundedPageAllocator,
            usize,
            *const rt::c_void,
        ) -> unique_ptr<PageAllocatorSharedMemory, default_delete<PageAllocatorSharedMemory>>,
    pub can_allocate_shared_pages: unsafe fn(*mut BoundedPageAllocator) -> bool,
}

impl rt::Destroy for BoundedPageAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut BoundedPageAllocator) { BoundedPageAllocator::destroy(this) }
}

#[cfg(not(feature = "libv8.so"))]
pub static BOUNDED_PAGE_ALLOCATOR_VTABLE: rt::Const<(rt::VTable<BoundedPageAllocatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BoundedPageAllocatorVtable {
            destroy: BoundedPageAllocator::destroy,
            delete: |p0| unsafe {
                BoundedPageAllocator::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            allocate_page_size: BoundedPageAllocator::allocate_page_size,
            commit_page_size: BoundedPageAllocator::commit_page_size,
            set_random_mmap_seed: BoundedPageAllocator::set_random_mmap_seed,
            get_random_mmap_addr: BoundedPageAllocator::get_random_mmap_addr,
            allocate_pages: |p0, p1, p2, p3, p4| unsafe {
                BoundedPageAllocator::allocate_pages(p0, p1, p2, p3, PageAllocatorPermission::from_raw(p4))
            },
            allocate_pages_2: |p0, p1, p2, p3, p4| unsafe {
                BoundedPageAllocator::allocate_pages_usize(p0, p1, p2, PageAllocatorPermission::from_raw(p3), p4)
            },
            resize_allocation_at: |p0, p1, p2, p3, p4| unsafe {
                BoundedPageAllocator::resize_allocation_at(p0, p1, p2, p3, PageAllocatorPermission::from_raw(p4))
            },
            free_pages: BoundedPageAllocator::free_pages,
            release_pages: BoundedPageAllocator::release_pages,
            set_permissions: |p0, p1, p2, p3| unsafe {
                BoundedPageAllocator::set_permissions(p0, p1, p2, PageAllocatorPermission::from_raw(p3))
            },
            recommit_pages: |p0, p1, p2, p3| unsafe {
                BoundedPageAllocator::recommit_pages(p0, p1, p2, PageAllocatorPermission::from_raw(p3))
            },
            discard_system_pages: BoundedPageAllocator::discard_system_pages,
            decommit_pages: BoundedPageAllocator::decommit_pages,
            seal_pages: BoundedPageAllocator::seal_pages,
            reserve_for_shared_memory_mapping: BoundedPageAllocator::reserve_for_shared_memory_mapping,
            allocate_shared_pages: |p0, p1, p2| unsafe {
                PageAllocator::allocate_shared_pages(p0 as *mut PageAllocator, p1, p2)
            },
            can_allocate_shared_pages: |p0| unsafe {
                PageAllocator::can_allocate_shared_pages(p0 as *mut PageAllocator)
            },
        },
    },));

#[cfg(not(feature = "libv8.so"))]
rt::forward!(BoundedPageAllocator as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

#[inline]
pub unsafe fn to_string(status: BoundedPageAllocatorAllocationStatus) -> *const i8 {
    match status {
        BoundedPageAllocatorAllocationStatus::Success => c"success".as_ptr(),
        BoundedPageAllocatorAllocationStatus::FailedToCommit => c"failed to commit".as_ptr(),
        BoundedPageAllocatorAllocationStatus::RanOutOfReservation => c"ran out of reservation".as_ptr(),
        BoundedPageAllocatorAllocationStatus::HintedAddressTakenOrNotFound => {
            c"hinted address taken or not found".as_ptr()
        }
    }
}

impl BoundedPageAllocator {
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn construct(
        this: *mut Self,
        page_allocator: *mut PageAllocator,
        start: usize,
        size: usize,
        allocate_page_size: usize,
        page_initialization_mode: PageInitializationMode,
        page_freeing_mode: PageFreeingMode,
    ) {
        *(this as *mut PageAllocator) = PageAllocator::new();
        (*this).base.vptr = rt::table!(BOUNDED_PAGE_ALLOCATOR_VTABLE);
        Mutex::construct(&raw mut (*this).mutex);
        (*this).allocate_page_size = allocate_page_size;
        (*this).commit_page_size = PageAllocator::commit_page_size(page_allocator);
        (*this).page_allocator = page_allocator;
        RegionAllocator::construct(&raw mut (*this).region_allocator, start, size, (*this).allocate_page_size);
        (*this).page_initialization_mode = page_initialization_mode;
        (*this).page_freeing_mode = page_freeing_mode;
        (*this).allocation_status = BoundedPageAllocatorAllocationStatus::Success;
        rt::dcheck!(!page_allocator.is_null());
        rt::dcheck!(is_aligned(allocate_page_size, PageAllocator::allocate_page_size(page_allocator)));
        rt::dcheck!(is_aligned((*this).allocate_page_size, (*this).commit_page_size));
    }

    /// These functions are not inlined to avoid https://crbug.com/v8/8275.
    pub unsafe fn begin(this: *const Self) -> usize { RegionAllocator::begin(&raw const (*this).region_allocator) }

    pub unsafe fn size(this: *const Self) -> usize { RegionAllocator::size(&raw const (*this).region_allocator) }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn allocate_pages(
        this: *mut Self,
        hint: *mut rt::c_void,
        size: usize,
        alignment: usize,
        access: PageAllocatorPermission,
    ) -> *mut rt::c_void {
        Self::allocate_pages_usize(this, size, alignment, access, PageAllocatorAllocationHint::new().with_address(hint))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn allocate_pages_usize(
        this: *mut Self,
        size: usize,
        alignment: usize,
        access: PageAllocatorPermission,
        hint: PageAllocatorAllocationHint,
    ) -> *mut rt::c_void {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        rt::dcheck!(is_aligned(alignment, RegionAllocator::page_size(&raw const (*this).region_allocator)));
        rt::dcheck!(is_aligned(alignment, (*this).allocate_page_size));
        if size == 0 || size > RegionAllocator::size(&raw const (*this).region_allocator) {
            (*this).allocation_status = BoundedPageAllocatorAllocationStatus::RanOutOfReservation;
            return ptr::null_mut();
        }
        let mut address = RegionAllocator::ALLOCATION_FAILURE;
        let hint_address = hint.address() as usize;
        if hint_address != 0
            && is_aligned(hint_address, alignment)
            && RegionAllocator::contains(&raw const (*this).region_allocator, hint_address, size)
        {
            if RegionAllocator::allocate_region_at(
                &raw mut (*this).region_allocator,
                hint_address,
                size,
                RegionState::Allocated,
            ) {
                address = hint_address;
            }
        }
        let allocation_strategy: AllocationStrategy =
            if hint.may_grow() { AllocationStrategy::LargestFit } else { AllocationStrategy::FirstFit };
        if address == RegionAllocator::ALLOCATION_FAILURE {
            if alignment <= (*this).allocate_page_size {
                // TODO(ishell): Consider using randomized version here.
                address =
                    RegionAllocator::allocate_region(&raw mut (*this).region_allocator, size, allocation_strategy);
            } else {
                address = RegionAllocator::allocate_aligned_region(&raw mut (*this).region_allocator, size, alignment);
            }
        }
        if address == RegionAllocator::ALLOCATION_FAILURE {
            (*this).allocation_status = BoundedPageAllocatorAllocationStatus::RanOutOfReservation;
            return ptr::null_mut();
        }
        let ptr = address as *mut rt::c_void;
        // It's assumed that free regions are in kNoAccess/kNoAccessWillJitLater
        // state.
        if matches!(access, PageAllocatorPermission::NoAccess | PageAllocatorPermission::NoAccessWillJitLater) {
            (*this).allocation_status = BoundedPageAllocatorAllocationStatus::Success;
            return ptr;
        }
        if matches!((*this).page_initialization_mode, PageInitializationMode::RecommitOnly) {
            if PageAllocator::dyn_recommit_pages((*this).page_allocator, ptr, size, access) {
                (*this).allocation_status = BoundedPageAllocatorAllocationStatus::Success;
                return ptr;
            }
        } else if PageAllocator::set_permissions((*this).page_allocator, ptr, size, access) {
            (*this).allocation_status = BoundedPageAllocatorAllocationStatus::Success;
            return ptr;
        }
        // This most likely means that we ran out of memory.
        check_eq_3!(
            RegionAllocator::free_region(&raw mut (*this).region_allocator, address, ptr::null_mut()),
            size,
            c"region_allocator_.FreeRegion(address) == size"
        );
        (*this).allocation_status = BoundedPageAllocatorAllocationStatus::FailedToCommit;
        ptr::null_mut()
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Allocates pages at given address, returns true on success.
    pub unsafe fn allocate_pages_at(
        this: *mut Self,
        address: usize,
        size: usize,
        access: PageAllocatorPermission,
    ) -> bool {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        if size == 0 || size > RegionAllocator::size(&raw const (*this).region_allocator) {
            (*this).allocation_status = BoundedPageAllocatorAllocationStatus::HintedAddressTakenOrNotFound;
            return false;
        }
        rt::dcheck!(is_aligned(address, (*this).allocate_page_size));
        rt::dcheck!(is_aligned(size, (*this).allocate_page_size));
        rt::dcheck!(RegionAllocator::contains(&raw const (*this).region_allocator, address, size));
        if !RegionAllocator::allocate_region_at(
            &raw mut (*this).region_allocator,
            address,
            size,
            RegionState::Allocated,
        ) {
            (*this).allocation_status = BoundedPageAllocatorAllocationStatus::HintedAddressTakenOrNotFound;
            return false;
        }
        let ptr = address as *mut rt::c_void;
        if !PageAllocator::set_permissions((*this).page_allocator, ptr, size, access) {
            // This most likely means that we ran out of memory.
            check_eq_3!(
                RegionAllocator::free_region(&raw mut (*this).region_allocator, address, ptr::null_mut()),
                size,
                c"region_allocator_.FreeRegion(address) == size"
            );
            (*this).allocation_status = BoundedPageAllocatorAllocationStatus::FailedToCommit;
            return false;
        }
        (*this).allocation_status = BoundedPageAllocatorAllocationStatus::Success;
        true
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn resize_allocation_at(
        this: *mut Self,
        address: *mut rt::c_void,
        old_size: usize,
        new_size: usize,
        access: PageAllocatorPermission,
    ) -> bool {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        let address_at = address as usize;
        rt::dcheck!(is_aligned(old_size, (*this).commit_page_size));
        rt::dcheck!(is_aligned(new_size, (*this).commit_page_size));
        if new_size < old_size || new_size > RegionAllocator::size(&raw const (*this).region_allocator) {
            // Shrinking is not supported at the moment.
            return false;
        } else if new_size == old_size {
            // Nothing to do in this case.
            return true;
        }
        rt::dcheck!(old_size < new_size);
        let allocated_old_size = round_up_usize(old_size, (*this).allocate_page_size as isize);
        let allocated_new_size = round_up_usize(new_size, (*this).allocate_page_size as isize);
        if allocated_old_size < allocated_new_size {
            if !RegionAllocator::try_grow_region(&raw mut (*this).region_allocator, address_at, allocated_new_size) {
                (*this).allocation_status = BoundedPageAllocatorAllocationStatus::HintedAddressTakenOrNotFound;
                return false;
            }
        }
        if !PageAllocator::set_permissions(
            (*this).page_allocator,
            address_at.wrapping_add(old_size) as *mut rt::c_void,
            new_size.wrapping_sub(old_size),
            access,
        ) {
            if allocated_old_size < allocated_new_size {
                // This most likely means that we ran out of memory.
                check_eq_3!(RegionAllocator::trim_region(&raw mut (*this).region_allocator, address_at, allocated_old_size, ptr::null_mut()), allocated_new_size.wrapping_sub(allocated_old_size), c"region_allocator_.TrimRegion(address_at, allocated_old_size) == allocated_new_size - allocated_old_size");
            }
            (*this).allocation_status = BoundedPageAllocatorAllocationStatus::FailedToCommit;
            return false;
        }
        (*this).allocation_status = BoundedPageAllocatorAllocationStatus::Success;
        true
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn reserve_for_shared_memory_mapping(this: *mut Self, ptr: *mut rt::c_void, size: usize) -> bool {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        if size == 0 || size > RegionAllocator::size(&raw const (*this).region_allocator) {
            (*this).allocation_status = BoundedPageAllocatorAllocationStatus::HintedAddressTakenOrNotFound;
            return false;
        }
        let address = ptr as usize;
        rt::dcheck!(is_aligned(address, (*this).allocate_page_size));
        rt::dcheck!(is_aligned(size, (*this).commit_page_size));
        rt::dcheck!(RegionAllocator::contains(&raw const (*this).region_allocator, address, size));
        // Region allocator requires page size rather than commit size so just over-
        // allocate there since any extra space couldn't be used anyway.
        let region_size = round_up_usize(size, (*this).allocate_page_size as isize);
        if !RegionAllocator::allocate_region_at(
            &raw mut (*this).region_allocator,
            address,
            region_size,
            RegionState::Excluded,
        ) {
            (*this).allocation_status = BoundedPageAllocatorAllocationStatus::HintedAddressTakenOrNotFound;
            return false;
        }
        let success =
            PageAllocator::set_permissions((*this).page_allocator, ptr, size, PageAllocatorPermission::NoAccess);
        if success {
            (*this).allocation_status = BoundedPageAllocatorAllocationStatus::Success;
        } else {
            (*this).allocation_status = BoundedPageAllocatorAllocationStatus::FailedToCommit;
        }
        success
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn free_pages(this: *mut Self, raw_address: *mut rt::c_void, size: usize) -> bool {
        if size == 0 || size > RegionAllocator::size(&raw const (*this).region_allocator) {
            return false;
        }
        // Careful: we are not locked here, do not touch BoundedPageAllocator
        // metadata.
        let address = raw_address as usize;
        // The operations below can be expensive, don't hold the lock while they
        // happen. There is still potentially contention in the kernel, but at least
        // we don't need to hold the V8-side lock.
        let success: bool;
        if matches!((*this).page_initialization_mode, PageInitializationMode::AllocatedPagesMustBeZeroInitialized) {
            rt::dcheck!(!matches!((*this).page_freeing_mode, PageFreeingMode::Discard));
            // When we are required to return zero-initialized pages, we decommit the
            // pages here, which will cause any wired pages to be removed by the OS.
            success = PageAllocator::decommit_pages((*this).page_allocator, raw_address, size);
            // Since we require zero-initialized pages, we must fail here if we cannot
            // decomitt the range.
            check!(success, c"success");
        } else {
            match (*this).page_freeing_mode {
                PageFreeingMode::MakeInaccessible => {
                    rt::dcheck!(matches!(
                        (*this).page_initialization_mode,
                        PageInitializationMode::AllocatedPagesCanBeUninitialized
                    ));
                    success = PageAllocator::set_permissions(
                        (*this).page_allocator,
                        raw_address,
                        size,
                        PageAllocatorPermission::NoAccess,
                    );
                }
                PageFreeingMode::Discard => {
                    success = PageAllocator::dyn_discard_system_pages((*this).page_allocator, raw_address, size);
                }
            }
        }
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        check_eq_3!(
            size,
            RegionAllocator::free_region(&raw mut (*this).region_allocator, address, ptr::null_mut()),
            c"size == region_allocator_.FreeRegion(address)"
        );
        success
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn release_pages(this: *mut Self, raw_address: *mut rt::c_void, size: usize, new_size: usize) -> bool {
        if size == 0 || new_size >= size || size > RegionAllocator::size(&raw const (*this).region_allocator) {
            return false;
        }
        let address = raw_address as usize;
        rt::dcheck!(is_aligned(address, (*this).allocate_page_size));
        rt::dcheck!(new_size < size);
        rt::dcheck!(is_aligned(size.wrapping_sub(new_size), (*this).commit_page_size));
        // This must be held until the page permissions are updated.
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        // Check if we freed any allocatable pages by this release.
        let allocated_size = round_up_usize(size, (*this).allocate_page_size as isize);
        let new_allocated_size = round_up_usize(new_size, (*this).allocate_page_size as isize);
        if new_allocated_size < allocated_size {
            RegionAllocator::trim_region(
                &raw mut (*this).region_allocator,
                address,
                new_allocated_size,
                ptr::null_mut(),
            );
        }
        // Keep the region in "used" state just uncommit some pages.
        let free_address = address.wrapping_add(new_size) as *mut rt::c_void;
        let free_size = size.wrapping_sub(new_size);
        if matches!((*this).page_initialization_mode, PageInitializationMode::AllocatedPagesMustBeZeroInitialized) {
            rt::dcheck!(!matches!((*this).page_freeing_mode, PageFreeingMode::Discard));
            // See comment in free_pages().
            return PageAllocator::decommit_pages((*this).page_allocator, free_address, free_size);
        }
        if matches!((*this).page_freeing_mode, PageFreeingMode::MakeInaccessible) {
            rt::dcheck!(matches!(
                (*this).page_initialization_mode,
                PageInitializationMode::AllocatedPagesCanBeUninitialized
            ));
            return PageAllocator::set_permissions(
                (*this).page_allocator,
                free_address,
                free_size,
                PageAllocatorPermission::NoAccess,
            );
        }
        let _cmp = cmp_eq_impl_page_freeing_mode((*this).page_freeing_mode, PageFreeingMode::Discard);
        rt::check!(_cmp, v8_fatal, c"page_freeing_mode_ == PageFreeingMode::kDiscard");
        PageAllocator::dyn_discard_system_pages((*this).page_allocator, free_address, free_size)
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn set_permissions(
        this: *mut Self,
        address: *mut rt::c_void,
        size: usize,
        access: PageAllocatorPermission,
    ) -> bool {
        rt::dcheck!(is_aligned(address as usize, (*this).commit_page_size));
        rt::dcheck!(is_aligned(size, (*this).commit_page_size));
        rt::dcheck!(RegionAllocator::contains(&raw const (*this).region_allocator, address as usize, size));
        let success = PageAllocator::set_permissions((*this).page_allocator, address, size, access);
        if !success {
            (*this).allocation_status = BoundedPageAllocatorAllocationStatus::FailedToCommit;
        }
        success
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn recommit_pages(
        this: *mut Self,
        address: *mut rt::c_void,
        size: usize,
        access: PageAllocatorPermission,
    ) -> bool {
        rt::dcheck!(is_aligned(address as usize, (*this).commit_page_size));
        rt::dcheck!(is_aligned(size, (*this).commit_page_size));
        rt::dcheck!(RegionAllocator::contains(&raw const (*this).region_allocator, address as usize, size));
        let success = PageAllocator::dyn_recommit_pages((*this).page_allocator, address, size, access);
        if !success {
            (*this).allocation_status = BoundedPageAllocatorAllocationStatus::FailedToCommit;
        }
        success
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn discard_system_pages(this: *mut Self, address: *mut rt::c_void, size: usize) -> bool {
        PageAllocator::dyn_discard_system_pages((*this).page_allocator, address, size)
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn decommit_pages(this: *mut Self, address: *mut rt::c_void, size: usize) -> bool {
        PageAllocator::decommit_pages((*this).page_allocator, address, size)
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn seal_pages(this: *mut Self, address: *mut rt::c_void, size: usize) -> bool {
        PageAllocator::dyn_seal_pages((*this).page_allocator, address, size)
    }

    pub unsafe fn allocation_status_to_string(allocation_status: BoundedPageAllocatorAllocationStatus) -> *const i8 {
        match allocation_status {
            BoundedPageAllocatorAllocationStatus::Success => c"Success".as_ptr(),
            BoundedPageAllocatorAllocationStatus::FailedToCommit => c"Failed to commit".as_ptr(),
            BoundedPageAllocatorAllocationStatus::RanOutOfReservation => c"Ran out of reservation".as_ptr(),
            BoundedPageAllocatorAllocationStatus::HintedAddressTakenOrNotFound => {
                c"Hinted address was taken or not found".as_ptr()
            }
        }
    }

    pub unsafe fn record_stats(this: *mut Self) -> BoundedPageAllocatorStats {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        BoundedPageAllocatorStats {
            free_size: RegionAllocator::free_size(&raw const (*this).region_allocator),
            largest_free_region: RegionAllocator::get_largest_free_region_size(&raw const (*this).region_allocator),
            allocation_status: (*this).allocation_status,
        }
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/base/bounded_page_allocator.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
