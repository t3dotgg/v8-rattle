// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/caged-heap.cc, src/heap/cppgc-internal/caged-heap.h
// What libv8.so has in another form than src/heap/cppgc_internal/caged_heap.rs, or alone.

use super::*;
use crate::imports::{G_AGE_TABLE_SIZE, G_HEAP_BASE};
use crate::include::v8_platform::PageAllocatorVtable;

impl CagedHeap {
    pub unsafe fn reserve_caged_heap(ret: Ptr<CagedHeapReservation>, platform_allocator: Ptr<PageAllocator>) {
        // We want compressed pointers to have the most significant bit set to 1.
        // That way, on decompression the bit will be sign-extended. This saves us a
        // branch and 'or' operation during compression.
        //
        // We achieve this by over-reserving the cage and selecting a sub-region
        // that has the bit battern we need.
        //
        // TODO(chromium:1325007): Provide API in PageAllocator to left trim
        // allocations and return unused portions of the reservation back to the OS.
        let mut hint = Ptr::new(round_down_usize(
            Ptr::new(((*platform_allocator.cast::<Ptr<PageAllocatorVtable>>()).get_random_mmap_addr)(
                platform_allocator.raw(),
            ))
            .raw() as usize,
            RESERVATION_ALIGNMENT as isize,
        ) as *mut rt::c_void);
        // First, try to reserve 32GB blob and pick the half in which the LSB of the
        // masked out part is 1. This will internally try to reserve 48GB -
        // SystemPageSize, which may fail on system with small virtual address space.
        let start = Ptr::new(((*platform_allocator.cast::<Ptr<PageAllocatorVtable>>()).allocate_pages)(
            platform_allocator.raw(),
            hint.raw(),
            TRY_RESERVE_SIZE,
            RESERVATION_ALIGNMENT,
            PageAllocatorPermission::NoAccess as u32,
        ));
        if !start.is_null() {
            let lower_half = start.raw() as usize;
            let upper_half = (start.raw() as usize).wrapping_add(USEFUL_RESERVATION_SIZE);
            if (lower_half & MASKED_OUT_LSB) != 0 {
                ((*platform_allocator.cast::<Ptr<PageAllocatorVtable>>()).free_pages)(
                    platform_allocator.raw(),
                    Ptr::new(upper_half as *mut rt::c_void).raw(),
                    USEFUL_RESERVATION_SIZE,
                );
                ret.memory.construct(
                    platform_allocator,
                    Ptr::new(lower_half as *mut rt::c_void),
                    USEFUL_RESERVATION_SIZE,
                );
                ret.m().offset_into_cage_start = 0;
                return;
            }
            ((*platform_allocator.cast::<Ptr<PageAllocatorVtable>>()).free_pages)(
                platform_allocator.raw(),
                Ptr::new(lower_half as *mut rt::c_void).raw(),
                USEFUL_RESERVATION_SIZE,
            );
            ret.memory.construct(platform_allocator, Ptr::new(upper_half as *mut rt::c_void), USEFUL_RESERVATION_SIZE);
            ret.m().offset_into_cage_start = 0;
            return;
        }
        // Otherwise, try to reserve USEFUL_RESERVATION_SIZE and hope the LSB of the
        // masked out part is 1.
        for _ in 0..ALLOCATION_TRIES {
            hint = Ptr::new(round_down_usize(
                Ptr::new(((*platform_allocator.cast::<Ptr<PageAllocatorVtable>>()).get_random_mmap_addr)(
                    platform_allocator.raw(),
                ))
                .raw() as usize,
                RESERVATION_ALIGNMENT as isize,
            ) as *mut rt::c_void);
            rt::object!(
                memory = VirtualMemory::construct_with_size(
                    platform_allocator,
                    USEFUL_RESERVATION_SIZE,
                    RESERVATION_ALIGNMENT,
                    hint
                )
            );
            if !memory.is_reserved() {
                continue;
            }
            if (memory.address().raw() as usize & MASKED_OUT_LSB) != 0 {
                ret.memory.construct_move(memory);
                ret.m().offset_into_cage_start = 0;
                return;
            }
        }
        get_global_oom_handler().call(
            Ptr::to(
                &mut rt::scoped(string::with_value(c"Oilpan: CagedHeap reservation.".p(), rt::zeroed!(allocator<i8>)))
                    .0,
            ),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_808_VALUE.p() }),
        )
    }
}

