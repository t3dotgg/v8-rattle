// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/caged-heap.cc, src/heap/cppgc-internal/caged-heap.h

use crate::include::cppgc::internal::api_constants::{
    kCagedHeapDefaultReservationSize, kCagedHeapMaxReservationSize, kCagedHeapReservationAlignment,
};
use crate::include::cppgc::internal::caged_heap_local_data::{AgeTable, CagedHeapLocalData};
use crate::include::cppgc::internal::member_storage::CageBaseGlobal;
use crate::include::v8_platform::{PageAllocator, PageAllocator_vtable};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__bit::bit_ceil::bit_ceil_usize;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::unique_ptr_BoundedPageAllocator;
use crate::lib::source_location::{
    __Cr_source_location___impl_value_38a23, __Cr_source_location___impl_value_eeb33, source_location,
};
use crate::lib::string::basic_string;
use crate::src::base::bounded_page_allocator::{BoundedPageAllocator, page_freeing_mode, page_initialization_mode};
use crate::src::base::lazy_instance::LeakyObject;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::macros::{RoundDown_usize, RoundUp_usize};
use crate::src::copies::base::logging::CmpEQImpl_usize_i32;
use crate::src::copies::lib::__memory::unique_ptr::make_unique_BoundedPageAllocator_0;
use crate::src::heap::cppgc_internal::globals::{kMB, kPageSize};
use crate::src::heap::cppgc_internal::member_storage::CageBaseGlobalUpdater;
use crate::src::heap::cppgc_internal::platform::{FatalOutOfMemoryHandler, GetGlobalOOMHandler};
use crate::src::heap::cppgc_internal::virtual_memory::VirtualMemory;

pub static CagedHeapBase_g_heap_base_: rt::Global<usize> = rt::Global::new(0);

pub static CagedHeapBase_g_age_table_size_: rt::Global<usize> = rt::Global::new(0);

pub static CagedHeap_instance_: rt::Global<*mut CagedHeap> = rt::Global::new(std::ptr::null_mut::<CagedHeap>());

impl CagedHeap {
    pub unsafe fn ReserveCagedHeap(ret: *mut CagedHeap_Reservation, platform_allocator: *mut PageAllocator) {
        // We want compressed pointers to have the most significant bit set to 1.
        // That way, on decompression the bit will be sign-extended. This saves us a
        // branch and 'or' operation during compression.
        //
        // We achieve this by over-reserving the cage and selecting a sub-region
        // that has the bit battern we need.
        //
        // TODO(chromium:1325007): Provide API in PageAllocator to left trim
        // allocations and return unused portions of the reservation back to the OS.
        let mut hint = RoundDown_usize(
            ((**(platform_allocator as *const *const PageAllocator_vtable)).GetRandomMmapAddr)(platform_allocator)
                as usize,
            CagedHeap_ReserveCagedHeap_kReservationAlignment as isize,
        ) as *mut rt::c_void;
        // First, try to reserve 32GB blob and pick the half in which the LSB of the
        // masked out part is 1. This will internally try to reserve 48GB -
        // SystemPageSize, which may fail on system with small virtual address space.
        let start: *mut rt::c_void = ((**(platform_allocator as *const *const PageAllocator_vtable)).AllocatePages)(
            platform_allocator,
            hint,
            CagedHeap_ReserveCagedHeap_kTryReserveSize,
            CagedHeap_ReserveCagedHeap_kReservationAlignment,
            PageAllocator::kNoAccess,
        );
        if !start.is_null() {
            let lower_half = start as usize;
            let upper_half = (start as usize).wrapping_add(CagedHeap_ReserveCagedHeap_kUsefulReservationSize);
            if (lower_half & CagedHeap_ReserveCagedHeap_kMaskedOutLSB) != 0 {
                ((**(platform_allocator as *const *const PageAllocator_vtable)).FreePages)(
                    platform_allocator,
                    upper_half as *mut rt::c_void,
                    CagedHeap_ReserveCagedHeap_kUsefulReservationSize,
                );
                VirtualMemory::ctor_PageAllocator_ptr_void_ptr_usize(
                    &raw mut (*ret).memory,
                    platform_allocator,
                    lower_half as *mut rt::c_void,
                    CagedHeap_ReserveCagedHeap_kUsefulReservationSize,
                );
                (*ret).offset_into_cage_start = 0;
                return;
            }
            ((**(platform_allocator as *const *const PageAllocator_vtable)).FreePages)(
                platform_allocator,
                lower_half as *mut rt::c_void,
                CagedHeap_ReserveCagedHeap_kUsefulReservationSize,
            );
            VirtualMemory::ctor_PageAllocator_ptr_void_ptr_usize(
                &raw mut (*ret).memory,
                platform_allocator,
                upper_half as *mut rt::c_void,
                CagedHeap_ReserveCagedHeap_kUsefulReservationSize,
            );
            (*ret).offset_into_cage_start = 0;
            return;
        }
        // Otherwise, try to reserve kUsefulReservationSize and hope the LSB of the
        // masked out part is 1.
        for _ in 0..CagedHeap_ReserveCagedHeap_kAllocationTries {
            hint = RoundDown_usize(
                ((**(platform_allocator as *const *const PageAllocator_vtable)).GetRandomMmapAddr)(platform_allocator)
                    as usize,
                CagedHeap_ReserveCagedHeap_kReservationAlignment as isize,
            ) as *mut rt::c_void;
            rt::local!(memory, VirtualMemory);
            VirtualMemory::ctor_PageAllocator_ptr_usize_usize_void_ptr(
                memory,
                platform_allocator,
                CagedHeap_ReserveCagedHeap_kUsefulReservationSize,
                CagedHeap_ReserveCagedHeap_kReservationAlignment,
                hint,
            );
            let _memory = rt::guard(memory);
            if !VirtualMemory::IsReserved(memory) {
                continue;
            }
            if (VirtualMemory::address(memory) as usize & CagedHeap_ReserveCagedHeap_kMaskedOutLSB) != 0 {
                VirtualMemory::ctor(&raw mut (*ret).memory, memory);
                (*ret).offset_into_cage_start = 0;
                return;
            }
        }
        {
            rt::temp!(t_1, basic_string<i8>);
            FatalOutOfMemoryHandler::call(
                GetGlobalOOMHandler(),
                {
                    <basic_string<i8>>::ctor_0(
                        t_1.p(),
                        c"Oilpan: CagedHeap reservation.".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                },
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_38a23.p() }),
            )
        }
    }
}

