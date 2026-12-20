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

use crate::lib::__algorithm::copy::{__Cr_copy_T_T_T_128_0e451, __Cr_copy_T_T_T_128_0edff};
use crate::lib::__algorithm::equal::{__Cr_equal_T_T_T_T_315_1290d, __Cr_equal_T_T_T_T_315_3d94b};
use crate::lib::__iterator::next::{__Cr_next_T_isize_28_0b063, __Cr_next_T_isize_28_989f9};
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__optional::optional::{
    __Cr___optional_destruct_base_85709, __Cr___optional_move_base_b371d, __Cr_optional_15d95, __Cr_optional_695cf,
    __optional_storage_base_DictionaryEntry_string, __optional_storage_base_DictionaryEntry_vector_i32,
    __optional_storage_base_DictionaryEntry_vector_u16, __optional_storage_base_DictionaryEntry_vector_u8,
    optional_DictionaryEntry_string, optional_DictionaryEntry_vector_i32, optional_DictionaryEntry_vector_u16,
    optional_DictionaryEntry_vector_u8,
};
use crate::lib::__split_buffer::{__Cr___split_buffer_03b59, __split_buffer__ConstructTransaction};
use crate::lib::__vector::vector::{__Cr_vector_a38e9, vector_JsType, vector__ConstructTransaction, vector_i32, vector_u16};
use crate::lib::string::basic_string;
use crate::lib::third_party::abseil_cpp::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::third_party::abseil_cpp::absl::random::distributions::{
    Uniform_i32_BitGenRef_ref, Zipf_usize_BitGenRef_ref,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::value_mutation_helpers::{
    internal_RunOne_Lambda_Lambda_BitGenRef_Lambda_Lambda_59_10b96,
    internal_RunOne_Lambda_Lambda_BitGenRef_Lambda_Lambda_59_2f932,
    internal_RunOne_Lambda_Lambda_BitGenRef_Lambda_Lambda_59_5c936,
    internal_RunOne_Lambda_Lambda_BitGenRef_Lambda_Lambda_59_6c49a,
    internal_RunOne_Lambda_Lambda_BitGenRef_Lambda_Lambda_59_a0668,
    internal_RunOne_Lambda_Lambda_BitGenRef_Lambda_Lambda_59_cb9b6,
    internal_RunOne_Lambda_Lambda_BitGenRef_Lambda_Lambda_59_edc4d,
    internal_RunOne_Lambda_Lambda_BitGenRef_Lambda_Lambda_59_f83ac,
};
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    ChooseOffset, ContainerDictionary, DictionaryEntry, TablesOfRecentCompares,
};

/// Trying to copy a segment from `from` to `to`, with given offsets.
/// Invalid offset that cause boundary check failures will make this function
/// return false. `is_self` tells the function whether `from` and `to` points
/// to the same object. Returns `true` iff copying results in `to` being mutated.
pub unsafe fn CopyPart_0_string(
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
    if from_segment_start_offset >= <basic_string<i8>>::__Cr_size_const_a6eef(from)
        || to_segment_start_offset > <basic_string<i8>>::__Cr_size_const_a6eef(to)
        || from_segment_end_offset > <basic_string<i8>>::__Cr_size_const_a6eef(from)
        || to_segment_end_offset > max_size
    {
        return mutated;
    }
    if to_segment_end_offset > <basic_string<i8>>::__Cr_size_const_a6eef(to) {
        mutated = true;
        <basic_string<i8>>::__Cr_resize_usize_e5ae4(to, to_segment_end_offset);
    } else if !__Cr_equal_T_T_T_T_315_1290d::<i8>(
        __Cr_next_T_isize_28_989f9::<i8>(<basic_string<i8>>::__Cr_begin_97e26(to), to_segment_start_offset as isize),
        __Cr_next_T_isize_28_989f9::<i8>(<basic_string<i8>>::__Cr_begin_97e26(to), to_segment_end_offset as isize),
        __Cr_next_T_isize_28_0b063::<i8>(
            <basic_string<i8>>::__Cr_begin_const_a7072(from),
            from_segment_start_offset as isize,
        ),
        __Cr_next_T_isize_28_0b063::<i8>(
            <basic_string<i8>>::__Cr_begin_const_a7072(from),
            from_segment_end_offset as isize,
        ),
    ) {
        mutated = true;
    }
    if !mutated {
        return mutated;
    }
    __Cr_copy_T_T_T_128_0edff::<i8>(
        __Cr_next_T_isize_28_0b063::<i8>(
            <basic_string<i8>>::__Cr_begin_const_a7072(from),
            from_segment_start_offset as isize,
        ),
        __Cr_next_T_isize_28_0b063::<i8>(
            <basic_string<i8>>::__Cr_begin_const_a7072(from),
            from_segment_end_offset as isize,
        ),
        __Cr_next_T_isize_28_989f9::<i8>(<basic_string<i8>>::__Cr_begin_97e26(to), to_segment_start_offset as isize),
    );
    mutated
}

pub unsafe fn CopyPart_0_vector_i32(
    from: *const vector_i32,
    to: *mut vector_i32,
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
    if from_segment_start_offset >= vector_i32::size(from)
        || to_segment_start_offset > vector_i32::size(to)
        || from_segment_end_offset > vector_i32::size(from)
        || to_segment_end_offset > max_size
    {
        return mutated;
    }
    if to_segment_end_offset > vector_i32::size(to) {
        mutated = true;
        vector_i32::__Cr_resize_usize_f75e0(to, to_segment_end_offset);
    } else if !__Cr_equal_T_T_T_T_315_3d94b::<i32>(
        __Cr_next_T_isize_28_989f9::<i32>(vector_i32::begin(to), to_segment_start_offset as isize),
        __Cr_next_T_isize_28_989f9::<i32>(vector_i32::begin(to), to_segment_end_offset as isize),
        __Cr_next_T_isize_28_0b063::<i32>(vector_i32::begin_const(from), from_segment_start_offset as isize),
        __Cr_next_T_isize_28_0b063::<i32>(vector_i32::begin_const(from), from_segment_end_offset as isize),
    ) {
        mutated = true;
    }
    if !mutated {
        return mutated;
    }
    __Cr_copy_T_T_T_128_0e451::<i32>(
        __Cr_next_T_isize_28_0b063::<i32>(vector_i32::begin_const(from), from_segment_start_offset as isize),
        __Cr_next_T_isize_28_0b063::<i32>(vector_i32::begin_const(from), from_segment_end_offset as isize),
        __Cr_next_T_isize_28_989f9::<i32>(vector_i32::begin(to), to_segment_start_offset as isize),
    );
    mutated
}

pub unsafe fn CopyPart_0_vector_u8(
    from: *const vector_JsType,
    to: *mut vector_JsType,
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
    if from_segment_start_offset >= vector_JsType::size(from)
        || to_segment_start_offset > vector_JsType::size(to)
        || from_segment_end_offset > vector_JsType::size(from)
        || to_segment_end_offset > max_size
    {
        return mutated;
    }
    if to_segment_end_offset > vector_JsType::size(to) {
        mutated = true;
        vector_JsType::__Cr_resize_usize_cfbe3(to, to_segment_end_offset);
    } else if !__Cr_equal_T_T_T_T_315_1290d::<u8>(
        __Cr_next_T_isize_28_989f9::<u8>(vector_JsType::begin(to), to_segment_start_offset as isize),
        __Cr_next_T_isize_28_989f9::<u8>(vector_JsType::begin(to), to_segment_end_offset as isize),
        __Cr_next_T_isize_28_0b063::<u8>(vector_JsType::begin_const(from), from_segment_start_offset as isize),
        __Cr_next_T_isize_28_0b063::<u8>(vector_JsType::begin_const(from), from_segment_end_offset as isize),
    ) {
        mutated = true;
    }
    if !mutated {
        return mutated;
    }
    __Cr_copy_T_T_T_128_0edff::<u8>(
        __Cr_next_T_isize_28_0b063::<u8>(vector_JsType::begin_const(from), from_segment_start_offset as isize),
        __Cr_next_T_isize_28_0b063::<u8>(vector_JsType::begin_const(from), from_segment_end_offset as isize),
        __Cr_next_T_isize_28_989f9::<u8>(vector_JsType::begin(to), to_segment_start_offset as isize),
    );
    mutated
}

