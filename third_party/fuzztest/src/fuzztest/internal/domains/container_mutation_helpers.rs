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

use crate::experimental::fuzztests::modules_fuzztest::AssignMove;
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::include::v8_local_handle::Size;
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::absl::random::distributions::{uniform_bit_gen_ref, zipf};
use crate::lib::absl::random::uniform_int_distribution::uniform_int_distribution;
use crate::lib::algorithm::{EqualImpl, __equal_to, copy, copy_ptr___wrap_iter, equal_with_last2};
use crate::lib::functional::__identity;
use crate::lib::iterator::{__wrap_iter, next};
use crate::lib::memory::{Construct_3, allocator, allocator_traits};
use crate::lib::optional::{
    Assign, AssignFrom, OptionalMoveAssignBaseFalse, __optional_destruct_base, __optional_move_base,
    __optional_storage_base, optional, optional_2,
};
use crate::lib::split_buffer::{SplitBufferConstructTransaction, __split_buffer};
use crate::lib::string::basic_string;
use crate::lib::vector::{
    Erase, Insert_3, Insert_5, VectorConstructTransaction, VectorI32Allocator, VectorU16Allocator, VectorWasmType,
    vector,
};
use crate::src::base::small_vector::Begin;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::value_mutation_helpers::{RunOne, RunOne_2};
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    ContainerDictionary, DictionaryEntry, GetMatchingContainerDictionaryEntries, GetRandomSide_2,
    TableOfRecentlyComparedBuffers, TablesOfRecentCompares, choose_offset,
};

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

/// Trying to copy a segment from `from` to `to`, with given offsets.
/// Invalid offset that cause boundary check failures will make this function
/// return false. `is_self` tells the function whether `from` and `to` points
/// to the same object. Returns `true` iff copying results in `to` being mutated.
pub unsafe fn copy_part_string(
    from: *const basic_string<i8>,
    to: *mut basic_string<i8>,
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
    if from_segment_start_offset >= <basic_string<i8>>::size(from)
        || to_segment_start_offset > <basic_string<i8>>::size(to)
        || from_segment_end_offset > <basic_string<i8>>::size(from)
        || to_segment_end_offset > max_size
    {
        return mutated;
    }
    if to_segment_end_offset > <basic_string<i8>>::size(to) {
        mutated = true;
        <basic_string<i8>>::resize(to, to_segment_end_offset);
    } else if !equal_with_last2::<__wrap_iter<*mut i8>, __wrap_iter<*const i8>>(
        next::<__wrap_iter<*mut i8>>(<basic_string<i8>>::begin(to), to_segment_start_offset as isize),
        next::<__wrap_iter<*mut i8>>(<basic_string<i8>>::begin(to), to_segment_end_offset as isize),
        next::<__wrap_iter<*const i8>>(<basic_string<i8>>::begin_const(from), from_segment_start_offset as isize),
        next::<__wrap_iter<*const i8>>(<basic_string<i8>>::begin_const(from), from_segment_end_offset as isize),
    ) {
        mutated = true;
    }
    if !mutated {
        return mutated;
    }
    copy::<__wrap_iter<*const i8>, __wrap_iter<*mut i8>, ()>(
        next::<__wrap_iter<*const i8>>(<basic_string<i8>>::begin_const(from), from_segment_start_offset as isize),
        next::<__wrap_iter<*const i8>>(<basic_string<i8>>::begin_const(from), from_segment_end_offset as isize),
        next::<__wrap_iter<*mut i8>>(<basic_string<i8>>::begin(to), to_segment_start_offset as isize),
    );
    mutated
}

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
    allocator_traits<allocator<T>>: Construct_3<allocator<T>, T>,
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
        next::<__wrap_iter<*mut T>>(vector::<T, allocator<T>>::begin(to), to_segment_start_offset as isize),
        next::<__wrap_iter<*mut T>>(vector::<T, allocator<T>>::begin(to), to_segment_end_offset as isize),
        next::<__wrap_iter<*const T>>(vector::<T, allocator<T>>::begin_const(from), from_segment_start_offset as isize),
        next::<__wrap_iter<*const T>>(vector::<T, allocator<T>>::begin_const(from), from_segment_end_offset as isize),
    ) {
        mutated = true;
    }
    if !mutated {
        return mutated;
    }
    copy_ptr___wrap_iter::<T>(
        next::<__wrap_iter<*const T>>(vector::<T, allocator<T>>::begin_const(from), from_segment_start_offset as isize),
        next::<__wrap_iter<*const T>>(vector::<T, allocator<T>>::begin_const(from), from_segment_end_offset as isize),
        next::<__wrap_iter<*mut T>>(vector::<T, allocator<T>>::begin(to), to_segment_start_offset as isize),
    );
    mutated
}

