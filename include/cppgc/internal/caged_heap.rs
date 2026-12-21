// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/caged-heap.h

use crate::include::cppgc::internal::api_constants::{
    CAGED_HEAP_MAX_RESERVATION_SIZE, CAGED_HEAP_RESERVATION_ALIGNMENT, POINTER_COMPRESSION_SHIFT,
};
use rt::{Place as _, Ptr, Text as _};
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::cppgc_internal::caged_heap::{G_AGE_TABLE_SIZE, G_HEAP_BASE};
#[cfg(feature = "libv8.so")]
use crate::imports::{G_AGE_TABLE_SIZE, G_HEAP_BASE};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CagedHeapBase {
    pub _empty: u8,
}

impl CagedHeapBase {
    #[inline(always)]
    pub unsafe fn offset_from_address(address: Ptr<rt::c_void>) -> usize {
        address.raw() as usize & (CAGED_HEAP_RESERVATION_ALIGNMENT - 1)
    }

    #[inline(always)]
    pub unsafe fn is_within_cage(address: Ptr<rt::c_void>) -> bool {
        (address.raw() as usize & !(CAGED_HEAP_RESERVATION_ALIGNMENT - 1)) == *G_HEAP_BASE.p()
    }

    #[inline(always)]
    pub unsafe fn are_within_cage(addr1: Ptr<rt::c_void>, addr2: Ptr<rt::c_void>) -> bool {
        const { assert!(1 << (31 + POINTER_COMPRESSION_SHIFT) as usize == CAGED_HEAP_MAX_RESERVATION_SIZE) };
        ((addr1.raw() as usize ^ *G_HEAP_BASE.p()) | (addr2.raw() as usize ^ *G_HEAP_BASE.p())) >> HEAP_BASE_SHIFT == 0
    }
}

pub const HEAP_BASE_SHIFT: usize = (31 + POINTER_COMPRESSION_SHIFT) as usize;

impl CagedHeapBase {
    #[inline(always)]
    pub unsafe fn get_base() -> usize { *G_HEAP_BASE.p() }

    #[inline(always)]
    pub unsafe fn get_age_table_size() -> usize { *G_AGE_TABLE_SIZE.p() }
}
