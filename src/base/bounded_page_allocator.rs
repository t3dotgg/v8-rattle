// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/bounded-page-allocator.cc, src/base/bounded-page-allocator.h

use crate::include::v8_platform::{PageAllocator, PageAllocatorAllocationHint, PageAllocatorPermission};
use crate::src::base::logging::{check, check_eq, v8_fatal};
use crate::src::base::macros::{is_aligned, round_up_usize};
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::region_allocator::{AllocationStrategy, RegionAllocator, RegionState};
use rt::{Place as _, Ptr, Text as _};
use std::ptr;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_platform::PageAllocatorSharedMemory;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::{default_delete, unique_ptr};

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
    pub page_allocator: Ptr<PageAllocator>,
    pub region_allocator: RegionAllocator,
    pub page_initialization_mode: PageInitializationMode,
    pub page_freeing_mode: PageFreeingMode,
    pub allocation_status: BoundedPageAllocatorAllocationStatus,
}

rt::derives!(BoundedPageAllocator, base: PageAllocator);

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
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<BoundedPageAllocatorVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(BOUNDED_PAGE_ALLOCATOR_VTABLE));
        self.region_allocator.destroy();
        self.mutex.destroy();
        PageAllocator::destroy(self);
    }

    #[inline]
    pub unsafe fn allocate_page_size(&self) -> usize { self.allocate_page_size }

    #[inline]
    pub unsafe fn commit_page_size(&self) -> usize { self.commit_page_size }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn set_random_mmap_seed(&self, seed: isize) { self.page_allocator.set_random_mmap_seed(seed); }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn get_random_mmap_addr(&self) -> Ptr<rt::c_void> { self.page_allocator.get_random_mmap_addr() }

    #[inline]
    pub unsafe fn get_last_allocation_status(&self) -> BoundedPageAllocatorAllocationStatus { self.allocation_status }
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
    unsafe fn destroy(this: *mut BoundedPageAllocator) { BoundedPageAllocator::destroy(&*this) }
}

#[cfg(not(feature = "libv8.so"))]
pub static BOUNDED_PAGE_ALLOCATOR_VTABLE: rt::Const<(rt::VTable<BoundedPageAllocatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BoundedPageAllocatorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            allocate_page_size: |p0| unsafe { (*p0).allocate_page_size() },
            commit_page_size: |p0| unsafe { (*p0).commit_page_size() },
            set_random_mmap_seed: |p0, p1| unsafe { (*p0).set_random_mmap_seed(p1) },
            get_random_mmap_addr: |p0| unsafe { (*p0).get_random_mmap_addr().raw() },
            allocate_pages: |p0, p1, p2, p3, p4| unsafe {
                (*p0).allocate_pages(Ptr::new(p1), p2, p3, PageAllocatorPermission::from_raw(p4)).raw()
            },
            allocate_pages_2: |p0, p1, p2, p3, p4| unsafe {
                (*p0).allocate_pages_usize(p1, p2, PageAllocatorPermission::from_raw(p3), p4).raw()
            },
            resize_allocation_at: |p0, p1, p2, p3, p4| unsafe {
                (*p0).resize_allocation_at(Ptr::new(p1), p2, p3, PageAllocatorPermission::from_raw(p4))
            },
            free_pages: |p0, p1, p2| unsafe { (*p0).free_pages(Ptr::new(p1), p2) },
            release_pages: |p0, p1, p2, p3| unsafe { (*p0).release_pages(Ptr::new(p1), p2, p3) },
            set_permissions: |p0, p1, p2, p3| unsafe {
                (*p0).set_permissions(Ptr::new(p1), p2, PageAllocatorPermission::from_raw(p3))
            },
            recommit_pages: |p0, p1, p2, p3| unsafe {
                (*p0).recommit_pages(Ptr::new(p1), p2, PageAllocatorPermission::from_raw(p3))
            },
            discard_system_pages: |p0, p1, p2| unsafe { (*p0).discard_system_pages(Ptr::new(p1), p2) },
            decommit_pages: |p0, p1, p2| unsafe { (*p0).decommit_pages(Ptr::new(p1), p2) },
            seal_pages: |p0, p1, p2| unsafe { (*p0).seal_pages(Ptr::new(p1), p2) },
            reserve_for_shared_memory_mapping: |p0, p1, p2| unsafe {
                (*p0).reserve_for_shared_memory_mapping(Ptr::new(p1), p2)
            },
            allocate_shared_pages: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut PageAllocator).allocate_shared_pages(p1, Ptr::new(p2))
            },
            can_allocate_shared_pages: |p0| unsafe { Ptr::new(p0 as *mut PageAllocator).can_allocate_shared_pages() },
        },
    },));