pub const CagedHeap_ReserveCagedHeap_kAllocationTries: usize = 4;

/// We want compressed pointers to have the most significant bit set to 1.
/// That way, on decompression the bit will be sign-extended. This saves us a
/// branch and 'or' operation during compression.
///
/// We achieve this by over-reserving the cage and selecting a sub-region
/// that has the bit battern we need.
///
/// TODO(chromium:1325007): Provide API in PageAllocator to left trim
/// allocations and return unused portions of the reservation back to the OS.
pub const CagedHeap_ReserveCagedHeap_kUsefulReservationSize: usize = kCagedHeapMaxReservationSize;

pub const CagedHeap_ReserveCagedHeap_kTryReserveSize: usize = 2 * kCagedHeapMaxReservationSize;

pub const CagedHeap_ReserveCagedHeap_kReservationAlignment: usize = kCagedHeapReservationAlignment;

pub const CagedHeap_ReserveCagedHeap_kMaskedOutLSB: usize = 17179869184;

impl CagedHeap {
    pub unsafe fn InitializeIfNeeded(platform_allocator: *mut PageAllocator, desired_heap_size: usize) {
        if CagedHeap_InitializeIfNeeded_caged_heap_guard.begin() {
            LeakyObject::<Self, 40>::ctor_PageAllocator_ref_usize_ref(
                CagedHeap_InitializeIfNeeded_caged_heap.p(),
                platform_allocator,
                desired_heap_size,
            );
            CagedHeap_InitializeIfNeeded_caged_heap_guard.end();
        }
    }
}

pub static CagedHeap_InitializeIfNeeded_caged_heap: rt::Global<LeakyObject<CagedHeap, 40>> = rt::Global::zeroed();

pub static CagedHeap_InitializeIfNeeded_caged_heap_guard: rt::StaticGuard = rt::StaticGuard::new();

impl CagedHeap {
    pub unsafe fn Instance() -> *mut Self { *CagedHeap_instance_.p() }

