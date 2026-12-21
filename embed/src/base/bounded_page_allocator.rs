// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/bounded-page-allocator.cc, src/base/bounded-page-allocator.h
// What libv8.so has in another form than src/base/bounded_page_allocator.rs, or alone.

use super::*;
use crate::include::v8_platform::PageAllocatorVtable;

impl BoundedPageAllocator {
    #[inline]
    pub unsafe fn set_random_mmap_seed(&self, seed: isize) {
        ((*self.page_allocator.cast::<Ptr<PageAllocatorVtable>>()).set_random_mmap_seed)(
            self.page_allocator.raw(),
            seed,
        );
    }

    #[inline]
    pub unsafe fn get_random_mmap_addr(&self) -> Ptr<rt::c_void> {
        Ptr::new(((*self.page_allocator.cast::<Ptr<PageAllocatorVtable>>()).get_random_mmap_addr)(
            self.page_allocator.raw(),
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BoundedPageAllocatorVtable {
    pub destroy: unsafe extern "C" fn(*mut BoundedPageAllocator),
    pub delete: unsafe extern "C" fn(*mut BoundedPageAllocator),
    pub allocate_page_size: unsafe extern "C" fn(*mut BoundedPageAllocator) -> usize,
    pub commit_page_size: unsafe extern "C" fn(*mut BoundedPageAllocator) -> usize,
    pub set_random_mmap_seed: unsafe extern "C" fn(*mut BoundedPageAllocator, isize),
    pub get_random_mmap_addr: unsafe extern "C" fn(*mut BoundedPageAllocator) -> *mut rt::c_void,
    pub allocate_pages:
        unsafe extern "C" fn(*mut BoundedPageAllocator, *mut rt::c_void, usize, usize, u32) -> *mut rt::c_void,
    pub allocate_pages_2:
        unsafe extern "C" fn(*mut BoundedPageAllocator, usize, usize, u32, rt::Words<u64, u64>) -> *mut rt::c_void,
    pub resize_allocation_at:
        unsafe extern "C" fn(*mut BoundedPageAllocator, *mut rt::c_void, usize, usize, u32) -> bool,
    pub free_pages: unsafe extern "C" fn(*mut BoundedPageAllocator, *mut rt::c_void, usize) -> bool,
    pub release_pages: unsafe extern "C" fn(*mut BoundedPageAllocator, *mut rt::c_void, usize, usize) -> bool,
    pub set_permissions: unsafe extern "C" fn(*mut BoundedPageAllocator, *mut rt::c_void, usize, u32) -> bool,
    pub recommit_pages: unsafe extern "C" fn(*mut BoundedPageAllocator, *mut rt::c_void, usize, u32) -> bool,
    pub discard_system_pages: unsafe extern "C" fn(*mut BoundedPageAllocator, *mut rt::c_void, usize) -> bool,
    pub decommit_pages: unsafe extern "C" fn(*mut BoundedPageAllocator, *mut rt::c_void, usize) -> bool,
    pub seal_pages: unsafe extern "C" fn(*mut BoundedPageAllocator, *mut rt::c_void, usize) -> bool,
    pub reserve_for_shared_memory_mapping:
        unsafe extern "C" fn(*mut BoundedPageAllocator, *mut rt::c_void, usize) -> bool,
    pub allocate_shared_pages: unsafe extern "C" fn(*mut BoundedPageAllocator, usize, *const rt::c_void) -> u64,
    pub can_allocate_shared_pages: unsafe extern "C" fn(*mut BoundedPageAllocator) -> bool,
}

unsafe extern "C" fn bounded_page_allocator_vtable_destroy(p0: *mut BoundedPageAllocator) { (*p0).destroy() }

unsafe extern "C" fn bounded_page_allocator_vtable_delete(p0: *mut BoundedPageAllocator) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn bounded_page_allocator_vtable_allocate_page_size(p0: *mut BoundedPageAllocator) -> usize {
    (*p0).allocate_page_size()
}

unsafe extern "C" fn bounded_page_allocator_vtable_commit_page_size(p0: *mut BoundedPageAllocator) -> usize {
    (*p0).commit_page_size()
}

unsafe extern "C" fn bounded_page_allocator_vtable_set_random_mmap_seed(p0: *mut BoundedPageAllocator, p1: isize) {
    (*p0).set_random_mmap_seed(p1)
}

unsafe extern "C" fn bounded_page_allocator_vtable_get_random_mmap_addr(
    p0: *mut BoundedPageAllocator,
) -> *mut rt::c_void {
    (*p0).get_random_mmap_addr().raw()
}

unsafe extern "C" fn bounded_page_allocator_vtable_allocate_pages(
    p0: *mut BoundedPageAllocator,
    p1: *mut rt::c_void,
    p2: usize,
    p3: usize,
    p4: u32,
) -> *mut rt::c_void {
    (*p0).allocate_pages(Ptr::new(p1), p2, p3, PageAllocatorPermission::from_raw(p4)).raw()
}

unsafe extern "C" fn bounded_page_allocator_vtable_allocate_pages_2(
    p0: *mut BoundedPageAllocator,
    p1: usize,
    p2: usize,
    p3: u32,
    p4: rt::Words<u64, u64>,
) -> *mut rt::c_void {
    (*p0).allocate_pages_usize(p1, p2, PageAllocatorPermission::from_raw(p3), rt::same_bytes(p4)).raw()
}

unsafe extern "C" fn bounded_page_allocator_vtable_resize_allocation_at(
    p0: *mut BoundedPageAllocator,
    p1: *mut rt::c_void,
    p2: usize,
    p3: usize,
    p4: u32,
) -> bool {
    (*p0).resize_allocation_at(Ptr::new(p1), p2, p3, PageAllocatorPermission::from_raw(p4))
}

unsafe extern "C" fn bounded_page_allocator_vtable_free_pages(
    p0: *mut BoundedPageAllocator,
    p1: *mut rt::c_void,
    p2: usize,
) -> bool {
    (*p0).free_pages(Ptr::new(p1), p2)
}

unsafe extern "C" fn bounded_page_allocator_vtable_release_pages(
    p0: *mut BoundedPageAllocator,
    p1: *mut rt::c_void,
    p2: usize,
    p3: usize,
) -> bool {
    (*p0).release_pages(Ptr::new(p1), p2, p3)
}

unsafe extern "C" fn bounded_page_allocator_vtable_set_permissions(
    p0: *mut BoundedPageAllocator,
    p1: *mut rt::c_void,
    p2: usize,
    p3: u32,
) -> bool {
    (*p0).set_permissions(Ptr::new(p1), p2, PageAllocatorPermission::from_raw(p3))
}

unsafe extern "C" fn bounded_page_allocator_vtable_recommit_pages(
    p0: *mut BoundedPageAllocator,
    p1: *mut rt::c_void,
    p2: usize,
    p3: u32,
) -> bool {
    (*p0).recommit_pages(Ptr::new(p1), p2, PageAllocatorPermission::from_raw(p3))
}

unsafe extern "C" fn bounded_page_allocator_vtable_discard_system_pages(
    p0: *mut BoundedPageAllocator,
    p1: *mut rt::c_void,
    p2: usize,
) -> bool {
    (*p0).discard_system_pages(Ptr::new(p1), p2)
}

unsafe extern "C" fn bounded_page_allocator_vtable_decommit_pages(
    p0: *mut BoundedPageAllocator,
    p1: *mut rt::c_void,
    p2: usize,
) -> bool {
    (*p0).decommit_pages(Ptr::new(p1), p2)
}

unsafe extern "C" fn bounded_page_allocator_vtable_seal_pages(
    p0: *mut BoundedPageAllocator,
    p1: *mut rt::c_void,
    p2: usize,
) -> bool {
    (*p0).seal_pages(Ptr::new(p1), p2)
}

unsafe extern "C" fn bounded_page_allocator_vtable_reserve_for_shared_memory_mapping(
    p0: *mut BoundedPageAllocator,
    p1: *mut rt::c_void,
    p2: usize,
) -> bool {
    (*p0).reserve_for_shared_memory_mapping(Ptr::new(p1), p2)
}

unsafe extern "C" fn bounded_page_allocator_vtable_allocate_shared_pages(
    p0: *mut BoundedPageAllocator,
    p1: usize,
    p2: *const rt::c_void,
) -> u64 {
    rt::same_bytes(Ptr::new(p0 as *mut PageAllocator).allocate_shared_pages(p1, Ptr::new(p2)))
}

unsafe extern "C" fn bounded_page_allocator_vtable_can_allocate_shared_pages(p0: *mut BoundedPageAllocator) -> bool {
    Ptr::new(p0 as *mut PageAllocator).can_allocate_shared_pages()
}

pub static BOUNDED_PAGE_ALLOCATOR_VTABLE: rt::Const<(rt::VTable<BoundedPageAllocatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BoundedPageAllocatorVtable {
            destroy: bounded_page_allocator_vtable_destroy,
            delete: bounded_page_allocator_vtable_delete,
            allocate_page_size: bounded_page_allocator_vtable_allocate_page_size,
            commit_page_size: bounded_page_allocator_vtable_commit_page_size,
            set_random_mmap_seed: bounded_page_allocator_vtable_set_random_mmap_seed,
            get_random_mmap_addr: bounded_page_allocator_vtable_get_random_mmap_addr,
            allocate_pages: bounded_page_allocator_vtable_allocate_pages,
            allocate_pages_2: bounded_page_allocator_vtable_allocate_pages_2,
            resize_allocation_at: bounded_page_allocator_vtable_resize_allocation_at,
            free_pages: bounded_page_allocator_vtable_free_pages,
            release_pages: bounded_page_allocator_vtable_release_pages,
            set_permissions: bounded_page_allocator_vtable_set_permissions,
            recommit_pages: bounded_page_allocator_vtable_recommit_pages,
            discard_system_pages: bounded_page_allocator_vtable_discard_system_pages,
            decommit_pages: bounded_page_allocator_vtable_decommit_pages,
            seal_pages: bounded_page_allocator_vtable_seal_pages,
            reserve_for_shared_memory_mapping: bounded_page_allocator_vtable_reserve_for_shared_memory_mapping,
            allocate_shared_pages: bounded_page_allocator_vtable_allocate_shared_pages,
            can_allocate_shared_pages: bounded_page_allocator_vtable_can_allocate_shared_pages,
        },
    },));

impl BoundedPageAllocator {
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
        self.m().commit_page_size =
            ((*page_allocator.cast::<Ptr<PageAllocatorVtable>>()).commit_page_size)(page_allocator.raw());
        self.m().page_allocator = page_allocator;
        self.region_allocator.construct(start, size, self.allocate_page_size);
        self.m().page_initialization_mode = page_initialization_mode;
        self.m().page_freeing_mode = page_freeing_mode;
        self.m().allocation_status = BoundedPageAllocatorAllocationStatus::Success;
    }

    pub unsafe fn allocate_pages(
        &self,
        hint: Ptr<rt::c_void>,
        size: usize,
        alignment: usize,
        access: PageAllocatorPermission,
    ) -> Ptr<rt::c_void> {
        Ptr::new(((*self.p().cast::<Ptr<BoundedPageAllocatorVtable>>()).allocate_pages_2)(
            self.p().raw(),
            size,
            alignment,
            access as u32,
            rt::same_bytes(PageAllocatorAllocationHint::new().with_address(hint)),
        ))
    }

    pub unsafe fn allocate_pages_usize(
        &self,
        size: usize,
        alignment: usize,
        access: PageAllocatorPermission,
        hint: PageAllocatorAllocationHint,
    ) -> Ptr<rt::c_void> {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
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
            if ((*self.page_allocator.cast::<Ptr<PageAllocatorVtable>>()).recommit_pages)(
                self.page_allocator.raw(),
                ptr.raw(),
                size,
                access as u32,
            ) {
                self.m().allocation_status = BoundedPageAllocatorAllocationStatus::Success;
                return ptr;
            }
        } else if ((*self.page_allocator.cast::<Ptr<PageAllocatorVtable>>()).set_permissions)(
            self.page_allocator.raw(),
            ptr.raw(),
            size,
            access as u32,
        ) {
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

    /// Allocates pages at given address, returns true on success.
    pub unsafe fn allocate_pages_at(&self, address: usize, size: usize, access: PageAllocatorPermission) -> bool {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        if size == 0 || size > self.region_allocator.size() {
            self.m().allocation_status = BoundedPageAllocatorAllocationStatus::HintedAddressTakenOrNotFound;
            return false;
        }
        if !self.region_allocator.allocate_region_at(address, size, RegionState::Allocated) {
            self.m().allocation_status = BoundedPageAllocatorAllocationStatus::HintedAddressTakenOrNotFound;
            return false;
        }
        let ptr = Ptr::new(address as *mut rt::c_void);
        if !((*self.page_allocator.cast::<Ptr<PageAllocatorVtable>>()).set_permissions)(
            self.page_allocator.raw(),
            ptr.raw(),
            size,
            access as u32,
        ) {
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

    pub unsafe fn resize_allocation_at(
        &self,
        address: Ptr<rt::c_void>,
        old_size: usize,
        new_size: usize,
        access: PageAllocatorPermission,
    ) -> bool {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        let address_at = address.raw() as usize;
        if new_size < old_size || new_size > self.region_allocator.size() {
            // Shrinking is not supported at the moment.
            return false;
        } else if new_size == old_size {
            // Nothing to do in this case.
            return true;
        }
        let allocated_old_size = round_up_usize(old_size, self.allocate_page_size as isize);
        let allocated_new_size = round_up_usize(new_size, self.allocate_page_size as isize);
        if allocated_old_size < allocated_new_size {
            if !self.region_allocator.try_grow_region(address_at, allocated_new_size) {
                self.m().allocation_status = BoundedPageAllocatorAllocationStatus::HintedAddressTakenOrNotFound;
                return false;
            }
        }
        if !((*self.page_allocator.cast::<Ptr<PageAllocatorVtable>>()).set_permissions)(
            self.page_allocator.raw(),
            Ptr::new(address_at.wrapping_add(old_size) as *mut rt::c_void).raw(),
            new_size.wrapping_sub(old_size),
            access as u32,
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

    pub unsafe fn reserve_for_shared_memory_mapping(&self, ptr: Ptr<rt::c_void>, size: usize) -> bool {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        if size == 0 || size > self.region_allocator.size() {
            self.m().allocation_status = BoundedPageAllocatorAllocationStatus::HintedAddressTakenOrNotFound;
            return false;
        }
        let address = ptr.raw() as usize;
        // Region allocator requires page size rather than commit size so just over-
        // allocate there since any extra space couldn't be used anyway.
        let region_size = round_up_usize(size, self.allocate_page_size as isize);
        if !self.region_allocator.allocate_region_at(address, region_size, RegionState::Excluded) {
            self.m().allocation_status = BoundedPageAllocatorAllocationStatus::HintedAddressTakenOrNotFound;
            return false;
        }
        let success: bool = ((*self.page_allocator.cast::<Ptr<PageAllocatorVtable>>()).set_permissions)(
            self.page_allocator.raw(),
            ptr.raw(),
            size,
            PageAllocatorPermission::NoAccess as u32,
        );
        if success {
            self.m().allocation_status = BoundedPageAllocatorAllocationStatus::Success;
        } else {
            self.m().allocation_status = BoundedPageAllocatorAllocationStatus::FailedToCommit;
        }
        success
    }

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
            // When we are required to return zero-initialized pages, we decommit the
            // pages here, which will cause any wired pages to be removed by the OS.
            success = ((*self.page_allocator.cast::<Ptr<PageAllocatorVtable>>()).decommit_pages)(
                self.page_allocator.raw(),
                raw_address.raw(),
                size,
            );
            // Since we require zero-initialized pages, we must fail here if we cannot
            // decomitt the range.
            check!(success, c"success");
        } else {
            match self.page_freeing_mode {
                PageFreeingMode::MakeInaccessible => {
                    success = ((*self.page_allocator.cast::<Ptr<PageAllocatorVtable>>()).set_permissions)(
                        self.page_allocator.raw(),
                        raw_address.raw(),
                        size,
                        PageAllocatorPermission::NoAccess as u32,
                    );
                }
                PageFreeingMode::Discard => {
                    success = ((*self.page_allocator.cast::<Ptr<PageAllocatorVtable>>()).discard_system_pages)(
                        self.page_allocator.raw(),
                        raw_address.raw(),
                        size,
                    );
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

    pub unsafe fn release_pages(&self, raw_address: Ptr<rt::c_void>, size: usize, new_size: usize) -> bool {
        if size == 0 || new_size >= size || size > self.region_allocator.size() {
            return false;
        }
        let address = raw_address.raw() as usize;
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
            // See comment in free_pages().
            return ((*self.page_allocator.cast::<Ptr<PageAllocatorVtable>>()).decommit_pages)(
                self.page_allocator.raw(),
                free_address.raw(),
                free_size,
            );
        }
        if matches!(self.page_freeing_mode, PageFreeingMode::MakeInaccessible) {
            return ((*self.page_allocator.cast::<Ptr<PageAllocatorVtable>>()).set_permissions)(
                self.page_allocator.raw(),
                free_address.raw(),
                free_size,
                PageAllocatorPermission::NoAccess as u32,
            );
        }
        let _cmp = matches!(self.page_freeing_mode, PageFreeingMode::Discard);
        rt::check!(_cmp, v8_fatal, c"page_freeing_mode_ == PageFreeingMode::kDiscard");
        ((*self.page_allocator.cast::<Ptr<PageAllocatorVtable>>()).discard_system_pages)(
            self.page_allocator.raw(),
            free_address.raw(),
            free_size,
        )
    }

    pub unsafe fn set_permissions(
        &self,
        address: Ptr<rt::c_void>,
        size: usize,
        access: PageAllocatorPermission,
    ) -> bool {
        let success: bool = ((*self.page_allocator.cast::<Ptr<PageAllocatorVtable>>()).set_permissions)(
            self.page_allocator.raw(),
            address.raw(),
            size,
            access as u32,
        );
        if !success {
            self.m().allocation_status = BoundedPageAllocatorAllocationStatus::FailedToCommit;
        }
        success
    }

    pub unsafe fn recommit_pages(
        &self,
        address: Ptr<rt::c_void>,
        size: usize,
        access: PageAllocatorPermission,
    ) -> bool {
        let success: bool = ((*self.page_allocator.cast::<Ptr<PageAllocatorVtable>>()).recommit_pages)(
            self.page_allocator.raw(),
            address.raw(),
            size,
            access as u32,
        );
        if !success {
            self.m().allocation_status = BoundedPageAllocatorAllocationStatus::FailedToCommit;
        }
        success
    }

    pub unsafe fn discard_system_pages(&self, address: Ptr<rt::c_void>, size: usize) -> bool {
        ((*self.page_allocator.cast::<Ptr<PageAllocatorVtable>>()).discard_system_pages)(
            self.page_allocator.raw(),
            address.raw(),
            size,
        )
    }

    pub unsafe fn decommit_pages(&self, address: Ptr<rt::c_void>, size: usize) -> bool {
        ((*self.page_allocator.cast::<Ptr<PageAllocatorVtable>>()).decommit_pages)(
            self.page_allocator.raw(),
            address.raw(),
            size,
        )
    }

    pub unsafe fn seal_pages(&self, address: Ptr<rt::c_void>, size: usize) -> bool {
        ((*self.page_allocator.cast::<Ptr<PageAllocatorVtable>>()).seal_pages)(
            self.page_allocator.raw(),
            address.raw(),
            size,
        )
    }
}
