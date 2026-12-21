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
use crate::lib::algorithm::{copy, equal_with_last2};
use crate::lib::iterator::{__wrap_iter, next};
use crate::lib::optional::{OptionalMoveBaseStringDictionaryEntry, optional, optional_2};
use crate::lib::string::string;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_mutation_helpers::get_or_guess_position_hint;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{DictionaryEntry, choose_offset};
use rt::{Place as _, Ptr, Text as _};

/// Trying to copy a segment from `from` to `to`, with given offsets.
/// Invalid offset that cause boundary check failures will make this function
/// return false. `is_self` tells the function whether `from` and `to` points
/// to the same object. Returns `true` iff copying results in `to` being mutated.
pub unsafe fn copy_part(
    from: Ptr<string>,
    to: Ptr<string>,
    from_segment_start_offset: usize,
    from_segment_size: usize,
    to_segment_start_offset: usize,
    max_size: usize,
) -> bool {
    let mut mutated = false;
    if from_segment_size == 0 {
        return mutated;
    }
    let from_segment_end_offset = from_segment_start_offset.wrapping_add(from_segment_size);
    let to_segment_end_offset = to_segment_start_offset.wrapping_add(from_segment_size);
    if from_segment_start_offset >= from.size()
        || to_segment_start_offset > to.size()
        || from_segment_end_offset > from.size()
        || to_segment_end_offset > max_size
    {
        return mutated;
    }
    if to_segment_end_offset > to.size() {
        mutated = true;
        to.resize(to_segment_end_offset);
    } else if !equal_with_last2(
        next(to.begin_mut(), to_segment_start_offset as isize),
        next(to.begin_mut(), to_segment_end_offset as isize),
        next(from.begin(), from_segment_start_offset as isize),
        next(from.begin(), from_segment_end_offset as isize),
    ) {
        mutated = true;
    }
    if !mutated {
        return mutated;
    }
    copy(
        next(from.begin(), from_segment_start_offset as isize),
        next(from.begin(), from_segment_end_offset as isize),
        next(to.begin_mut(), to_segment_start_offset as isize),
    );
    mutated
}

/// Trying to insert a segment from `from` to `to`, with given offsets.
/// Invalid offset that cause boundary check failures will make this function
/// return false. `is_self` tells the function whether `from` and `to` points
/// to the same object. Returns `true` iff insertion results in `to` being
/// mutated.
pub unsafe fn insert_part(
    from: Ptr<string>,
    to: Ptr<string>,
    from_segment_start_offset: usize,
    from_segment_size: usize,
    to_segment_start_offset: usize,
    max_size: usize,
) -> bool {
    let mut mutated = false;
    if from_segment_size == 0 {
        return mutated;
    }
    let from_segment_end_offset = from_segment_start_offset.wrapping_add(from_segment_size);
    if from_segment_start_offset >= from.size()
        || to_segment_start_offset > to.size()
        || from_segment_end_offset > from.size()
        || from_segment_size > max_size.wrapping_sub(to.size())
    {
        return mutated;
    }
    mutated = true;
    to.insert_str_str(
        __wrap_iter::from_ptr(next(to.begin_mut(), to_segment_start_offset as isize)),
        next(from.begin(), from_segment_start_offset as isize),
        next(from.begin(), from_segment_end_offset as isize),
    );
    mutated
}

/// Try to copy `dict_entry.value` to `val`:
/// If `dict_entry` has a position hint, copy to that offset; otherwise,
/// guess a position hint. Return the copied-to position if mutation succeed,
/// otherwise std::nullopt. Return true iff `val` is successfully mutated.
pub unsafe fn copy_from_dictionary_entry(
    dict_entry: Ptr<DictionaryEntry<string>>,
    prng: BitGenRef,
    val: Ptr<string>,
    max_size: usize,
) -> bool {
    if dict_entry.value.size() > max_size {
        return false;
    }
    let position_hint = get_or_guess_position_hint(
        dict_entry.position_hint,
        val.size().min(max_size.wrapping_sub(dict_entry.value.size())),
        prng,
    );
    copy_part(dict_entry.value.p(), val, 0, dict_entry.value.size(), position_hint, max_size)
}