#[inline]
pub unsafe fn to_string(status: BoundedPageAllocatorAllocationStatus) -> Ptr<i8> {
    match status {
        BoundedPageAllocatorAllocationStatus::Success => c"success".p(),
        BoundedPageAllocatorAllocationStatus::FailedToCommit => c"failed to commit".p(),
        BoundedPageAllocatorAllocationStatus::RanOutOfReservation => c"ran out of reservation".p(),
        BoundedPageAllocatorAllocationStatus::HintedAddressTakenOrNotFound => c"hinted address taken or not found".p(),
    }
}

impl BoundedPageAllocator {
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn construct(
        &self,
        page_allocator: Ptr<PageAllocator>,
        start: usize,
        size: usize,
        allocate_page_size: usize,
        page_initialization_mode: PageInitializationMode,
        page_freeing_mode: PageFreeingMode,
    ) {
        *self.p().cast::<PageAllocator>().m() = PageAllocator::new();
        self.m().vptr = Ptr::new(rt::table!(BOUNDED_PAGE_ALLOCATOR_VTABLE));
        self.mutex.construct();
        self.m().allocate_page_size = allocate_page_size;
        self.m().commit_page_size = page_allocator.commit_page_size();
        self.m().page_allocator = page_allocator;
        self.region_allocator.construct(start, size, self.allocate_page_size);
        self.m().page_initialization_mode = page_initialization_mode;
        self.m().page_freeing_mode = page_freeing_mode;
        self.m().allocation_status = BoundedPageAllocatorAllocationStatus::Success;
        rt::dcheck!(!page_allocator.is_null());
        rt::dcheck!(is_aligned(allocate_page_size, page_allocator.allocate_page_size()));
        rt::dcheck!(is_aligned(self.allocate_page_size, self.commit_page_size));
    }

    /// These functions are not inlined to avoid https://crbug.com/v8/8275.
    pub unsafe fn begin(&self) -> usize { self.region_allocator.begin() }

