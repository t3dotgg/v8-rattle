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
use crate::lib::memory::allocator;
use crate::lib::optional::{OptionalMoveBaseStringDictionaryEntry, OptionalU8DictionaryEntry, optional, optional_2};
use crate::lib::string::string;
use crate::lib::vector::vector;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_mutation_helpers;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_mutation_helpers::{
    ApplyDictionaryMutationAndSavePermanentCandidateClosure, ApplyDictionaryMutationAndSavePermanentCandidateClosure_2,
    MemoryDictionaryMutationClosure, get_or_guess_position_hint,
};
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    ContainerDictionary, DictionaryEntry, choose_offset,
};

/// Trying to copy a segment from `from` to `to`, with given offsets.
/// Invalid offset that cause boundary check failures will make this function
/// return false. `is_self` tells the function whether `from` and `to` points
/// to the same object. Returns `true` iff copying results in `to` being mutated.
pub unsafe fn copy_part_string(
    from: *const string,
    to: *mut string,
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
    if from_segment_start_offset >= string::size(from)
        || to_segment_start_offset > string::size(to)
        || from_segment_end_offset > string::size(from)
        || to_segment_end_offset > max_size
    {
        return mutated;
    }
    if to_segment_end_offset > string::size(to) {
        mutated = true;
        string::resize(to, to_segment_end_offset);
    } else if !equal_with_last2::<__wrap_iter<*mut i8>, __wrap_iter<*const i8>>(
        next::<__wrap_iter<*mut i8>>(string::begin_mut(to), to_segment_start_offset as isize),
        next::<__wrap_iter<*mut i8>>(string::begin_mut(to), to_segment_end_offset as isize),
        next::<__wrap_iter<*const i8>>(string::begin(from), from_segment_start_offset as isize),
        next::<__wrap_iter<*const i8>>(string::begin(from), from_segment_end_offset as isize),
    ) {
        mutated = true;
    }
    if !mutated {
        return mutated;
    }
    copy::<__wrap_iter<*const i8>, __wrap_iter<*mut i8>, ()>(
        next::<__wrap_iter<*const i8>>(string::begin(from), from_segment_start_offset as isize),
        next::<__wrap_iter<*const i8>>(string::begin(from), from_segment_end_offset as isize),
        next::<__wrap_iter<*mut i8>>(string::begin_mut(to), to_segment_start_offset as isize),
    );
    mutated
}

pub unsafe fn copy_part_u8(
    from: *const vector<u8, allocator<u8>>,
    to: *mut vector<u8, allocator<u8>>,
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
    if from_segment_start_offset >= vector::<u8, allocator<u8>>::size(from)
        || to_segment_start_offset > vector::<u8, allocator<u8>>::size(to)
        || from_segment_end_offset > vector::<u8, allocator<u8>>::size(from)
        || to_segment_end_offset > max_size
    {
        return mutated;
    }
    if to_segment_end_offset > vector::<u8, allocator<u8>>::size(to) {
        mutated = true;
        vector::<u8, allocator<u8>>::resize_usize(to, to_segment_end_offset);
    } else if !equal_with_last2::<__wrap_iter<*mut u8>, __wrap_iter<*const u8>>(
        next::<__wrap_iter<*mut u8>>(vector::<u8, allocator<u8>>::begin_mut(to), to_segment_start_offset as isize),
        next::<__wrap_iter<*mut u8>>(vector::<u8, allocator<u8>>::begin_mut(to), to_segment_end_offset as isize),
        next::<__wrap_iter<*const u8>>(vector::<u8, allocator<u8>>::begin(from), from_segment_start_offset as isize),
        next::<__wrap_iter<*const u8>>(vector::<u8, allocator<u8>>::begin(from), from_segment_end_offset as isize),
    ) {
        mutated = true;
    }
    if !mutated {
        return mutated;
    }
    copy::<__wrap_iter<*const u8>, __wrap_iter<*mut u8>, ()>(
        next::<__wrap_iter<*const u8>>(vector::<u8, allocator<u8>>::begin(from), from_segment_start_offset as isize),
        next::<__wrap_iter<*const u8>>(vector::<u8, allocator<u8>>::begin(from), from_segment_end_offset as isize),
        next::<__wrap_iter<*mut u8>>(vector::<u8, allocator<u8>>::begin_mut(to), to_segment_start_offset as isize),
    );
    mutated
}