pub unsafe fn copy_part_u8(
    from: *const VectorWasmType,
    to: *mut VectorWasmType,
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
    if from_segment_start_offset >= VectorWasmType::size(from)
        || to_segment_start_offset > VectorWasmType::size(to)
        || from_segment_end_offset > VectorWasmType::size(from)
        || to_segment_end_offset > max_size
    {
        return mutated;
    }
    if to_segment_end_offset > VectorWasmType::size(to) {
        mutated = true;
        VectorWasmType::resize_usize_4(to, to_segment_end_offset);
    } else if !equal_with_last2::<__wrap_iter<*mut u8>, __wrap_iter<*const u8>>(
        next::<__wrap_iter<*mut u8>>(VectorWasmType::begin(to), to_segment_start_offset as isize),
        next::<__wrap_iter<*mut u8>>(VectorWasmType::begin(to), to_segment_end_offset as isize),
        next::<__wrap_iter<*const u8>>(VectorWasmType::begin_const(from), from_segment_start_offset as isize),
        next::<__wrap_iter<*const u8>>(VectorWasmType::begin_const(from), from_segment_end_offset as isize),
    ) {
        mutated = true;
    }
    if !mutated {
        return mutated;
    }
    copy::<__wrap_iter<*const u8>, __wrap_iter<*mut u8>, ()>(
        next::<__wrap_iter<*const u8>>(VectorWasmType::begin_const(from), from_segment_start_offset as isize),
        next::<__wrap_iter<*const u8>>(VectorWasmType::begin_const(from), from_segment_end_offset as isize),
        next::<__wrap_iter<*mut u8>>(VectorWasmType::begin(to), to_segment_start_offset as isize),
    );
    mutated
}

impl CopyPart<basic_string<i8>> for *const basic_string<i8> {
    #[inline(always)]
    unsafe fn copy_part(
        from: Self,
        to: *mut basic_string<i8>,
        from_segment_start_offset: usize,
        from_segment_size: usize,
        to_segment_start_offset: usize,
        max_size: usize,
    ) -> bool {
        copy_part_string(from, to, from_segment_start_offset, from_segment_size, to_segment_start_offset, max_size)
    }
}

impl CopyPart<VectorI32Allocator> for *const VectorI32Allocator {
    #[inline(always)]
    unsafe fn copy_part(
        from: Self,
        to: *mut VectorI32Allocator,
        from_segment_start_offset: usize,
        from_segment_size: usize,
        to_segment_start_offset: usize,
        max_size: usize,
    ) -> bool {
        copy_part::<i32>(from, to, from_segment_start_offset, from_segment_size, to_segment_start_offset, max_size)
    }
}

impl CopyPart<VectorU16Allocator> for *const VectorU16Allocator {
    #[inline(always)]
    unsafe fn copy_part(
        from: Self,
        to: *mut VectorU16Allocator,
        from_segment_start_offset: usize,
        from_segment_size: usize,
        to_segment_start_offset: usize,
        max_size: usize,
    ) -> bool {
        copy_part::<u16>(from, to, from_segment_start_offset, from_segment_size, to_segment_start_offset, max_size)
    }
}

