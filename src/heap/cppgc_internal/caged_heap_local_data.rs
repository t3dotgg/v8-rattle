// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/caged-heap-local-data.cc

use crate::include::cppgc::internal::caged_heap::CagedHeapBase;
use crate::include::cppgc::internal::caged_heap_local_data::{AdjacentCardsPolicy, AgeTable, AgeTableAge};
use crate::lib::algorithm::fill;
use crate::src::base::macros::{is_aligned, round_down_usize, round_up_usize};

impl AgeTable {
    pub unsafe fn set_age_for_range(
        this: *mut Self,
        offset_begin: usize,
        offset_end: usize,
        age: AgeTableAge,
        adjacent_cards_policy: AdjacentCardsPolicy,
    ) {
        // First, mark inner cards.
        let inner_card_offset_begin = round_up_usize(offset_begin, Self::CARD_SIZE_IN_BYTES as isize);
        let outer_card_offset_end = round_down_usize(offset_end, Self::CARD_SIZE_IN_BYTES as isize);
        let mut inner_offset = inner_card_offset_begin;
        while inner_offset < outer_card_offset_end {
            Self::set_age(this, inner_offset, age);
            inner_offset = inner_offset.wrapping_add(Self::CARD_SIZE_IN_BYTES);
        }
        // If outer cards are not card-aligned and are not of the same age, mark them
        // as mixed.
        let set_age_for_outer_card = SetAgeForRangeClosure { this_: this, age, adjacent_cards_policy };
        SetAgeForRangeClosure::call(&raw const set_age_for_outer_card, offset_begin);
        SetAgeForRangeClosure::call(&raw const set_age_for_outer_card, offset_end);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetAgeForRangeClosure {
    pub this_: *mut AgeTable,
    pub age: AgeTableAge,
    pub adjacent_cards_policy: AdjacentCardsPolicy,
}

impl SetAgeForRangeClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, offset: usize) {
        if is_aligned(offset, AgeTable::CARD_SIZE_IN_BYTES) {
            return;
        }
        if matches!((*this).adjacent_cards_policy, AdjacentCardsPolicy::Ignore) {
            AgeTable::set_age((*this).this_, offset, (*this).age);
        } else if AgeTable::get_age((*this).this_, offset) != (*this).age {
            AgeTable::set_age((*this).this_, offset, AgeTableAge::Mixed);
        }
    }
}

impl AgeTable {
    pub unsafe fn get_age_for_range(this: *const Self, offset_begin: usize, offset_end: usize) -> AgeTableAge {
        let mut result = Self::get_age(this, offset_begin);
        let mut offset = offset_begin.wrapping_add(Self::CARD_SIZE_IN_BYTES);
        while offset < offset_end {
            if result != Self::get_age(this, offset) {
                result = AgeTableAge::Mixed;
            }
            offset = offset.wrapping_add(Self::CARD_SIZE_IN_BYTES);
        }
        result
    }

    pub unsafe fn reset_for_testing(this: *mut Self) {
        fill::<*mut AgeTableAge, AgeTableAge>(
            (&raw mut (*this).table as *mut AgeTableAge).add(0),
            (&raw mut (*this).table as *mut AgeTableAge).add(CagedHeapBase::get_age_table_size()),
            &AgeTableAge::Old,
        );
    }
}
