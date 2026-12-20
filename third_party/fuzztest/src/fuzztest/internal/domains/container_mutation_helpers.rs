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

use crate::lib::iterator::{__wrap_iter, next};
use crate::src::maglev::maglev_known_node_aspects::Begin;
#[cfg(feature = "unittests")]
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
#[cfg(feature = "unittests")]
use crate::lib::absl::random::distributions::{uniform_bit_gen_ref, zipf};
#[cfg(feature = "unittests")]
use crate::lib::absl::random::uniform_int_distribution::uniform_int_distribution;
#[cfg(feature = "unittests")]
use crate::lib::optional::OptionalMoveBaseStringDictionaryEntry;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::container_mutation_helpers::{
    copy_from_dictionary_entry_string, copy_part_string, copy_part_u8,
    insert_from_dictionary_entry_dictionary_entry_string,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::value_mutation_helpers::{Call, Call_2, run_one};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    TableOfRecentlyComparedBuffers, TablesOfRecentCompares, choose_offset,
};
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_maybe::{AssignMove, Destroy, NewWithZone};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::absl::memory::memory::Construct;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::algorithm::{EqualImpl, __equal_to, copy_wrap_iter, equal_with_last2};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::functional::__identity;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::{allocator, allocator_traits};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::optional::{__optional_destruct_base, __optional_move_base, __optional_storage_base, optional, optional_2};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::split_buffer::{SplitBufferConstructTransaction, __split_buffer};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string::string;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::vector::{VectorConstructTransaction, vector};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    Assign, ContainerDictionary, DictionaryEntry, GetMatchingContainerDictionaryEntries, MakeContainer,
};

/// Trying to copy a segment from `from` to `to`, with given offsets.
/// Invalid offset that cause boundary check failures will make this function
/// return false. `is_self` tells the function whether `from` and `to` points
/// to the same object. Returns `true` iff copying results in `to` being mutated.
#[cfg(feature = "unittests")]
pub unsafe fn copy_part<T: Copy>(
    from: *const vector<T, allocator<T>>,
    to: *mut vector<T, allocator<T>>,
    from_segment_start_offset: usize,
    from_segment_size: usize,
    to_segment_start_offset: usize,
    max_size: usize,
) -> bool
where
    VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    SplitBufferConstructTransaction<T, allocator<T>, __split_buffer<T>>: rt::Destroy,
    __split_buffer<T>: rt::Destroy,
    allocator_traits<allocator<T>>: Construct<allocator<T>, T>,
    *mut T: EqualImpl<*const T, __equal_to, __identity>,
{
    let mut mutated = false;
    if from_segment_size == 0 {
        return mutated;
    }
    let from_segment_end_offset = from_segment_start_offset.wrapping_add(from_segment_size);
    let to_segment_end_offset = to_segment_start_offset.wrapping_add(from_segment_size);
    if from_segment_start_offset >= vector::<T, allocator<T>>::size(from)
        || to_segment_start_offset > vector::<T, allocator<T>>::size(to)
        || from_segment_end_offset > vector::<T, allocator<T>>::size(from)
        || to_segment_end_offset > max_size
    {
        return mutated;
    }
    if to_segment_end_offset > vector::<T, allocator<T>>::size(to) {
        mutated = true;
        vector::<T, allocator<T>>::resize(to, to_segment_end_offset);
    } else if !equal_with_last2::<__wrap_iter<*mut T>, __wrap_iter<*const T>>(
        next::<__wrap_iter<*mut T>>(vector::<T, allocator<T>>::begin_mut(to), to_segment_start_offset as isize),
        next::<__wrap_iter<*mut T>>(vector::<T, allocator<T>>::begin_mut(to), to_segment_end_offset as isize),
        next::<__wrap_iter<*const T>>(vector::<T, allocator<T>>::begin(from), from_segment_start_offset as isize),
        next::<__wrap_iter<*const T>>(vector::<T, allocator<T>>::begin(from), from_segment_end_offset as isize),
    ) {
        mutated = true;
    }
    if !mutated {
        return mutated;
    }
    copy_wrap_iter::<T>(
        next::<__wrap_iter<*const T>>(vector::<T, allocator<T>>::begin(from), from_segment_start_offset as isize),
        next::<__wrap_iter<*const T>>(vector::<T, allocator<T>>::begin(from), from_segment_end_offset as isize),
        next::<__wrap_iter<*mut T>>(vector::<T, allocator<T>>::begin_mut(to), to_segment_start_offset as isize),
    );
    mutated
}

