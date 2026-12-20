// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/caged-heap.cc, src/heap/cppgc-internal/caged-heap.h

use crate::include::cppgc::internal::api_constants::{
    CAGED_HEAP_DEFAULT_RESERVATION_SIZE, CAGED_HEAP_MAX_RESERVATION_SIZE, CAGED_HEAP_RESERVATION_ALIGNMENT,
};
use crate::include::cppgc::internal::caged_heap_local_data::{AgeTable, CagedHeapLocalData};
use crate::include::cppgc::internal::member_storage::CageBaseGlobal;
use crate::include::v8_platform::{PageAllocator, PageAllocatorPermission, PageAllocatorVtable};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::bit::bit_ceil;
use crate::lib::memory::{UniquePtrBoundedPageAllocator, allocator};
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_282_VALUE, SOURCE_LOCATION_IMPL_337_VALUE, source_location};
use crate::lib::string::basic_string;
use crate::src::base::bounded_page_allocator::{BoundedPageAllocator, PageFreeingMode, PageInitializationMode};
use crate::src::base::lazy_instance::LeakyObject;
use crate::src::base::logging::{check, cmp_eq_impl_13, v8_fatal};
use crate::src::base::macros::{round_down_usize, round_up_usize};
use crate::src::copies::lib::memory::make_unique_bounded_page_allocator;
use crate::src::heap::cppgc_internal::globals::{MB, PAGE_SIZE};
use crate::src::heap::cppgc_internal::member_storage::CageBaseGlobalUpdater;
use crate::src::heap::cppgc_internal::platform::{FatalOutOfMemoryHandler, get_global_oom_handler};
use crate::src::heap::cppgc_internal::virtual_memory::VirtualMemory;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CagedHeap {
    pub reservation: CagedHeapReservation,
    /// BoundedPageAllocator is thread-safe, no need to use external
    /// synchronization.
    pub page_bounded_allocator: UniquePtrBoundedPageAllocator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CagedHeapReservation {
    pub memory: VirtualMemory,
    pub offset_into_cage_start: usize,
}

impl CagedHeap {
    #[inline]
    pub unsafe fn offset_from_address(address: *const rt::c_void) -> usize {
        address as usize & (CAGED_HEAP_RESERVATION_ALIGNMENT - 1)
    }

    #[inline]
    pub unsafe fn page_allocator(this: *mut Self) -> *mut BoundedPageAllocator {
        (*this).page_bounded_allocator.deref()
    }
}

pub static G_HEAP_BASE: rt::Global<usize> = rt::Global::new(0);

pub static G_AGE_TABLE_SIZE: rt::Global<usize> = rt::Global::new(0);

pub static CAGED_HEAP_INSTANCE: rt::Global<*mut CagedHeap> = rt::Global::new(std::ptr::null_mut::<CagedHeap>());

impl CagedHeap {
    pub unsafe fn reserve_caged_heap(ret: *mut CagedHeapReservation, platform_allocator: *mut PageAllocator) {
        // We want compressed pointers to have the most significant bit set to 1.
        // That way, on decompression the bit will be sign-extended. This saves us a
        // branch and 'or' operation during compression.
        //
        // We achieve this by over-reserving the cage and selecting a sub-region
        // that has the bit battern we need.
        //
        // TODO(chromium:1325007): Provide API in PageAllocator to left trim
        // allocations and return unused portions of the reservation back to the OS.
        let mut hint = round_down_usize(
            ((**(platform_allocator as *const *const PageAllocatorVtable)).get_random_mmap_addr)(platform_allocator)
                as usize,
            RESERVATION_ALIGNMENT as isize,
        ) as *mut rt::c_void;
        // First, try to reserve 32GB blob and pick the half in which the LSB of the
        // masked out part is 1. This will internally try to reserve 48GB -
        // SystemPageSize, which may fail on system with small virtual address space.
        let start: *mut rt::c_void = ((**(platform_allocator as *const *const PageAllocatorVtable)).allocate_pages)(
            platform_allocator,
            hint,
            TRY_RESERVE_SIZE,
            RESERVATION_ALIGNMENT,
            PageAllocatorPermission::NoAccess as u32,
        );
        if !start.is_null() {
            let lower_half = start as usize;
            let upper_half = (start as usize).wrapping_add(USEFUL_RESERVATION_SIZE);
            if (lower_half & MASKED_OUT_LSB) != 0 {
                ((**(platform_allocator as *const *const PageAllocatorVtable)).free_pages)(
                    platform_allocator,
                    upper_half as *mut rt::c_void,
                    USEFUL_RESERVATION_SIZE,
                );
                VirtualMemory::construct(
                    &raw mut (*ret).memory,
                    platform_allocator,
                    lower_half as *mut rt::c_void,
                    USEFUL_RESERVATION_SIZE,
                );
                (*ret).offset_into_cage_start = 0;
                return;
            }
            ((**(platform_allocator as *const *const PageAllocatorVtable)).free_pages)(
                platform_allocator,
                lower_half as *mut rt::c_void,
                USEFUL_RESERVATION_SIZE,
            );
            VirtualMemory::construct(
                &raw mut (*ret).memory,
                platform_allocator,
                upper_half as *mut rt::c_void,
                USEFUL_RESERVATION_SIZE,
            );
            (*ret).offset_into_cage_start = 0;
            return;
        }
        // Otherwise, try to reserve USEFUL_RESERVATION_SIZE and hope the LSB of the
        // masked out part is 1.
        for _ in 0..ALLOCATION_TRIES {
            hint = round_down_usize(
                ((**(platform_allocator as *const *const PageAllocatorVtable)).get_random_mmap_addr)(platform_allocator)
                    as usize,
                RESERVATION_ALIGNMENT as isize,
            ) as *mut rt::c_void;
            rt::object!(
                memory = VirtualMemory::construct_with_size(
                    platform_allocator,
                    USEFUL_RESERVATION_SIZE,
                    RESERVATION_ALIGNMENT,
                    hint
                )
            );
            if !VirtualMemory::is_reserved(memory) {
                continue;
            }
            if (VirtualMemory::address(memory) as usize & MASKED_OUT_LSB) != 0 {
                VirtualMemory::construct_move(&raw mut (*ret).memory, memory);
                (*ret).offset_into_cage_start = 0;
                return;
            }
        }
        {
            rt::temp!(t, basic_string<i8>);
            FatalOutOfMemoryHandler::call(
                get_global_oom_handler(),
                {
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"Oilpan: CagedHeap reservation.".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                },
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_337_VALUE.p() }),
            )
        }
    }
}