pub unsafe fn CopyPart_0_vector_u16(
    from: *const vector_u16,
    to: *mut vector_u16,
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
    if from_segment_start_offset >= vector_u16::size(from)
        || to_segment_start_offset > vector_u16::size(to)
        || from_segment_end_offset > vector_u16::size(from)
        || to_segment_end_offset > max_size
    {
        return mutated;
    }
    if to_segment_end_offset > vector_u16::size(to) {
        mutated = true;
        vector_u16::__Cr_resize_usize_6be5e(to, to_segment_end_offset);
    } else if !__Cr_equal_T_T_T_T_315_3d94b::<u16>(
        __Cr_next_T_isize_28_989f9::<u16>(vector_u16::begin(to), to_segment_start_offset as isize),
        __Cr_next_T_isize_28_989f9::<u16>(vector_u16::begin(to), to_segment_end_offset as isize),
        __Cr_next_T_isize_28_0b063::<u16>(vector_u16::begin_const(from), from_segment_start_offset as isize),
        __Cr_next_T_isize_28_0b063::<u16>(vector_u16::begin_const(from), from_segment_end_offset as isize),
    ) {
        mutated = true;
    }
    if !mutated {
        return mutated;
    }
    __Cr_copy_T_T_T_128_0e451::<u16>(
        __Cr_next_T_isize_28_0b063::<u16>(vector_u16::begin_const(from), from_segment_start_offset as isize),
        __Cr_next_T_isize_28_0b063::<u16>(vector_u16::begin_const(from), from_segment_end_offset as isize),
        __Cr_next_T_isize_28_989f9::<u16>(vector_u16::begin(to), to_segment_start_offset as isize),
    );
    mutated
}

/// Trying to insert a segment from `from` to `to`, with given offsets.
/// Invalid offset that cause boundary check failures will make this function
/// return false. `is_self` tells the function whether `from` and `to` points
/// to the same object. Returns `true` iff insertion results in `to` being
/// mutated.
pub unsafe fn InsertPart_0_string(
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
    if from_segment_start_offset >= <basic_string<i8>>::__Cr_size_const_a6eef(from)
        || to_segment_start_offset > <basic_string<i8>>::__Cr_size_const_a6eef(to)
        || from_segment_end_offset > <basic_string<i8>>::__Cr_size_const_a6eef(from)
        || from_segment_size > max_size.wrapping_sub(<basic_string<i8>>::__Cr_size_const_a6eef(to))
    {
        return mutated;
    }
    mutated = true;
    <basic_string<i8>>::insert___wrap_iter_const_i8_ptr_0(
        to,
        __wrap_iter::<*const i8>::new_T_56(__Cr_next_T_isize_28_989f9::<i8>(
            <basic_string<i8>>::__Cr_begin_97e26(to),
            to_segment_start_offset as isize,
        )),
        __Cr_next_T_isize_28_0b063::<i8>(
            <basic_string<i8>>::__Cr_begin_const_a7072(from),
            from_segment_start_offset as isize,
        ),
        __Cr_next_T_isize_28_0b063::<i8>(
            <basic_string<i8>>::__Cr_begin_const_a7072(from),
            from_segment_end_offset as isize,
        ),
    );
    mutated
}

pub unsafe fn InsertPart<T: Copy>(
    from: *const __Cr_vector_a38e9<T, allocator<T>>,
    to: *mut __Cr_vector_a38e9<T, allocator<T>>,
    from_segment_start_offset: usize,
    from_segment_size: usize,
    to_segment_start_offset: usize,
    max_size: usize,
) -> bool
where
    vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
    __split_buffer__ConstructTransaction<T, allocator<T>, __Cr___split_buffer_03b59<T>>: rt::Destroy,
    __Cr___split_buffer_03b59<T>: rt::Destroy,
{
    let mut mutated = false;
    if from_segment_size == 0 {
        return mutated;
    }
    let from_segment_end_offset = from_segment_start_offset.wrapping_add(from_segment_size);
    if from_segment_start_offset >= __Cr_vector_a38e9::<T, allocator<T>>::size(from)
        || to_segment_start_offset > __Cr_vector_a38e9::<T, allocator<T>>::size(to)
        || from_segment_end_offset > __Cr_vector_a38e9::<T, allocator<T>>::size(from)
        || from_segment_size > max_size.wrapping_sub(__Cr_vector_a38e9::<T, allocator<T>>::size(to))
    {
        return mutated;
    }
    mutated = true;
    __Cr_vector_a38e9::<T, allocator<T>>::__Cr_insert_T_T_T_542_3e311(
        to,
        __wrap_iter::<*const T>::new_T_56(__Cr_next_T_isize_28_989f9::<T>(
            __Cr_vector_a38e9::<T, allocator<T>>::begin(to),
            to_segment_start_offset as isize,
        )),
        __Cr_next_T_isize_28_0b063::<T>(
            __Cr_vector_a38e9::<T, allocator<T>>::begin_const(from),
            from_segment_start_offset as isize,
        ),
        __Cr_next_T_isize_28_0b063::<T>(
            __Cr_vector_a38e9::<T, allocator<T>>::begin_const(from),
            from_segment_end_offset as isize,
        ),
    );
    mutated
}

pub unsafe fn InsertPart_0_vector_u8(
    from: *const vector_JsType,
    to: *mut vector_JsType,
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
    if from_segment_start_offset >= vector_JsType::size(from)
        || to_segment_start_offset > vector_JsType::size(to)
        || from_segment_end_offset > vector_JsType::size(from)
        || from_segment_size > max_size.wrapping_sub(vector_JsType::size(to))
    {
        return mutated;
    }
    mutated = true;
    vector_JsType::insert___wrap_iter_const_u8_ptr_0(
        to,
        __wrap_iter::<*const u8>::new_T_56(__Cr_next_T_isize_28_989f9::<u8>(
            vector_JsType::begin(to),
            to_segment_start_offset as isize,
        )),
        __Cr_next_T_isize_28_0b063::<u8>(vector_JsType::begin_const(from), from_segment_start_offset as isize),
        __Cr_next_T_isize_28_0b063::<u8>(vector_JsType::begin_const(from), from_segment_end_offset as isize),
    );
    mutated
}

#[inline]
pub unsafe fn GetOrGuessPositionHint(
    mut position_hint: __Cr_optional_15d95<usize>,
    max: usize,
    prng: BitGenRef,
) -> usize {
    if position_hint.base.base.base.base.base.__Cr_has_value_const_bef97() {
        *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut position_hint)
    } else {
        ChooseOffset(max.wrapping_add(1), prng)
    }
}

/// Try to copy `dict_entry.value` to `val`:
/// If `dict_entry` has a position hint, copy to that offset; otherwise,
/// guess a position hint. Return the copied-to position if mutation succeed,
/// otherwise std::nullopt. Return true iff `val` is successfully mutated.
pub unsafe fn CopyFromDictionaryEntry_0_string(
    dict_entry: *const DictionaryEntry<basic_string<i8>>,
    prng: BitGenRef,
    val: *mut basic_string<i8>,
    max_size: usize,
) -> bool {
    if <basic_string<i8>>::__Cr_size_const_a6eef(&raw const (*dict_entry).value) > max_size {
        return false;
    }
    let position_hint = GetOrGuessPositionHint(
        (*dict_entry).position_hint,
        <basic_string<i8>>::__Cr_size_const_a6eef(val)
            .min(max_size.wrapping_sub(<basic_string<i8>>::__Cr_size_const_a6eef(&raw const (*dict_entry).value))),
        prng,
    );
    CopyPart_0_string(
        &raw const (*dict_entry).value,
        val,
        0,
        <basic_string<i8>>::__Cr_size_const_a6eef(&raw const (*dict_entry).value),
        position_hint,
        max_size,
    )
}

pub unsafe fn CopyFromDictionaryEntry_0_vector_i32(
    dict_entry: *const DictionaryEntry<vector_i32>,
    prng: BitGenRef,
    val: *mut vector_i32,
    max_size: usize,
) -> bool {
    if vector_i32::size(&raw const (*dict_entry).value) > max_size {
        return false;
    }
    let position_hint = GetOrGuessPositionHint(
        (*dict_entry).position_hint,
        vector_i32::size(val).min(max_size.wrapping_sub(vector_i32::size(&raw const (*dict_entry).value))),
        prng,
    );
    CopyPart_0_vector_i32(
        &raw const (*dict_entry).value,
        val,
        0,
        vector_i32::size(&raw const (*dict_entry).value),
        position_hint,
        max_size,
    )
}

pub unsafe fn CopyFromDictionaryEntry_0_vector_u8(
    dict_entry: *const DictionaryEntry<vector_JsType>,
    prng: BitGenRef,
    val: *mut vector_JsType,
    max_size: usize,
) -> bool {
    if vector_JsType::size(&raw const (*dict_entry).value) > max_size {
        return false;
    }
    let position_hint = GetOrGuessPositionHint(
        (*dict_entry).position_hint,
        vector_JsType::size(val).min(max_size.wrapping_sub(vector_JsType::size(&raw const (*dict_entry).value))),
        prng,
    );
    CopyPart_0_vector_u8(
        &raw const (*dict_entry).value,
        val,
        0,
        vector_JsType::size(&raw const (*dict_entry).value),
        position_hint,
        max_size,
    )
}

