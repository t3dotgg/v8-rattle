// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/caged-heap-local-data.h

use crate::include::cppgc::internal::api_constants::{kCagedHeapDefaultReservationSize, kMB};
use crate::include::cppgc::internal::caged_heap::CagedHeapBase;

/// AgeTable is the bytemap needed for the fast generation check in the write
/// barrier. AgeTable contains entries that correspond to 4096 bytes memory
/// regions (cards). Each entry in the table represents generation of the objects
/// that reside on the corresponding card (young, old or mixed).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AgeTable {
    /// gcc disallows flexible arrays in otherwise empty classes.
    pub table_: [AgeTable_Age; 0],
    pub _empty: [u8; 0],
}

impl AgeTable {
    pub const kRequiredSize: usize = 1 * kMB;
}

/// Represents age of the objects living on a single card.
pub type AgeTable_Age = u8;
pub mod age_table_age {
    pub const kOld: u8 = 0;
    pub const kYoung: u8 = 1;
    pub const kMixed: u8 = 2;
}

/// When setting age for a range, consider or ignore ages of the adjacent
/// cards.
pub type AgeTable_AdjacentCardsPolicy = u8;
pub mod age_table_adjacent_cards_policy {
    pub const kConsider: u8 = 0;
    pub const kIgnore: u8 = 1;
}

impl AgeTable {
    pub const kCardSizeInBytes: usize = kCagedHeapDefaultReservationSize / Self::kRequiredSize;

    #[inline]
    pub unsafe fn CalculateAgeTableSizeForHeapSize(heap_size: usize) -> usize { heap_size / Self::kCardSizeInBytes }

    #[inline]
    pub unsafe fn SetAge(this: *mut Self, cage_offset: usize, age: AgeTable_Age) {
        *(&raw mut (*this).table_ as *mut AgeTable_Age).add((*this).card(cage_offset)) = age;
    }

    #[inline(always)]
    pub unsafe fn GetAge(this: *const Self, cage_offset: usize) -> AgeTable_Age {
        *(&raw const (*this).table_ as *const AgeTable_Age).add((*this).card(cage_offset))
    }

    #[inline(always)]
    pub unsafe fn card(self, offset: usize) -> usize {
        let kGranularityBits: usize = 12;
        let entry = offset.wrapping_shr(kGranularityBits as u32);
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
    pub unsafe fn Get() -> *mut Self { CagedHeapBase::GetBase() as *mut Self }

    #[inline]
    pub unsafe fn CalculateLocalDataSizeForHeapSize(heap_size: usize) -> usize {
        AgeTable::CalculateAgeTableSizeForHeapSize(heap_size)
    }
}