/// Trying to insert a segment from `from` to `to`, with given offsets.
/// Invalid offset that cause boundary check failures will make this function
/// return false. `is_self` tells the function whether `from` and `to` points
/// to the same object. Returns `true` iff insertion results in `to` being
/// mutated.
pub unsafe fn insert_part(
    from: *const vector<u8, allocator<u8>>,
    to: *mut vector<u8, allocator<u8>>,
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
    if from_segment_start_offset >= vector::<u8, allocator<u8>>::size(from)
        || to_segment_start_offset > vector::<u8, allocator<u8>>::size(to)
        || from_segment_end_offset > vector::<u8, allocator<u8>>::size(from)
        || from_segment_size > max_size.wrapping_sub(vector::<u8, allocator<u8>>::size(to))
    {
        return mutated;
    }
    mutated = true;
    vector::<u8, allocator<u8>>::insert_copy_with_last_str_wrap_iter_2(
        to,
        __wrap_iter::<*const u8>::from_ptr(next::<__wrap_iter<*mut u8>>(
            vector::<u8, allocator<u8>>::begin_mut(to),
            to_segment_start_offset as isize,
        )),
        next::<__wrap_iter<*const u8>>(vector::<u8, allocator<u8>>::begin(from), from_segment_start_offset as isize),
        next::<__wrap_iter<*const u8>>(vector::<u8, allocator<u8>>::begin(from), from_segment_end_offset as isize),
    );
    mutated
}

/// The same as above, but set `permanent_dict_candidate` iff successfully
/// mutated.
pub unsafe fn copy_from_dictionary_entry_string(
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
    let mutated = copy_part_string(
        &raw const (*dict_entry).value,
        val,
        0,
        string::size(&raw const (*dict_entry).value),
        position_hint,
        max_size,
    );
    if mutated {
        optional_2::<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>::assign_v_move(
            permanent_dict_candidate,
            &mut rt::scoped(DictionaryEntry::<string> {
                position_hint: optional::<usize>::from_v_ref(position_hint),
                value: string::new_copy(val),
            })
            .0,
        );
    }
    mutated
}

pub unsafe fn copy_from_dictionary_entry_u8(
    dict_entry: *const DictionaryEntry<vector<u8, allocator<u8>>>,
    prng: BitGenRef,
    val: *mut vector<u8, allocator<u8>>,
    max_size: usize,
    permanent_dict_candidate: *mut OptionalU8DictionaryEntry,
) -> bool {
    if vector::<u8, allocator<u8>>::size(&raw const (*dict_entry).value) > max_size {
        return false;
    }
    let position_hint = get_or_guess_position_hint(
        (*dict_entry).position_hint,
        vector::<u8, allocator<u8>>::size(val)
            .min(max_size.wrapping_sub(vector::<u8, allocator<u8>>::size(&raw const (*dict_entry).value))),
        prng,
    );
    let mutated = copy_part_u8(
        &raw const (*dict_entry).value,
        val,
        0,
        vector::<u8, allocator<u8>>::size(&raw const (*dict_entry).value),
        position_hint,
        max_size,
    );
    if mutated {
        OptionalU8DictionaryEntry::assign_v_move(
            permanent_dict_candidate,
            &mut rt::scoped(DictionaryEntry::<vector<u8, allocator<u8>>> {
                position_hint: optional::<usize>::from_v_ref(position_hint),
                value: vector::<u8, allocator<u8>>::new_copy_vector(val),
            })
            .0,
        );
    }
    mutated
}

/// Try to insert `dict_entry.value` to `val`:
/// If `dict_entry` has a position hint, copy to that offset; otherwise,
/// guess a position hint. Return the inserted-to position if mutation succeed,
/// otherwise std::nullopt. Return true iff successfully mutated.
pub unsafe fn insert_from_dictionary_entry(
    dict_entry: *const DictionaryEntry<vector<u8, allocator<u8>>>,
    prng: BitGenRef,
    val: *mut vector<u8, allocator<u8>>,
    max_size: usize,
) -> bool {
    if vector::<u8, allocator<u8>>::size(val)
        .wrapping_add(vector::<u8, allocator<u8>>::size(&raw const (*dict_entry).value))
        > max_size
    {
        return false;
    }
    let position_hint =
        get_or_guess_position_hint((*dict_entry).position_hint, vector::<u8, allocator<u8>>::size(val), prng);
    insert_part(
        &raw const (*dict_entry).value,
        val,
        0,
        vector::<u8, allocator<u8>>::size(&raw const (*dict_entry).value),
        position_hint,
        max_size,
    )
}

/// The same as above, but set `permanent_dict_candidate` iff successfully
/// mutated.
pub unsafe fn insert_from_dictionary_entry_dictionary_entry_string(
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
    let mutated = container_mutation_helpers::insert_part::<string, i8>(
        &raw const (*dict_entry).value,
        val,
        0,
        string::size(&raw const (*dict_entry).value),
        position_hint,
        max_size,
    );
    if mutated {
        optional_2::<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>::assign_v_move(
            permanent_dict_candidate,
            &mut rt::scoped(DictionaryEntry::<string> {
                position_hint: optional::<usize>::from_v_ref(position_hint),
                value: string::new_copy(val),
            })
            .0,
        );
    }
    mutated
}