/// The same as above, but set `permanent_dict_candidate` iff successfully
/// mutated.
pub unsafe fn copy_from_dictionary_entry_with_permanent_dict_candidate(
    dict_entry: Ptr<DictionaryEntry<string>>,
    prng: BitGenRef,
    val: Ptr<string>,
    max_size: usize,
    permanent_dict_candidate: Ptr<optional<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>>,
) -> bool {
    if dict_entry.value.size() > max_size {
        return false;
    }
    let position_hint = get_or_guess_position_hint(
        dict_entry.position_hint,
        val.size().min(max_size.wrapping_sub(dict_entry.value.size())),
        prng,
    );
    let mutated = copy_part(dict_entry.value.p(), val, 0, dict_entry.value.size(), position_hint, max_size);
    if mutated {
        permanent_dict_candidate.assign_value(Ptr::to(
            &mut rt::scoped(DictionaryEntry::<string> {
                position_hint: optional_2::from_value_2(position_hint),
                value: string::new_copy(val),
            })
            .0,
        ));
    }
    mutated
}

/// Try to insert `dict_entry.value` to `val`:
/// If `dict_entry` has a position hint, copy to that offset; otherwise,
/// guess a position hint. Return the inserted-to position if mutation succeed,
/// otherwise std::nullopt. Return true iff successfully mutated.
pub unsafe fn insert_from_dictionary_entry(
    dict_entry: Ptr<DictionaryEntry<string>>,
    prng: BitGenRef,
    val: Ptr<string>,
    max_size: usize,
) -> bool {
    if val.size().wrapping_add(dict_entry.value.size()) > max_size {
        return false;
    }
    let position_hint = get_or_guess_position_hint(dict_entry.position_hint, val.size(), prng);
    insert_part(dict_entry.value.p(), val, 0, dict_entry.value.size(), position_hint, max_size)
}

/// The same as above, but set `permanent_dict_candidate` iff successfully
/// mutated.
pub unsafe fn insert_from_dictionary_entry_with_permanent_dict_candidate(
    dict_entry: Ptr<DictionaryEntry<string>>,
    prng: BitGenRef,
    val: Ptr<string>,
    max_size: usize,
    permanent_dict_candidate: Ptr<optional<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>>,
) -> bool {
    if val.size().wrapping_add(dict_entry.value.size()) > max_size {
        return false;
    }
    let position_hint = get_or_guess_position_hint(dict_entry.position_hint, val.size(), prng);
    let mutated = insert_part(dict_entry.value.p(), val, 0, dict_entry.value.size(), position_hint, max_size);
    if mutated {
        permanent_dict_candidate.assign_value(Ptr::to(
            &mut rt::scoped(DictionaryEntry::<string> {
                position_hint: optional_2::from_value_2(position_hint),
                value: string::new_copy(val),
            })
            .0,
        ));
    }
    mutated
}

/// Randomly erases a contiguous chunk of at least 1 and at most half the
/// elements in `val`. The chunk's size is sampled from a distribution that makes
/// smaller chunks more likely. The final size of `val` will be at least
/// `min_size`.
pub unsafe fn erase_random_chunk(val: Ptr<string>, mut prng: BitGenRef, min_size: usize) {
    if val.size() <= min_size {
        return;
    }
    let min_final_size = min_size.max(val.size() / 2);
    let chunk_size: usize = if min_final_size.wrapping_add(1) == val.size() {
        1
    } else {
        1usize.wrapping_add(zipf(prng.p(), val.size().wrapping_sub(min_final_size).wrapping_sub(1), 2.0, 1.0))
    };
    let chunk_offset = choose_offset(val.size().wrapping_sub(chunk_size).wrapping_add(1), prng);
    let it_start = next(val.begin_mut(), chunk_offset as isize);
    let it_end = next(it_start, chunk_size as isize);
    val.erase_with_last(__wrap_iter::from_ptr(it_start), __wrap_iter::from_ptr(it_end));
}

/// Inserts a chunk consisting of `new_element_val` at a random position in
/// `val`. The chunk's size is sampled from a distribution so that the
/// final size of `val` is between `val.size() + 1` and `max_size`, with smaller
/// chunks being more likely.
pub unsafe fn insert_random_chunk(val: Ptr<string>, mut prng: BitGenRef, max_size: usize, new_element_val: i8) {
    if val.size() >= max_size {
        return;
    }
    let mut chunk_size: usize = if val.size().wrapping_add(1) == max_size {
        1
    } else {
        1usize.wrapping_add(zipf(prng.p(), max_size.wrapping_sub(val.size()).wrapping_sub(1), 2.0, 1.0))
    };
    let chunk_offset = choose_offset(val.size().wrapping_add(1), prng);
    while {
        let v = chunk_size;
        chunk_size = v.wrapping_sub(1);
        v
    } != 0
    {
        val.insert_wrap_iter(__wrap_iter::from_ptr(next(val.begin_mut(), chunk_offset as isize)), new_element_val);
    }
}