impl CopyPart<VectorWasmType> for *const VectorWasmType {
    #[inline(always)]
    unsafe fn copy_part(
        from: Self,
        to: *mut VectorWasmType,
        from_segment_start_offset: usize,
        from_segment_size: usize,
        to_segment_start_offset: usize,
        max_size: usize,
    ) -> bool {
        copy_part_u8(from, to, from_segment_start_offset, from_segment_size, to_segment_start_offset, max_size)
    }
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
        + Insert_5<T, __wrap_iter<*const T>>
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
    <ContainerT as Insert_5<T, __wrap_iter<*const T>>>::insert(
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

pub trait InsertPart<ContainerT>: Sized {
    unsafe fn insert_part(
        from: Self,
        to: *mut ContainerT,
        from_segment_start_offset: usize,
        from_segment_size: usize,
        to_segment_start_offset: usize,
        max_size: usize,
    ) -> bool;
}

pub unsafe fn insert_part_u8(
    from: *const VectorWasmType,
    to: *mut VectorWasmType,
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
    if from_segment_start_offset >= VectorWasmType::size(from)
        || to_segment_start_offset > VectorWasmType::size(to)
        || from_segment_end_offset > VectorWasmType::size(from)
        || from_segment_size > max_size.wrapping_sub(VectorWasmType::size(to))
    {
        return mutated;
    }
    mutated = true;
    VectorWasmType::insert_with_last_str___wrap_iter_2(
        to,
        __wrap_iter::<*const u8>::from_ptr(next::<__wrap_iter<*mut u8>>(
            VectorWasmType::begin(to),
            to_segment_start_offset as isize,
        )),
        next::<__wrap_iter<*const u8>>(VectorWasmType::begin_const(from), from_segment_start_offset as isize),
        next::<__wrap_iter<*const u8>>(VectorWasmType::begin_const(from), from_segment_end_offset as isize),
    );
    mutated
}

impl InsertPart<basic_string<i8>> for *const basic_string<i8> {
    #[inline(always)]
    unsafe fn insert_part(
        from: Self,
        to: *mut basic_string<i8>,
        from_segment_start_offset: usize,
        from_segment_size: usize,
        to_segment_start_offset: usize,
        max_size: usize,
    ) -> bool {
        insert_part::<basic_string<i8>, i8>(
            from,
            to,
            from_segment_start_offset,
            from_segment_size,
            to_segment_start_offset,
            max_size,
        )
    }
}

impl InsertPart<VectorI32Allocator> for *const VectorI32Allocator {
    #[inline(always)]
    unsafe fn insert_part(
        from: Self,
        to: *mut VectorI32Allocator,
        from_segment_start_offset: usize,
        from_segment_size: usize,
        to_segment_start_offset: usize,
        max_size: usize,
    ) -> bool {
        insert_part::<VectorI32Allocator, i32>(
            from,
            to,
            from_segment_start_offset,
            from_segment_size,
            to_segment_start_offset,
            max_size,
        )
    }
}

impl InsertPart<VectorU16Allocator> for *const VectorU16Allocator {
    #[inline(always)]
    unsafe fn insert_part(
        from: Self,
        to: *mut VectorU16Allocator,
        from_segment_start_offset: usize,
        from_segment_size: usize,
        to_segment_start_offset: usize,
        max_size: usize,
    ) -> bool {
        insert_part::<VectorU16Allocator, u16>(
            from,
            to,
            from_segment_start_offset,
            from_segment_size,
            to_segment_start_offset,
            max_size,
        )
    }
}

impl InsertPart<VectorWasmType> for *const VectorWasmType {
    #[inline(always)]
    unsafe fn insert_part(
        from: Self,
        to: *mut VectorWasmType,
        from_segment_start_offset: usize,
        from_segment_size: usize,
        to_segment_start_offset: usize,
        max_size: usize,
    ) -> bool {
        insert_part_u8(from, to, from_segment_start_offset, from_segment_size, to_segment_start_offset, max_size)
    }
}

#[inline]
pub unsafe fn get_or_guess_position_hint(mut position_hint: optional<usize>, max: usize, prng: BitGenRef) -> usize {
    if position_hint.base.base.base.base.base.has_value() {
        *optional::<usize>::deref_mut(&raw mut position_hint)
    } else {
        choose_offset(max.wrapping_add(1), prng)
    }
}

/// Try to copy `dict_entry.value` to `val`:
/// If `dict_entry` has a position hint, copy to that offset; otherwise,
/// guess a position hint. Return the copied-to position if mutation succeed,
/// otherwise std::nullopt. Return true iff `val` is successfully mutated.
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
pub unsafe fn copy_from_dictionary_entry_with_permanent_dict_candidate<ContainerT: Copy>(
    dict_entry: *const DictionaryEntry<ContainerT>,
    prng: BitGenRef,
    val: *mut ContainerT,
    max_size: usize,
    permanent_dict_candidate: *mut optional_2<
        DictionaryEntry<ContainerT>,
        __optional_move_base<DictionaryEntry<ContainerT>, __optional_destruct_base<DictionaryEntry<ContainerT>>>,
    >,
) -> bool
where
    DictionaryEntry<ContainerT>: rt::Destroy,
    ContainerT: Size + ConstructCopy<*const ContainerT, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    *const ContainerT: CopyPart<ContainerT>,
    optional_2<
        DictionaryEntry<ContainerT>,
        __optional_move_base<DictionaryEntry<ContainerT>, __optional_destruct_base<DictionaryEntry<ContainerT>>>,
    >: Assign<*mut DictionaryEntry<ContainerT>, DictionaryEntry<ContainerT>>,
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
    let mutated = <*const ContainerT as CopyPart<ContainerT>>::copy_part(
        &raw const (*dict_entry).value,
        val,
        0,
        <ContainerT as Size>::size(&raw const (*dict_entry).value),
        position_hint,
        max_size,
    );
    if mutated {
        {
            rt::temp!(t, DictionaryEntry<ContainerT>);
            let v = t.p();
            (*v).position_hint = optional::<usize>::from_v_ref(position_hint);
            <ContainerT as ConstructCopy<*const ContainerT, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(&raw mut (*v).value, val);
            <optional_2<
                DictionaryEntry<ContainerT>,
                __optional_move_base<
                    DictionaryEntry<ContainerT>,
                    __optional_destruct_base<DictionaryEntry<ContainerT>>,
                >,
            > as Assign<*mut DictionaryEntry<ContainerT>, DictionaryEntry<ContainerT>>>::assign(
                permanent_dict_candidate,
                t.live(),
            );
        }
    }
    mutated
}

/// Try to insert `dict_entry.value` to `val`:
/// If `dict_entry` has a position hint, copy to that offset; otherwise,
/// guess a position hint. Return the inserted-to position if mutation succeed,
/// otherwise std::nullopt. Return true iff successfully mutated.
pub unsafe fn insert_from_dictionary_entry<ContainerT: Copy>(
    dict_entry: *const DictionaryEntry<ContainerT>,
    prng: BitGenRef,
    val: *mut ContainerT,
    max_size: usize,
) -> bool
where
    ContainerT: Size,
    *const ContainerT: InsertPart<ContainerT>,
{
    if <ContainerT as Size>::size(val).wrapping_add(<ContainerT as Size>::size(&raw const (*dict_entry).value))
        > max_size
    {
        return false;
    }
    let position_hint = get_or_guess_position_hint((*dict_entry).position_hint, <ContainerT as Size>::size(val), prng);
    <*const ContainerT as InsertPart<ContainerT>>::insert_part(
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
pub unsafe fn insert_from_dictionary_entry_with_permanent_dict_candidate<ContainerT: Copy>(
    dict_entry: *const DictionaryEntry<ContainerT>,
    prng: BitGenRef,
    val: *mut ContainerT,
    max_size: usize,
    permanent_dict_candidate: *mut optional_2<
        DictionaryEntry<ContainerT>,
        __optional_move_base<DictionaryEntry<ContainerT>, __optional_destruct_base<DictionaryEntry<ContainerT>>>,
    >,
) -> bool
where
    DictionaryEntry<ContainerT>: rt::Destroy,
    ContainerT: Size + ConstructCopy<*const ContainerT, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    *const ContainerT: InsertPart<ContainerT>,
    optional_2<
        DictionaryEntry<ContainerT>,
        __optional_move_base<DictionaryEntry<ContainerT>, __optional_destruct_base<DictionaryEntry<ContainerT>>>,
    >: Assign<*mut DictionaryEntry<ContainerT>, DictionaryEntry<ContainerT>>,
{
    if <ContainerT as Size>::size(val).wrapping_add(<ContainerT as Size>::size(&raw const (*dict_entry).value))
        > max_size
    {
        return false;
    }
    let position_hint = get_or_guess_position_hint((*dict_entry).position_hint, <ContainerT as Size>::size(val), prng);
    let mutated = <*const ContainerT as InsertPart<ContainerT>>::insert_part(
        &raw const (*dict_entry).value,
        val,
        0,
        <ContainerT as Size>::size(&raw const (*dict_entry).value),
        position_hint,
        max_size,
    );
    if mutated {
        {
            rt::temp!(t, DictionaryEntry<ContainerT>);
            let v = t.p();
            (*v).position_hint = optional::<usize>::from_v_ref(position_hint);
            <ContainerT as ConstructCopy<*const ContainerT, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(&raw mut (*v).value, val);
            <optional_2<
                DictionaryEntry<ContainerT>,
                __optional_move_base<
                    DictionaryEntry<ContainerT>,
                    __optional_destruct_base<DictionaryEntry<ContainerT>>,
                >,
            > as Assign<*mut DictionaryEntry<ContainerT>, DictionaryEntry<ContainerT>>>::assign(
                permanent_dict_candidate,
                t.live(),
            );
        }
    }
    mutated
}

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

impl<ContainerT: Copy> ApplyDictionaryMutationAndSavePermanentCandidateClosure<ContainerT> {
    #[inline]
    pub unsafe fn call(this: *const Self)
    where
        DictionaryEntry<ContainerT>: rt::Destroy,
        ContainerT: Size + ConstructCopy<*const ContainerT, 0, (), (), (), (), (), (), (), (), (), (), 0>,
        *const ContainerT: CopyPart<ContainerT>,
        optional_2<
            DictionaryEntry<ContainerT>,
            __optional_move_base<DictionaryEntry<ContainerT>, __optional_destruct_base<DictionaryEntry<ContainerT>>>,
        >: Assign<*mut DictionaryEntry<ContainerT>, DictionaryEntry<ContainerT>>,
    {
        *(*this).mutated = copy_from_dictionary_entry_with_permanent_dict_candidate::<ContainerT>(
            (*this).entry,
            *(*this).prng,
            (*this).val,
            *(*this).max_size,
            (*this).permanent_dict_candidate,
        );
    }
}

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

impl<ContainerT: Copy> ApplyDictionaryMutationAndSavePermanentCandidateClosure_2<ContainerT> {
    #[inline]
    pub unsafe fn call(this: *const Self)
    where
        DictionaryEntry<ContainerT>: rt::Destroy,
        ContainerT: Size + ConstructCopy<*const ContainerT, 0, (), (), (), (), (), (), (), (), (), (), 0>,
        *const ContainerT: InsertPart<ContainerT>,
        optional_2<
            DictionaryEntry<ContainerT>,
            __optional_move_base<DictionaryEntry<ContainerT>, __optional_destruct_base<DictionaryEntry<ContainerT>>>,
        >: Assign<*mut DictionaryEntry<ContainerT>, DictionaryEntry<ContainerT>>,
    {
        *(*this).mutated = insert_from_dictionary_entry_with_permanent_dict_candidate::<ContainerT>(
            (*this).entry,
            *(*this).prng,
            (*this).val,
            *(*this).max_size,
            (*this).permanent_dict_candidate,
        );
    }
}

pub trait Call: Sized {
    unsafe fn call(this: *const Self);
}

impl<ContainerT: Copy> Call for ApplyDictionaryMutationAndSavePermanentCandidateClosure<ContainerT>
where
    DictionaryEntry<ContainerT>: rt::Destroy,
    ContainerT: Size + ConstructCopy<*const ContainerT, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    *const ContainerT: CopyPart<ContainerT>,
    optional_2<
        DictionaryEntry<ContainerT>,
        __optional_move_base<DictionaryEntry<ContainerT>, __optional_destruct_base<DictionaryEntry<ContainerT>>>,
    >: Assign<*mut DictionaryEntry<ContainerT>, DictionaryEntry<ContainerT>>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        ApplyDictionaryMutationAndSavePermanentCandidateClosure::<ContainerT>::call(this)
    }
}

pub trait Call_2: Sized {
    unsafe fn call(this: *const Self);
}

impl<ContainerT: Copy> Call_2 for ApplyDictionaryMutationAndSavePermanentCandidateClosure_2<ContainerT>
where
    DictionaryEntry<ContainerT>: rt::Destroy,
    ContainerT: Size + ConstructCopy<*const ContainerT, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    *const ContainerT: InsertPart<ContainerT>,
    optional_2<
        DictionaryEntry<ContainerT>,
        __optional_move_base<DictionaryEntry<ContainerT>, __optional_destruct_base<DictionaryEntry<ContainerT>>>,
    >: Assign<*mut DictionaryEntry<ContainerT>, DictionaryEntry<ContainerT>>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        ApplyDictionaryMutationAndSavePermanentCandidateClosure_2::<ContainerT>::call(this)
    }
}

