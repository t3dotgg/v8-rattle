// Copyright 2022 Google LLC
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/fuzztest/src/fuzztest/internal/domains/container_mutation_helpers.h

use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::absl::random::distributions::zipf;
use crate::lib::iterator::{__wrap_iter, next};
use crate::lib::optional::{OptionalMoveBaseStringDictionaryEntry, optional, optional_2};
use crate::lib::string::string;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_mutation_helpers::{
    copy_part, get_or_guess_position_hint, insert_part,
};
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{DictionaryEntry, choose_offset};

/// The same as above, but set `permanent_dict_candidate` iff successfully
/// mutated.
pub unsafe fn copy_from_dictionary_entry(
    dict_entry: *const DictionaryEntry<string>,
    prng: BitGenRef,
    val: *mut string,
    max_size: usize,
    permanent_dict_candidate: *mut optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
) -> bool {
    if string::size(&raw const (*dict_entry).value) > max_size {
        return false;
    }
    let position_hint = get_or_guess_position_hint(
        (*dict_entry).position_hint,
        string::size(val).min(max_size.wrapping_sub(string::size(&raw const (*dict_entry).value))),
        prng,
    );
    let mutated = copy_part(
        &raw const (*dict_entry).value,
        val,
        0,
        string::size(&raw const (*dict_entry).value),
        position_hint,
        max_size,
    );
    if mutated {
        optional_2::<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>::assign_value::<
            *mut DictionaryEntry<string>,
        >(
            permanent_dict_candidate,
            &mut rt::scoped(DictionaryEntry::<string> {
                position_hint: optional::from_value_ref(position_hint),
                value: string::new_copy(val),
            })
            .0,
        );
    }
    mutated
}

/// The same as above, but set `permanent_dict_candidate` iff successfully
/// mutated.
pub unsafe fn insert_from_dictionary_entry(
    dict_entry: *const DictionaryEntry<string>,
    prng: BitGenRef,
    val: *mut string,
    max_size: usize,
    permanent_dict_candidate: *mut optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
) -> bool {
    if string::size(val).wrapping_add(string::size(&raw const (*dict_entry).value)) > max_size {
        return false;
    }
    let position_hint = get_or_guess_position_hint((*dict_entry).position_hint, string::size(val), prng);
    let mutated = insert_part(
        &raw const (*dict_entry).value,
        val,
        0,
        string::size(&raw const (*dict_entry).value),
        position_hint,
        max_size,
    );
    if mutated {
        optional_2::<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>::assign_value::<
            *mut DictionaryEntry<string>,
        >(
            permanent_dict_candidate,
            &mut rt::scoped(DictionaryEntry::<string> {
                position_hint: optional::from_value_ref(position_hint),
                value: string::new_copy(val),
            })
            .0,
        );
    }
    mutated
}

/// Inserts a chunk consisting of `new_element_val` at a random position in
/// `val`. The chunk's size is sampled from a distribution so that the
/// final size of `val` is between `val.size() + 1` and `max_size`, with smaller
/// chunks being more likely.
pub unsafe fn insert_random_chunk(val: *mut string, mut prng: BitGenRef, max_size: usize, new_element_val: i8) {
    if string::size(val) >= max_size {
        return;
    }
    let mut chunk_size: usize = if string::size(val).wrapping_add(1) == max_size {
        1
    } else {
        1usize.wrapping_add(zipf(&raw mut prng, max_size.wrapping_sub(string::size(val)).wrapping_sub(1), 2.0, 1.0))
    };
    let chunk_offset = choose_offset(string::size(val).wrapping_add(1), prng);
    while {
        let v = chunk_size;
        chunk_size = v.wrapping_sub(1);
        v
    } != 0
    {
        string::insert_wrap_iter(
            val,
            __wrap_iter::from_ptr(next(string::begin_mut(val), chunk_offset as isize)),
            new_element_val,
        );
    }
}
