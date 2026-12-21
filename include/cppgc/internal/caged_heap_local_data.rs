// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/caged-heap-local-data.h

use crate::include::cppgc::internal::api_constants::{CAGED_HEAP_DEFAULT_RESERVATION_SIZE, MB};
use crate::include::cppgc::internal::caged_heap::CagedHeapBase;
use rt::{Place as _, Ptr, Text as _};

/// AgeTable is the bytemap needed for the fast generation check in the write
/// barrier. AgeTable contains entries that correspond to 4096 bytes memory
/// regions (cards). Each entry in the table represents generation of the objects
/// that reside on the corresponding card (young, old or mixed).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AgeTable {
    /// gcc disallows flexible arrays in otherwise empty classes.
    pub table: [AgeTableAge; 0],
    pub _empty: [u8; 0],
}

/// Represents age of the objects living on a single card.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AgeTableAge {
    Old,
    Young,
    Mixed,
}

/// When setting age for a range, consider or ignore ages of the adjacent
/// cards.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AdjacentCardsPolicy {
    Consider,
    Ignore,
}

impl AgeTable {
    pub const REQUIRED_SIZE: usize = 1 * MB;

    pub const CARD_SIZE_IN_BYTES: usize = CAGED_HEAP_DEFAULT_RESERVATION_SIZE / Self::REQUIRED_SIZE;

    #[inline]
    pub unsafe fn calculate_age_table_size_for_heap_size(heap_size: usize) -> usize {
        heap_size / Self::CARD_SIZE_IN_BYTES
    }

    #[inline]
    pub unsafe fn set_age(&self, cage_offset: usize, age: AgeTableAge) {
        *self.table.p().cast::<AgeTableAge>().add(self.card(cage_offset)).m() = age;
    }

    #[inline(always)]
    pub unsafe fn get_age(&self, cage_offset: usize) -> AgeTableAge {
        *self.table.p().cast::<AgeTableAge>().add(self.card(cage_offset))
    }

    #[inline(always)]
    pub unsafe fn card(self, offset: usize) -> usize {
        let granularity_bits: usize = 12;
        let entry = offset >> granularity_bits;
        entry
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CagedHeapLocalData {
    pub age_table: AgeTable,
    pub _empty: [u8; 0],
}

impl CagedHeapLocalData {
    #[inline(always)]
    pub unsafe fn get() -> Ptr<Self> { Ptr::new(CagedHeapBase::get_base() as *mut Self) }

    #[inline]
    pub unsafe fn calculate_local_data_size_for_heap_size(heap_size: usize) -> usize {
        AgeTable::calculate_age_table_size_for_heap_size(heap_size)
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/include/cppgc/internal/caged_heap_local_data.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