/// Replace or insert the dictionary contents to position hints.
pub unsafe fn memory_dictionary_mutation<ContainerT: Copy, const N: usize>(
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
    optional_2<
        DictionaryEntry<ContainerT>,
        __optional_move_base<DictionaryEntry<ContainerT>, __optional_destruct_base<DictionaryEntry<ContainerT>>>,
    >: rt::Destroy,
    vector<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>: rt::Destroy,
    BitGenRef: RunOne<
            ContainerT,
            ApplyDictionaryMutationAndSavePermanentCandidateClosure<ContainerT>,
            ApplyDictionaryMutationAndSavePermanentCandidateClosure_2<ContainerT>,
        > + RunOne_2<ContainerT, MemoryDictionaryMutationClosure<ContainerT>, MemoryDictionaryMutationClosure_2<ContainerT>>,
    TableOfRecentlyComparedBuffers: GetMatchingContainerDictionaryEntries<ContainerT> + GetRandomSide_2<ContainerT, N>,
    DictionaryEntry<ContainerT>: AssignMove<*const DictionaryEntry<ContainerT>, (), ()>,
    ContainerT: ConstructCopy<*const ContainerT, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    __optional_storage_base<DictionaryEntry<ContainerT>, __optional_destruct_base<DictionaryEntry<ContainerT>>>:
        AssignFrom<
                DictionaryEntry<ContainerT>,
                OptionalMoveAssignBaseFalse<
                    DictionaryEntry<ContainerT>,
                    __optional_move_base<
                        DictionaryEntry<ContainerT>,
                        __optional_destruct_base<DictionaryEntry<ContainerT>>,
                    >,
                >,
            >,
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
        <BitGenRef as RunOne_2<
            ContainerT,
            MemoryDictionaryMutationClosure<ContainerT>,
            MemoryDictionaryMutationClosure_2<ContainerT>,
        >>::run_one(
            prng,
            MemoryDictionaryMutationClosure::<ContainerT> {
                mutated: &raw mut mutated,
                permanent_dict,
                prng: &raw mut prng,
                val,
                max_size: &raw mut max_size,
            },
            MemoryDictionaryMutationClosure_2::<ContainerT> {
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
        ContainerDictionary::<ContainerT>::get_random_torc_entry::<N>(&raw mut dictionary_entry, val, prng, cmp_tables);
        let _dictionary_entry = rt::guard(&raw mut dictionary_entry);
        if __optional_storage_base::<DictionaryEntry<ContainerT>, __optional_destruct_base<DictionaryEntry<ContainerT>>>::has_value_2(&raw const dictionary_entry.base.base.base.base.base) {
            mutated = apply_dictionary_mutation_and_save_permanent_candidate::<ContainerT>(val, optional_2::<DictionaryEntry<ContainerT>, __optional_move_base<DictionaryEntry<ContainerT>, __optional_destruct_base<DictionaryEntry<ContainerT>>>>::deref_mut(&raw mut dictionary_entry), prng, permanent_dict_candidate, max_size);
        }
    }
    mutated
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryDictionaryMutationClosure<ContainerT> {
    pub mutated: *mut bool,
    pub permanent_dict: *mut ContainerDictionary<ContainerT>,
    pub prng: *mut BitGenRef,
    pub val: *mut ContainerT,
    pub max_size: *mut usize,
}

impl<ContainerT: Copy> MemoryDictionaryMutationClosure<ContainerT> {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryDictionaryMutationClosure_2<ContainerT> {
    pub mutated: *mut bool,
    pub permanent_dict: *mut ContainerDictionary<ContainerT>,
    pub prng: *mut BitGenRef,
    pub val: *mut ContainerT,
    pub max_size: *mut usize,
}

impl<ContainerT: Copy> MemoryDictionaryMutationClosure_2<ContainerT> {
    #[inline]
    pub unsafe fn call(this: *const Self)
    where
        ContainerT: Size,
        *const ContainerT: InsertPart<ContainerT>,
    {
        *(*this).mutated = insert_from_dictionary_entry::<ContainerT>(
            ContainerDictionary::<ContainerT>::get_random_saved_entry((*this).permanent_dict, *(*this).prng),
            *(*this).prng,
            (*this).val,
            *(*this).max_size,
        );
    }
}

impl<ContainerT: Copy> Call for MemoryDictionaryMutationClosure<ContainerT>
where
    ContainerT: Size,
    *const ContainerT: CopyPart<ContainerT>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self) { MemoryDictionaryMutationClosure::<ContainerT>::call(this) }
}

impl<ContainerT: Copy> Call_2 for MemoryDictionaryMutationClosure_2<ContainerT>
where
    ContainerT: Size,
    *const ContainerT: InsertPart<ContainerT>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self) { MemoryDictionaryMutationClosure_2::<ContainerT>::call(this) }
}

