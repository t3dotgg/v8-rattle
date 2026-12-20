// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/caged-heap-local-data.cc

use crate::include::cppgc::internal::caged_heap::CagedHeapBase;
use crate::include::cppgc::internal::caged_heap_local_data::{
    AgeTable, AgeTable_AdjacentCardsPolicy, AgeTable_Age, age_table_adjacent_cards_policy, age_table_age,
};
use crate::lib::__algorithm::fill::__Cr_fill_T_T_T_57_ecb6f;
use crate::src::base::macros::{IsAligned_usize_usize, RoundDown_usize, RoundUp_usize};

impl AgeTable {
    pub unsafe fn SetAgeForRange(
        this: *mut Self,
        offset_begin: usize,
        offset_end: usize,
        age: AgeTable_Age,
        adjacent_cards_policy: AgeTable_AdjacentCardsPolicy,
    ) {
        // First, mark inner cards.
        let inner_card_offset_begin = RoundUp_usize(offset_begin, Self::kCardSizeInBytes as isize);
        let outer_card_offset_end = RoundDown_usize(offset_end, Self::kCardSizeInBytes as isize);
        let mut inner_offset = inner_card_offset_begin;
        while inner_offset < outer_card_offset_end {
            Self::SetAge(this, inner_offset, age);
            inner_offset = inner_offset.wrapping_add(Self::kCardSizeInBytes);
        }
        // If outer cards are not card-aligned and are not of the same age, mark them
        // as mixed.
        let set_age_for_outer_card = AgeTable_SetAgeForRange_Lambda { this_: this, age, adjacent_cards_policy };
        AgeTable_SetAgeForRange_Lambda::call(&raw const set_age_for_outer_card, offset_begin);
        AgeTable_SetAgeForRange_Lambda::call(&raw const set_age_for_outer_card, offset_end);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AgeTable_SetAgeForRange_Lambda {
    pub this_: *mut AgeTable,
    pub age: AgeTable_Age,
    pub adjacent_cards_policy: AgeTable_AdjacentCardsPolicy,
}

impl AgeTable_SetAgeForRange_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, offset: usize) {
        if IsAligned_usize_usize(offset, AgeTable::kCardSizeInBytes) {
            return;
        }
        if (*this).adjacent_cards_policy == age_table_adjacent_cards_policy::kIgnore {
            AgeTable::SetAge((*this).this_, offset, (*this).age);
        } else if AgeTable::GetAge((*this).this_, offset) != (*this).age {
            AgeTable::SetAge((*this).this_, offset, age_table_age::kMixed);
        }
    }
}

impl AgeTable {
    pub unsafe fn GetAgeForRange(this: *const Self, offset_begin: usize, offset_end: usize) -> AgeTable_Age {
        let mut result = Self::GetAge(this, offset_begin);
        let mut offset = offset_begin.wrapping_add(Self::kCardSizeInBytes);
        while offset < offset_end {
            if result != Self::GetAge(this, offset) {
                result = age_table_age::kMixed;
            }
            offset = offset.wrapping_add(Self::kCardSizeInBytes);
        }
        result
    }

    pub unsafe fn ResetForTesting(this: *mut Self) {
        __Cr_fill_T_T_T_57_ecb6f::<AgeTable_Age>(
            (&raw mut (*this).table_ as *mut AgeTable_Age).add(0),
            (&raw mut (*this).table_ as *mut AgeTable_Age).add(CagedHeapBase::GetAgeTableSize()),
            &age_table_age::kOld,
        );
    }
}