impl CagedHeap {
    pub unsafe fn construct(&self, platform_allocator: Ptr<PageAllocator>, desired_heap_size: usize) {
        Self::reserve_caged_heap(self.reservation.p(), platform_allocator);
        self.m().page_bounded_allocator =
            unique_ptr::<BoundedPageAllocator, default_delete<BoundedPageAllocator>>::new();
        let cage_start = self
            .reservation
            .memory
            .address()
            .cast::<u8>()
            .add(self.reservation.offset_into_cage_start)
            .cast::<rt::c_void>();
        *G_HEAP_BASE.p().m() = cage_start.raw() as usize;
        // With pointer compression only single heap per thread is allowed.
        check!(!CageBaseGlobal::is_set(), c"!CageBaseGlobal::IsSet()");
        CageBaseGlobalUpdater::update_cage_base(*G_HEAP_BASE.p());
        let total_heap_size: usize = rt::clamp(
            bit_ceil(desired_heap_size),
            CAGED_HEAP_DEFAULT_RESERVATION_SIZE,
            CAGED_HEAP_MAX_RESERVATION_SIZE,
        );
        let commit_page_size: usize =
            ((*platform_allocator.cast::<Ptr<PageAllocatorVtable>>()).commit_page_size)(platform_allocator.raw());
        // A redzone that prevents stack slots containing small integers to produce
        // false positives when being decompressed to heap pointers. This helps
        // conservative stack scanning to avoid false positives when retaining
        // objects.
        let _cmp = cmp_eq_impl_i32_lhs::<usize>(rt::rem(MIN_RED_ZONE_SIZE, commit_page_size), 0);
        rt::check!(_cmp, v8_fatal, c"kMinRedZoneSize % commit_page_size == 0");
        let local_data_size = round_up_usize(
            CagedHeapLocalData::calculate_local_data_size_for_heap_size(total_heap_size),
            commit_page_size as isize,
        );
        // CagedHeapLocalData is already a red zone for stack scanning.
        let offset_to_allocatable_start = local_data_size.max(MIN_RED_ZONE_SIZE);
        let caged_heap_start =
            round_up_usize((cage_start.raw() as usize).wrapping_add(offset_to_allocatable_start), PAGE_SIZE as isize);
        let unusable_red_zone_size = caged_heap_start.wrapping_sub(cage_start.raw() as usize);
        self.page_bounded_allocator.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(make_unique_bounded_page_allocator(
                platform_allocator,
                caged_heap_start,
                total_heap_size.wrapping_sub(unusable_red_zone_size),
                PAGE_SIZE,
                PageInitializationMode::AllocatedPagesMustBeZeroInitialized,
                PageFreeingMode::MakeInaccessible,
            ))
            .0,
        ));
        *CAGED_HEAP_INSTANCE.p().m() = self.p();
        *G_AGE_TABLE_SIZE.p().m() =
            AgeTable::calculate_age_table_size_for_heap_size(CAGED_HEAP_DEFAULT_RESERVATION_SIZE);
    }
}

impl CagedHeap {
    pub unsafe fn commit_age_table(platform_allocator: Ptr<PageAllocator>) {
        if !((*platform_allocator.cast::<Ptr<PageAllocatorVtable>>()).set_permissions)(
            platform_allocator.raw(),
            Ptr::new(*G_HEAP_BASE.p() as *mut rt::c_void).raw(),
            round_up_usize(
                *G_AGE_TABLE_SIZE.p(),
                ((*platform_allocator.cast::<Ptr<PageAllocatorVtable>>()).commit_page_size)(platform_allocator.raw())
                    as isize,
            ),
            PageAllocatorPermission::ReadWrite as u32,
        ) {
            get_global_oom_handler().call(
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"Oilpan: CagedHeap commit CageHeapLocalData.".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_246_VALUE.p() }),
            );
        }
    }
}
