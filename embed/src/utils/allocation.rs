// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/utils/allocation.cc, src/utils/allocation.h
// What libv8.so has in another form than src/utils/allocation.rs, or alone.

use super::*;
use crate::include::v8_platform::{PageAllocatorVtable, PlatformVtable};

impl PageAllocatorInitializer {
    #[inline]
    pub unsafe fn new() -> Self {
        let object = V8::get_current_platform();
        let mut this =
            Self { page_allocator: ((**(object as *const *const PlatformVtable)).get_page_allocator)(object) };
        if this.page_allocator.is_null() {
            if DEFAULT_PAGE_ALLOCATOR_GUARD.begin() {
                LeakyObject::<page_allocator::PageAllocator>::construct_2(DEFAULT_PAGE_ALLOCATOR.p());
                DEFAULT_PAGE_ALLOCATOR_GUARD.end();
            }
            this.page_allocator =
                LeakyObject::<page_allocator::PageAllocator>::get(DEFAULT_PAGE_ALLOCATOR.p()) as *mut PageAllocator;
        }
        this
    }
}

pub unsafe fn allocate_page_size() -> usize {
    let object = get_platform_page_allocator();
    ((**(object as *const *const PageAllocatorVtable)).allocate_page_size)(object)
}

pub unsafe fn commit_page_size() -> usize {
    let object = get_platform_page_allocator();
    ((**(object as *const *const PageAllocatorVtable)).commit_page_size)(object)
}

pub unsafe fn get_random_mmap_addr() -> *mut rt::c_void {
    let object = get_platform_page_allocator();
    ((**(object as *const *const PageAllocatorVtable)).get_random_mmap_addr)(object)
}

pub unsafe fn allocate_pages(
    page_allocator: *mut PageAllocator,
    size: usize,
    alignment: usize,
    access: PageAllocatorPermission,
    mut hint: PageAllocatorAllocationHint,
) -> *mut rt::c_void {
    if hint.address().is_null() && V8_FLAGS.randomize_all_allocations.to_bool() {
        hint = hint.with_address(aligned_address(
            ((**(page_allocator as *const *const PageAllocatorVtable)).get_random_mmap_addr)(page_allocator),
            alignment,
        ));
    }
    let mut result: *mut rt::c_void = std::ptr::null_mut::<rt::c_void>();
    for _ in 0..ALLOCATION_TRIES {
        result = ((**(page_allocator as *const *const PageAllocatorVtable)).allocate_pages_2)(
            page_allocator,
            size,
            alignment,
            access as u32,
            hint,
        );
        if !result.is_null() {
            break;
        }
        on_critical_memory_pressure();
    }
    result
}

pub unsafe fn free_pages(page_allocator: *mut PageAllocator, address: *mut rt::c_void, size: usize) {
    if !((**(page_allocator as *const *const PageAllocatorVtable)).free_pages)(page_allocator, address, size) {
        V8::fatal_process_out_of_memory(std::ptr::null_mut::<Isolate>(), c"FreePages".as_ptr(), NO_OOM_DETAILS.p());
    }
}

pub unsafe fn release_pages(
    page_allocator: *mut PageAllocator,
    address: *mut rt::c_void,
    size: usize,
    new_size: usize,
) {
    check!(
        ((**(page_allocator as *const *const PageAllocatorVtable)).release_pages)(
            page_allocator,
            address,
            size,
            new_size
        ),
        c"page_allocator->ReleasePages(address, size, new_size)"
    );
}

pub unsafe fn set_permissions_void(
    page_allocator: *mut PageAllocator,
    address: *mut rt::c_void,
    size: usize,
    access: PageAllocatorPermission,
) -> bool {
    ((**(page_allocator as *const *const PageAllocatorVtable)).set_permissions)(
        page_allocator,
        address,
        size,
        access as u32,
    )
}

pub unsafe fn on_critical_memory_pressure() {
    if V8_FLAGS.memory_pool_release_on_malloc_failures.to_bool() {
        MemoryPool::release_all_immediately(IsolateGroup::memory_pool(IsolateGroup::current()));
    }
    let object = V8::get_current_platform();
    ((**(object as *const *const PlatformVtable)).on_critical_memory_pressure)(object);
}