/// Randomly erases a contiguous chunk of at least 1 and at most half the
/// elements in `val`. The chunk's size is sampled from a distribution that makes
/// smaller chunks more likely. The final size of `val` will be at least
/// `min_size`.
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

pub trait EraseRandomChunk: Sized {
    unsafe fn erase_random_chunk(val: Self, prng: BitGenRef, min_size: usize);
}

pub unsafe fn erase_random_chunk_u8(val: *mut VectorWasmType, mut prng: BitGenRef, min_size: usize) {
    if VectorWasmType::size(val) <= min_size {
        return;
    }
    let min_final_size = min_size.max(VectorWasmType::size(val) / 2);
    let chunk_size: usize = if min_final_size.wrapping_add(1) == VectorWasmType::size(val) {
        1
    } else {
        1usize.wrapping_add(zipf::<usize>(
            &raw mut prng,
            VectorWasmType::size(val).wrapping_sub(min_final_size).wrapping_sub(1),
            2.0,
            1.0,
        ))
    };
    let chunk_offset = choose_offset(VectorWasmType::size(val).wrapping_sub(chunk_size).wrapping_add(1), prng);
    let it_start = next::<__wrap_iter<*mut u8>>(VectorWasmType::begin(val), chunk_offset as isize);
    let it_end = next::<__wrap_iter<*mut u8>>(it_start, chunk_size as isize);
    VectorWasmType::erase_wrap_iter_u8(
        val,
        __wrap_iter::<*const u8>::from_ptr(it_start),
        __wrap_iter::<*const u8>::from_ptr(it_end),
    );
}

