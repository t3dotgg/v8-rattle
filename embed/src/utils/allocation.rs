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
        let mut this = Self {
            page_allocator: Ptr::new(((*object.cast::<Ptr<PlatformVtable>>()).get_page_allocator)(object.raw())),
        };
        if this.page_allocator.is_null() {
            if DEFAULT_PAGE_ALLOCATOR_GUARD.begin() {
                DEFAULT_PAGE_ALLOCATOR.p().construct_page_allocator();
                DEFAULT_PAGE_ALLOCATOR_GUARD.end();
            }
            this.page_allocator = DEFAULT_PAGE_ALLOCATOR.p().get().cast();
        }
        this
    }
}

pub unsafe fn allocate_page_size() -> usize {
    let object = get_platform_page_allocator();
    ((*object.cast::<Ptr<PageAllocatorVtable>>()).allocate_page_size)(object.raw())
}

pub unsafe fn commit_page_size() -> usize {
    let object = get_platform_page_allocator();
    ((*object.cast::<Ptr<PageAllocatorVtable>>()).commit_page_size)(object.raw())
}

pub unsafe fn get_random_mmap_addr() -> Ptr<rt::c_void> {
    let object = get_platform_page_allocator();
    Ptr::new(((*object.cast::<Ptr<PageAllocatorVtable>>()).get_random_mmap_addr)(object.raw()))
}

pub unsafe fn allocate_pages(
    page_allocator: Ptr<PageAllocator>,
    size: usize,
    alignment: usize,
    access: PageAllocatorPermission,
    mut hint: PageAllocatorAllocationHint,
) -> Ptr<rt::c_void> {
    if hint.address().is_null() && V8_FLAGS.randomize_all_allocations.to_value() {
        hint = hint.with_address(aligned_address(
            Ptr::new(((*page_allocator.cast::<Ptr<PageAllocatorVtable>>()).get_random_mmap_addr)(page_allocator.raw())),
            alignment,
        ));
    }
    let mut result: Ptr<rt::c_void> = Ptr::null();
    for _ in 0..ALLOCATION_TRIES {
        result = Ptr::new(((*page_allocator.cast::<Ptr<PageAllocatorVtable>>()).allocate_pages_2)(
            page_allocator.raw(),
            size,
            alignment,
            access as u32,
            rt::same_bytes(hint),
        ));
        if !result.is_null() {
            break;
        }
        on_critical_memory_pressure();
    }
    result
}

pub unsafe fn free_pages(page_allocator: Ptr<PageAllocator>, address: Ptr<rt::c_void>, size: usize) {
    if !((*page_allocator.cast::<Ptr<PageAllocatorVtable>>()).free_pages)(page_allocator.raw(), address.raw(), size) {
        V8::fatal_process_out_of_memory(Ptr::null(), c"FreePages".p(), NO_OOM_DETAILS.p());
    }
}

pub unsafe fn release_pages(
    page_allocator: Ptr<PageAllocator>,
    address: Ptr<rt::c_void>,
    size: usize,
    new_size: usize,
) {
    check!(
        ((*page_allocator.cast::<Ptr<PageAllocatorVtable>>()).release_pages)(
            page_allocator.raw(),
            address.raw(),
            size,
            new_size
        ),
        c"page_allocator->ReleasePages(address, size, new_size)"
    );
}

pub unsafe fn set_permissions_void(
    page_allocator: Ptr<PageAllocator>,
    address: Ptr<rt::c_void>,
    size: usize,
    access: PageAllocatorPermission,
) -> bool {
    ((*page_allocator.cast::<Ptr<PageAllocatorVtable>>()).set_permissions)(
        page_allocator.raw(),
        address.raw(),
        size,
        access as u32,
    )
}

pub unsafe fn on_critical_memory_pressure() {
    if V8_FLAGS.memory_pool_release_on_malloc_failures.to_value() {
        IsolateGroup::current().memory_pool().release_all_immediately();
    }
    let object = V8::get_current_platform();
    ((*object.cast::<Ptr<PlatformVtable>>()).on_critical_memory_pressure)(object.raw());
}

impl VirtualMemory {
    pub unsafe fn construct_with_page_allocator(
        &self,
        page_allocator: Ptr<PageAllocator>,
        size: usize,
        hint: PageAllocatorAllocationHint,
        mut alignment: usize,
        permissions: PageAllocatorPermission,
    ) {
        self.m().page_allocator = page_allocator;
        self.m().region = AddressRegion::new();
        let page_size: usize =
            ((*self.page_allocator.cast::<Ptr<PageAllocatorVtable>>()).allocate_page_size)(self.page_allocator.raw());
        alignment = round_up_usize(alignment, page_size as isize);
        let address =
            allocate_pages(self.page_allocator, round_up_usize(size, page_size as isize), alignment, permissions, hint)
                .raw() as usize;
        if address != NULL_ADDRESS {
            self.m().region = AddressRegion::with_address(address, size);
        }
    }

    pub unsafe fn set_permissions(&self, address: usize, size: usize, access: PageAllocatorPermission) -> bool {
        check!(self.in_vm(address, size), c"InVM(address, size)");
        let result: bool = ((*self.page_allocator.cast::<Ptr<PageAllocatorVtable>>()).set_permissions)(
            self.page_allocator.raw(),
            Ptr::new(address as *mut rt::c_void).raw(),
            size,
            access as u32,
        );
        result
    }