    pub unsafe fn ctor(this: *mut Self, platform_allocator: *mut PageAllocator, desired_heap_size: usize) {
        Self::ReserveCagedHeap(&raw mut (*this).reservation_, platform_allocator);
        (*this).page_bounded_allocator_ = unique_ptr_BoundedPageAllocator::new_157();
        let cage_start = (VirtualMemory::address(&raw const (*this).reservation_.memory) as *mut u8)
            .add((*this).reservation_.offset_into_cage_start) as *mut rt::c_void;
        *CagedHeapBase_g_heap_base_.p() = cage_start as usize;
        // With pointer compression only single heap per thread is allowed.
        rt::check!(!CageBaseGlobal::IsSet(), V8_Fatal, c"!CageBaseGlobal::IsSet()");
        CageBaseGlobalUpdater::UpdateCageBase(*CagedHeapBase_g_heap_base_.p());
        let total_heap_size: usize = rt::clamp(
            bit_ceil_usize(desired_heap_size),
            kCagedHeapDefaultReservationSize,
            kCagedHeapMaxReservationSize,
        );
        let commit_page_size: usize =
            ((**(platform_allocator as *const *const PageAllocator_vtable)).CommitPageSize)(platform_allocator);
        // A redzone that prevents stack slots containing small integers to produce
        // false positives when being decompressed to heap pointers. This helps
        // conservative stack scanning to avoid false positives when retaining
        // objects.
        let _cmp = CmpEQImpl_usize_i32(rt::rem(CagedHeap_ctor_kMinRedZoneSize, commit_page_size), 0);
        rt::check!(_cmp, V8_Fatal, c"kMinRedZoneSize % commit_page_size == 0");
        let local_data_size = RoundUp_usize(
            CagedHeapLocalData::CalculateLocalDataSizeForHeapSize(total_heap_size),
            commit_page_size as isize,
        );
        // CagedHeapLocalData is already a red zone for stack scanning.
        let offset_to_allocatable_start = local_data_size.max(CagedHeap_ctor_kMinRedZoneSize);
        let caged_heap_start =
            RoundUp_usize((cage_start as usize).wrapping_add(offset_to_allocatable_start), kPageSize as isize);
        let unusable_red_zone_size = caged_heap_start.wrapping_sub(cage_start as usize);
        unique_ptr_BoundedPageAllocator::op_assign_unique_ptr_BoundedPageAllocator_ref(
            &raw mut (*this).page_bounded_allocator_,
            &mut rt::scoped(make_unique_BoundedPageAllocator_0(
                platform_allocator,
                caged_heap_start,
                total_heap_size.wrapping_sub(unusable_red_zone_size),
                kPageSize,
                page_initialization_mode::kAllocatedPagesMustBeZeroInitialized,
                page_freeing_mode::kMakeInaccessible,
            ))
            .0,
        );
        *CagedHeap_instance_.p() = this;
        *CagedHeapBase_g_age_table_size_.p() =
            AgeTable::CalculateAgeTableSizeForHeapSize(kCagedHeapDefaultReservationSize);
    }
}

/// A redzone that prevents stack slots containing small integers to produce
/// false positives when being decompressed to heap pointers. This helps
/// conservative stack scanning to avoid false positives when retaining
/// objects.
pub const CagedHeap_ctor_kMinRedZoneSize: usize = 32 * kMB;

impl CagedHeap {
    pub unsafe fn CommitAgeTable(platform_allocator: *mut PageAllocator) {
        if !((**(platform_allocator as *const *const PageAllocator_vtable)).SetPermissions)(
            platform_allocator,
            *CagedHeapBase_g_heap_base_.p() as *mut rt::c_void,
            RoundUp_usize(
                *CagedHeapBase_g_age_table_size_.p(),
                ((**(platform_allocator as *const *const PageAllocator_vtable)).CommitPageSize)(platform_allocator)
                    as isize,
            ),
            PageAllocator::kReadWrite,
        ) {
            {
                rt::temp!(t_1, basic_string<i8>);
                FatalOutOfMemoryHandler::call(
                    GetGlobalOOMHandler(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_1.p(),
                            c"Oilpan: CagedHeap commit CageHeapLocalData.".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_1.live()
                    },
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_eeb33.p() }),
                )
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CagedHeap {
    pub reservation_: CagedHeap_Reservation,
    /// BoundedPageAllocator is thread-safe, no need to use external
    /// synchronization.
    pub page_bounded_allocator_: unique_ptr_BoundedPageAllocator,
}

impl CagedHeap {
    #[inline]
    pub unsafe fn OffsetFromAddress_usize(address: *const rt::c_void) -> usize {
        address as usize & (kCagedHeapReservationAlignment - 1)
    }

    #[inline]
    pub unsafe fn page_allocator(this: *mut Self) -> *mut BoundedPageAllocator {
        (*this).page_bounded_allocator_.op_deref()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CagedHeap_Reservation {
    pub memory: VirtualMemory,
    pub offset_into_cage_start: usize,
}