impl VirtualMemory {
    pub unsafe fn construct_with_page_allocator(
        this: *mut Self,
        page_allocator: *mut PageAllocator,
        size: usize,
        hint: PageAllocatorAllocationHint,
        mut alignment: usize,
        permissions: PageAllocatorPermission,
    ) {
        (*this).page_allocator = page_allocator;
        (*this).region = AddressRegion::new();
        let page_size: usize = ((**((*this).page_allocator as *const *const PageAllocatorVtable)).allocate_page_size)(
            (*this).page_allocator,
        );
        alignment = round_up_usize(alignment, page_size as isize);
        let address = allocate_pages(
            (*this).page_allocator,
            round_up_usize(size, page_size as isize),
            alignment,
            permissions,
            hint,
        ) as usize;
        if address != NULL_ADDRESS {
            (*this).region = AddressRegion::with_address(address, size);
        }
    }
}

impl VirtualMemory {
    pub unsafe fn set_permissions(
        this: *mut Self,
        address: usize,
        size: usize,
        access: PageAllocatorPermission,
    ) -> bool {
        check!(Self::in_vm(this, address, size), c"InVM(address, size)");
        let result: bool = ((**((*this).page_allocator as *const *const PageAllocatorVtable)).set_permissions)(
            (*this).page_allocator,
            address as *mut rt::c_void,
            size,
            access as u32,
        );
        result
    }

    pub unsafe fn recommit_pages(
        this: *mut Self,
        address: usize,
        size: usize,
        access: PageAllocatorPermission,
    ) -> bool {
        check!(Self::in_vm(this, address, size), c"InVM(address, size)");
        let result: bool = ((**((*this).page_allocator as *const *const PageAllocatorVtable)).recommit_pages)(
            (*this).page_allocator,
            address as *mut rt::c_void,
            size,
            access as u32,
        );
        result
    }

    pub unsafe fn resize(this: *mut Self, address: usize, new_size: usize, access: PageAllocatorPermission) -> bool {
        if !((**((*this).page_allocator as *const *const PageAllocatorVtable)).resize_allocation_at)(
            (*this).page_allocator,
            address as *mut rt::c_void,
            (*this).region.size(),
            new_size,
            access as u32,
        ) {
            return false;
        }
        AddressRegion::set_size(&raw mut (*this).region, new_size);
        true
    }

    pub unsafe fn discard_system_pages(this: *mut Self, address: usize, size: usize) -> bool {
        check!(Self::in_vm(this, address, size), c"InVM(address, size)");
        let result: bool = ((**((*this).page_allocator as *const *const PageAllocatorVtable)).discard_system_pages)(
            (*this).page_allocator,
            address as *mut rt::c_void,
            size,
        );
        result
    }

    pub unsafe fn free(this: *mut Self) {
        // Notice: Order is important here. The VirtualMemory object might live
        // inside the allocated region.
        let page_allocator = (*this).page_allocator;
        let region = (*this).region;
        Self::reset(this);
        // free_pages expects size to be aligned to allocation granularity however
        // release_pages may leave size at only commit granularity. Align it here.
        free_pages(
            page_allocator,
            region.begin() as *mut rt::c_void,
            round_up_usize(
                region.size(),
                ((**(page_allocator as *const *const PageAllocatorVtable)).allocate_page_size)(page_allocator) as isize,
            ),
        );
    }
}