    pub unsafe fn recommit_pages(&self, address: usize, size: usize, access: PageAllocatorPermission) -> bool {
        check!(self.in_vm(address, size), c"InVM(address, size)");
        let result: bool = ((*self.page_allocator.cast::<Ptr<PageAllocatorVtable>>()).recommit_pages)(
            self.page_allocator.raw(),
            Ptr::new(address as *mut rt::c_void).raw(),
            size,
            access as u32,
        );
        result
    }

    pub unsafe fn resize(&self, address: usize, new_size: usize, access: PageAllocatorPermission) -> bool {
        if !((*self.page_allocator.cast::<Ptr<PageAllocatorVtable>>()).resize_allocation_at)(
            self.page_allocator.raw(),
            Ptr::new(address as *mut rt::c_void).raw(),
            self.region.size(),
            new_size,
            access as u32,
        ) {
            return false;
        }
        self.region.set_size(new_size);
        true
    }

    pub unsafe fn discard_system_pages(&self, address: usize, size: usize) -> bool {
        check!(self.in_vm(address, size), c"InVM(address, size)");
        let result: bool = ((*self.page_allocator.cast::<Ptr<PageAllocatorVtable>>()).discard_system_pages)(
            self.page_allocator.raw(),
            Ptr::new(address as *mut rt::c_void).raw(),
            size,
        );
        result
    }

    pub unsafe fn free(&self) {
        // Notice: Order is important here. The VirtualMemory object might live
        // inside the allocated region.
        let page_allocator = self.page_allocator;
        let region = self.region;
        self.reset();
        // free_pages expects size to be aligned to allocation granularity however
        // release_pages may leave size at only commit granularity. Align it here.
        free_pages(
            page_allocator,
            Ptr::new(region.begin() as *mut rt::c_void),
            round_up_usize(
                region.size(),
                ((*page_allocator.cast::<Ptr<PageAllocatorVtable>>()).allocate_page_size)(page_allocator.raw())
                    as isize,
            ),
        );
    }
}

impl VirtualMemoryCage {
    /// A number of attempts is made to try to reserve a region that satisfies the
    /// constraints in params, but this may fail. The base address may be different
    /// than the one requested.
    /// If an existing reservation is provided, it will be used for this cage
    /// instead. The caller retains ownership of the reservation and is responsible
    /// for keeping the memory reserved during the lifetime of this object.
    pub unsafe fn init_reservation(&self, params: Ptr<ReservationParams>, existing_reservation: AddressRegion) -> bool {
        let allocate_page_size: usize = ((*params.page_allocator.cast::<Ptr<PageAllocatorVtable>>())
            .allocate_page_size)(params.page_allocator.raw());
        check!(
            is_aligned(params.reservation_size, allocate_page_size),
            c"IsAligned(params.reservation_size, allocate_page_size)"
        );
        check!(params.base_alignment == ReservationParams::ANY_BASE_ALIGNMENT || is_aligned(params.base_alignment, allocate_page_size), c"params.base_alignment == ReservationParams::kAnyBaseAlignment || IsAligned(params.base_alignment, allocate_page_size)");
        if !existing_reservation.is_empty() {
            check_eq!(
                existing_reservation.size(),
                params.reservation_size,
                c"existing_reservation.size() == params.reservation_size"
            );
            check!(params.base_alignment == ReservationParams::ANY_BASE_ALIGNMENT || is_aligned(existing_reservation.begin(), params.base_alignment), c"params.base_alignment == ReservationParams::kAnyBaseAlignment || IsAligned(existing_reservation.begin(), params.base_alignment)");
            self.reservation.assign_move(Ptr::to(
                &mut rt::scoped(VirtualMemory::new(
                    params.page_allocator,
                    existing_reservation.begin(),
                    existing_reservation.size(),
                ))
                .0,
            ));
            self.m().base = self.reservation.address();
        } else {
            let hint = params.requested_start_hint;
            // Require the hint to be properly aligned because here it's not clear
            // anymore whether it should be rounded up or down.
            check!(is_aligned(hint, params.base_alignment), c"IsAligned(hint, params.base_alignment)");
            rt::object!(
                reservation = VirtualMemory::construct_with_page_allocator(
                    params.page_allocator,
                    params.reservation_size,
                    PageAllocatorAllocationHint::new().with_address(Ptr::new(hint as *mut rt::c_void)),
                    params.base_alignment,
                    params.permissions
                )
            );
            // The virtual memory reservation fails only due to OOM.
            if !reservation.is_reserved() {
                return false;
            }
            self.reservation.assign_move(reservation);
            self.m().base = self.reservation.address();
            check_eq!(
                self.reservation.size(),
                params.reservation_size,
                c"reservation_.size() == params.reservation_size"
            );
        }
        let _cmp = self.base != NULL_ADDRESS;
        rt::check!(_cmp, v8_fatal, c"base_ != kNullAddress");
        check!(is_aligned(self.base, params.base_alignment), c"IsAligned(base_, params.base_alignment)");
        let allocatable_base = round_up_usize(self.base, params.page_size as isize);
        let allocatable_size = round_down_usize(
            params.reservation_size.wrapping_sub(allocatable_base.wrapping_sub(self.base)),
            params.page_size as isize,
        );
        self.m().size = allocatable_base.wrapping_add(allocatable_size).wrapping_sub(self.base);
        self.page_allocator.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(make_unique_bounded_page_allocator(
                params.page_allocator,
                allocatable_base,
                allocatable_size,
                params.page_size,
                params.page_initialization_mode,
                params.page_freeing_mode,
            ))
            .0,
        ));
        true
    }
}