#[cfg(feature = "unittests")]
rt::forward!(*const string as CopyPart<string>: copy_part(from: Self, to: *mut string, from_segment_start_offset: usize, from_segment_size: usize, to_segment_start_offset: usize, max_size: usize) -> bool = copy_part_string);
#[cfg(feature = "unittests")]
rt::forward!(*const vector<i32, allocator<i32>> as CopyPart<vector<i32, allocator<i32>>>: copy_part(from: Self, to: *mut vector<i32, allocator<i32>>, from_segment_start_offset: usize, from_segment_size: usize, to_segment_start_offset: usize, max_size: usize) -> bool = copy_part::<i32>);
#[cfg(feature = "unittests")]
rt::forward!(*const vector<u16, allocator<u16>> as CopyPart<vector<u16, allocator<u16>>>: copy_part(from: Self, to: *mut vector<u16, allocator<u16>>, from_segment_start_offset: usize, from_segment_size: usize, to_segment_start_offset: usize, max_size: usize) -> bool = copy_part::<u16>);
#[cfg(feature = "unittests")]
rt::forward!(*const vector<u8, allocator<u8>> as CopyPart<vector<u8, allocator<u8>>>: copy_part(from: Self, to: *mut vector<u8, allocator<u8>>, from_segment_start_offset: usize, from_segment_size: usize, to_segment_start_offset: usize, max_size: usize) -> bool = copy_part_u8);

pub trait Size: Sized {
    unsafe fn size(this: *const Self) -> usize;
}

/// Trying to insert a segment from `from` to `to`, with given offsets.
/// Invalid offset that cause boundary check failures will make this function
/// return false. `is_self` tells the function whether `from` and `to` points
/// to the same object. Returns `true` iff insertion results in `to` being
/// mutated.
pub unsafe fn insert_part<ContainerT: Copy, T: Copy>(
    from: *const ContainerT,
    to: *mut ContainerT,
    from_segment_start_offset: usize,
    from_segment_size: usize,
    to_segment_start_offset: usize,
    max_size: usize,
) -> bool
where
    ContainerT: Size
        + InsertWithPos<T, __wrap_iter<*const T>>
        + Begin<*mut ContainerT, __wrap_iter<*mut T>>
        + Begin<*const ContainerT, __wrap_iter<*const T>>,
{
    let mut mutated = false;
    if from_segment_size == 0 {
        return mutated;
    }
    let from_segment_end_offset = from_segment_start_offset.wrapping_add(from_segment_size);
    if from_segment_start_offset >= <ContainerT as Size>::size(from)
        || to_segment_start_offset > <ContainerT as Size>::size(to)
        || from_segment_end_offset > <ContainerT as Size>::size(from)
        || from_segment_size > max_size.wrapping_sub(<ContainerT as Size>::size(to))
    {
        return mutated;
    }
    mutated = true;
    <ContainerT as InsertWithPos<T, __wrap_iter<*const T>>>::insert(
        to,
        __wrap_iter::<*const T>::from_ptr(next::<__wrap_iter<*mut T>>(
            <ContainerT as Begin<*mut ContainerT, __wrap_iter<*mut T>>>::begin(to),
            to_segment_start_offset as isize,
        )),
        next::<__wrap_iter<*const T>>(
            <ContainerT as Begin<*const ContainerT, __wrap_iter<*const T>>>::begin(from),
            from_segment_start_offset as isize,
        ),
        next::<__wrap_iter<*const T>>(
            <ContainerT as Begin<*const ContainerT, __wrap_iter<*const T>>>::begin(from),
            from_segment_end_offset as isize,
        ),
    );
    mutated
}