pub unsafe fn CopyFromDictionaryEntry_0_vector_u16(
    dict_entry: *const DictionaryEntry<vector_u16>,
    prng: BitGenRef,
    val: *mut vector_u16,
    max_size: usize,
) -> bool {
    if vector_u16::size(&raw const (*dict_entry).value) > max_size {
        return false;
    }
    let position_hint = GetOrGuessPositionHint(
        (*dict_entry).position_hint,
        vector_u16::size(val).min(max_size.wrapping_sub(vector_u16::size(&raw const (*dict_entry).value))),
        prng,
    );
    CopyPart_0_vector_u16(
        &raw const (*dict_entry).value,
        val,
        0,
        vector_u16::size(&raw const (*dict_entry).value),
        position_hint,
        max_size,
    )
}

/// The same as above, but set `permanent_dict_candidate` iff successfully
/// mutated.
pub unsafe fn CopyFromDictionaryEntry_0_string_optional_DictionaryEntry_string_ref(
    dict_entry: *const DictionaryEntry<basic_string<i8>>,
    prng: BitGenRef,
    val: *mut basic_string<i8>,
    max_size: usize,
    permanent_dict_candidate: *mut optional_DictionaryEntry_string,
) -> bool {
    if <basic_string<i8>>::__Cr_size_const_a6eef(&raw const (*dict_entry).value) > max_size {
        return false;
    }
    let position_hint = GetOrGuessPositionHint(
        (*dict_entry).position_hint,
        <basic_string<i8>>::__Cr_size_const_a6eef(val)
            .min(max_size.wrapping_sub(<basic_string<i8>>::__Cr_size_const_a6eef(&raw const (*dict_entry).value))),
        prng,
    );
    let mutated = CopyPart_0_string(
        &raw const (*dict_entry).value,
        val,
        0,
        <basic_string<i8>>::__Cr_size_const_a6eef(&raw const (*dict_entry).value),
        position_hint,
        max_size,
    );
    if mutated {
        {
            rt::temp!(t_1, DictionaryEntry<basic_string<i8>>);
            let v_2 = t_1.p();
            (*v_2).position_hint = __Cr_optional_15d95::<usize>::__Cr_new_T_389_124fd(position_hint);
            <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*v_2).value, val);
            optional_DictionaryEntry_string::op_assign_DictionaryEntry_string_0(permanent_dict_candidate, t_1.live());
        }
    }
    mutated
}

pub unsafe fn CopyFromDictionaryEntry_0_vector_i32_optional_DictionaryEntry_vector_i32_ref(
    dict_entry: *const DictionaryEntry<vector_i32>,
    prng: BitGenRef,
    val: *mut vector_i32,
    max_size: usize,
    permanent_dict_candidate: *mut optional_DictionaryEntry_vector_i32,
) -> bool {
    if vector_i32::size(&raw const (*dict_entry).value) > max_size {
        return false;
    }
    let position_hint = GetOrGuessPositionHint(
        (*dict_entry).position_hint,
        vector_i32::size(val).min(max_size.wrapping_sub(vector_i32::size(&raw const (*dict_entry).value))),
        prng,
    );
    let mutated = CopyPart_0_vector_i32(
        &raw const (*dict_entry).value,
        val,
        0,
        vector_i32::size(&raw const (*dict_entry).value),
        position_hint,
        max_size,
    );
    if mutated {
        {
            rt::temp!(t_1, DictionaryEntry<vector_i32>);
            let v_2 = t_1.p();
            (*v_2).position_hint = __Cr_optional_15d95::<usize>::__Cr_new_T_389_124fd(position_hint);
            vector_i32::__Cr_ctor_T_b7b0f(&raw mut (*v_2).value, val);
            optional_DictionaryEntry_vector_i32::__Cr_op_assign_T_444_36dcf(permanent_dict_candidate, t_1.live());
        }
    }
    mutated
}

pub unsafe fn CopyFromDictionaryEntry_0_vector_u8_optional_DictionaryEntry_vector_u8_ref(
    dict_entry: *const DictionaryEntry<vector_JsType>,
    prng: BitGenRef,
    val: *mut vector_JsType,
    max_size: usize,
    permanent_dict_candidate: *mut optional_DictionaryEntry_vector_u8,
) -> bool {
    if vector_JsType::size(&raw const (*dict_entry).value) > max_size {
        return false;
    }
    let position_hint = GetOrGuessPositionHint(
        (*dict_entry).position_hint,
        vector_JsType::size(val).min(max_size.wrapping_sub(vector_JsType::size(&raw const (*dict_entry).value))),
        prng,
    );
    let mutated = CopyPart_0_vector_u8(
        &raw const (*dict_entry).value,
        val,
        0,
        vector_JsType::size(&raw const (*dict_entry).value),
        position_hint,
        max_size,
    );
    if mutated {
        {
            rt::temp!(t_1, DictionaryEntry<vector_JsType>);
            let v_2 = t_1.p();
            (*v_2).position_hint = __Cr_optional_15d95::<usize>::__Cr_new_T_389_124fd(position_hint);
            vector_JsType::__Cr_ctor_T_02379(&raw mut (*v_2).value, val);
            optional_DictionaryEntry_vector_u8::__Cr_op_assign_T_444_36dcf(permanent_dict_candidate, t_1.live());
        }
    }
    mutated
}

pub unsafe fn CopyFromDictionaryEntry_0_vector_u16_optional_DictionaryEntry_vector_u16_ref(
    dict_entry: *const DictionaryEntry<vector_u16>,
    prng: BitGenRef,
    val: *mut vector_u16,
    max_size: usize,
    permanent_dict_candidate: *mut optional_DictionaryEntry_vector_u16,
) -> bool {
    if vector_u16::size(&raw const (*dict_entry).value) > max_size {
        return false;
    }
    let position_hint = GetOrGuessPositionHint(
        (*dict_entry).position_hint,
        vector_u16::size(val).min(max_size.wrapping_sub(vector_u16::size(&raw const (*dict_entry).value))),
        prng,
    );
    let mutated = CopyPart_0_vector_u16(
        &raw const (*dict_entry).value,
        val,
        0,
        vector_u16::size(&raw const (*dict_entry).value),
        position_hint,
        max_size,
    );
    if mutated {
        {
            rt::temp!(t_1, DictionaryEntry<vector_u16>);
            let v_2 = t_1.p();
            (*v_2).position_hint = __Cr_optional_15d95::<usize>::__Cr_new_T_389_124fd(position_hint);
            vector_u16::__Cr_ctor_T_b7b0f(&raw mut (*v_2).value, val);
            optional_DictionaryEntry_vector_u16::__Cr_op_assign_T_444_36dcf(permanent_dict_candidate, t_1.live());
        }
    }
    mutated
}

/// Try to insert `dict_entry.value` to `val`:
/// If `dict_entry` has a position hint, copy to that offset; otherwise,
/// guess a position hint. Return the inserted-to position if mutation succeed,
/// otherwise std::nullopt. Return true iff successfully mutated.
pub unsafe fn InsertFromDictionaryEntry_0_string(
    dict_entry: *const DictionaryEntry<basic_string<i8>>,
    prng: BitGenRef,
    val: *mut basic_string<i8>,
    max_size: usize,
) -> bool {
    if <basic_string<i8>>::__Cr_size_const_a6eef(val)
        .wrapping_add(<basic_string<i8>>::__Cr_size_const_a6eef(&raw const (*dict_entry).value))
        > max_size
    {
        return false;
    }
    let position_hint =
        GetOrGuessPositionHint((*dict_entry).position_hint, <basic_string<i8>>::__Cr_size_const_a6eef(val), prng);
    InsertPart_0_string(
        &raw const (*dict_entry).value,
        val,
        0,
        <basic_string<i8>>::__Cr_size_const_a6eef(&raw const (*dict_entry).value),
        position_hint,
        max_size,
    )
}

pub unsafe fn InsertFromDictionaryEntry<T: Copy>(
    dict_entry: *const DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    prng: BitGenRef,
    val: *mut __Cr_vector_a38e9<T, allocator<T>>,
    max_size: usize,
) -> bool
where
    vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
    __split_buffer__ConstructTransaction<T, allocator<T>, __Cr___split_buffer_03b59<T>>: rt::Destroy,
    __Cr___split_buffer_03b59<T>: rt::Destroy,
{
    if __Cr_vector_a38e9::<T, allocator<T>>::size(val)
        .wrapping_add(__Cr_vector_a38e9::<T, allocator<T>>::size(&raw const (*dict_entry).value))
        > max_size
    {
        return false;
    }
    let position_hint =
        GetOrGuessPositionHint((*dict_entry).position_hint, __Cr_vector_a38e9::<T, allocator<T>>::size(val), prng);
    InsertPart::<T>(
        &raw const (*dict_entry).value,
        val,
        0,
        __Cr_vector_a38e9::<T, allocator<T>>::size(&raw const (*dict_entry).value),
        position_hint,
        max_size,
    )
}