pub const ALLOCATION_TRIES: usize = 4;

/// We want compressed pointers to have the most significant bit set to 1.
/// That way, on decompression the bit will be sign-extended. This saves us a
/// branch and 'or' operation during compression.
///
/// We achieve this by over-reserving the cage and selecting a sub-region
/// that has the bit battern we need.
///
/// TODO(chromium:1325007): Provide API in PageAllocator to left trim
/// allocations and return unused portions of the reservation back to the OS.
pub const USEFUL_RESERVATION_SIZE: usize = CAGED_HEAP_MAX_RESERVATION_SIZE;

pub const TRY_RESERVE_SIZE: usize = 2 * CAGED_HEAP_MAX_RESERVATION_SIZE;

pub const RESERVATION_ALIGNMENT: usize = CAGED_HEAP_RESERVATION_ALIGNMENT;

pub const MASKED_OUT_LSB: usize = 17179869184;

impl CagedHeap {
    pub unsafe fn initialize_if_needed(platform_allocator: *mut PageAllocator, desired_heap_size: usize) {
        if CAGED_HEAP_GUARD.begin() {
            LeakyObject::<Self>::construct_page_allocator(CAGED_HEAP.p(), platform_allocator, desired_heap_size);
            CAGED_HEAP_GUARD.end();
        }
    }
}

pub static CAGED_HEAP: rt::Global<LeakyObject<CagedHeap>> = rt::Global::zeroed();

