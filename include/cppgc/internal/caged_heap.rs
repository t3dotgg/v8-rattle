// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/caged-heap.h

use crate::include::cppgc::internal::api_constants::{
    kCagedHeapMaxReservationSize, kCagedHeapReservationAlignment, kPointerCompressionShift,
};
use crate::src::heap::cppgc_internal::caged_heap::{CagedHeapBase_g_age_table_size_, CagedHeapBase_g_heap_base_};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CagedHeapBase {
    pub _empty: u8,
}

impl CagedHeapBase {
    #[inline(always)]
    pub unsafe fn OffsetFromAddress(address: *const rt::c_void) -> usize {
        address as usize & (kCagedHeapReservationAlignment - 1)
    }

    #[inline(always)]
    pub unsafe fn IsWithinCage(address: *const rt::c_void) -> bool {
        (address as usize & !(kCagedHeapReservationAlignment - 1)) == *CagedHeapBase_g_heap_base_.p()
    }

    #[inline(always)]
    pub unsafe fn AreWithinCage(addr1: *const rt::c_void, addr2: *const rt::c_void) -> bool {
        const { assert!(1 << (31 + kPointerCompressionShift) as usize == kCagedHeapMaxReservationSize) };
        ((addr1 as usize ^ *CagedHeapBase_g_heap_base_.p()) | (addr2 as usize ^ *CagedHeapBase_g_heap_base_.p()))
            .wrapping_shr(CagedHeapBase_AreWithinCage_kHeapBaseShift as u32)
            == 0
    }
}

pub const CagedHeapBase_AreWithinCage_kHeapBaseShift: usize = (31 + kPointerCompressionShift) as usize;

impl CagedHeapBase {
    #[inline(always)]
    pub unsafe fn GetBase() -> usize { *CagedHeapBase_g_heap_base_.p() }

    #[inline(always)]
    pub unsafe fn GetAgeTableSize() -> usize { *CagedHeapBase_g_age_table_size_.p() }
}