pub trait InsertWithPos<_CharT, T>: Sized {
    unsafe fn insert(
        this: *mut Self,
        __pos: __wrap_iter<*const _CharT>,
        __first: T,
        __last: T,
    ) -> __wrap_iter<*mut _CharT>;
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn get_or_guess_position_hint(mut position_hint: optional<usize>, max: usize, prng: BitGenRef) -> usize {
    if position_hint.base.base.base.base.base.has_value() {
        *optional::<usize>::deref_mut(&raw mut position_hint)
    } else {
        choose_offset(max.wrapping_add(1), prng)
    }
}

pub trait CopyPart<ContainerT>: Sized {
    unsafe fn copy_part(
        from: Self,
        to: *mut ContainerT,
        from_segment_start_offset: usize,
        from_segment_size: usize,
        to_segment_start_offset: usize,
        max_size: usize,
    ) -> bool;
}

/// Try to copy `dict_entry.value` to `val`:
/// If `dict_entry` has a position hint, copy to that offset; otherwise,
/// guess a position hint. Return the copied-to position if mutation succeed,
/// otherwise std::nullopt. Return true iff `val` is successfully mutated.
#[cfg(feature = "unittests")]
pub unsafe fn copy_from_dictionary_entry<ContainerT: Copy>(
    dict_entry: *const DictionaryEntry<ContainerT>,
    prng: BitGenRef,
    val: *mut ContainerT,
    max_size: usize,
) -> bool
where
    ContainerT: Size,
    *const ContainerT: CopyPart<ContainerT>,
{
    if <ContainerT as Size>::size(&raw const (*dict_entry).value) > max_size {
        return false;
    }
    let position_hint = get_or_guess_position_hint(
        (*dict_entry).position_hint,
        <ContainerT as Size>::size(val)
            .min(max_size.wrapping_sub(<ContainerT as Size>::size(&raw const (*dict_entry).value))),
        prng,
    );
    <*const ContainerT as CopyPart<ContainerT>>::copy_part(
        &raw const (*dict_entry).value,
        val,
        0,
        <ContainerT as Size>::size(&raw const (*dict_entry).value),
        position_hint,
        max_size,
    )
}

/// The same as above, but set `permanent_dict_candidate` iff successfully
/// mutated.
#[cfg(feature = "unittests")]
pub unsafe fn copy_from_dictionary_entry_vector<T: Copy>(
    dict_entry: *const DictionaryEntry<vector<T, allocator<T>>>,
    prng: BitGenRef,
    val: *mut vector<T, allocator<T>>,
    max_size: usize,
    permanent_dict_candidate: *mut optional_2<
        DictionaryEntry<vector<T, allocator<T>>>,
        __optional_move_base<
            DictionaryEntry<vector<T, allocator<T>>>,
            __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
        >,
    >,
) -> bool
where
    VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    SplitBufferConstructTransaction<T, allocator<T>, __split_buffer<T>>: rt::Destroy,
    __split_buffer<T>: rt::Destroy,
    DictionaryEntry<vector<T, allocator<T>>>: rt::Destroy,
    allocator_traits<allocator<T>>: Construct<allocator<T>, T>,
    *mut T: EqualImpl<*const T, __equal_to, __identity>,
{
    if vector::<T, allocator<T>>::size(&raw const (*dict_entry).value) > max_size {
        return false;
    }
    let position_hint = get_or_guess_position_hint(
        (*dict_entry).position_hint,
        vector::<T, allocator<T>>::size(val)
            .min(max_size.wrapping_sub(vector::<T, allocator<T>>::size(&raw const (*dict_entry).value))),
        prng,
    );
    let mutated = copy_part::<T>(
        &raw const (*dict_entry).value,
        val,
        0,
        vector::<T, allocator<T>>::size(&raw const (*dict_entry).value),
        position_hint,
        max_size,
    );
    if mutated {
        optional_2::<
            DictionaryEntry<vector<T, allocator<T>>>,
            __optional_move_base<
                DictionaryEntry<vector<T, allocator<T>>>,
                __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
            >,
        >::assign_v_move(
            permanent_dict_candidate,
            &mut rt::scoped(DictionaryEntry::<vector<T, allocator<T>>> {
                position_hint: optional::<usize>::from_v_ref(position_hint),
                value: vector::<T, allocator<T>>::new_copy(val),
            })
            .0,
        );
    }
    mutated
}

#[cfg(feature = "unittests")]
rt::forward!(*const DictionaryEntry<string> as CopyFromDictionaryEntry<string>: copy_from_dictionary_entry(dict_entry: Self, prng: BitGenRef, val: *mut string, max_size: usize, permanent_dict_candidate: *mut optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>) -> bool = copy_from_dictionary_entry_string);

#[cfg(feature = "unittests")]
impl<T: Copy> CopyFromDictionaryEntry<vector<T, allocator<T>>> for *const DictionaryEntry<vector<T, allocator<T>>>
where
    VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    SplitBufferConstructTransaction<T, allocator<T>, __split_buffer<T>>: rt::Destroy,
    __split_buffer<T>: rt::Destroy,
    DictionaryEntry<vector<T, allocator<T>>>: rt::Destroy,
    allocator_traits<allocator<T>>: Construct<allocator<T>, T>,
    *mut T: EqualImpl<*const T, __equal_to, __identity>,
{
    #[inline(always)]
    unsafe fn copy_from_dictionary_entry(
        dict_entry: Self,
        prng: BitGenRef,
        val: *mut vector<T, allocator<T>>,
        max_size: usize,
        permanent_dict_candidate: *mut optional_2<
            DictionaryEntry<vector<T, allocator<T>>>,
            __optional_move_base<
                DictionaryEntry<vector<T, allocator<T>>>,
                __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
            >,
        >,
    ) -> bool {
        copy_from_dictionary_entry_vector::<T>(dict_entry, prng, val, max_size, permanent_dict_candidate)
    }
}

/// Try to insert `dict_entry.value` to `val`:
/// If `dict_entry` has a position hint, copy to that offset; otherwise,
/// guess a position hint. Return the inserted-to position if mutation succeed,
/// otherwise std::nullopt. Return true iff successfully mutated.
#[cfg(feature = "unittests")]
pub unsafe fn insert_from_dictionary_entry<ContainerT: Copy, T: Copy>(
    dict_entry: *const DictionaryEntry<ContainerT>,
    prng: BitGenRef,
    val: *mut ContainerT,
    max_size: usize,
) -> bool
where
    ContainerT: Size
        + InsertWithPos<T, __wrap_iter<*const T>>
        + Begin<*mut ContainerT, __wrap_iter<*mut T>>
        + Begin<*const ContainerT, __wrap_iter<*const T>>,
{
    if <ContainerT as Size>::size(val).wrapping_add(<ContainerT as Size>::size(&raw const (*dict_entry).value))
        > max_size
    {
        return false;
    }
    let position_hint = get_or_guess_position_hint((*dict_entry).position_hint, <ContainerT as Size>::size(val), prng);
    insert_part::<ContainerT, T>(
        &raw const (*dict_entry).value,
        val,
        0,
        <ContainerT as Size>::size(&raw const (*dict_entry).value),
        position_hint,
        max_size,
    )
}

/// The same as above, but set `permanent_dict_candidate` iff successfully
/// mutated.
#[cfg(feature = "unittests")]
pub unsafe fn insert_from_dictionary_entry_vector<T: Copy>(
    dict_entry: *const DictionaryEntry<vector<T, allocator<T>>>,
    prng: BitGenRef,
    val: *mut vector<T, allocator<T>>,
    max_size: usize,
    permanent_dict_candidate: *mut optional_2<
        DictionaryEntry<vector<T, allocator<T>>>,
        __optional_move_base<
            DictionaryEntry<vector<T, allocator<T>>>,
            __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
        >,
    >,
) -> bool
where
    VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    __split_buffer<T>: rt::Destroy,
    SplitBufferConstructTransaction<T, allocator<T>, __split_buffer<T>>: rt::Destroy,
    DictionaryEntry<vector<T, allocator<T>>>: rt::Destroy,
{
    if vector::<T, allocator<T>>::size(val)
        .wrapping_add(vector::<T, allocator<T>>::size(&raw const (*dict_entry).value))
        > max_size
    {
        return false;
    }
    let position_hint =
        get_or_guess_position_hint((*dict_entry).position_hint, vector::<T, allocator<T>>::size(val), prng);
    let mutated = insert_part::<vector<T, allocator<T>>, T>(
        &raw const (*dict_entry).value,
        val,
        0,
        vector::<T, allocator<T>>::size(&raw const (*dict_entry).value),
        position_hint,
        max_size,
    );
    if mutated {
        optional_2::<
            DictionaryEntry<vector<T, allocator<T>>>,
            __optional_move_base<
                DictionaryEntry<vector<T, allocator<T>>>,
                __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
            >,
        >::assign_v_move(
            permanent_dict_candidate,
            &mut rt::scoped(DictionaryEntry::<vector<T, allocator<T>>> {
                position_hint: optional::<usize>::from_v_ref(position_hint),
                value: vector::<T, allocator<T>>::new_copy(val),
            })
            .0,
        );
    }
    mutated
}

#[cfg(feature = "unittests")]
rt::forward!(*const DictionaryEntry<string> as InsertFromDictionaryEntry<string>: insert_from_dictionary_entry(dict_entry: Self, prng: BitGenRef, val: *mut string, max_size: usize, permanent_dict_candidate: *mut optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>) -> bool = insert_from_dictionary_entry_dictionary_entry_string);

#[cfg(feature = "unittests")]
impl<T: Copy> InsertFromDictionaryEntry<vector<T, allocator<T>>> for *const DictionaryEntry<vector<T, allocator<T>>>
where
    VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    __split_buffer<T>: rt::Destroy,
    SplitBufferConstructTransaction<T, allocator<T>, __split_buffer<T>>: rt::Destroy,
    DictionaryEntry<vector<T, allocator<T>>>: rt::Destroy,
{
    #[inline(always)]
    unsafe fn insert_from_dictionary_entry(
        dict_entry: Self,
        prng: BitGenRef,
        val: *mut vector<T, allocator<T>>,
        max_size: usize,
        permanent_dict_candidate: *mut optional_2<
            DictionaryEntry<vector<T, allocator<T>>>,
            __optional_move_base<
                DictionaryEntry<vector<T, allocator<T>>>,
                __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
            >,
        >,
    ) -> bool {
        insert_from_dictionary_entry_vector::<T>(dict_entry, prng, val, max_size, permanent_dict_candidate)
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn apply_dictionary_mutation_and_save_permanent_candidate<ContainerT: Copy>(
    val: *mut ContainerT,
    entry: *const DictionaryEntry<ContainerT>,
    mut prng: BitGenRef,
    permanent_dict_candidate: *mut optional_2<
        DictionaryEntry<ContainerT>,
        __optional_move_base<DictionaryEntry<ContainerT>, __optional_destruct_base<DictionaryEntry<ContainerT>>>,
    >,
    mut max_size: usize,
) -> bool
where
    ApplyDictionaryMutationAndSavePermanentCandidateClosure<ContainerT>: Call_2,
    ApplyDictionaryMutationAndSavePermanentCandidateClosure_2<ContainerT>: Call,
{
    let mut mutated = false;
    // Temporary dictionary replace contents from position hint.
    // Temporary dictionary insert into position hint.
    run_one::<
        ApplyDictionaryMutationAndSavePermanentCandidateClosure<ContainerT>,
        ApplyDictionaryMutationAndSavePermanentCandidateClosure_2<ContainerT>,
    >(
        prng,
        ApplyDictionaryMutationAndSavePermanentCandidateClosure::<ContainerT> {
            mutated: &raw mut mutated,
            entry,
            prng: &raw mut prng,
            val,
            max_size: &raw mut max_size,
            permanent_dict_candidate,
        },
        ApplyDictionaryMutationAndSavePermanentCandidateClosure_2::<ContainerT> {
            mutated: &raw mut mutated,
            entry,
            prng: &raw mut prng,
            val,
            max_size: &raw mut max_size,
            permanent_dict_candidate,
        },
    );
    mutated
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApplyDictionaryMutationAndSavePermanentCandidateClosure<ContainerT> {
    pub mutated: *mut bool,
    pub entry: *const DictionaryEntry<ContainerT>,
    pub prng: *mut BitGenRef,
    pub val: *mut ContainerT,
    pub max_size: *mut usize,
    pub permanent_dict_candidate: *mut optional_2<
        DictionaryEntry<ContainerT>,
        __optional_move_base<DictionaryEntry<ContainerT>, __optional_destruct_base<DictionaryEntry<ContainerT>>>,
    >,
}

#[cfg(feature = "unittests")]
impl<ContainerT: Copy> ApplyDictionaryMutationAndSavePermanentCandidateClosure<ContainerT> {
    #[inline]
    pub unsafe fn call(this: *const Self)
    where
        *const DictionaryEntry<ContainerT>: CopyFromDictionaryEntry<ContainerT>,
    {
        *(*this).mutated =
            <*const DictionaryEntry<ContainerT> as CopyFromDictionaryEntry<ContainerT>>::copy_from_dictionary_entry(
                (*this).entry,
                *(*this).prng,
                (*this).val,
                *(*this).max_size,
                (*this).permanent_dict_candidate,
            );
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApplyDictionaryMutationAndSavePermanentCandidateClosure_2<ContainerT> {
    pub mutated: *mut bool,
    pub entry: *const DictionaryEntry<ContainerT>,
    pub prng: *mut BitGenRef,
    pub val: *mut ContainerT,
    pub max_size: *mut usize,
    pub permanent_dict_candidate: *mut optional_2<
        DictionaryEntry<ContainerT>,
        __optional_move_base<DictionaryEntry<ContainerT>, __optional_destruct_base<DictionaryEntry<ContainerT>>>,
    >,
}

#[cfg(feature = "unittests")]
impl<ContainerT: Copy> ApplyDictionaryMutationAndSavePermanentCandidateClosure_2<ContainerT> {
    #[inline]
    pub unsafe fn call(this: *const Self)
    where
        *const DictionaryEntry<ContainerT>: InsertFromDictionaryEntry<ContainerT>,
    {
        *(*this).mutated =
            <*const DictionaryEntry<ContainerT> as InsertFromDictionaryEntry<ContainerT>>::insert_from_dictionary_entry(
                (*this).entry,
                *(*this).prng,
                (*this).val,
                *(*this).max_size,
                (*this).permanent_dict_candidate,
            );
    }
}

#[cfg(feature = "unittests")]
pub trait CopyFromDictionaryEntry<ContainerT>: Sized {
    unsafe fn copy_from_dictionary_entry(
        dict_entry: Self,
        prng: BitGenRef,
        val: *mut ContainerT,
        max_size: usize,
        permanent_dict_candidate: *mut optional_2<
            DictionaryEntry<ContainerT>,
            __optional_move_base<DictionaryEntry<ContainerT>, __optional_destruct_base<DictionaryEntry<ContainerT>>>,
        >,
    ) -> bool;
}

#[cfg(feature = "unittests")]
rt::forward!(ApplyDictionaryMutationAndSavePermanentCandidateClosure<string> as Call_2: call(this: *const Self) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(ApplyDictionaryMutationAndSavePermanentCandidateClosure<vector<i32, allocator<i32>>> as Call_2: call(this: *const Self) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(ApplyDictionaryMutationAndSavePermanentCandidateClosure<vector<u16, allocator<u16>>> as Call_2: call(this: *const Self) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(ApplyDictionaryMutationAndSavePermanentCandidateClosure<vector<u8, allocator<u8>>> as Call_2: call(this: *const Self) = ApplyDictionaryMutationAndSavePermanentCandidateClosure::<vector<u8, allocator<u8>>>::call_u8);

#[cfg(feature = "unittests")]
pub trait InsertFromDictionaryEntry<ContainerT>: Sized {
    unsafe fn insert_from_dictionary_entry(
        dict_entry: Self,
        prng: BitGenRef,
        val: *mut ContainerT,
        max_size: usize,
        permanent_dict_candidate: *mut optional_2<
            DictionaryEntry<ContainerT>,
            __optional_move_base<DictionaryEntry<ContainerT>, __optional_destruct_base<DictionaryEntry<ContainerT>>>,
        >,
    ) -> bool;
}

#[cfg(feature = "unittests")]
rt::forward!(ApplyDictionaryMutationAndSavePermanentCandidateClosure_2<string> as Call: call(this: *const Self) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(ApplyDictionaryMutationAndSavePermanentCandidateClosure_2<vector<i32, allocator<i32>>> as Call: call(this: *const Self) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(ApplyDictionaryMutationAndSavePermanentCandidateClosure_2<vector<u16, allocator<u16>>> as Call: call(this: *const Self) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(ApplyDictionaryMutationAndSavePermanentCandidateClosure_2<vector<u8, allocator<u8>>> as Call: call(this: *const Self) = ApplyDictionaryMutationAndSavePermanentCandidateClosure_2::<vector<u8, allocator<u8>>>::call_u8);

/// Replace or insert the dictionary contents to position hints.
#[cfg(feature = "unittests")]
pub unsafe fn memory_dictionary_mutation<ContainerT: Copy, const N: usize, T: Copy>(
    val: *mut ContainerT,
    mut prng: BitGenRef,
    cmp_tables: *const TablesOfRecentCompares,
    temporary_dict: *mut ContainerDictionary<ContainerT>,
    manual_dict: *mut ContainerDictionary<ContainerT>,
    permanent_dict: *mut ContainerDictionary<ContainerT>,
    permanent_dict_candidate: *mut optional_2<
        DictionaryEntry<ContainerT>,
        __optional_move_base<DictionaryEntry<ContainerT>, __optional_destruct_base<DictionaryEntry<ContainerT>>>,
    >,
    mut max_size: usize,
) -> bool
where
    DictionaryEntry<ContainerT>: rt::Destroy,
    optional_2<
        DictionaryEntry<ContainerT>,
        __optional_move_base<DictionaryEntry<ContainerT>, __optional_destruct_base<DictionaryEntry<ContainerT>>>,
    >: rt::Destroy + Assign<DictionaryEntry<ContainerT>, *const DictionaryEntry<ContainerT>>,
    vector<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>: rt::Destroy,
    TableOfRecentlyComparedBuffers: GetMatchingContainerDictionaryEntries<ContainerT> + MakeContainer<ContainerT, T>,
    ContainerT: AssignMove<*mut ContainerT, (), (), ()>
        + Size
        + Destroy<(), (), (), 0, 0, 0>
        + NewWithZone<*mut ContainerT, (), false, (), (), false>,
    ApplyDictionaryMutationAndSavePermanentCandidateClosure<ContainerT>: Call_2,
    ApplyDictionaryMutationAndSavePermanentCandidateClosure_2<ContainerT>: Call,
    *const ContainerT: CopyPart<ContainerT>,
    MemoryDictionaryMutationClosure<ContainerT>: Call,
{
    let mut mutated = false;
    let can_use_manual_dictionary = !ContainerDictionary::<ContainerT>::is_empty(manual_dict);
    let can_use_temporary_dictionary = !ContainerDictionary::<ContainerT>::is_empty(temporary_dict);
    let can_use_permanent_dictionary = !ContainerDictionary::<ContainerT>::is_empty(permanent_dict);
    let dictionary_action_count = can_use_manual_dictionary as i32
        + can_use_temporary_dictionary as i32
        + can_use_permanent_dictionary as i32
        + if cmp_tables.is_null() { 0 } else { 1 };
    let mut dictionary_action =
        uniform_bit_gen_ref::<i32, uniform_int_distribution<i32, u32>>(&raw mut prng, 0, dictionary_action_count);
    if can_use_temporary_dictionary && {
        let v = dictionary_action;
        dictionary_action = v.wrapping_sub(1);
        v
    } == 0
    {
        mutated = apply_dictionary_mutation_and_save_permanent_candidate::<ContainerT>(
            val,
            ContainerDictionary::<ContainerT>::get_random_saved_entry(temporary_dict, prng),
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
        mutated = apply_dictionary_mutation_and_save_permanent_candidate::<ContainerT>(
            val,
            ContainerDictionary::<ContainerT>::get_random_saved_entry(manual_dict, prng),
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
        run_one::<MemoryDictionaryMutationClosure_2<ContainerT>, MemoryDictionaryMutationClosure<ContainerT>>(
            prng,
            MemoryDictionaryMutationClosure_2::<ContainerT> {
                mutated: &raw mut mutated,
                permanent_dict,
                prng: &raw mut prng,
                val,
                max_size: &raw mut max_size,
            },
            MemoryDictionaryMutationClosure::<ContainerT> {
                mutated: &raw mut mutated,
                permanent_dict,
                prng: &raw mut prng,
                val,
                max_size: &raw mut max_size,
            },
        );
    }
    // Pick entries from tables_of_recent_compares(TORC) directly.
    let is = dictionary_action == 0;
    dictionary_action = dictionary_action.wrapping_sub(1);
    if is {
        let mut dictionary_entry = rt::room::<
            optional_2<
                DictionaryEntry<ContainerT>,
                __optional_move_base<
                    DictionaryEntry<ContainerT>,
                    __optional_destruct_base<DictionaryEntry<ContainerT>>,
                >,
            >,
        >();
        ContainerDictionary::<ContainerT>::get_random_torc_entry::<N, T>(
            &raw mut dictionary_entry,
            val,
            prng,
            cmp_tables,
        );
        let _dictionary_entry = rt::guard(&raw mut dictionary_entry);
        if __optional_storage_base::<DictionaryEntry<ContainerT>, __optional_destruct_base<DictionaryEntry<ContainerT>>>::has_value(&raw const dictionary_entry.base.base.base.base.base) {
            mutated = apply_dictionary_mutation_and_save_permanent_candidate::<ContainerT>(val, optional_2::<DictionaryEntry<ContainerT>, __optional_move_base<DictionaryEntry<ContainerT>, __optional_destruct_base<DictionaryEntry<ContainerT>>>>::deref_mut(&raw mut dictionary_entry), prng, permanent_dict_candidate, max_size);
        }
    }
    mutated
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryDictionaryMutationClosure_2<ContainerT> {
    pub mutated: *mut bool,
    pub permanent_dict: *mut ContainerDictionary<ContainerT>,
    pub prng: *mut BitGenRef,
    pub val: *mut ContainerT,
    pub max_size: *mut usize,
}

#[cfg(feature = "unittests")]
impl<ContainerT: Copy> MemoryDictionaryMutationClosure_2<ContainerT> {
    #[inline]
    pub unsafe fn call(this: *const Self)
    where
        ContainerT: Size,
        *const ContainerT: CopyPart<ContainerT>,
    {
        *(*this).mutated = copy_from_dictionary_entry::<ContainerT>(
            ContainerDictionary::<ContainerT>::get_random_saved_entry((*this).permanent_dict, *(*this).prng),
            *(*this).prng,
            (*this).val,
            *(*this).max_size,
        );
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryDictionaryMutationClosure<ContainerT> {
    pub mutated: *mut bool,
    pub permanent_dict: *mut ContainerDictionary<ContainerT>,
    pub prng: *mut BitGenRef,
    pub val: *mut ContainerT,
    pub max_size: *mut usize,
}

#[cfg(feature = "unittests")]
impl<ContainerT: Copy> MemoryDictionaryMutationClosure<ContainerT> {
    #[inline]
    pub unsafe fn call<T: Copy>(this: *const Self)
    where
        ContainerT: Size
            + InsertWithPos<T, __wrap_iter<*const T>>
            + Begin<*mut ContainerT, __wrap_iter<*mut T>>
            + Begin<*const ContainerT, __wrap_iter<*const T>>,
    {
        *(*this).mutated = insert_from_dictionary_entry::<ContainerT, T>(
            ContainerDictionary::<ContainerT>::get_random_saved_entry((*this).permanent_dict, *(*this).prng),
            *(*this).prng,
            (*this).val,
            *(*this).max_size,
        );
    }
}

#[cfg(feature = "unittests")]
impl<ContainerT: Copy> Call_2 for MemoryDictionaryMutationClosure_2<ContainerT>
where
    ContainerT: Size,
    *const ContainerT: CopyPart<ContainerT>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self) { MemoryDictionaryMutationClosure_2::<ContainerT>::call(this) }
}

#[cfg(feature = "unittests")]
rt::forward!(MemoryDictionaryMutationClosure<string> as Call: call(this: *const Self) = Self::call::<i8>);
#[cfg(feature = "unittests")]
rt::forward!(MemoryDictionaryMutationClosure<vector<i32, allocator<i32>>> as Call: call(this: *const Self) = Self::call::<i32>);
#[cfg(feature = "unittests")]
rt::forward!(MemoryDictionaryMutationClosure<vector<u16, allocator<u16>>> as Call: call(this: *const Self) = Self::call::<u16>);
#[cfg(feature = "unittests")]
rt::forward!(MemoryDictionaryMutationClosure<vector<u8, allocator<u8>>> as Call: call(this: *const Self) = MemoryDictionaryMutationClosure::<vector<u8, allocator<u8>>>::call_u8);

/// Randomly erases a contiguous chunk of at least 1 and at most half the
/// elements in `val`. The chunk's size is sampled from a distribution that makes
/// smaller chunks more likely. The final size of `val` will be at least
/// `min_size`.
#[cfg(feature = "unittests")]
pub unsafe fn erase_random_chunk<ContainerT: Copy, T: Copy>(val: *mut ContainerT, mut prng: BitGenRef, min_size: usize)
where
    ContainerT: Size + Begin<*mut ContainerT, __wrap_iter<*mut T>> + Erase<T>,
{
    if <ContainerT as Size>::size(val) <= min_size {
        return;
    }
    let min_final_size = min_size.max(<ContainerT as Size>::size(val) / 2);
    let chunk_size: usize = if min_final_size.wrapping_add(1) == <ContainerT as Size>::size(val) {
        1
    } else {
        1usize.wrapping_add(zipf::<usize>(
            &raw mut prng,
            <ContainerT as Size>::size(val).wrapping_sub(min_final_size).wrapping_sub(1),
            2.0,
            1.0,
        ))
    };
    let chunk_offset = choose_offset(<ContainerT as Size>::size(val).wrapping_sub(chunk_size).wrapping_add(1), prng);
    let it_start = next::<__wrap_iter<*mut T>>(
        <ContainerT as Begin<*mut ContainerT, __wrap_iter<*mut T>>>::begin(val),
        chunk_offset as isize,
    );
    let it_end = next::<__wrap_iter<*mut T>>(it_start, chunk_size as isize);
    <ContainerT as Erase<T>>::erase(
        val,
        __wrap_iter::<*const T>::from_ptr(it_start),
        __wrap_iter::<*const T>::from_ptr(it_end),
    );
}

pub trait Erase<_Tp>: Sized {
    unsafe fn erase(
        this: *mut Self,
        __first: __wrap_iter<*const _Tp>,
        __last: __wrap_iter<*const _Tp>,
    ) -> __wrap_iter<*mut _Tp>;
}

/// Inserts a chunk consisting of `new_element_val` at a random position in
/// `val`. The chunk's size is sampled from a distribution so that the
/// final size of `val` is between `val.size() + 1` and `max_size`, with smaller
/// chunks being more likely.
#[cfg(feature = "unittests")]
pub unsafe fn insert_random_chunk<T: Copy>(
    val: *mut vector<T, allocator<T>>,
    mut prng: BitGenRef,
    max_size: usize,
    new_element_val: T,
) where
    vector<T, allocator<T>>: Insert<T>,
{
    if vector::<T, allocator<T>>::size(val) >= max_size {
        return;
    }
    let mut chunk_size: usize = if vector::<T, allocator<T>>::size(val).wrapping_add(1) == max_size {
        1
    } else {
        1usize.wrapping_add(zipf::<usize>(
            &raw mut prng,
            max_size.wrapping_sub(vector::<T, allocator<T>>::size(val)).wrapping_sub(1),
            2.0,
            1.0,
        ))
    };
    let chunk_offset = choose_offset(vector::<T, allocator<T>>::size(val).wrapping_add(1), prng);
    while {
        let v = chunk_size;
        chunk_size = v.wrapping_sub(1);
        v
    } != 0
    {
        <vector<T, allocator<T>> as Insert<T>>::insert(
            val,
            __wrap_iter::<*const T>::from_ptr(next::<__wrap_iter<*mut T>>(
                vector::<T, allocator<T>>::begin_mut(val),
                chunk_offset as isize,
            )),
            &raw const new_element_val,
        );
    }
}

pub trait Insert<_Tp>: Sized {
    unsafe fn insert(this: *mut Self, __position: __wrap_iter<*const _Tp>, __x: *const _Tp) -> __wrap_iter<*mut _Tp>;
}