impl EraseRandomChunk for *mut basic_string<i8> {
    #[inline(always)]
    unsafe fn erase_random_chunk(val: Self, prng: BitGenRef, min_size: usize) {
        erase_random_chunk::<basic_string<i8>, i8>(val, prng, min_size)
    }
}

impl EraseRandomChunk for *mut VectorI32Allocator {
    #[inline(always)]
    unsafe fn erase_random_chunk(val: Self, prng: BitGenRef, min_size: usize) {
        erase_random_chunk::<VectorI32Allocator, i32>(val, prng, min_size)
    }
}

impl EraseRandomChunk for *mut VectorU16Allocator {
    #[inline(always)]
    unsafe fn erase_random_chunk(val: Self, prng: BitGenRef, min_size: usize) {
        erase_random_chunk::<VectorU16Allocator, u16>(val, prng, min_size)
    }
}

impl EraseRandomChunk for *mut VectorWasmType {
    #[inline(always)]
    unsafe fn erase_random_chunk(val: Self, prng: BitGenRef, min_size: usize) {
        erase_random_chunk_u8(val, prng, min_size)
    }
}

pub trait InsertRandomChunk<T>: Sized {
    unsafe fn insert_random_chunk(val: Self, prng: BitGenRef, max_size: usize, new_element_val: T);
}