pub unsafe fn InsertFromDictionaryEntry_0_vector_u8(
    dict_entry: *const DictionaryEntry<vector_JsType>,
    prng: BitGenRef,
    val: *mut vector_JsType,
    max_size: usize,
) -> bool {
    if vector_JsType::size(val).wrapping_add(vector_JsType::size(&raw const (*dict_entry).value)) > max_size {
        return false;
    }
    let position_hint = GetOrGuessPositionHint((*dict_entry).position_hint, vector_JsType::size(val), prng);
    InsertPart_0_vector_u8(
        &raw const (*dict_entry).value,
        val,
        0,
        vector_JsType::size(&raw const (*dict_entry).value),
        position_hint,
        max_size,
    )
}

/// The same as above, but set `permanent_dict_candidate` iff successfully
/// mutated.
pub unsafe fn InsertFromDictionaryEntry_0_string_optional_DictionaryEntry_string_ref(
    dict_entry: *const DictionaryEntry<basic_string<i8>>,
    prng: BitGenRef,
    val: *mut basic_string<i8>,
    max_size: usize,
    permanent_dict_candidate: *mut optional_DictionaryEntry_string,
) -> bool {
    if <basic_string<i8>>::__Cr_size_const_a6eef(val)
        .wrapping_add(<basic_string<i8>>::__Cr_size_const_a6eef(&raw const (*dict_entry).value))
        > max_size
    {
        return false;
    }
    let position_hint =
        GetOrGuessPositionHint((*dict_entry).position_hint, <basic_string<i8>>::__Cr_size_const_a6eef(val), prng);
    let mutated = InsertPart_0_string(
        &raw const (*dict_entry).value,
        val,
        0,
        <basic_string<i8>>::__Cr_size_const_a6eef(&raw const (*dict_entry).value),
        position_hint,
        max_size,
    );
    if mutated {
        {
            rt::temp!(t_1, DictionaryEntry<basic_string<i8>>);
            let v_2 = t_1.p();
            (*v_2).position_hint = __Cr_optional_15d95::<usize>::__Cr_new_T_389_124fd(position_hint);
            <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*v_2).value, val);
            optional_DictionaryEntry_string::op_assign_DictionaryEntry_string_0(permanent_dict_candidate, t_1.live());
        }
    }
    mutated
}

pub unsafe fn InsertFromDictionaryEntry_T<T: Copy>(
    dict_entry: *const DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    prng: BitGenRef,
    val: *mut __Cr_vector_a38e9<T, allocator<T>>,
    max_size: usize,
    permanent_dict_candidate: *mut __Cr_optional_695cf<
        DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        __Cr___optional_move_base_b371d<
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            __Cr___optional_destruct_base_85709<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
        >,
    >,
) -> bool
where
    DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
    vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
    __split_buffer__ConstructTransaction<T, allocator<T>, __Cr___split_buffer_03b59<T>>: rt::Destroy,
    __Cr___split_buffer_03b59<T>: rt::Destroy,
{
    if __Cr_vector_a38e9::<T, allocator<T>>::size(val)
        .wrapping_add(__Cr_vector_a38e9::<T, allocator<T>>::size(&raw const (*dict_entry).value))
        > max_size
    {
        return false;
    }
    let position_hint =
        GetOrGuessPositionHint((*dict_entry).position_hint, __Cr_vector_a38e9::<T, allocator<T>>::size(val), prng);
    let mutated = InsertPart::<T>(
        &raw const (*dict_entry).value,
        val,
        0,
        __Cr_vector_a38e9::<T, allocator<T>>::size(&raw const (*dict_entry).value),
        position_hint,
        max_size,
    );
    if mutated {
        {
            rt::temp!(t_1, DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>);
            let v_2 = t_1.p();
            (*v_2).position_hint = __Cr_optional_15d95::<usize>::__Cr_new_T_389_124fd(position_hint);
            __Cr_vector_a38e9::<T, allocator<T>>::__Cr_ctor_T_b7b0f(&raw mut (*v_2).value, val);
            __Cr_optional_695cf::<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                __Cr___optional_move_base_b371d<
                    DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                    __Cr___optional_destruct_base_85709<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
                >,
            >::__Cr_op_assign_T_444_36dcf(permanent_dict_candidate, t_1.live());
        }
    }
    mutated
}

pub unsafe fn InsertFromDictionaryEntry_0_vector_u8_optional_DictionaryEntry_vector_u8_ref(
    dict_entry: *const DictionaryEntry<vector_JsType>,
    prng: BitGenRef,
    val: *mut vector_JsType,
    max_size: usize,
    permanent_dict_candidate: *mut optional_DictionaryEntry_vector_u8,
) -> bool {
    if vector_JsType::size(val).wrapping_add(vector_JsType::size(&raw const (*dict_entry).value)) > max_size {
        return false;
    }
    let position_hint = GetOrGuessPositionHint((*dict_entry).position_hint, vector_JsType::size(val), prng);
    let mutated = InsertPart_0_vector_u8(
        &raw const (*dict_entry).value,
        val,
        0,
        vector_JsType::size(&raw const (*dict_entry).value),
        position_hint,
        max_size,
    );
    if mutated {
        {
            rt::temp!(t_1, DictionaryEntry<vector_JsType>);
            let v_2 = t_1.p();
            (*v_2).position_hint = __Cr_optional_15d95::<usize>::__Cr_new_T_389_124fd(position_hint);
            vector_JsType::__Cr_ctor_T_02379(&raw mut (*v_2).value, val);
            optional_DictionaryEntry_vector_u8::__Cr_op_assign_T_444_36dcf(permanent_dict_candidate, t_1.live());
        }
    }
    mutated
}

