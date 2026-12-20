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
    pub unsafe fn set_random_mmap_seed(this: *mut Self, seed: isize) {
        ((**((*this).page_allocator as *const *const PageAllocatorVtable)).set_random_mmap_seed)(
            (*this).page_allocator,
            seed,
        );
    }

    #[inline]
    pub unsafe fn get_random_mmap_addr(this: *mut Self) -> *mut rt::c_void {
        ((**((*this).page_allocator as *const *const PageAllocatorVtable)).get_random_mmap_addr)((*this).page_allocator)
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
    pub allocate_pages_2: unsafe extern "C" fn(
        *mut BoundedPageAllocator,
        usize,
        usize,
        u32,
        PageAllocatorAllocationHint,
    ) -> *mut rt::c_void,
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
    pub allocate_shared_pages: unsafe extern "C" fn(*mut BoundedPageAllocator, usize, *const rt::c_void) -> usize,
    pub can_allocate_shared_pages: unsafe extern "C" fn(*mut BoundedPageAllocator) -> bool,
}

unsafe extern "C" fn bounded_page_allocator_vtable_destroy(p0: *mut BoundedPageAllocator) {
    BoundedPageAllocator::destroy(p0)
}

unsafe extern "C" fn bounded_page_allocator_vtable_delete(p0: *mut BoundedPageAllocator) {
    BoundedPageAllocator::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn bounded_page_allocator_vtable_allocate_page_size(p0: *mut BoundedPageAllocator) -> usize {
    BoundedPageAllocator::allocate_page_size(p0)
}

unsafe extern "C" fn bounded_page_allocator_vtable_commit_page_size(p0: *mut BoundedPageAllocator) -> usize {
    BoundedPageAllocator::commit_page_size(p0)
}

unsafe extern "C" fn bounded_page_allocator_vtable_set_random_mmap_seed(p0: *mut BoundedPageAllocator, p1: isize) {
    BoundedPageAllocator::set_random_mmap_seed(p0, p1)
}

unsafe extern "C" fn bounded_page_allocator_vtable_get_random_mmap_addr(
    p0: *mut BoundedPageAllocator,
) -> *mut rt::c_void {
    BoundedPageAllocator::get_random_mmap_addr(p0)
}

unsafe extern "C" fn bounded_page_allocator_vtable_allocate_pages(
    p0: *mut BoundedPageAllocator,
    p1: *mut rt::c_void,
    p2: usize,
    p3: usize,
    p4: u32,
) -> *mut rt::c_void {
    BoundedPageAllocator::allocate_pages(p0, p1, p2, p3, PageAllocatorPermission::from_raw(p4))
}

unsafe extern "C" fn bounded_page_allocator_vtable_allocate_pages_2(
    p0: *mut BoundedPageAllocator,
    p1: usize,
    p2: usize,
    p3: u32,
    p4: PageAllocatorAllocationHint,
) -> *mut rt::c_void {
    BoundedPageAllocator::allocate_pages_usize(p0, p1, p2, PageAllocatorPermission::from_raw(p3), p4)
}

unsafe extern "C" fn bounded_page_allocator_vtable_resize_allocation_at(
    p0: *mut BoundedPageAllocator,
    p1: *mut rt::c_void,
    p2: usize,
    p3: usize,
    p4: u32,
) -> bool {
    BoundedPageAllocator::resize_allocation_at(p0, p1, p2, p3, PageAllocatorPermission::from_raw(p4))
}

unsafe extern "C" fn bounded_page_allocator_vtable_free_pages(
    p0: *mut BoundedPageAllocator,
    p1: *mut rt::c_void,
    p2: usize,
) -> bool {
    BoundedPageAllocator::free_pages(p0, p1, p2)
}

unsafe extern "C" fn bounded_page_allocator_vtable_release_pages(
    p0: *mut BoundedPageAllocator,
    p1: *mut rt::c_void,
    p2: usize,
    p3: usize,
) -> bool {
    BoundedPageAllocator::release_pages(p0, p1, p2, p3)
}

unsafe extern "C" fn bounded_page_allocator_vtable_set_permissions(
    p0: *mut BoundedPageAllocator,
    p1: *mut rt::c_void,
    p2: usize,
    p3: u32,
) -> bool {
    BoundedPageAllocator::set_permissions(p0, p1, p2, PageAllocatorPermission::from_raw(p3))
}

unsafe extern "C" fn bounded_page_allocator_vtable_recommit_pages(
    p0: *mut BoundedPageAllocator,
    p1: *mut rt::c_void,
    p2: usize,
    p3: u32,
) -> bool {
    BoundedPageAllocator::recommit_pages(p0, p1, p2, PageAllocatorPermission::from_raw(p3))
}

unsafe extern "C" fn bounded_page_allocator_vtable_discard_system_pages(
    p0: *mut BoundedPageAllocator,
    p1: *mut rt::c_void,
    p2: usize,
) -> bool {
    BoundedPageAllocator::discard_system_pages(p0, p1, p2)
}

unsafe extern "C" fn bounded_page_allocator_vtable_decommit_pages(
    p0: *mut BoundedPageAllocator,
    p1: *mut rt::c_void,
    p2: usize,
) -> bool {
    BoundedPageAllocator::decommit_pages(p0, p1, p2)
}

unsafe extern "C" fn bounded_page_allocator_vtable_seal_pages(
    p0: *mut BoundedPageAllocator,
    p1: *mut rt::c_void,
    p2: usize,
) -> bool {
    BoundedPageAllocator::seal_pages(p0, p1, p2)
}

unsafe extern "C" fn bounded_page_allocator_vtable_reserve_for_shared_memory_mapping(
    p0: *mut BoundedPageAllocator,
    p1: *mut rt::c_void,
    p2: usize,
) -> bool {
    BoundedPageAllocator::reserve_for_shared_memory_mapping(p0, p1, p2)
}

unsafe extern "C" fn bounded_page_allocator_vtable_allocate_shared_pages(
    p0: *mut BoundedPageAllocator,
    p1: usize,
    p2: *const rt::c_void,
) -> usize {
    rt::same_bytes(PageAllocator::allocate_shared_pages(p0 as *mut PageAllocator, p1, p2))
}

unsafe extern "C" fn bounded_page_allocator_vtable_can_allocate_shared_pages(p0: *mut BoundedPageAllocator) -> bool {
    PageAllocator::can_allocate_shared_pages(p0 as *mut PageAllocator)
}

pub static BOUNDED_PAGE_ALLOCATOR_VTABLE: rt::Const<(rt::VTable<BoundedPageAllocatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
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
        (*this).commit_page_size =
            ((**(page_allocator as *const *const PageAllocatorVtable)).commit_page_size)(page_allocator);
        (*this).page_allocator = page_allocator;
        RegionAllocator::construct(&raw mut (*this).region_allocator, start, size, (*this).allocate_page_size);
        (*this).page_initialization_mode = page_initialization_mode;
        (*this).page_freeing_mode = page_freeing_mode;
        (*this).allocation_status = BoundedPageAllocatorAllocationStatus::Success;
    }

    pub unsafe fn allocate_pages(
        this: *mut Self,
        hint: *mut rt::c_void,
        size: usize,
        alignment: usize,
        access: PageAllocatorPermission,
    ) -> *mut rt::c_void {
        ((**(this as *const *const BoundedPageAllocatorVtable)).allocate_pages_2)(
            this,
            size,
            alignment,
            access as u32,
            PageAllocatorAllocationHint::new().with_address(hint),
        )
    }

    pub unsafe fn allocate_pages_usize(
        this: *mut Self,
        size: usize,
        alignment: usize,
        access: PageAllocatorPermission,
        hint: PageAllocatorAllocationHint,
    ) -> *mut rt::c_void {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        if size == 0 || size > RegionAllocator::size(&raw const (*this).region_allocator) {
            (*this).allocation_status = BoundedPageAllocatorAllocationStatus::RanOutOfReservation;
            return std::ptr::null_mut::<rt::c_void>();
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
            return std::ptr::null_mut::<rt::c_void>();
        }
        let ptr = address as *mut rt::c_void;
        // It's assumed that free regions are in kNoAccess/kNoAccessWillJitLater
        // state.
        if matches!(access, PageAllocatorPermission::NoAccess | PageAllocatorPermission::NoAccessWillJitLater) {
            (*this).allocation_status = BoundedPageAllocatorAllocationStatus::Success;
            return ptr;
        }
        if matches!((*this).page_initialization_mode, PageInitializationMode::RecommitOnly) {
            if ((**((*this).page_allocator as *const *const PageAllocatorVtable)).recommit_pages)(
                (*this).page_allocator,
                ptr,
                size,
                access as u32,
            ) {
                (*this).allocation_status = BoundedPageAllocatorAllocationStatus::Success;
                return ptr;
            }
        } else if ((**((*this).page_allocator as *const *const PageAllocatorVtable)).set_permissions)(
            (*this).page_allocator,
            ptr,
            size,
            access as u32,
        ) {
            (*this).allocation_status = BoundedPageAllocatorAllocationStatus::Success;
            return ptr;
        }
        // This most likely means that we ran out of memory.
        check_eq_3!(
            RegionAllocator::free_region(
                &raw mut (*this).region_allocator,
                address,
                std::ptr::null_mut::<AddressRegion>()
            ),
            size,
            c"region_allocator_.FreeRegion(address) == size"
        );
        (*this).allocation_status = BoundedPageAllocatorAllocationStatus::FailedToCommit;
        std::ptr::null_mut::<rt::c_void>()
    }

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
        if !((**((*this).page_allocator as *const *const PageAllocatorVtable)).set_permissions)(
            (*this).page_allocator,
            ptr,
            size,
            access as u32,
        ) {
            // This most likely means that we ran out of memory.
            check_eq_3!(
                RegionAllocator::free_region(
                    &raw mut (*this).region_allocator,
                    address,
                    std::ptr::null_mut::<AddressRegion>()
                ),
                size,
                c"region_allocator_.FreeRegion(address) == size"
            );
            (*this).allocation_status = BoundedPageAllocatorAllocationStatus::FailedToCommit;
            return false;
        }
        (*this).allocation_status = BoundedPageAllocatorAllocationStatus::Success;
        true
    }

    pub unsafe fn resize_allocation_at(
        this: *mut Self,
        address: *mut rt::c_void,
        old_size: usize,
        new_size: usize,
        access: PageAllocatorPermission,
    ) -> bool {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        let address_at = address as usize;
        if new_size < old_size || new_size > RegionAllocator::size(&raw const (*this).region_allocator) {
            // Shrinking is not supported at the moment.
            return false;
        } else if new_size == old_size {
            // Nothing to do in this case.
            return true;
        }
        let allocated_old_size = round_up_usize(old_size, (*this).allocate_page_size as isize);
        let allocated_new_size = round_up_usize(new_size, (*this).allocate_page_size as isize);
        if allocated_old_size < allocated_new_size {
            if !RegionAllocator::try_grow_region(&raw mut (*this).region_allocator, address_at, allocated_new_size) {
                (*this).allocation_status = BoundedPageAllocatorAllocationStatus::HintedAddressTakenOrNotFound;
                return false;
            }
        }
        if !((**((*this).page_allocator as *const *const PageAllocatorVtable)).set_permissions)(
            (*this).page_allocator,
            address_at.wrapping_add(old_size) as *mut rt::c_void,
            new_size.wrapping_sub(old_size),
            access as u32,
        ) {
            if allocated_old_size < allocated_new_size {
                // This most likely means that we ran out of memory.
                check_eq_3!(RegionAllocator::trim_region(&raw mut (*this).region_allocator, address_at, allocated_old_size, std::ptr::null_mut::<AddressRegion>()), allocated_new_size.wrapping_sub(allocated_old_size), c"region_allocator_.TrimRegion(address_at, allocated_old_size) == allocated_new_size - allocated_old_size");
            }
            (*this).allocation_status = BoundedPageAllocatorAllocationStatus::FailedToCommit;
            return false;
        }
        (*this).allocation_status = BoundedPageAllocatorAllocationStatus::Success;
        true
    }

    pub unsafe fn reserve_for_shared_memory_mapping(this: *mut Self, ptr: *mut rt::c_void, size: usize) -> bool {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        if size == 0 || size > RegionAllocator::size(&raw const (*this).region_allocator) {
            (*this).allocation_status = BoundedPageAllocatorAllocationStatus::HintedAddressTakenOrNotFound;
            return false;
        }
        let address = ptr as usize;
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
        let success: bool = ((**((*this).page_allocator as *const *const PageAllocatorVtable)).set_permissions)(
            (*this).page_allocator,
            ptr,
            size,
            PageAllocatorPermission::NoAccess as u32,
        );
        if success {
            (*this).allocation_status = BoundedPageAllocatorAllocationStatus::Success;
        } else {
            (*this).allocation_status = BoundedPageAllocatorAllocationStatus::FailedToCommit;
        }
        success
    }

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
            // When we are required to return zero-initialized pages, we decommit the
            // pages here, which will cause any wired pages to be removed by the OS.
            success = ((**((*this).page_allocator as *const *const PageAllocatorVtable)).decommit_pages)(
                (*this).page_allocator,
                raw_address,
                size,
            );
            // Since we require zero-initialized pages, we must fail here if we cannot
            // decomitt the range.
            check!(success, c"success");
        } else {
            match (*this).page_freeing_mode {
                PageFreeingMode::MakeInaccessible => {
                    success = ((**((*this).page_allocator as *const *const PageAllocatorVtable)).set_permissions)(
                        (*this).page_allocator,
                        raw_address,
                        size,
                        PageAllocatorPermission::NoAccess as u32,
                    );
                }
                PageFreeingMode::Discard => {
                    success = ((**((*this).page_allocator as *const *const PageAllocatorVtable)).discard_system_pages)(
                        (*this).page_allocator,
                        raw_address,
                        size,
                    );
                }
            }
        }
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
        success
    }

    pub unsafe fn release_pages(this: *mut Self, raw_address: *mut rt::c_void, size: usize, new_size: usize) -> bool {
        if size == 0 || new_size >= size || size > RegionAllocator::size(&raw const (*this).region_allocator) {
            return false;
        }
        let address = raw_address as usize;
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
                std::ptr::null_mut::<AddressRegion>(),
            );
        }
        // Keep the region in "used" state just uncommit some pages.
        let free_address = address.wrapping_add(new_size) as *mut rt::c_void;
        let free_size = size.wrapping_sub(new_size);
        if matches!((*this).page_initialization_mode, PageInitializationMode::AllocatedPagesMustBeZeroInitialized) {
            // See comment in free_pages().
            return ((**((*this).page_allocator as *const *const PageAllocatorVtable)).decommit_pages)(
                (*this).page_allocator,
                free_address,
                free_size,
            );
        }
        if matches!((*this).page_freeing_mode, PageFreeingMode::MakeInaccessible) {
            return ((**((*this).page_allocator as *const *const PageAllocatorVtable)).set_permissions)(
                (*this).page_allocator,
                free_address,
                free_size,
                PageAllocatorPermission::NoAccess as u32,
            );
        }
        let _cmp = cmp_eq_impl_page_freeing_mode((*this).page_freeing_mode, PageFreeingMode::Discard);
        rt::check!(_cmp, v8_fatal, c"page_freeing_mode_ == PageFreeingMode::kDiscard");
        ((**((*this).page_allocator as *const *const PageAllocatorVtable)).discard_system_pages)(
            (*this).page_allocator,
            free_address,
            free_size,
        )
    }

    pub unsafe fn set_permissions(
        this: *mut Self,
        address: *mut rt::c_void,
        size: usize,
        access: PageAllocatorPermission,
    ) -> bool {
        let success: bool = ((**((*this).page_allocator as *const *const PageAllocatorVtable)).set_permissions)(
            (*this).page_allocator,
            address,
            size,
            access as u32,
        );
        if !success {
            (*this).allocation_status = BoundedPageAllocatorAllocationStatus::FailedToCommit;
        }
        success
    }

    pub unsafe fn recommit_pages(
        this: *mut Self,
        address: *mut rt::c_void,
        size: usize,
        access: PageAllocatorPermission,
    ) -> bool {
        let success: bool = ((**((*this).page_allocator as *const *const PageAllocatorVtable)).recommit_pages)(
            (*this).page_allocator,
            address,
            size,
            access as u32,
        );
        if !success {
            (*this).allocation_status = BoundedPageAllocatorAllocationStatus::FailedToCommit;
        }
        success
    }

    pub unsafe fn discard_system_pages(this: *mut Self, address: *mut rt::c_void, size: usize) -> bool {
        ((**((*this).page_allocator as *const *const PageAllocatorVtable)).discard_system_pages)(
            (*this).page_allocator,
            address,
            size,
        )
    }

    pub unsafe fn decommit_pages(this: *mut Self, address: *mut rt::c_void, size: usize) -> bool {
        ((**((*this).page_allocator as *const *const PageAllocatorVtable)).decommit_pages)(
            (*this).page_allocator,
            address,
            size,
        )
    }

    pub unsafe fn seal_pages(this: *mut Self, address: *mut rt::c_void, size: usize) -> bool {
        ((**((*this).page_allocator as *const *const PageAllocatorVtable)).seal_pages)(
            (*this).page_allocator,
            address,
            size,
        )
    }
}