/// Inserts a chunk consisting of `new_element_val` at a random position in
/// `val`. The chunk's size is sampled from a distribution so that the
/// final size of `val` is between `val.size() + 1` and `max_size`, with smaller
/// chunks being more likely.
pub unsafe fn insert_random_chunk_string(
    val: *mut basic_string<i8>,
    mut prng: BitGenRef,
    max_size: usize,
    new_element_val: i8,
) {
    if <basic_string<i8>>::size(val) >= max_size {
        return;
    }
    let mut chunk_size: usize = if <basic_string<i8>>::size(val).wrapping_add(1) == max_size {
        1
    } else {
        1usize.wrapping_add(zipf::<usize>(
            &raw mut prng,
            max_size.wrapping_sub(<basic_string<i8>>::size(val)).wrapping_sub(1),
            2.0,
            1.0,
        ))
    };
    let chunk_offset = choose_offset(<basic_string<i8>>::size(val).wrapping_add(1), prng);
    while {
        let v = chunk_size;
        chunk_size = v.wrapping_sub(1);
        v
    } != 0
    {
        <basic_string<i8>>::insert_wrap_iter(
            val,
            __wrap_iter::<*const i8>::from_ptr(next::<__wrap_iter<*mut i8>>(
                <basic_string<i8>>::begin(val),
                chunk_offset as isize,
            )),
            new_element_val,
        );
    }
}