pub unsafe fn ApplyDictionaryMutationAndSavePermanentCandidate_string(
    val: *mut basic_string<i8>,
    entry: *const DictionaryEntry<basic_string<i8>>,
    mut prng: BitGenRef,
    permanent_dict_candidate: *mut optional_DictionaryEntry_string,
    mut max_size: usize,
) -> bool {
    let mut mutated = false;
    // Temporary dictionary replace contents from position hint.
    // Temporary dictionary insert into position hint.
    internal_RunOne_Lambda_Lambda_BitGenRef_Lambda_Lambda_59_a0668(
        prng,
        ApplyDictionaryMutationAndSavePermanentCandidate_Lambda_191::<basic_string<i8>> {
            mutated: &raw mut mutated,
            entry,
            prng: &raw mut prng,
            val,
            max_size: &raw mut max_size,
            permanent_dict_candidate,
        },
        ApplyDictionaryMutationAndSavePermanentCandidate_Lambda_196::<basic_string<i8>> {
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

pub unsafe fn ApplyDictionaryMutationAndSavePermanentCandidate_vector_i32(
    val: *mut vector_i32,
    entry: *const DictionaryEntry<vector_i32>,
    mut prng: BitGenRef,
    permanent_dict_candidate: *mut optional_DictionaryEntry_vector_i32,
    mut max_size: usize,
) -> bool {
    let mut mutated = false;
    // Temporary dictionary replace contents from position hint.
    // Temporary dictionary insert into position hint.
    internal_RunOne_Lambda_Lambda_BitGenRef_Lambda_Lambda_59_edc4d(
        prng,
        ApplyDictionaryMutationAndSavePermanentCandidate_Lambda_191::<vector_i32> {
            mutated: &raw mut mutated,
            entry,
            prng: &raw mut prng,
            val,
            max_size: &raw mut max_size,
            permanent_dict_candidate,
        },
        ApplyDictionaryMutationAndSavePermanentCandidate_Lambda_196::<vector_i32> {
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

pub unsafe fn ApplyDictionaryMutationAndSavePermanentCandidate_vector_u8(
    val: *mut vector_JsType,
    entry: *const DictionaryEntry<vector_JsType>,
    mut prng: BitGenRef,
    permanent_dict_candidate: *mut optional_DictionaryEntry_vector_u8,
    mut max_size: usize,
) -> bool {
    let mut mutated = false;
    // Temporary dictionary replace contents from position hint.
    // Temporary dictionary insert into position hint.
    internal_RunOne_Lambda_Lambda_BitGenRef_Lambda_Lambda_59_f83ac(
        prng,
        ApplyDictionaryMutationAndSavePermanentCandidate_Lambda_191::<vector_JsType> {
            mutated: &raw mut mutated,
            entry,
            prng: &raw mut prng,
            val,
            max_size: &raw mut max_size,
            permanent_dict_candidate,
        },
        ApplyDictionaryMutationAndSavePermanentCandidate_Lambda_196::<vector_JsType> {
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

pub unsafe fn ApplyDictionaryMutationAndSavePermanentCandidate_vector_u16(
    val: *mut vector_u16,
    entry: *const DictionaryEntry<vector_u16>,
    mut prng: BitGenRef,
    permanent_dict_candidate: *mut optional_DictionaryEntry_vector_u16,
    mut max_size: usize,
) -> bool {
    let mut mutated = false;
    // Temporary dictionary replace contents from position hint.
    // Temporary dictionary insert into position hint.
    internal_RunOne_Lambda_Lambda_BitGenRef_Lambda_Lambda_59_10b96(
        prng,
        ApplyDictionaryMutationAndSavePermanentCandidate_Lambda_191::<vector_u16> {
            mutated: &raw mut mutated,
            entry,
            prng: &raw mut prng,
            val,
            max_size: &raw mut max_size,
            permanent_dict_candidate,
        },
        ApplyDictionaryMutationAndSavePermanentCandidate_Lambda_196::<vector_u16> {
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
pub struct ApplyDictionaryMutationAndSavePermanentCandidate_Lambda_191<ContainerT> {
    pub mutated: *mut bool,
    pub entry: *const DictionaryEntry<ContainerT>,
    pub prng: *mut BitGenRef,
    pub val: *mut ContainerT,
    pub max_size: *mut usize,
    pub permanent_dict_candidate: *mut __Cr_optional_695cf<
        DictionaryEntry<ContainerT>,
        __Cr___optional_move_base_b371d<
            DictionaryEntry<ContainerT>,
            __Cr___optional_destruct_base_85709<DictionaryEntry<ContainerT>>,
        >,
    >,
}

impl ApplyDictionaryMutationAndSavePermanentCandidate_Lambda_191<basic_string<i8>> {
    #[inline]
    pub unsafe fn internal_call_const_dff34(this: *const Self) {
        *(*this).mutated = CopyFromDictionaryEntry_0_string_optional_DictionaryEntry_string_ref(
            (*this).entry,
            *(*this).prng,
            (*this).val,
            *(*this).max_size,
            (*this).permanent_dict_candidate,
        );
    }
}

impl ApplyDictionaryMutationAndSavePermanentCandidate_Lambda_191<vector_i32> {
    #[inline]
    pub unsafe fn internal_call_const_fc560(this: *const Self) {
        *(*this).mutated = CopyFromDictionaryEntry_0_vector_i32_optional_DictionaryEntry_vector_i32_ref(
            (*this).entry,
            *(*this).prng,
            (*this).val,
            *(*this).max_size,
            (*this).permanent_dict_candidate,
        );
    }
}

impl ApplyDictionaryMutationAndSavePermanentCandidate_Lambda_191<vector_JsType> {
    #[inline]
    pub unsafe fn internal_call_const_12976(this: *const Self) {
        *(*this).mutated = CopyFromDictionaryEntry_0_vector_u8_optional_DictionaryEntry_vector_u8_ref(
            (*this).entry,
            *(*this).prng,
            (*this).val,
            *(*this).max_size,
            (*this).permanent_dict_candidate,
        );
    }
}

impl ApplyDictionaryMutationAndSavePermanentCandidate_Lambda_191<vector_u16> {
    #[inline]
    pub unsafe fn internal_call_const_a3792(this: *const Self) {
        *(*this).mutated = CopyFromDictionaryEntry_0_vector_u16_optional_DictionaryEntry_vector_u16_ref(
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
pub struct ApplyDictionaryMutationAndSavePermanentCandidate_Lambda_196<ContainerT> {
    pub mutated: *mut bool,
    pub entry: *const DictionaryEntry<ContainerT>,
    pub prng: *mut BitGenRef,
    pub val: *mut ContainerT,
    pub max_size: *mut usize,
    pub permanent_dict_candidate: *mut __Cr_optional_695cf<
        DictionaryEntry<ContainerT>,
        __Cr___optional_move_base_b371d<
            DictionaryEntry<ContainerT>,
            __Cr___optional_destruct_base_85709<DictionaryEntry<ContainerT>>,
        >,
    >,
}

impl ApplyDictionaryMutationAndSavePermanentCandidate_Lambda_196<basic_string<i8>> {
    #[inline]
    pub unsafe fn internal_call_const_e5e11(this: *const Self) {
        *(*this).mutated = InsertFromDictionaryEntry_0_string_optional_DictionaryEntry_string_ref(
            (*this).entry,
            *(*this).prng,
            (*this).val,
            *(*this).max_size,
            (*this).permanent_dict_candidate,
        );
    }
}

impl<T: Copy> ApplyDictionaryMutationAndSavePermanentCandidate_Lambda_196<__Cr_vector_a38e9<T, allocator<T>>> {
    #[inline]
    pub unsafe fn internal_call_const_b2f85(this: *const Self)
    where
        DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
        __split_buffer__ConstructTransaction<T, allocator<T>, __Cr___split_buffer_03b59<T>>: rt::Destroy,
        __Cr___split_buffer_03b59<T>: rt::Destroy,
    {
        *(*this).mutated = InsertFromDictionaryEntry_T::<T>(
            (*this).entry,
            *(*this).prng,
            (*this).val,
            *(*this).max_size,
            (*this).permanent_dict_candidate,
        );
    }
}

impl ApplyDictionaryMutationAndSavePermanentCandidate_Lambda_196<vector_JsType> {
    #[inline]
    pub unsafe fn internal_call_const_15d5c(this: *const Self) {
        *(*this).mutated = InsertFromDictionaryEntry_0_vector_u8_optional_DictionaryEntry_vector_u8_ref(
            (*this).entry,
            *(*this).prng,
            (*this).val,
            *(*this).max_size,
            (*this).permanent_dict_candidate,
        );
    }
}

/// Replace or insert the dictionary contents to position hints.
pub unsafe fn MemoryDictionaryMutation_string(
    val: *mut basic_string<i8>,
    mut prng: BitGenRef,
    cmp_tables: *const TablesOfRecentCompares,
    temporary_dict: *mut ContainerDictionary<basic_string<i8>>,
    manual_dict: *mut ContainerDictionary<basic_string<i8>>,
    permanent_dict: *mut ContainerDictionary<basic_string<i8>>,
    permanent_dict_candidate: *mut optional_DictionaryEntry_string,
    mut max_size: usize,
) -> bool {
    let mut mutated = false;
    let can_use_manual_dictionary = !ContainerDictionary::<basic_string<i8>>::IsEmpty(manual_dict);
    let can_use_temporary_dictionary = !ContainerDictionary::<basic_string<i8>>::IsEmpty(temporary_dict);
    let can_use_permanent_dictionary = !ContainerDictionary::<basic_string<i8>>::IsEmpty(permanent_dict);
    let dictionary_action_count = can_use_manual_dictionary as i32
        + can_use_temporary_dictionary as i32
        + can_use_permanent_dictionary as i32
        + if cmp_tables.is_null() { 0 } else { 1 };
    let mut dictionary_action = Uniform_i32_BitGenRef_ref(&raw mut prng, 0, dictionary_action_count);
    if can_use_temporary_dictionary && {
        let v_1 = dictionary_action;
        dictionary_action = v_1.wrapping_sub(1);
        v_1
    } == 0
    {
        mutated = ApplyDictionaryMutationAndSavePermanentCandidate_string(
            val,
            ContainerDictionary::<basic_string<i8>>::GetRandomSavedEntry(temporary_dict, prng),
            prng,
            permanent_dict_candidate,
            max_size,
        );
    }
    if can_use_manual_dictionary && {
        let v_2 = dictionary_action;
        dictionary_action = v_2.wrapping_sub(1);
        v_2
    } == 0
    {
        mutated = ApplyDictionaryMutationAndSavePermanentCandidate_string(
            val,
            ContainerDictionary::<basic_string<i8>>::GetRandomSavedEntry(manual_dict, prng),
            prng,
            permanent_dict_candidate,
            max_size,
        );
    }
    if can_use_permanent_dictionary && {
        let v_3 = dictionary_action;
        dictionary_action = v_3.wrapping_sub(1);
        v_3
    } == 0
    {
        // Permanent dictionary replace contents from position hint.
        // Permanent dictionary insert into position hint.
        internal_RunOne_Lambda_Lambda_BitGenRef_Lambda_Lambda_59_5c936(
            prng,
            MemoryDictionaryMutation_Lambda_235::<basic_string<i8>> {
                mutated: &raw mut mutated,
                permanent_dict,
                prng: &raw mut prng,
                val,
                max_size: &raw mut max_size,
            },
            MemoryDictionaryMutation_Lambda_240::<basic_string<i8>> {
                mutated: &raw mut mutated,
                permanent_dict,
                prng: &raw mut prng,
                val,
                max_size: &raw mut max_size,
            },
        );
    }
    // Pick entries from tables_of_recent_compares(TORC) directly.
    let is_4 = dictionary_action == 0;
    dictionary_action = dictionary_action.wrapping_sub(1);
    if is_4 {
        let mut dictionary_entry = rt::room!(optional_DictionaryEntry_string);
        ContainerDictionary::<basic_string<i8>>::GetRandomTORCEntry(&raw mut dictionary_entry, val, prng, cmp_tables);
        let _dictionary_entry = rt::guard(&raw mut dictionary_entry);
        if __optional_storage_base_DictionaryEntry_string::__Cr_has_value_const_c7ad7(
            &raw const dictionary_entry.base.base.base.base.base,
        ) {
            mutated = ApplyDictionaryMutationAndSavePermanentCandidate_string(
                val,
                optional_DictionaryEntry_string::__Cr_op_deref_6c06b(&raw mut dictionary_entry),
                prng,
                permanent_dict_candidate,
                max_size,
            );
        }
    }
    mutated
}

pub unsafe fn MemoryDictionaryMutation_vector_i32(
    val: *mut vector_i32,
    mut prng: BitGenRef,
    cmp_tables: *const TablesOfRecentCompares,
    temporary_dict: *mut ContainerDictionary<vector_i32>,
    manual_dict: *mut ContainerDictionary<vector_i32>,
    permanent_dict: *mut ContainerDictionary<vector_i32>,
    permanent_dict_candidate: *mut optional_DictionaryEntry_vector_i32,
    mut max_size: usize,
) -> bool {
    let mut mutated = false;
    let can_use_manual_dictionary = !ContainerDictionary::<vector_i32>::IsEmpty(manual_dict);
    let can_use_temporary_dictionary = !ContainerDictionary::<vector_i32>::IsEmpty(temporary_dict);
    let can_use_permanent_dictionary = !ContainerDictionary::<vector_i32>::IsEmpty(permanent_dict);
    let dictionary_action_count = can_use_manual_dictionary as i32
        + can_use_temporary_dictionary as i32
        + can_use_permanent_dictionary as i32
        + if cmp_tables.is_null() { 0 } else { 1 };
    let mut dictionary_action = Uniform_i32_BitGenRef_ref(&raw mut prng, 0, dictionary_action_count);
    if can_use_temporary_dictionary && {
        let v_1 = dictionary_action;
        dictionary_action = v_1.wrapping_sub(1);
        v_1
    } == 0
    {
        mutated = ApplyDictionaryMutationAndSavePermanentCandidate_vector_i32(
            val,
            ContainerDictionary::<vector_i32>::GetRandomSavedEntry(temporary_dict, prng),
            prng,
            permanent_dict_candidate,
            max_size,
        );
    }
    if can_use_manual_dictionary && {
        let v_2 = dictionary_action;
        dictionary_action = v_2.wrapping_sub(1);
        v_2
    } == 0
    {
        mutated = ApplyDictionaryMutationAndSavePermanentCandidate_vector_i32(
            val,
            ContainerDictionary::<vector_i32>::GetRandomSavedEntry(manual_dict, prng),
            prng,
            permanent_dict_candidate,
            max_size,
        );
    }
    if can_use_permanent_dictionary && {
        let v_3 = dictionary_action;
        dictionary_action = v_3.wrapping_sub(1);
        v_3
    } == 0
    {
        // Permanent dictionary replace contents from position hint.
        // Permanent dictionary insert into position hint.
        internal_RunOne_Lambda_Lambda_BitGenRef_Lambda_Lambda_59_cb9b6(
            prng,
            MemoryDictionaryMutation_Lambda_235::<vector_i32> {
                mutated: &raw mut mutated,
                permanent_dict,
                prng: &raw mut prng,
                val,
                max_size: &raw mut max_size,
            },
            MemoryDictionaryMutation_Lambda_240::<vector_i32> {
                mutated: &raw mut mutated,
                permanent_dict,
                prng: &raw mut prng,
                val,
                max_size: &raw mut max_size,
            },
        );
    }
    // Pick entries from tables_of_recent_compares(TORC) directly.
    let is_4 = dictionary_action == 0;
    dictionary_action = dictionary_action.wrapping_sub(1);
    if is_4 {
        let mut dictionary_entry = rt::room!(optional_DictionaryEntry_vector_i32);
        ContainerDictionary::<vector_i32>::GetRandomTORCEntry_vector_i32_ref(
            &raw mut dictionary_entry,
            val,
            prng,
            cmp_tables,
        );
        let _dictionary_entry = rt::guard(&raw mut dictionary_entry);
        if __optional_storage_base_DictionaryEntry_vector_i32::__Cr_has_value_const_c7ad7(
            &raw const dictionary_entry.base.base.base.base.base,
        ) {
            mutated = ApplyDictionaryMutationAndSavePermanentCandidate_vector_i32(
                val,
                optional_DictionaryEntry_vector_i32::__Cr_op_deref_6c06b(&raw mut dictionary_entry),
                prng,
                permanent_dict_candidate,
                max_size,
            );
        }
    }
    mutated
}

pub unsafe fn MemoryDictionaryMutation_vector_u8(
    val: *mut vector_JsType,
    mut prng: BitGenRef,
    cmp_tables: *const TablesOfRecentCompares,
    temporary_dict: *mut ContainerDictionary<vector_JsType>,
    manual_dict: *mut ContainerDictionary<vector_JsType>,
    permanent_dict: *mut ContainerDictionary<vector_JsType>,
    permanent_dict_candidate: *mut optional_DictionaryEntry_vector_u8,
    mut max_size: usize,
) -> bool {
    let mut mutated = false;
    let can_use_manual_dictionary = !ContainerDictionary::<vector_JsType>::IsEmpty(manual_dict);
    let can_use_temporary_dictionary = !ContainerDictionary::<vector_JsType>::IsEmpty(temporary_dict);
    let can_use_permanent_dictionary = !ContainerDictionary::<vector_JsType>::IsEmpty(permanent_dict);
    let dictionary_action_count = can_use_manual_dictionary as i32
        + can_use_temporary_dictionary as i32
        + can_use_permanent_dictionary as i32
        + if cmp_tables.is_null() { 0 } else { 1 };
    let mut dictionary_action = Uniform_i32_BitGenRef_ref(&raw mut prng, 0, dictionary_action_count);
    if can_use_temporary_dictionary && {
        let v_1 = dictionary_action;
        dictionary_action = v_1.wrapping_sub(1);
        v_1
    } == 0
    {
        mutated = ApplyDictionaryMutationAndSavePermanentCandidate_vector_u8(
            val,
            ContainerDictionary::<vector_JsType>::GetRandomSavedEntry(temporary_dict, prng),
            prng,
            permanent_dict_candidate,
            max_size,
        );
    }
    if can_use_manual_dictionary && {
        let v_2 = dictionary_action;
        dictionary_action = v_2.wrapping_sub(1);
        v_2
    } == 0
    {
        mutated = ApplyDictionaryMutationAndSavePermanentCandidate_vector_u8(
            val,
            ContainerDictionary::<vector_JsType>::GetRandomSavedEntry(manual_dict, prng),
            prng,
            permanent_dict_candidate,
            max_size,
        );
    }
    if can_use_permanent_dictionary && {
        let v_3 = dictionary_action;
        dictionary_action = v_3.wrapping_sub(1);
        v_3
    } == 0
    {
        // Permanent dictionary replace contents from position hint.
        // Permanent dictionary insert into position hint.
        internal_RunOne_Lambda_Lambda_BitGenRef_Lambda_Lambda_59_2f932(
            prng,
            MemoryDictionaryMutation_Lambda_235::<vector_JsType> {
                mutated: &raw mut mutated,
                permanent_dict,
                prng: &raw mut prng,
                val,
                max_size: &raw mut max_size,
            },
            MemoryDictionaryMutation_Lambda_240::<vector_JsType> {
                mutated: &raw mut mutated,
                permanent_dict,
                prng: &raw mut prng,
                val,
                max_size: &raw mut max_size,
            },
        );
    }
    // Pick entries from tables_of_recent_compares(TORC) directly.
    let is_4 = dictionary_action == 0;
    dictionary_action = dictionary_action.wrapping_sub(1);
    if is_4 {
        let mut dictionary_entry = rt::room!(optional_DictionaryEntry_vector_u8);
        ContainerDictionary::<vector_JsType>::GetRandomTORCEntry_vector_u8_ref(
            &raw mut dictionary_entry,
            val,
            prng,
            cmp_tables,
        );
        let _dictionary_entry = rt::guard(&raw mut dictionary_entry);
        if __optional_storage_base_DictionaryEntry_vector_u8::__Cr_has_value_const_c7ad7(
            &raw const dictionary_entry.base.base.base.base.base,
        ) {
            mutated = ApplyDictionaryMutationAndSavePermanentCandidate_vector_u8(
                val,
                optional_DictionaryEntry_vector_u8::__Cr_op_deref_6c06b(&raw mut dictionary_entry),
                prng,
                permanent_dict_candidate,
                max_size,
            );
        }
    }
    mutated
}

pub unsafe fn MemoryDictionaryMutation_vector_u16(
    val: *mut vector_u16,
    mut prng: BitGenRef,
    cmp_tables: *const TablesOfRecentCompares,
    temporary_dict: *mut ContainerDictionary<vector_u16>,
    manual_dict: *mut ContainerDictionary<vector_u16>,
    permanent_dict: *mut ContainerDictionary<vector_u16>,
    permanent_dict_candidate: *mut optional_DictionaryEntry_vector_u16,
    mut max_size: usize,
) -> bool {
    let mut mutated = false;
    let can_use_manual_dictionary = !ContainerDictionary::<vector_u16>::IsEmpty(manual_dict);
    let can_use_temporary_dictionary = !ContainerDictionary::<vector_u16>::IsEmpty(temporary_dict);
    let can_use_permanent_dictionary = !ContainerDictionary::<vector_u16>::IsEmpty(permanent_dict);
    let dictionary_action_count = can_use_manual_dictionary as i32
        + can_use_temporary_dictionary as i32
        + can_use_permanent_dictionary as i32
        + if cmp_tables.is_null() { 0 } else { 1 };
    let mut dictionary_action = Uniform_i32_BitGenRef_ref(&raw mut prng, 0, dictionary_action_count);
    if can_use_temporary_dictionary && {
        let v_1 = dictionary_action;
        dictionary_action = v_1.wrapping_sub(1);
        v_1
    } == 0
    {
        mutated = ApplyDictionaryMutationAndSavePermanentCandidate_vector_u16(
            val,
            ContainerDictionary::<vector_u16>::GetRandomSavedEntry(temporary_dict, prng),
            prng,
            permanent_dict_candidate,
            max_size,
        );
    }
    if can_use_manual_dictionary && {
        let v_2 = dictionary_action;
        dictionary_action = v_2.wrapping_sub(1);
        v_2
    } == 0
    {
        mutated = ApplyDictionaryMutationAndSavePermanentCandidate_vector_u16(
            val,
            ContainerDictionary::<vector_u16>::GetRandomSavedEntry(manual_dict, prng),
            prng,
            permanent_dict_candidate,
            max_size,
        );
    }
    if can_use_permanent_dictionary && {
        let v_3 = dictionary_action;
        dictionary_action = v_3.wrapping_sub(1);
        v_3
    } == 0
    {
        // Permanent dictionary replace contents from position hint.
        // Permanent dictionary insert into position hint.
        internal_RunOne_Lambda_Lambda_BitGenRef_Lambda_Lambda_59_6c49a(
            prng,
            MemoryDictionaryMutation_Lambda_235::<vector_u16> {
                mutated: &raw mut mutated,
                permanent_dict,
                prng: &raw mut prng,
                val,
                max_size: &raw mut max_size,
            },
            MemoryDictionaryMutation_Lambda_240::<vector_u16> {
                mutated: &raw mut mutated,
                permanent_dict,
                prng: &raw mut prng,
                val,
                max_size: &raw mut max_size,
            },
        );
    }
    // Pick entries from tables_of_recent_compares(TORC) directly.
    let is_4 = dictionary_action == 0;
    dictionary_action = dictionary_action.wrapping_sub(1);
    if is_4 {
        let mut dictionary_entry = rt::room!(optional_DictionaryEntry_vector_u16);
        ContainerDictionary::<vector_u16>::GetRandomTORCEntry_vector_u16_ref(
            &raw mut dictionary_entry,
            val,
            prng,
            cmp_tables,
        );
        let _dictionary_entry = rt::guard(&raw mut dictionary_entry);
        if __optional_storage_base_DictionaryEntry_vector_u16::__Cr_has_value_const_c7ad7(
            &raw const dictionary_entry.base.base.base.base.base,
        ) {
            mutated = ApplyDictionaryMutationAndSavePermanentCandidate_vector_u16(
                val,
                optional_DictionaryEntry_vector_u16::__Cr_op_deref_6c06b(&raw mut dictionary_entry),
                prng,
                permanent_dict_candidate,
                max_size,
            );
        }
    }
    mutated
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryDictionaryMutation_Lambda_235<ContainerT> {
    pub mutated: *mut bool,
    pub permanent_dict: *mut ContainerDictionary<ContainerT>,
    pub prng: *mut BitGenRef,
    pub val: *mut ContainerT,
    pub max_size: *mut usize,
}

impl MemoryDictionaryMutation_Lambda_235<basic_string<i8>> {
    #[inline]
    pub unsafe fn internal_call_const_70e79(this: *const Self) {
        *(*this).mutated = CopyFromDictionaryEntry_0_string(
            ContainerDictionary::<basic_string<i8>>::GetRandomSavedEntry((*this).permanent_dict, *(*this).prng),
            *(*this).prng,
            (*this).val,
            *(*this).max_size,
        );
    }
}

impl MemoryDictionaryMutation_Lambda_235<vector_i32> {
    #[inline]
    pub unsafe fn internal_call_const_610fa(this: *const Self) {
        *(*this).mutated = CopyFromDictionaryEntry_0_vector_i32(
            ContainerDictionary::<vector_i32>::GetRandomSavedEntry((*this).permanent_dict, *(*this).prng),
            *(*this).prng,
            (*this).val,
            *(*this).max_size,
        );
    }
}

impl MemoryDictionaryMutation_Lambda_235<vector_JsType> {
    #[inline]
    pub unsafe fn internal_call_const_0757a(this: *const Self) {
        *(*this).mutated = CopyFromDictionaryEntry_0_vector_u8(
            ContainerDictionary::<vector_JsType>::GetRandomSavedEntry((*this).permanent_dict, *(*this).prng),
            *(*this).prng,
            (*this).val,
            *(*this).max_size,
        );
    }
}

impl MemoryDictionaryMutation_Lambda_235<vector_u16> {
    #[inline]
    pub unsafe fn internal_call_const_42660(this: *const Self) {
        *(*this).mutated = CopyFromDictionaryEntry_0_vector_u16(
            ContainerDictionary::<vector_u16>::GetRandomSavedEntry((*this).permanent_dict, *(*this).prng),
            *(*this).prng,
            (*this).val,
            *(*this).max_size,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryDictionaryMutation_Lambda_240<ContainerT> {
    pub mutated: *mut bool,
    pub permanent_dict: *mut ContainerDictionary<ContainerT>,
    pub prng: *mut BitGenRef,
    pub val: *mut ContainerT,
    pub max_size: *mut usize,
}

impl MemoryDictionaryMutation_Lambda_240<basic_string<i8>> {
    #[inline]
    pub unsafe fn internal_call_const_1ef36(this: *const Self) {
        *(*this).mutated = InsertFromDictionaryEntry_0_string(
            ContainerDictionary::<basic_string<i8>>::GetRandomSavedEntry((*this).permanent_dict, *(*this).prng),
            *(*this).prng,
            (*this).val,
            *(*this).max_size,
        );
    }
}

impl<T: Copy> MemoryDictionaryMutation_Lambda_240<__Cr_vector_a38e9<T, allocator<T>>> {
    #[inline]
    pub unsafe fn internal_call_const_d9dad(this: *const Self)
    where
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
        __split_buffer__ConstructTransaction<T, allocator<T>, __Cr___split_buffer_03b59<T>>: rt::Destroy,
        __Cr___split_buffer_03b59<T>: rt::Destroy,
    {
        *(*this).mutated = InsertFromDictionaryEntry::<T>(
            ContainerDictionary::<__Cr_vector_a38e9<T, allocator<T>>>::GetRandomSavedEntry(
                (*this).permanent_dict,
                *(*this).prng,
            ),
            *(*this).prng,
            (*this).val,
            *(*this).max_size,
        );
    }
}

impl MemoryDictionaryMutation_Lambda_240<vector_JsType> {
    #[inline]
    pub unsafe fn internal_call_const_eb780(this: *const Self) {
        *(*this).mutated = InsertFromDictionaryEntry_0_vector_u8(
            ContainerDictionary::<vector_JsType>::GetRandomSavedEntry((*this).permanent_dict, *(*this).prng),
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
pub unsafe fn EraseRandomChunk_string(val: *mut basic_string<i8>, mut prng: BitGenRef, min_size: usize) {
    if <basic_string<i8>>::__Cr_size_const_a6eef(val) <= min_size {
        return;
    }
    let min_final_size = min_size.max(<basic_string<i8>>::__Cr_size_const_a6eef(val) / 2);
    let chunk_size: usize = if min_final_size.wrapping_add(1) == <basic_string<i8>>::__Cr_size_const_a6eef(val) {
        1
    } else {
        1usize.wrapping_add(Zipf_usize_BitGenRef_ref(
            &raw mut prng,
            <basic_string<i8>>::__Cr_size_const_a6eef(val).wrapping_sub(min_final_size).wrapping_sub(1),
            2.0,
            1.0,
        ))
    };
    let chunk_offset =
        ChooseOffset(<basic_string<i8>>::__Cr_size_const_a6eef(val).wrapping_sub(chunk_size).wrapping_add(1), prng);
    let it_start = __Cr_next_T_isize_28_989f9::<i8>(<basic_string<i8>>::__Cr_begin_97e26(val), chunk_offset as isize);
    let it_end = __Cr_next_T_isize_28_989f9::<i8>(it_start, chunk_size as isize);
    <basic_string<i8>>::erase___wrap_iter_const_i8_ptr(
        val,
        __wrap_iter::<*const i8>::new_T_56(it_start),
        __wrap_iter::<*const i8>::new_T_56(it_end),
    );
}

pub unsafe fn EraseRandomChunk<T: Copy>(
    val: *mut __Cr_vector_a38e9<T, allocator<T>>,
    mut prng: BitGenRef,
    min_size: usize,
) {
    if __Cr_vector_a38e9::<T, allocator<T>>::size(val) <= min_size {
        return;
    }
    let min_final_size = min_size.max(__Cr_vector_a38e9::<T, allocator<T>>::size(val) / 2);
    let chunk_size: usize = if min_final_size.wrapping_add(1) == __Cr_vector_a38e9::<T, allocator<T>>::size(val) {
        1
    } else {
        1usize.wrapping_add(Zipf_usize_BitGenRef_ref(
            &raw mut prng,
            __Cr_vector_a38e9::<T, allocator<T>>::size(val).wrapping_sub(min_final_size).wrapping_sub(1),
            2.0,
            1.0,
        ))
    };
    let chunk_offset =
        ChooseOffset(__Cr_vector_a38e9::<T, allocator<T>>::size(val).wrapping_sub(chunk_size).wrapping_add(1), prng);
    let it_start =
        __Cr_next_T_isize_28_989f9::<T>(__Cr_vector_a38e9::<T, allocator<T>>::begin(val), chunk_offset as isize);
    let it_end = __Cr_next_T_isize_28_989f9::<T>(it_start, chunk_size as isize);
    __Cr_vector_a38e9::<T, allocator<T>>::__Cr_erase_T_T_dadc1(
        val,
        __wrap_iter::<*const T>::new_T_56(it_start),
        __wrap_iter::<*const T>::new_T_56(it_end),
    );
}

pub unsafe fn EraseRandomChunk_vector_u8(val: *mut vector_JsType, mut prng: BitGenRef, min_size: usize) {
    if vector_JsType::size(val) <= min_size {
        return;
    }
    let min_final_size = min_size.max(vector_JsType::size(val) / 2);
    let chunk_size: usize = if min_final_size.wrapping_add(1) == vector_JsType::size(val) {
        1
    } else {
        1usize.wrapping_add(Zipf_usize_BitGenRef_ref(
            &raw mut prng,
            vector_JsType::size(val).wrapping_sub(min_final_size).wrapping_sub(1),
            2.0,
            1.0,
        ))
    };
    let chunk_offset = ChooseOffset(vector_JsType::size(val).wrapping_sub(chunk_size).wrapping_add(1), prng);
    let it_start = __Cr_next_T_isize_28_989f9::<u8>(vector_JsType::begin(val), chunk_offset as isize);
    let it_end = __Cr_next_T_isize_28_989f9::<u8>(it_start, chunk_size as isize);
    vector_JsType::erase___wrap_iter_const_u8_ptr(
        val,
        __wrap_iter::<*const u8>::new_T_56(it_start),
        __wrap_iter::<*const u8>::new_T_56(it_end),
    );
}

/// Inserts a chunk consisting of `new_element_val` at a random position in
/// `val`. The chunk's size is sampled from a distribution so that the
/// final size of `val` is between `val.size() + 1` and `max_size`, with smaller
/// chunks being more likely.
pub unsafe fn InsertRandomChunk_string_i8(
    val: *mut basic_string<i8>,
    mut prng: BitGenRef,
    max_size: usize,
    new_element_val: i8,
) {
    if <basic_string<i8>>::__Cr_size_const_a6eef(val) >= max_size {
        return;
    }
    let mut chunk_size: usize = if <basic_string<i8>>::__Cr_size_const_a6eef(val).wrapping_add(1) == max_size {
        1
    } else {
        1usize.wrapping_add(Zipf_usize_BitGenRef_ref(
            &raw mut prng,
            max_size.wrapping_sub(<basic_string<i8>>::__Cr_size_const_a6eef(val)).wrapping_sub(1),
            2.0,
            1.0,
        ))
    };
    let chunk_offset = ChooseOffset(<basic_string<i8>>::__Cr_size_const_a6eef(val).wrapping_add(1), prng);
    while {
        let v_1 = chunk_size;
        chunk_size = v_1.wrapping_sub(1);
        v_1
    } != 0
    {
        <basic_string<i8>>::insert___wrap_iter_const_i8_ptr(
            val,
            __wrap_iter::<*const i8>::new_T_56(__Cr_next_T_isize_28_989f9::<i8>(
                <basic_string<i8>>::__Cr_begin_97e26(val),
                chunk_offset as isize,
            )),
            new_element_val,
        );
    }
}

pub unsafe fn InsertRandomChunk<T: Copy>(
    val: *mut __Cr_vector_a38e9<T, allocator<T>>,
    mut prng: BitGenRef,
    max_size: usize,
    new_element_val: T,
) where
    vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
    __split_buffer__ConstructTransaction<T, allocator<T>, __Cr___split_buffer_03b59<T>>: rt::Destroy,
    __Cr___split_buffer_03b59<T>: rt::Destroy,
{
    if __Cr_vector_a38e9::<T, allocator<T>>::size(val) >= max_size {
        return;
    }
    let mut chunk_size: usize = if __Cr_vector_a38e9::<T, allocator<T>>::size(val).wrapping_add(1) == max_size {
        1
    } else {
        1usize.wrapping_add(Zipf_usize_BitGenRef_ref(
            &raw mut prng,
            max_size.wrapping_sub(__Cr_vector_a38e9::<T, allocator<T>>::size(val)).wrapping_sub(1),
            2.0,
            1.0,
        ))
    };
    let chunk_offset = ChooseOffset(__Cr_vector_a38e9::<T, allocator<T>>::size(val).wrapping_add(1), prng);
    while {
        let v_1 = chunk_size;
        chunk_size = v_1.wrapping_sub(1);
        v_1
    } != 0
    {
        __Cr_vector_a38e9::<T, allocator<T>>::__Cr_insert_T_T_d1c23(
            val,
            __wrap_iter::<*const T>::new_T_56(__Cr_next_T_isize_28_989f9::<T>(
                __Cr_vector_a38e9::<T, allocator<T>>::begin(val),
                chunk_offset as isize,
            )),
            &raw const new_element_val,
        );
    }
}

pub unsafe fn InsertRandomChunk_vector_u8_u8(
    val: *mut vector_JsType,
    mut prng: BitGenRef,
    max_size: usize,
    new_element_val: u8,
) {
    if vector_JsType::size(val) >= max_size {
        return;
    }
    let mut chunk_size: usize = if vector_JsType::size(val).wrapping_add(1) == max_size {
        1
    } else {
        1usize.wrapping_add(Zipf_usize_BitGenRef_ref(
            &raw mut prng,
            max_size.wrapping_sub(vector_JsType::size(val)).wrapping_sub(1),
            2.0,
            1.0,
        ))
    };
    let chunk_offset = ChooseOffset(vector_JsType::size(val).wrapping_add(1), prng);
    while {
        let v_1 = chunk_size;
        chunk_size = v_1.wrapping_sub(1);
        v_1
    } != 0
    {
        vector_JsType::insert___wrap_iter_const_u8_ptr_u8_ref(
            val,
            __wrap_iter::<*const u8>::new_T_56(__Cr_next_T_isize_28_989f9::<u8>(
                vector_JsType::begin(val),
                chunk_offset as isize,
            )),
            &raw const new_element_val,
        );
    }
}