impl VirtualMemoryCage {
    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = rt::table!(VIRTUAL_MEMORY_CAGE_VTABLE);
        Self::free(this);
        VirtualMemory::destroy(&raw mut (*this).reservation);
        unique_ptr::<BoundedPageAllocator, default_delete<BoundedPageAllocator>>::destroy_bounded_page_allocator(
            &raw mut (*this).page_allocator,
        );
    }

    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        (*this).base = (*other).base;
        (*this).size = (*other).size;
        unique_ptr::<BoundedPageAllocator, default_delete<BoundedPageAllocator>>::assign_move_bounded_page_allocator(
            &raw mut (*this).page_allocator,
            &raw mut (*other).page_allocator,
        );
        VirtualMemory::assign_move(&raw mut (*this).reservation, &raw mut (*other).reservation);
        (*other).base = NULL_ADDRESS;
        (*other).size = 0;
        this
    }

    /// A number of attempts is made to try to reserve a region that satisfies the
    /// constraints in params, but this may fail. The base address may be different
    /// than the one requested.
    /// If an existing reservation is provided, it will be used for this cage
    /// instead. The caller retains ownership of the reservation and is responsible
    /// for keeping the memory reserved during the lifetime of this object.
    pub unsafe fn init_reservation(
        this: *mut Self,
        params: *const ReservationParams,
        existing_reservation: AddressRegion,
    ) -> bool {
        let allocate_page_size: usize = ((**((*params).page_allocator as *const *const PageAllocatorVtable))
            .allocate_page_size)((*params).page_allocator);
        check!(
            is_aligned((*params).reservation_size, allocate_page_size),
            c"IsAligned(params.reservation_size, allocate_page_size)"
        );
        check!((*params).base_alignment == ReservationParams::ANY_BASE_ALIGNMENT || is_aligned((*params).base_alignment, allocate_page_size), c"params.base_alignment == ReservationParams::kAnyBaseAlignment || IsAligned(params.base_alignment, allocate_page_size)");
        if !existing_reservation.is_empty() {
            check_eq_3!(
                existing_reservation.size(),
                (*params).reservation_size,
                c"existing_reservation.size() == params.reservation_size"
            );
            check!((*params).base_alignment == ReservationParams::ANY_BASE_ALIGNMENT || is_aligned(existing_reservation.begin(), (*params).base_alignment), c"params.base_alignment == ReservationParams::kAnyBaseAlignment || IsAligned(existing_reservation.begin(), params.base_alignment)");
            VirtualMemory::assign_move(
                &raw mut (*this).reservation,
                &mut rt::scoped(VirtualMemory::new(
                    (*params).page_allocator,
                    existing_reservation.begin(),
                    existing_reservation.size(),
                ))
                .0,
            );
            (*this).base = VirtualMemory::address(&raw const (*this).reservation);
        } else {
            let hint = (*params).requested_start_hint;
            // Require the hint to be properly aligned because here it's not clear
            // anymore whether it should be rounded up or down.
            check!(is_aligned(hint, (*params).base_alignment), c"IsAligned(hint, params.base_alignment)");
            rt::object!(
                reservation = VirtualMemory::construct_with_page_allocator(
                    (*params).page_allocator,
                    (*params).reservation_size,
                    PageAllocatorAllocationHint::new().with_address(hint as *mut rt::c_void),
                    (*params).base_alignment,
                    (*params).permissions
                )
            );
            // The virtual memory reservation fails only due to OOM.
            if !VirtualMemory::is_reserved(reservation) {
                return false;
            }
            VirtualMemory::assign_move(&raw mut (*this).reservation, reservation);
            (*this).base = VirtualMemory::address(&raw const (*this).reservation);
            check_eq_3!(
                VirtualMemory::size(&raw const (*this).reservation),
                (*params).reservation_size,
                c"reservation_.size() == params.reservation_size"
            );
        }
        let _cmp = cmp_ne_impl_usize((*this).base, NULL_ADDRESS);
        rt::check!(_cmp, v8_fatal, c"base_ != kNullAddress");
        check!(is_aligned((*this).base, (*params).base_alignment), c"IsAligned(base_, params.base_alignment)");
        let allocatable_base = round_up_usize((*this).base, (*params).page_size as isize);
        let allocatable_size = round_down_usize(
            (*params).reservation_size.wrapping_sub(allocatable_base.wrapping_sub((*this).base)),
            (*params).page_size as isize,
        );
        (*this).size = allocatable_base.wrapping_add(allocatable_size).wrapping_sub((*this).base);
        unique_ptr::<BoundedPageAllocator, default_delete<BoundedPageAllocator>>::assign_move_bounded_page_allocator(
            &raw mut (*this).page_allocator,
            &mut rt::scoped(make_unique_bounded_page_allocator(
                (*params).page_allocator,
                allocatable_base,
                allocatable_size,
                (*params).page_size,
                (*params).page_initialization_mode,
                (*params).page_freeing_mode,
            ))
            .0,
        );
        true
    }

    pub unsafe fn free(this: *mut Self) {
        if Self::is_reserved(this) {
            (*this).base = NULL_ADDRESS;
            (*this).size = 0;
            unique_ptr::<BoundedPageAllocator, default_delete<BoundedPageAllocator>>::reset_bounded_page_allocator(
                &raw mut (*this).page_allocator,
                std::ptr::null_mut::<BoundedPageAllocator>(),
            );
            VirtualMemory::free(&raw mut (*this).reservation);
        }
    }
}