pub unsafe fn insert_random_chunk<T: Copy>(
    val: *mut vector<T, allocator<T>>,
    mut prng: BitGenRef,
    max_size: usize,
    new_element_val: T,
) where
    vector<T, allocator<T>>: Insert_3<T>,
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
        <vector<T, allocator<T>> as Insert_3<T>>::insert(
            val,
            __wrap_iter::<*const T>::from_ptr(next::<__wrap_iter<*mut T>>(
                vector::<T, allocator<T>>::begin(val),
                chunk_offset as isize,
            )),
            &raw const new_element_val,
        );
    }
}

impl InsertRandomChunk<i8> for *mut basic_string<i8> {
    #[inline(always)]
    unsafe fn insert_random_chunk(val: Self, prng: BitGenRef, max_size: usize, new_element_val: i8) {
        insert_random_chunk_string(val, prng, max_size, new_element_val)
    }
}

impl<T: Copy> InsertRandomChunk<T> for *mut vector<T, allocator<T>>
where
    vector<T, allocator<T>>: Insert_3<T>,
{
    #[inline(always)]
    unsafe fn insert_random_chunk(val: Self, prng: BitGenRef, max_size: usize, new_element_val: T) {
        insert_random_chunk::<T>(val, prng, max_size, new_element_val)
    }
}