    pub unsafe fn size(&self) -> usize { self.region_allocator.size() }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn allocate_pages(
        &self,
        hint: Ptr<rt::c_void>,
        size: usize,
        alignment: usize,
        access: PageAllocatorPermission,
    ) -> Ptr<rt::c_void> {
        self.allocate_pages_usize(size, alignment, access, PageAllocatorAllocationHint::new().with_address(hint))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn allocate_pages_usize(
        &self,
        size: usize,
        alignment: usize,
        access: PageAllocatorPermission,
        hint: PageAllocatorAllocationHint,
    ) -> Ptr<rt::c_void> {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        rt::dcheck!(is_aligned(alignment, self.region_allocator.page_size()));
        rt::dcheck!(is_aligned(alignment, self.allocate_page_size));
        if size == 0 || size > self.region_allocator.size() {
            self.m().allocation_status = BoundedPageAllocatorAllocationStatus::RanOutOfReservation;
            return Ptr::null();
        }
        let mut address = RegionAllocator::ALLOCATION_FAILURE;
        let hint_address = hint.address().raw() as usize;
        if hint_address != 0
            && is_aligned(hint_address, alignment)
            && self.region_allocator.contains(hint_address, size)
        {
            if self.region_allocator.allocate_region_at(hint_address, size, RegionState::Allocated) {
                address = hint_address;
            }
        }
        let allocation_strategy: AllocationStrategy =
            if hint.may_grow() { AllocationStrategy::LargestFit } else { AllocationStrategy::FirstFit };
        if address == RegionAllocator::ALLOCATION_FAILURE {
            if alignment <= self.allocate_page_size {
                // TODO(ishell): Consider using randomized version here.
                address = self.region_allocator.allocate_region(size, allocation_strategy);
            } else {
                address = self.region_allocator.allocate_aligned_region(size, alignment);
            }
        }
        if address == RegionAllocator::ALLOCATION_FAILURE {
            self.m().allocation_status = BoundedPageAllocatorAllocationStatus::RanOutOfReservation;
            return Ptr::null();
        }
        let ptr = Ptr::new(address as *mut rt::c_void);
        // It's assumed that free regions are in kNoAccess/kNoAccessWillJitLater
        // state.
        if matches!(access, PageAllocatorPermission::NoAccess | PageAllocatorPermission::NoAccessWillJitLater) {
            self.m().allocation_status = BoundedPageAllocatorAllocationStatus::Success;
            return ptr;
        }
        if matches!(self.page_initialization_mode, PageInitializationMode::RecommitOnly) {
            if self.page_allocator.dyn_recommit_pages(ptr, size, access) {
                self.m().allocation_status = BoundedPageAllocatorAllocationStatus::Success;
                return ptr;
            }
        } else if self.page_allocator.set_permissions(ptr, size, access) {
            self.m().allocation_status = BoundedPageAllocatorAllocationStatus::Success;
            return ptr;
        }
        // This most likely means that we ran out of memory.
        check_eq!(
            self.region_allocator.free_region(address, Ptr::null()),
            size,
            c"region_allocator_.FreeRegion(address) == size"
        );
        self.m().allocation_status = BoundedPageAllocatorAllocationStatus::FailedToCommit;
        Ptr::null()
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Allocates pages at given address, returns true on success.
    pub unsafe fn allocate_pages_at(&self, address: usize, size: usize, access: PageAllocatorPermission) -> bool {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        if size == 0 || size > self.region_allocator.size() {
            self.m().allocation_status = BoundedPageAllocatorAllocationStatus::HintedAddressTakenOrNotFound;
            return false;
        }
        rt::dcheck!(is_aligned(address, self.allocate_page_size));
        rt::dcheck!(is_aligned(size, self.allocate_page_size));
        rt::dcheck!(self.region_allocator.contains(address, size));
        if !self.region_allocator.allocate_region_at(address, size, RegionState::Allocated) {
            self.m().allocation_status = BoundedPageAllocatorAllocationStatus::HintedAddressTakenOrNotFound;
            return false;
        }
        let ptr = Ptr::new(address as *mut rt::c_void);
        if !self.page_allocator.set_permissions(ptr, size, access) {
            // This most likely means that we ran out of memory.
            check_eq!(
                self.region_allocator.free_region(address, Ptr::null()),
                size,
                c"region_allocator_.FreeRegion(address) == size"
            );
            self.m().allocation_status = BoundedPageAllocatorAllocationStatus::FailedToCommit;
            return false;
        }
        self.m().allocation_status = BoundedPageAllocatorAllocationStatus::Success;
        true
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn resize_allocation_at(
        &self,
        address: Ptr<rt::c_void>,
        old_size: usize,
        new_size: usize,
        access: PageAllocatorPermission,
    ) -> bool {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        let address_at = address.raw() as usize;
        rt::dcheck!(is_aligned(old_size, self.commit_page_size));
        rt::dcheck!(is_aligned(new_size, self.commit_page_size));
        if new_size < old_size || new_size > self.region_allocator.size() {
            // Shrinking is not supported at the moment.
            return false;
        } else if new_size == old_size {
            // Nothing to do in this case.
            return true;
        }
        rt::dcheck!(old_size < new_size);
        let allocated_old_size = round_up_usize(old_size, self.allocate_page_size as isize);
        let allocated_new_size = round_up_usize(new_size, self.allocate_page_size as isize);
        if allocated_old_size < allocated_new_size {
            if !self.region_allocator.try_grow_region(address_at, allocated_new_size) {
                self.m().allocation_status = BoundedPageAllocatorAllocationStatus::HintedAddressTakenOrNotFound;
                return false;
            }
        }
        if !self.page_allocator.set_permissions(
            Ptr::new(address_at.wrapping_add(old_size) as *mut rt::c_void),
            new_size.wrapping_sub(old_size),
            access,
        ) {
            if allocated_old_size < allocated_new_size {
                // This most likely means that we ran out of memory.
                check_eq!(self.region_allocator.trim_region(address_at, allocated_old_size, Ptr::null()), allocated_new_size.wrapping_sub(allocated_old_size), c"region_allocator_.TrimRegion(address_at, allocated_old_size) == allocated_new_size - allocated_old_size");
            }
            self.m().allocation_status = BoundedPageAllocatorAllocationStatus::FailedToCommit;
            return false;
        }
        self.m().allocation_status = BoundedPageAllocatorAllocationStatus::Success;
        true
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn reserve_for_shared_memory_mapping(&self, ptr: Ptr<rt::c_void>, size: usize) -> bool {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        if size == 0 || size > self.region_allocator.size() {
            self.m().allocation_status = BoundedPageAllocatorAllocationStatus::HintedAddressTakenOrNotFound;
            return false;
        }
        let address = ptr.raw() as usize;
        rt::dcheck!(is_aligned(address, self.allocate_page_size));
        rt::dcheck!(is_aligned(size, self.commit_page_size));
        rt::dcheck!(self.region_allocator.contains(address, size));
        // Region allocator requires page size rather than commit size so just over-
        // allocate there since any extra space couldn't be used anyway.
        let region_size = round_up_usize(size, self.allocate_page_size as isize);
        if !self.region_allocator.allocate_region_at(address, region_size, RegionState::Excluded) {
            self.m().allocation_status = BoundedPageAllocatorAllocationStatus::HintedAddressTakenOrNotFound;
            return false;
        }
        let success = self.page_allocator.set_permissions(ptr, size, PageAllocatorPermission::NoAccess);
        if success {
            self.m().allocation_status = BoundedPageAllocatorAllocationStatus::Success;
        } else {
            self.m().allocation_status = BoundedPageAllocatorAllocationStatus::FailedToCommit;
        }
        success
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn free_pages(&self, raw_address: Ptr<rt::c_void>, size: usize) -> bool {
        if size == 0 || size > self.region_allocator.size() {
            return false;
        }
        // Careful: we are not locked here, do not touch BoundedPageAllocator
        // metadata.
        let address = raw_address.raw() as usize;
        // The operations below can be expensive, don't hold the lock while they
        // happen. There is still potentially contention in the kernel, but at least
        // we don't need to hold the V8-side lock.
        let success: bool;
        if matches!(self.page_initialization_mode, PageInitializationMode::AllocatedPagesMustBeZeroInitialized) {
            rt::dcheck!(!matches!(self.page_freeing_mode, PageFreeingMode::Discard));
            // When we are required to return zero-initialized pages, we decommit the
            // pages here, which will cause any wired pages to be removed by the OS.
            success = self.page_allocator.decommit_pages(raw_address, size);
            // Since we require zero-initialized pages, we must fail here if we cannot
            // decomitt the range.
            check!(success, c"success");
        } else {
            match self.page_freeing_mode {
                PageFreeingMode::MakeInaccessible => {
                    rt::dcheck!(matches!(
                        self.page_initialization_mode,
                        PageInitializationMode::AllocatedPagesCanBeUninitialized
                    ));
                    success = self.page_allocator.set_permissions(raw_address, size, PageAllocatorPermission::NoAccess);
                }
                PageFreeingMode::Discard => {
                    success = self.page_allocator.dyn_discard_system_pages(raw_address, size);
                }
            }
        }
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        check_eq!(
            size,
            self.region_allocator.free_region(address, Ptr::null()),
            c"size == region_allocator_.FreeRegion(address)"
        );
        success
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn release_pages(&self, raw_address: Ptr<rt::c_void>, size: usize, new_size: usize) -> bool {
        if size == 0 || new_size >= size || size > self.region_allocator.size() {
            return false;
        }
        let address = raw_address.raw() as usize;
        rt::dcheck!(is_aligned(address, self.allocate_page_size));
        rt::dcheck!(new_size < size);
        rt::dcheck!(is_aligned(size.wrapping_sub(new_size), self.commit_page_size));
        // This must be held until the page permissions are updated.
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        // Check if we freed any allocatable pages by this release.
        let allocated_size = round_up_usize(size, self.allocate_page_size as isize);
        let new_allocated_size = round_up_usize(new_size, self.allocate_page_size as isize);
        if new_allocated_size < allocated_size {
            self.region_allocator.trim_region(address, new_allocated_size, Ptr::null());
        }
        // Keep the region in "used" state just uncommit some pages.
        let free_address = Ptr::new(address.wrapping_add(new_size) as *mut rt::c_void);
        let free_size = size.wrapping_sub(new_size);
        if matches!(self.page_initialization_mode, PageInitializationMode::AllocatedPagesMustBeZeroInitialized) {
            rt::dcheck!(!matches!(self.page_freeing_mode, PageFreeingMode::Discard));
            // See comment in free_pages().
            return self.page_allocator.decommit_pages(free_address, free_size);
        }
        if matches!(self.page_freeing_mode, PageFreeingMode::MakeInaccessible) {
            rt::dcheck!(matches!(
                self.page_initialization_mode,
                PageInitializationMode::AllocatedPagesCanBeUninitialized
            ));
            return self.page_allocator.set_permissions(free_address, free_size, PageAllocatorPermission::NoAccess);
        }
        let _cmp = matches!(self.page_freeing_mode, PageFreeingMode::Discard);
        rt::check!(_cmp, v8_fatal, c"page_freeing_mode_ == PageFreeingMode::kDiscard");
        self.page_allocator.dyn_discard_system_pages(free_address, free_size)
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn set_permissions(
        &self,
        address: Ptr<rt::c_void>,
        size: usize,
        access: PageAllocatorPermission,
    ) -> bool {
        rt::dcheck!(is_aligned(address.raw() as usize, self.commit_page_size));
        rt::dcheck!(is_aligned(size, self.commit_page_size));
        rt::dcheck!(self.region_allocator.contains(address.raw() as usize, size));
        let success = self.page_allocator.set_permissions(address, size, access);
        if !success {
            self.m().allocation_status = BoundedPageAllocatorAllocationStatus::FailedToCommit;
        }
        success
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn recommit_pages(
        &self,
        address: Ptr<rt::c_void>,
        size: usize,
        access: PageAllocatorPermission,
    ) -> bool {
        rt::dcheck!(is_aligned(address.raw() as usize, self.commit_page_size));
        rt::dcheck!(is_aligned(size, self.commit_page_size));
        rt::dcheck!(self.region_allocator.contains(address.raw() as usize, size));
        let success = self.page_allocator.dyn_recommit_pages(address, size, access);
        if !success {
            self.m().allocation_status = BoundedPageAllocatorAllocationStatus::FailedToCommit;
        }
        success
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn discard_system_pages(&self, address: Ptr<rt::c_void>, size: usize) -> bool {
        self.page_allocator.dyn_discard_system_pages(address, size)
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn decommit_pages(&self, address: Ptr<rt::c_void>, size: usize) -> bool {
        self.page_allocator.decommit_pages(address, size)
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn seal_pages(&self, address: Ptr<rt::c_void>, size: usize) -> bool {
        self.page_allocator.dyn_seal_pages(address, size)
    }

    pub unsafe fn allocation_status_to_string(allocation_status: BoundedPageAllocatorAllocationStatus) -> Ptr<i8> {
        match allocation_status {
            BoundedPageAllocatorAllocationStatus::Success => c"Success".p(),
            BoundedPageAllocatorAllocationStatus::FailedToCommit => c"Failed to commit".p(),
            BoundedPageAllocatorAllocationStatus::RanOutOfReservation => c"Ran out of reservation".p(),
            BoundedPageAllocatorAllocationStatus::HintedAddressTakenOrNotFound => {
                c"Hinted address was taken or not found".p()
            }
        }
    }

    pub unsafe fn record_stats(&self) -> BoundedPageAllocatorStats {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        BoundedPageAllocatorStats {
            free_size: self.region_allocator.free_size(),
            largest_free_region: self.region_allocator.get_largest_free_region_size(),
            allocation_status: self.allocation_status,
        }
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/base/bounded_page_allocator.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