pub unsafe fn insert_from_dictionary_entry_dictionary_entry_u8(
    dict_entry: *const DictionaryEntry<vector<u8, allocator<u8>>>,
    prng: BitGenRef,
    val: *mut vector<u8, allocator<u8>>,
    max_size: usize,
    permanent_dict_candidate: *mut OptionalU8DictionaryEntry,
) -> bool {
    if vector::<u8, allocator<u8>>::size(val)
        .wrapping_add(vector::<u8, allocator<u8>>::size(&raw const (*dict_entry).value))
        > max_size
    {
        return false;
    }
    let position_hint =
        get_or_guess_position_hint((*dict_entry).position_hint, vector::<u8, allocator<u8>>::size(val), prng);
    let mutated = insert_part(
        &raw const (*dict_entry).value,
        val,
        0,
        vector::<u8, allocator<u8>>::size(&raw const (*dict_entry).value),
        position_hint,
        max_size,
    );
    if mutated {
        OptionalU8DictionaryEntry::assign_v_move(
            permanent_dict_candidate,
            &mut rt::scoped(DictionaryEntry::<vector<u8, allocator<u8>>> {
                position_hint: optional::<usize>::from_v_ref(position_hint),
                value: vector::<u8, allocator<u8>>::new_copy_vector(val),
            })
            .0,
        );
    }
    mutated
}

impl ApplyDictionaryMutationAndSavePermanentCandidateClosure<vector<u8, allocator<u8>>> {
    #[inline]
    pub unsafe fn call_u8(this: *const Self) {
        *(*this).mutated = copy_from_dictionary_entry_u8(
            (*this).entry,
            *(*this).prng,
            (*this).val,
            *(*this).max_size,
            (*this).permanent_dict_candidate,
        );
    }
}

impl ApplyDictionaryMutationAndSavePermanentCandidateClosure_2<vector<u8, allocator<u8>>> {
    #[inline]
    pub unsafe fn call_u8(this: *const Self) {
        *(*this).mutated = insert_from_dictionary_entry_dictionary_entry_u8(
            (*this).entry,
            *(*this).prng,
            (*this).val,
            *(*this).max_size,
            (*this).permanent_dict_candidate,
        );
    }
}

impl MemoryDictionaryMutationClosure<vector<u8, allocator<u8>>> {
    #[inline]
    pub unsafe fn call_u8(this: *const Self) {
        *(*this).mutated = insert_from_dictionary_entry(
            ContainerDictionary::<vector<u8, allocator<u8>>>::get_random_saved_entry(
                (*this).permanent_dict,
                *(*this).prng,
            ),
            *(*this).prng,
            (*this).val,
            *(*this).max_size,
        );
    }
}

/// Randomly erases a contiguous chunk of at least 1 and at most half the
/// elements in `val`. The chunk's size is sampled from a distribution that makes
/// smaller chunks more likely. The final size of `val` will be at least
/// `min_size`.
pub unsafe fn erase_random_chunk(val: *mut vector<u8, allocator<u8>>, mut prng: BitGenRef, min_size: usize) {
    if vector::<u8, allocator<u8>>::size(val) <= min_size {
        return;
    }
    let min_final_size = min_size.max(vector::<u8, allocator<u8>>::size(val) / 2);
    let chunk_size: usize = if min_final_size.wrapping_add(1) == vector::<u8, allocator<u8>>::size(val) {
        1
    } else {
        1usize.wrapping_add(zipf::<usize>(
            &raw mut prng,
            vector::<u8, allocator<u8>>::size(val).wrapping_sub(min_final_size).wrapping_sub(1),
            2.0,
            1.0,
        ))
    };
    let chunk_offset =
        choose_offset(vector::<u8, allocator<u8>>::size(val).wrapping_sub(chunk_size).wrapping_add(1), prng);
    let it_start = next::<__wrap_iter<*mut u8>>(vector::<u8, allocator<u8>>::begin_mut(val), chunk_offset as isize);
    let it_end = next::<__wrap_iter<*mut u8>>(it_start, chunk_size as isize);
    vector::<u8, allocator<u8>>::erase_wrap_iter_u8(
        val,
        __wrap_iter::<*const u8>::from_ptr(it_start),
        __wrap_iter::<*const u8>::from_ptr(it_end),
    );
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
        1usize.wrapping_add(zipf::<usize>(
            &raw mut prng,
            max_size.wrapping_sub(string::size(val)).wrapping_sub(1),
            2.0,
            1.0,
        ))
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
            __wrap_iter::<*const i8>::from_ptr(next::<__wrap_iter<*mut i8>>(
                string::begin_mut(val),
                chunk_offset as isize,
            )),
            new_element_val,
        );
    }
}
