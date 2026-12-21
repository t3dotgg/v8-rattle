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

use crate::lib::algorithm::{copy, equal_with_last2};
use crate::lib::iterator::{__wrap_iter, next};
use crate::lib::memory::{ConstructAt, allocator};
use crate::lib::split_buffer::{SplitBufferConstructTransaction, __split_buffer};
use crate::lib::vector::{VectorConstructTransaction, vector};
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "unittests")]
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
#[cfg(feature = "unittests")]
use crate::lib::absl::random::distributions::{uniform_bit_gen_ref, zipf};
#[cfg(feature = "unittests")]
use crate::lib::optional::OptionalMoveBaseStringDictionaryEntry;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::container_mutation_helpers;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    Assign, ContainerDictionary, DictionaryEntry, GetMatchingContainerDictionaryEntries, MakeContainer,
    TableOfRecentlyComparedBuffers, TablesOfRecentCompares, choose_offset,
};
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_maybe::NewWithZone;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::algorithm::AssignMove;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::Destroy_2;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::optional::{__optional_destruct_base, __optional_move_base, optional, optional_2};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string::string;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::vector::Emplace;

#[cfg(not(feature = "libv8.so"))]
/// Trying to copy a segment from `from` to `to`, with given offsets.
/// Invalid offset that cause boundary check failures will make this function
/// return false. `is_self` tells the function whether `from` and `to` points
/// to the same object. Returns `true` iff copying results in `to` being mutated.
pub unsafe fn copy_part<T: Copy>(
    from: Ptr<vector<T, allocator<T>>>,
    to: Ptr<vector<T, allocator<T>>>,
    from_segment_start_offset: usize,
    from_segment_size: usize,
    to_segment_start_offset: usize,
    max_size: usize,
) -> bool
where
    VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    SplitBufferConstructTransaction<T, allocator<T>, __split_buffer<T>>: rt::Destroy,
    __split_buffer<T>: rt::Destroy,
    Ptr<T>: ConstructAt,
{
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
pub unsafe fn insert_part<T: Copy>(
    from: Ptr<vector<T, allocator<T>>>,
    to: Ptr<vector<T, allocator<T>>>,
    from_segment_start_offset: usize,
    from_segment_size: usize,
    to_segment_start_offset: usize,
    max_size: usize,
) -> bool
where
    vector<T, allocator<T>>: Insert<T, __wrap_iter<Ptr<T>>>,
{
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
    <vector<T, allocator<T>> as Insert<T, __wrap_iter<Ptr<T>>>>::insert(
        &to,
        __wrap_iter::from_ptr(next(to.begin_mut(), to_segment_start_offset as isize)),
        next(from.begin(), from_segment_start_offset as isize),
        next(from.begin(), from_segment_end_offset as isize),
    );
    mutated
}

pub trait Insert<_Tp, _ForwardIterator>: Sized {
    unsafe fn insert(
        &self,
        __position: _ForwardIterator,
        __first: _ForwardIterator,
        __last: _ForwardIterator,
    ) -> _ForwardIterator;
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn get_or_guess_position_hint(position_hint: optional_2<usize>, max: usize, prng: BitGenRef) -> usize {
    if position_hint.has_value() { *position_hint.deref_mut() } else { choose_offset(max.wrapping_add(1), prng) }
}

/// Try to copy `dict_entry.value` to `val`:
/// If `dict_entry` has a position hint, copy to that offset; otherwise,
/// guess a position hint. Return the copied-to position if mutation succeed,
/// otherwise std::nullopt. Return true iff `val` is successfully mutated.
#[cfg(feature = "unittests")]
pub unsafe fn copy_from_dictionary_entry<T: Copy>(
    dict_entry: Ptr<DictionaryEntry<vector<T, allocator<T>>>>,
    prng: BitGenRef,
    val: Ptr<vector<T, allocator<T>>>,
    max_size: usize,
) -> bool
where
    VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    SplitBufferConstructTransaction<T, allocator<T>, __split_buffer<T>>: rt::Destroy,
    __split_buffer<T>: rt::Destroy,
    Ptr<T>: ConstructAt,
{
    if dict_entry.value.size() > max_size {
        return false;
    }
    let position_hint = get_or_guess_position_hint(
        dict_entry.position_hint,
        val.size().min(max_size.wrapping_sub(dict_entry.value.size())),
        prng,
    );
    copy_part::<T>(dict_entry.value.p(), val, 0, dict_entry.value.size(), position_hint, max_size)
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<DictionaryEntry<string>> as CopyFromDictionaryEntry<string>: copy_from_dictionary_entry(dict_entry: Self, prng: BitGenRef, val: Ptr<string>, max_size: usize) -> bool = container_mutation_helpers::copy_from_dictionary_entry);

#[cfg(feature = "unittests")]
impl<T: Copy> CopyFromDictionaryEntry<vector<T, allocator<T>>> for Ptr<DictionaryEntry<vector<T, allocator<T>>>>
where
    VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    SplitBufferConstructTransaction<T, allocator<T>, __split_buffer<T>>: rt::Destroy,
    __split_buffer<T>: rt::Destroy,
    Ptr<T>: ConstructAt,
{
    #[inline(always)]
    unsafe fn copy_from_dictionary_entry(
        dict_entry: Self,
        prng: BitGenRef,
        val: Ptr<vector<T, allocator<T>>>,
        max_size: usize,
    ) -> bool {
        copy_from_dictionary_entry::<T>(dict_entry, prng, val, max_size)
    }
}

/// The same as above, but set `permanent_dict_candidate` iff successfully
/// mutated.
#[cfg(feature = "unittests")]
pub unsafe fn copy_from_dictionary_entry_with_permanent_dict_candidate<T: Copy>(
    dict_entry: Ptr<DictionaryEntry<vector<T, allocator<T>>>>,
    prng: BitGenRef,
    val: Ptr<vector<T, allocator<T>>>,
    max_size: usize,
    permanent_dict_candidate: Ptr<
        optional<
            DictionaryEntry<vector<T, allocator<T>>>,
            __optional_move_base<
                DictionaryEntry<vector<T, allocator<T>>>,
                __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
            >,
        >,
    >,
) -> bool
where
    VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    SplitBufferConstructTransaction<T, allocator<T>, __split_buffer<T>>: rt::Destroy,
    __split_buffer<T>: rt::Destroy,
    DictionaryEntry<vector<T, allocator<T>>>: rt::Destroy,
    Ptr<T>: ConstructAt,
{
    if dict_entry.value.size() > max_size {
        return false;
    }
    let position_hint = get_or_guess_position_hint(
        dict_entry.position_hint,
        val.size().min(max_size.wrapping_sub(dict_entry.value.size())),
        prng,
    );
    let mutated = copy_part::<T>(dict_entry.value.p(), val, 0, dict_entry.value.size(), position_hint, max_size);
    if mutated {
        permanent_dict_candidate.assign_value(Ptr::to(
            &mut rt::scoped(DictionaryEntry::<vector<T, allocator<T>>> {
                position_hint: optional_2::from_value_2(position_hint),
                value: vector::new_copy(val),
            })
            .0,
        ));
    }
    mutated
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<DictionaryEntry<string>> as CopyFromDictionaryEntryWithPermanentDictCandidate<string>: copy_from_dictionary_entry(dict_entry: Self, prng: BitGenRef, val: Ptr<string>, max_size: usize, permanent_dict_candidate: Ptr<optional<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>>) -> bool = container_mutation_helpers::copy_from_dictionary_entry_with_permanent_dict_candidate);

#[cfg(feature = "unittests")]
impl<T: Copy> CopyFromDictionaryEntryWithPermanentDictCandidate<vector<T, allocator<T>>>
    for Ptr<DictionaryEntry<vector<T, allocator<T>>>>
where
    VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    SplitBufferConstructTransaction<T, allocator<T>, __split_buffer<T>>: rt::Destroy,
    __split_buffer<T>: rt::Destroy,
    DictionaryEntry<vector<T, allocator<T>>>: rt::Destroy,
    Ptr<T>: ConstructAt,
{
    #[inline(always)]
    unsafe fn copy_from_dictionary_entry(
        dict_entry: Self,
        prng: BitGenRef,
        val: Ptr<vector<T, allocator<T>>>,
        max_size: usize,
        permanent_dict_candidate: Ptr<
            optional<
                DictionaryEntry<vector<T, allocator<T>>>,
                __optional_move_base<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                >,
            >,
        >,
    ) -> bool {
        copy_from_dictionary_entry_with_permanent_dict_candidate::<T>(
            dict_entry,
            prng,
            val,
            max_size,
            permanent_dict_candidate,
        )
    }
}

/// Try to insert `dict_entry.value` to `val`:
/// If `dict_entry` has a position hint, copy to that offset; otherwise,
/// guess a position hint. Return the inserted-to position if mutation succeed,
/// otherwise std::nullopt. Return true iff successfully mutated.
#[cfg(feature = "unittests")]
pub unsafe fn insert_from_dictionary_entry<T: Copy>(
    dict_entry: Ptr<DictionaryEntry<vector<T, allocator<T>>>>,
    prng: BitGenRef,
    val: Ptr<vector<T, allocator<T>>>,
    max_size: usize,
) -> bool
where
    vector<T, allocator<T>>: Insert<T, __wrap_iter<Ptr<T>>>,
{
    if val.size().wrapping_add(dict_entry.value.size()) > max_size {
        return false;
    }
    let position_hint = get_or_guess_position_hint(dict_entry.position_hint, val.size(), prng);
    insert_part(dict_entry.value.p(), val, 0, dict_entry.value.size(), position_hint, max_size)
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<DictionaryEntry<string>> as InsertFromDictionaryEntry<string>: insert_from_dictionary_entry(dict_entry: Self, prng: BitGenRef, val: Ptr<string>, max_size: usize) -> bool = container_mutation_helpers::insert_from_dictionary_entry);

#[cfg(feature = "unittests")]
impl<T: Copy> InsertFromDictionaryEntry<vector<T, allocator<T>>> for Ptr<DictionaryEntry<vector<T, allocator<T>>>>
where
    vector<T, allocator<T>>: Insert<T, __wrap_iter<Ptr<T>>>,
{
    #[inline(always)]
    unsafe fn insert_from_dictionary_entry(
        dict_entry: Self,
        prng: BitGenRef,
        val: Ptr<vector<T, allocator<T>>>,
        max_size: usize,
    ) -> bool {
        insert_from_dictionary_entry::<T>(dict_entry, prng, val, max_size)
    }
}

/// The same as above, but set `permanent_dict_candidate` iff successfully
/// mutated.
#[cfg(feature = "unittests")]
pub unsafe fn insert_from_dictionary_entry_with_permanent_dict_candidate<T: Copy>(
    dict_entry: Ptr<DictionaryEntry<vector<T, allocator<T>>>>,
    prng: BitGenRef,
    val: Ptr<vector<T, allocator<T>>>,
    max_size: usize,
    permanent_dict_candidate: Ptr<
        optional<
            DictionaryEntry<vector<T, allocator<T>>>,
            __optional_move_base<
                DictionaryEntry<vector<T, allocator<T>>>,
                __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
            >,
        >,
    >,
) -> bool
where
    VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    DictionaryEntry<vector<T, allocator<T>>>: rt::Destroy,
    vector<T, allocator<T>>: Insert<T, __wrap_iter<Ptr<T>>>,
{
    if val.size().wrapping_add(dict_entry.value.size()) > max_size {
        return false;
    }
    let position_hint = get_or_guess_position_hint(dict_entry.position_hint, val.size(), prng);
    let mutated = insert_part(dict_entry.value.p(), val, 0, dict_entry.value.size(), position_hint, max_size);
    if mutated {
        permanent_dict_candidate.assign_value(Ptr::to(
            &mut rt::scoped(DictionaryEntry::<vector<T, allocator<T>>> {
                position_hint: optional_2::from_value_2(position_hint),
                value: vector::new_copy(val),
            })
            .0,
        ));
    }
    mutated
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<DictionaryEntry<string>> as InsertFromDictionaryEntryWithPermanentDictCandidate<string>: insert_from_dictionary_entry(dict_entry: Self, prng: BitGenRef, val: Ptr<string>, max_size: usize, permanent_dict_candidate: Ptr<optional<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>>) -> bool = container_mutation_helpers::insert_from_dictionary_entry_with_permanent_dict_candidate);

#[cfg(feature = "unittests")]
impl<T: Copy> InsertFromDictionaryEntryWithPermanentDictCandidate<vector<T, allocator<T>>>
    for Ptr<DictionaryEntry<vector<T, allocator<T>>>>
where
    VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    DictionaryEntry<vector<T, allocator<T>>>: rt::Destroy,
    vector<T, allocator<T>>: Insert<T, __wrap_iter<Ptr<T>>>,
{
    #[inline(always)]
    unsafe fn insert_from_dictionary_entry(
        dict_entry: Self,
        prng: BitGenRef,
        val: Ptr<vector<T, allocator<T>>>,
        max_size: usize,
        permanent_dict_candidate: Ptr<
            optional<
                DictionaryEntry<vector<T, allocator<T>>>,
                __optional_move_base<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                >,
            >,
        >,
    ) -> bool {
        insert_from_dictionary_entry_with_permanent_dict_candidate::<T>(
            dict_entry,
            prng,
            val,
            max_size,
            permanent_dict_candidate,
        )
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn apply_dictionary_mutation_and_save_permanent_candidate<ContainerT: Copy>(
    val: Ptr<ContainerT>,
    entry: Ptr<DictionaryEntry<ContainerT>>,
    mut prng: BitGenRef,
    permanent_dict_candidate: Ptr<
        optional<
            DictionaryEntry<ContainerT>,
            __optional_move_base<DictionaryEntry<ContainerT>, __optional_destruct_base<DictionaryEntry<ContainerT>>>,
        >,
    >,
    mut max_size: usize,
) -> bool
where
    BitGenRef: RunOne<
            ContainerT,
            ApplyDictionaryMutationAndSavePermanentCandidateClosure<ContainerT>,
            ApplyDictionaryMutationAndSavePermanentCandidateClosure_2<ContainerT>,
        >,
{
    let mut mutated = false;
    // Temporary dictionary replace contents from position hint.
    // Temporary dictionary insert into position hint.
    <BitGenRef as RunOne<
        ContainerT,
        ApplyDictionaryMutationAndSavePermanentCandidateClosure<ContainerT>,
        ApplyDictionaryMutationAndSavePermanentCandidateClosure_2<ContainerT>,
    >>::run_one(
        prng,
        ApplyDictionaryMutationAndSavePermanentCandidateClosure::<ContainerT> {
            mutated: mutated.p(),
            entry,
            prng: prng.p(),
            val,
            max_size: max_size.p(),
            permanent_dict_candidate,
        },
        ApplyDictionaryMutationAndSavePermanentCandidateClosure_2::<ContainerT> {
            mutated: mutated.p(),
            entry,
            prng: prng.p(),
            val,
            max_size: max_size.p(),
            permanent_dict_candidate,
        },
    );
    mutated
}

#[cfg(feature = "unittests")]
pub trait RunOne<T, F0, F1>: Sized {
    unsafe fn run_one(prng: BitGenRef, f: F0, f_2: F1);
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApplyDictionaryMutationAndSavePermanentCandidateClosure<ContainerT> {
    pub mutated: Ptr<bool>,
    pub entry: Ptr<DictionaryEntry<ContainerT>>,
    pub prng: Ptr<BitGenRef>,
    pub val: Ptr<ContainerT>,
    pub max_size: Ptr<usize>,
    pub permanent_dict_candidate: Ptr<
        optional<
            DictionaryEntry<ContainerT>,
            __optional_move_base<DictionaryEntry<ContainerT>, __optional_destruct_base<DictionaryEntry<ContainerT>>>,
        >,
    >,
}

#[cfg(feature = "unittests")]
impl<ContainerT: Copy> ApplyDictionaryMutationAndSavePermanentCandidateClosure<ContainerT> {
    #[inline]
    pub unsafe fn call(&self)
    where
        Ptr<DictionaryEntry<ContainerT>>: CopyFromDictionaryEntryWithPermanentDictCandidate<ContainerT>,
    {
        *self.mutated.m() = <Ptr<DictionaryEntry<ContainerT>> as CopyFromDictionaryEntryWithPermanentDictCandidate<
            ContainerT,
        >>::copy_from_dictionary_entry(
            self.entry, *self.prng, self.val, *self.max_size, self.permanent_dict_candidate
        );
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApplyDictionaryMutationAndSavePermanentCandidateClosure_2<ContainerT> {
    pub mutated: Ptr<bool>,
    pub entry: Ptr<DictionaryEntry<ContainerT>>,
    pub prng: Ptr<BitGenRef>,
    pub val: Ptr<ContainerT>,
    pub max_size: Ptr<usize>,
    pub permanent_dict_candidate: Ptr<
        optional<
            DictionaryEntry<ContainerT>,
            __optional_move_base<DictionaryEntry<ContainerT>, __optional_destruct_base<DictionaryEntry<ContainerT>>>,
        >,
    >,
}

#[cfg(feature = "unittests")]
impl<ContainerT: Copy> ApplyDictionaryMutationAndSavePermanentCandidateClosure_2<ContainerT> {
    #[inline]
    pub unsafe fn call(&self)
    where
        Ptr<DictionaryEntry<ContainerT>>: InsertFromDictionaryEntryWithPermanentDictCandidate<ContainerT>,
    {
        *self.mutated.m() = <Ptr<DictionaryEntry<ContainerT>> as InsertFromDictionaryEntryWithPermanentDictCandidate<
            ContainerT,
        >>::insert_from_dictionary_entry(
            self.entry,
            *self.prng,
            self.val,
            *self.max_size,
            self.permanent_dict_candidate,
        );
    }
}

#[cfg(feature = "unittests")]
pub trait CopyFromDictionaryEntryWithPermanentDictCandidate<ContainerT>: Sized {
    unsafe fn copy_from_dictionary_entry(
        dict_entry: Self,
        prng: BitGenRef,
        val: Ptr<ContainerT>,
        max_size: usize,
        permanent_dict_candidate: Ptr<
            optional<
                DictionaryEntry<ContainerT>,
                __optional_move_base<
                    DictionaryEntry<ContainerT>,
                    __optional_destruct_base<DictionaryEntry<ContainerT>>,
                >,
            >,
        >,
    ) -> bool;
}

#[cfg(feature = "unittests")]
pub trait InsertFromDictionaryEntryWithPermanentDictCandidate<ContainerT>: Sized {
    unsafe fn insert_from_dictionary_entry(
        dict_entry: Self,
        prng: BitGenRef,
        val: Ptr<ContainerT>,
        max_size: usize,
        permanent_dict_candidate: Ptr<
            optional<
                DictionaryEntry<ContainerT>,
                __optional_move_base<
                    DictionaryEntry<ContainerT>,
                    __optional_destruct_base<DictionaryEntry<ContainerT>>,
                >,
            >,
        >,
    ) -> bool;
}

/// Replace or insert the dictionary contents to position hints.
#[cfg(feature = "unittests")]
pub unsafe fn memory_dictionary_mutation<ContainerT: Copy, const N: usize, T: Copy>(
    val: Ptr<ContainerT>,
    mut prng: BitGenRef,
    cmp_tables: Ptr<TablesOfRecentCompares>,
    temporary_dict: Ptr<ContainerDictionary<ContainerT>>,
    manual_dict: Ptr<ContainerDictionary<ContainerT>>,
    permanent_dict: Ptr<ContainerDictionary<ContainerT>>,
    permanent_dict_candidate: Ptr<
        optional<
            DictionaryEntry<ContainerT>,
            __optional_move_base<DictionaryEntry<ContainerT>, __optional_destruct_base<DictionaryEntry<ContainerT>>>,
        >,
    >,
    mut max_size: usize,
) -> bool
where
    DictionaryEntry<ContainerT>: rt::Destroy + AssignMove + Destroy_2,
    optional<
        DictionaryEntry<ContainerT>,
        __optional_move_base<DictionaryEntry<ContainerT>, __optional_destruct_base<DictionaryEntry<ContainerT>>>,
    >: rt::Destroy + Assign<ContainerT, Ptr<DictionaryEntry<ContainerT>>>,
    vector<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>: rt::Destroy,
    BitGenRef: RunOne<
            ContainerT,
            ApplyDictionaryMutationAndSavePermanentCandidateClosure<ContainerT>,
            ApplyDictionaryMutationAndSavePermanentCandidateClosure_2<ContainerT>,
        > + RunOneMemoryDictionaryMutationClosure<
            ContainerT,
            MemoryDictionaryMutationClosure<ContainerT>,
            MemoryDictionaryMutationClosure_2<ContainerT>,
        >,
    TableOfRecentlyComparedBuffers: GetMatchingContainerDictionaryEntries<ContainerT> + MakeContainer<ContainerT, T>,
    ContainerT: NewWithZone<Ptr<ContainerT>, false, (), (), (), false>,
{
    let mut mutated = false;
    let can_use_manual_dictionary = !manual_dict.is_empty();
    let can_use_temporary_dictionary = !temporary_dict.is_empty();
    let can_use_permanent_dictionary = !permanent_dict.is_empty();
    let dictionary_action_count = can_use_manual_dictionary as i32
        + can_use_temporary_dictionary as i32
        + can_use_permanent_dictionary as i32
        + if cmp_tables.is_null() { 0 } else { 1 };
    let mut dictionary_action = uniform_bit_gen_ref(prng.p(), 0, dictionary_action_count);
    if can_use_temporary_dictionary && {
        let v = dictionary_action;
        dictionary_action = v.wrapping_sub(1);
        v
    } == 0
    {
        mutated = apply_dictionary_mutation_and_save_permanent_candidate(
            val,
            temporary_dict.get_random_saved_entry(prng),
            prng,
            permanent_dict_candidate,
            max_size,
        );
    }
    if can_use_manual_dictionary && {
        let v = dictionary_action;
        dictionary_action = v.wrapping_sub(1);
        v
    } == 0
    {
        mutated = apply_dictionary_mutation_and_save_permanent_candidate(
            val,
            manual_dict.get_random_saved_entry(prng),
            prng,
            permanent_dict_candidate,
            max_size,
        );
    }
    if can_use_permanent_dictionary && {
        let v = dictionary_action;
        dictionary_action = v.wrapping_sub(1);
        v
    } == 0
    {
        // Permanent dictionary replace contents from position hint.
        // Permanent dictionary insert into position hint.
        <BitGenRef as RunOneMemoryDictionaryMutationClosure<
            ContainerT,
            MemoryDictionaryMutationClosure<ContainerT>,
            MemoryDictionaryMutationClosure_2<ContainerT>,
        >>::run_one(
            prng,
            MemoryDictionaryMutationClosure::<ContainerT> {
                mutated: mutated.p(),
                permanent_dict,
                prng: prng.p(),
                val,
                max_size: max_size.p(),
            },
            MemoryDictionaryMutationClosure_2::<ContainerT> {
                mutated: mutated.p(),
                permanent_dict,
                prng: prng.p(),
                val,
                max_size: max_size.p(),
            },
        );
    }
    // Pick entries from tables_of_recent_compares(TORC) directly.
    let is = dictionary_action == 0;
    dictionary_action = dictionary_action.wrapping_sub(1);
    if is {
        rt::object!(optional<DictionaryEntry<ContainerT>, __optional_move_base<DictionaryEntry<ContainerT>, __optional_destruct_base<DictionaryEntry<ContainerT>>>>, mut dictionary_entry = ContainerDictionary::<ContainerT>::get_random_torc_entry::<N, T>(val, prng, cmp_tables));
        if dictionary_entry.base.has_value() {
            mutated = apply_dictionary_mutation_and_save_permanent_candidate(
                val,
                dictionary_entry.deref_mut(),
                prng,
                permanent_dict_candidate,
                max_size,
            );
        }
    }
    mutated
}

#[cfg(feature = "unittests")]
pub trait RunOneMemoryDictionaryMutationClosure<T, F0, F1>: Sized {
    unsafe fn run_one(prng: BitGenRef, f: F0, f_2: F1);
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryDictionaryMutationClosure<ContainerT> {
    pub mutated: Ptr<bool>,
    pub permanent_dict: Ptr<ContainerDictionary<ContainerT>>,
    pub prng: Ptr<BitGenRef>,
    pub val: Ptr<ContainerT>,
    pub max_size: Ptr<usize>,
}

#[cfg(feature = "unittests")]
impl<ContainerT: Copy> MemoryDictionaryMutationClosure<ContainerT> {
    #[inline]
    pub unsafe fn call(&self)
    where
        Ptr<DictionaryEntry<ContainerT>>: CopyFromDictionaryEntry<ContainerT>,
    {
        *self.mutated.m() =
            <Ptr<DictionaryEntry<ContainerT>> as CopyFromDictionaryEntry<ContainerT>>::copy_from_dictionary_entry(
                self.permanent_dict.get_random_saved_entry(*self.prng),
                *self.prng,
                self.val,
                *self.max_size,
            );
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryDictionaryMutationClosure_2<ContainerT> {
    pub mutated: Ptr<bool>,
    pub permanent_dict: Ptr<ContainerDictionary<ContainerT>>,
    pub prng: Ptr<BitGenRef>,
    pub val: Ptr<ContainerT>,
    pub max_size: Ptr<usize>,
}

#[cfg(feature = "unittests")]
impl<ContainerT: Copy> MemoryDictionaryMutationClosure_2<ContainerT> {
    #[inline]
    pub unsafe fn call(&self)
    where
        Ptr<DictionaryEntry<ContainerT>>: InsertFromDictionaryEntry<ContainerT>,
    {
        *self.mutated.m() =
            <Ptr<DictionaryEntry<ContainerT>> as InsertFromDictionaryEntry<ContainerT>>::insert_from_dictionary_entry(
                self.permanent_dict.get_random_saved_entry(*self.prng),
                *self.prng,
                self.val,
                *self.max_size,
            );
    }
}

#[cfg(feature = "unittests")]
pub trait CopyFromDictionaryEntry<ContainerT>: Sized {
    unsafe fn copy_from_dictionary_entry(
        dict_entry: Self,
        prng: BitGenRef,
        val: Ptr<ContainerT>,
        max_size: usize,
    ) -> bool;
}

#[cfg(feature = "unittests")]
pub trait InsertFromDictionaryEntry<ContainerT>: Sized {
    unsafe fn insert_from_dictionary_entry(
        dict_entry: Self,
        prng: BitGenRef,
        val: Ptr<ContainerT>,
        max_size: usize,
    ) -> bool;
}

/// Randomly erases a contiguous chunk of at least 1 and at most half the
/// elements in `val`. The chunk's size is sampled from a distribution that makes
/// smaller chunks more likely. The final size of `val` will be at least
/// `min_size`.
#[cfg(feature = "unittests")]
pub unsafe fn erase_random_chunk<T: Copy>(val: Ptr<vector<T, allocator<T>>>, mut prng: BitGenRef, min_size: usize) {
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
    val.erase_wrap_iter(__wrap_iter::from_ptr(it_start), __wrap_iter::from_ptr(it_end));
}

/// Inserts a chunk consisting of `new_element_val` at a random position in
/// `val`. The chunk's size is sampled from a distribution so that the
/// final size of `val` is between `val.size() + 1` and `max_size`, with smaller
/// chunks being more likely.
#[cfg(feature = "unittests")]
pub unsafe fn insert_random_chunk<T: Copy>(
    val: Ptr<vector<T, allocator<T>>>,
    mut prng: BitGenRef,
    max_size: usize,
    new_element_val: T,
) where
    vector<T, allocator<T>>: Emplace<T, Ptr<T>>,
{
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
        val.insert_copy(__wrap_iter::from_ptr(next(val.begin_mut(), chunk_offset as isize)), new_element_val.p());
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../../../../embed/third_party/fuzztest/src/fuzztest/internal/domains/container_mutation_helpers.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