pub static CAGED_HEAP_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl CagedHeap {
    pub unsafe fn instance() -> *mut Self { *CAGED_HEAP_INSTANCE.p() }

    pub unsafe fn construct(this: *mut Self, platform_allocator: *mut PageAllocator, desired_heap_size: usize) {
        Self::reserve_caged_heap(&raw mut (*this).reservation, platform_allocator);
        (*this).page_bounded_allocator = UniquePtrBoundedPageAllocator::new();
        let cage_start = (VirtualMemory::address(&raw const (*this).reservation.memory) as *mut u8)
            .add((*this).reservation.offset_into_cage_start) as *mut rt::c_void;
        *G_HEAP_BASE.p() = cage_start as usize;
        // With pointer compression only single heap per thread is allowed.
        check!(!CageBaseGlobal::is_set(), c"!CageBaseGlobal::IsSet()");
        CageBaseGlobalUpdater::update_cage_base(*G_HEAP_BASE.p());
        let total_heap_size: usize = rt::clamp(
            bit_ceil::<usize>(desired_heap_size),
            CAGED_HEAP_DEFAULT_RESERVATION_SIZE,
            CAGED_HEAP_MAX_RESERVATION_SIZE,
        );
        let commit_page_size: usize =
            ((**(platform_allocator as *const *const PageAllocatorVtable)).commit_page_size)(platform_allocator);
        // A redzone that prevents stack slots containing small integers to produce
        // false positives when being decompressed to heap pointers. This helps
        // conservative stack scanning to avoid false positives when retaining
        // objects.
        let _cmp = cmp_eq_impl_13::<usize, i32>(rt::rem(MIN_RED_ZONE_SIZE, commit_page_size), 0);
        rt::check!(_cmp, v8_fatal, c"kMinRedZoneSize % commit_page_size == 0");
        let local_data_size = round_up_usize(
            CagedHeapLocalData::calculate_local_data_size_for_heap_size(total_heap_size),
            commit_page_size as isize,
        );
        // CagedHeapLocalData is already a red zone for stack scanning.
        let offset_to_allocatable_start = local_data_size.max(MIN_RED_ZONE_SIZE);
        let caged_heap_start =
            round_up_usize((cage_start as usize).wrapping_add(offset_to_allocatable_start), PAGE_SIZE as isize);
        let unusable_red_zone_size = caged_heap_start.wrapping_sub(cage_start as usize);
        UniquePtrBoundedPageAllocator::assign_move::<(), ()>(
            &raw mut (*this).page_bounded_allocator,
            &mut rt::scoped(make_unique_bounded_page_allocator(
                platform_allocator,
                caged_heap_start,
                total_heap_size.wrapping_sub(unusable_red_zone_size),
                PAGE_SIZE,
                PageInitializationMode::AllocatedPagesMustBeZeroInitialized,
                PageFreeingMode::MakeInaccessible,
            ))
            .0,
        );
        *CAGED_HEAP_INSTANCE.p() = this;
        *G_AGE_TABLE_SIZE.p() = AgeTable::calculate_age_table_size_for_heap_size(CAGED_HEAP_DEFAULT_RESERVATION_SIZE);
    }
}

/// A redzone that prevents stack slots containing small integers to produce
/// false positives when being decompressed to heap pointers. This helps
/// conservative stack scanning to avoid false positives when retaining
/// objects.
pub const MIN_RED_ZONE_SIZE: usize = 32 * MB;

impl CagedHeap {
    pub unsafe fn commit_age_table(platform_allocator: *mut PageAllocator) {
        if !((**(platform_allocator as *const *const PageAllocatorVtable)).set_permissions)(
            platform_allocator,
            *G_HEAP_BASE.p() as *mut rt::c_void,
            round_up_usize(
                *G_AGE_TABLE_SIZE.p(),
                ((**(platform_allocator as *const *const PageAllocatorVtable)).commit_page_size)(platform_allocator)
                    as isize,
            ),
            PageAllocatorPermission::ReadWrite as u32,
        ) {
            {
                rt::temp!(t, basic_string<i8>);
                FatalOutOfMemoryHandler::call(
                    get_global_oom_handler(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"Oilpan: CagedHeap commit CageHeapLocalData.".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_282_VALUE.p() }),
                )
            }
        }
    }
}
