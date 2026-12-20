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

use crate::lib::__iterator::next::{
    next___wrap_iter_const_i32_ptr_0, next___wrap_iter_const_i8_ptr_0, next___wrap_iter_const_u16_ptr_0,
    next___wrap_iter_const_u8_ptr_0, next___wrap_iter_i8_ptr_0, next___wrap_iter_u8_ptr_0,
};
use crate::lib::__iterator::wrap_iter::__wrap_iter_const_i8_ptr;
use crate::lib::__optional::optional::optional_usize;
use crate::lib::string::string;
use crate::lib::third_party::abseil_cpp::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::third_party::abseil_cpp::absl::random::distributions::{
    Uniform_i32_BitGenRef_ref, Zipf_usize_BitGenRef_ref,
};
use crate::src::copies::lib::__algorithm::copy::copy_c2e0;
use crate::src::copies::lib::__iterator::wrap_iter::{
    __Cr___wrap_iter_const_u16_ptr_b8fd7, __wrap_iter_const_i32_ptr, __wrap_iter_const_u8_ptr,
};
use crate::src::copies::lib::__vector::vector::{__Cr_vector_u16_afb8d, vector_i32, vector_u8};
use crate::test_::unittests::copies::lib::__algorithm::copy::{copy_c19c, copy_d00b, copy_ff33};
use crate::test_::unittests::copies::lib::__algorithm::equal::{equal_04d8, equal_0f68, equal_7d4e, equal_e889};
use crate::test_::unittests::copies::lib::__iterator::next::{next___wrap_iter_i32_ptr_0, next___wrap_iter_u16_ptr_0};
use crate::test_::unittests::copies::lib::__optional::optional::{
    __optional_storage_base_DictionaryEntry_string, __optional_storage_base_DictionaryEntry_vector_i32,
    __optional_storage_base_DictionaryEntry_vector_u16, __optional_storage_base_DictionaryEntry_vector_u8,
    optional_DictionaryEntry_string, optional_DictionaryEntry_vector_i32, optional_DictionaryEntry_vector_u16,
    optional_DictionaryEntry_vector_u8,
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
    ChooseOffset, ContainerDictionary_string, ContainerDictionary_vector_i32, ContainerDictionary_vector_u16,
    ContainerDictionary_vector_u8, DictionaryEntry_string, DictionaryEntry_vector_i32, DictionaryEntry_vector_u16,
    DictionaryEntry_vector_u8, TablesOfRecentCompares,
};

// Trying to copy a segment from `from` to `to`, with given offsets.
// Invalid offset that cause boundary check failures will make this function
// return false. `is_self` tells the function whether `from` and `to` points
// to the same object. Returns `true` iff copying results in `to` being mutated.
pub unsafe fn CopyPart_0_string(
    from: *const string,
    to: *mut string,
    from_segment_start_offset: usize,
    from_segment_size: usize,
    to_segment_start_offset: usize,
    max_size: usize,
) -> bool {
    let mut mutated: bool = false;
    if from_segment_size == 0 {
        return mutated;
    }
    let from_segment_end_offset: usize = from_segment_start_offset.wrapping_add(from_segment_size);
    let to_segment_end_offset: usize = to_segment_start_offset.wrapping_add(from_segment_size);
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
    } else if !equal_7d4e(
        next___wrap_iter_i8_ptr_0(string::begin(to), to_segment_start_offset as isize),
        next___wrap_iter_i8_ptr_0(string::begin(to), to_segment_end_offset as isize),
        next___wrap_iter_const_i8_ptr_0(string::begin_const(from), from_segment_start_offset as isize),
        next___wrap_iter_const_i8_ptr_0(string::begin_const(from), from_segment_end_offset as isize),
    ) {
        mutated = true;
    }
    if !mutated {
        return mutated;
    }
    copy_ff33(
        next___wrap_iter_const_i8_ptr_0(string::begin_const(from), from_segment_start_offset as isize),
        next___wrap_iter_const_i8_ptr_0(string::begin_const(from), from_segment_end_offset as isize),
        next___wrap_iter_i8_ptr_0(string::begin(to), to_segment_start_offset as isize),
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
    let mut mutated: bool = false;
    if from_segment_size == 0 {
        return mutated;
    }
    let from_segment_end_offset: usize = from_segment_start_offset.wrapping_add(from_segment_size);
    let to_segment_end_offset: usize = to_segment_start_offset.wrapping_add(from_segment_size);
    if from_segment_start_offset >= vector_i32::size(from)
        || to_segment_start_offset > vector_i32::size(to)
        || from_segment_end_offset > vector_i32::size(from)
        || to_segment_end_offset > max_size
    {
        return mutated;
    }
    if to_segment_end_offset > vector_i32::size(to) {
        mutated = true;
        vector_i32::resize(to, to_segment_end_offset);
    } else if !equal_e889(
        next___wrap_iter_i32_ptr_0(vector_i32::begin(to), to_segment_start_offset as isize),
        next___wrap_iter_i32_ptr_0(vector_i32::begin(to), to_segment_end_offset as isize),
        next___wrap_iter_const_i32_ptr_0(vector_i32::begin_const(from), from_segment_start_offset as isize),
        next___wrap_iter_const_i32_ptr_0(vector_i32::begin_const(from), from_segment_end_offset as isize),
    ) {
        mutated = true;
    }
    if !mutated {
        return mutated;
    }
    copy_d00b(
        next___wrap_iter_const_i32_ptr_0(vector_i32::begin_const(from), from_segment_start_offset as isize),
        next___wrap_iter_const_i32_ptr_0(vector_i32::begin_const(from), from_segment_end_offset as isize),
        next___wrap_iter_i32_ptr_0(vector_i32::begin(to), to_segment_start_offset as isize),
    );
    mutated
}

pub unsafe fn CopyPart_0_vector_u8(
    from: *const vector_u8,
    to: *mut vector_u8,
    from_segment_start_offset: usize,
    from_segment_size: usize,
    to_segment_start_offset: usize,
    max_size: usize,
) -> bool {
    let mut mutated: bool = false;
    if from_segment_size == 0 {
        return mutated;
    }
    let from_segment_end_offset: usize = from_segment_start_offset.wrapping_add(from_segment_size);
    let to_segment_end_offset: usize = to_segment_start_offset.wrapping_add(from_segment_size);
    if from_segment_start_offset >= vector_u8::size(from)
        || to_segment_start_offset > vector_u8::size(to)
        || from_segment_end_offset > vector_u8::size(from)
        || to_segment_end_offset > max_size
    {
        return mutated;
    }
    if to_segment_end_offset > vector_u8::size(to) {
        mutated = true;
        vector_u8::resize(to, to_segment_end_offset);
    } else if !equal_04d8(
        next___wrap_iter_u8_ptr_0(vector_u8::begin(to), to_segment_start_offset as isize),
        next___wrap_iter_u8_ptr_0(vector_u8::begin(to), to_segment_end_offset as isize),
        next___wrap_iter_const_u8_ptr_0(vector_u8::begin_const(from), from_segment_start_offset as isize),
        next___wrap_iter_const_u8_ptr_0(vector_u8::begin_const(from), from_segment_end_offset as isize),
    ) {
        mutated = true;
    }
    if !mutated {
        return mutated;
    }
    copy_c2e0(
        next___wrap_iter_const_u8_ptr_0(vector_u8::begin_const(from), from_segment_start_offset as isize),
        next___wrap_iter_const_u8_ptr_0(vector_u8::begin_const(from), from_segment_end_offset as isize),
        next___wrap_iter_u8_ptr_0(vector_u8::begin(to), to_segment_start_offset as isize),
    );
    mutated
}

pub unsafe fn CopyPart_0_vector_u16(
    from: *const __Cr_vector_u16_afb8d,
    to: *mut __Cr_vector_u16_afb8d,
    from_segment_start_offset: usize,
    from_segment_size: usize,
    to_segment_start_offset: usize,
    max_size: usize,
) -> bool {
    let mut mutated: bool = false;
    if from_segment_size == 0 {
        return mutated;
    }
    let from_segment_end_offset: usize = from_segment_start_offset.wrapping_add(from_segment_size);
    let to_segment_end_offset: usize = to_segment_start_offset.wrapping_add(from_segment_size);
    if from_segment_start_offset >= __Cr_vector_u16_afb8d::size(from)
        || to_segment_start_offset > __Cr_vector_u16_afb8d::size(to)
        || from_segment_end_offset > __Cr_vector_u16_afb8d::size(from)
        || to_segment_end_offset > max_size
    {
        return mutated;
    }
    if to_segment_end_offset > __Cr_vector_u16_afb8d::size(to) {
        mutated = true;
        __Cr_vector_u16_afb8d::resize(to, to_segment_end_offset);
    } else if !equal_0f68(
        next___wrap_iter_u16_ptr_0(__Cr_vector_u16_afb8d::begin(to), to_segment_start_offset as isize),
        next___wrap_iter_u16_ptr_0(__Cr_vector_u16_afb8d::begin(to), to_segment_end_offset as isize),
        next___wrap_iter_const_u16_ptr_0(__Cr_vector_u16_afb8d::begin_const(from), from_segment_start_offset as isize),
        next___wrap_iter_const_u16_ptr_0(__Cr_vector_u16_afb8d::begin_const(from), from_segment_end_offset as isize),
    ) {
        mutated = true;
    }
    if !mutated {
        return mutated;
    }
    copy_c19c(
        next___wrap_iter_const_u16_ptr_0(__Cr_vector_u16_afb8d::begin_const(from), from_segment_start_offset as isize),
        next___wrap_iter_const_u16_ptr_0(__Cr_vector_u16_afb8d::begin_const(from), from_segment_end_offset as isize),
        next___wrap_iter_u16_ptr_0(__Cr_vector_u16_afb8d::begin(to), to_segment_start_offset as isize),
    );
    mutated
}

// Trying to insert a segment from `from` to `to`, with given offsets.
// Invalid offset that cause boundary check failures will make this function
// return false. `is_self` tells the function whether `from` and `to` points
// to the same object. Returns `true` iff insertion results in `to` being
// mutated.
pub unsafe fn InsertPart_0_string(
    from: *const string,
    to: *mut string,
    from_segment_start_offset: usize,
    from_segment_size: usize,
    to_segment_start_offset: usize,
    max_size: usize,
) -> bool {
    let mut mutated: bool = false;
    if from_segment_size == 0 {
        return mutated;
    }
    let from_segment_end_offset: usize = from_segment_start_offset.wrapping_add(from_segment_size);
    if from_segment_start_offset >= string::size(from)
        || to_segment_start_offset > string::size(to)
        || from_segment_end_offset > string::size(from)
        || from_segment_size > max_size.wrapping_sub(string::size(to))
    {
        return mutated;
    }
    mutated = true;
    string::insert___wrap_iter_const_i8_ptr_0(
        to,
        __wrap_iter_const_i8_ptr::new_i8_ptr_0(next___wrap_iter_i8_ptr_0(
            string::begin(to),
            to_segment_start_offset as isize,
        )),
        next___wrap_iter_const_i8_ptr_0(string::begin_const(from), from_segment_start_offset as isize),
        next___wrap_iter_const_i8_ptr_0(string::begin_const(from), from_segment_end_offset as isize),
    );
    mutated
}

pub unsafe fn InsertPart_0_vector_i32(
    from: *const vector_i32,
    to: *mut vector_i32,
    from_segment_start_offset: usize,
    from_segment_size: usize,
    to_segment_start_offset: usize,
    max_size: usize,
) -> bool {
    let mut mutated: bool = false;
    if from_segment_size == 0 {
        return mutated;
    }
    let from_segment_end_offset: usize = from_segment_start_offset.wrapping_add(from_segment_size);
    if from_segment_start_offset >= vector_i32::size(from)
        || to_segment_start_offset > vector_i32::size(to)
        || from_segment_end_offset > vector_i32::size(from)
        || from_segment_size > max_size.wrapping_sub(vector_i32::size(to))
    {
        return mutated;
    }
    mutated = true;
    vector_i32::insert___wrap_iter_const_i32_ptr_0(
        to,
        __wrap_iter_const_i32_ptr::new_i32_ptr_0(next___wrap_iter_i32_ptr_0(
            vector_i32::begin(to),
            to_segment_start_offset as isize,
        )),
        next___wrap_iter_const_i32_ptr_0(vector_i32::begin_const(from), from_segment_start_offset as isize),
        next___wrap_iter_const_i32_ptr_0(vector_i32::begin_const(from), from_segment_end_offset as isize),
    );
    mutated
}

pub unsafe fn InsertPart_0_vector_u8(
    from: *const vector_u8,
    to: *mut vector_u8,
    from_segment_start_offset: usize,
    from_segment_size: usize,
    to_segment_start_offset: usize,
    max_size: usize,
) -> bool {
    let mut mutated: bool = false;
    if from_segment_size == 0 {
        return mutated;
    }
    let from_segment_end_offset: usize = from_segment_start_offset.wrapping_add(from_segment_size);
    if from_segment_start_offset >= vector_u8::size(from)
        || to_segment_start_offset > vector_u8::size(to)
        || from_segment_end_offset > vector_u8::size(from)
        || from_segment_size > max_size.wrapping_sub(vector_u8::size(to))
    {
        return mutated;
    }
    mutated = true;
    vector_u8::insert___wrap_iter_const_u8_ptr_0(
        to,
        __wrap_iter_const_u8_ptr::new_u8_ptr_0(next___wrap_iter_u8_ptr_0(
            vector_u8::begin(to),
            to_segment_start_offset as isize,
        )),
        next___wrap_iter_const_u8_ptr_0(vector_u8::begin_const(from), from_segment_start_offset as isize),
        next___wrap_iter_const_u8_ptr_0(vector_u8::begin_const(from), from_segment_end_offset as isize),
    );
    mutated
}

pub unsafe fn InsertPart_0_vector_u16(
    from: *const __Cr_vector_u16_afb8d,
    to: *mut __Cr_vector_u16_afb8d,
    from_segment_start_offset: usize,
    from_segment_size: usize,
    to_segment_start_offset: usize,
    max_size: usize,
) -> bool {
    let mut mutated: bool = false;
    if from_segment_size == 0 {
        return mutated;
    }
    let from_segment_end_offset: usize = from_segment_start_offset.wrapping_add(from_segment_size);
    if from_segment_start_offset >= __Cr_vector_u16_afb8d::size(from)
        || to_segment_start_offset > __Cr_vector_u16_afb8d::size(to)
        || from_segment_end_offset > __Cr_vector_u16_afb8d::size(from)
        || from_segment_size > max_size.wrapping_sub(__Cr_vector_u16_afb8d::size(to))
    {
        return mutated;
    }
    mutated = true;
    __Cr_vector_u16_afb8d::insert___wrap_iter_const_u16_ptr_0(
        to,
        __Cr___wrap_iter_const_u16_ptr_b8fd7::new_u16_ptr_0(next___wrap_iter_u16_ptr_0(
            __Cr_vector_u16_afb8d::begin(to),
            to_segment_start_offset as isize,
        )),
        next___wrap_iter_const_u16_ptr_0(__Cr_vector_u16_afb8d::begin_const(from), from_segment_start_offset as isize),
        next___wrap_iter_const_u16_ptr_0(__Cr_vector_u16_afb8d::begin_const(from), from_segment_end_offset as isize),
    );
    mutated
}

#[inline]
pub unsafe fn GetOrGuessPositionHint(mut position_hint: optional_usize, max: usize, prng: BitGenRef) -> usize {
    if position_hint.base.base.base.base.base.__Cr_has_value_const_914d6() {
        *optional_usize::__Cr_op_deref_ab5e7(&raw mut position_hint)
    } else {
        ChooseOffset(max.wrapping_add(1), prng)
    }
}

// Try to copy `dict_entry.value` to `val`:
// If `dict_entry` has a position hint, copy to that offset; otherwise,
// guess a position hint. Return the copied-to position if mutation succeed,
// otherwise std::nullopt. Return true iff `val` is successfully mutated.
pub unsafe fn CopyFromDictionaryEntry_0_string(
    dict_entry: *const DictionaryEntry_string,
    prng: BitGenRef,
    val: *mut string,
    max_size: usize,
) -> bool {
    if string::size(&raw const (*dict_entry).value) > max_size {
        return false;
    }
    let position_hint = GetOrGuessPositionHint(
        (*dict_entry).position_hint,
        string::size(val).min(max_size.wrapping_sub(string::size(&raw const (*dict_entry).value))),
        prng,
    );
    CopyPart_0_string(
        &raw const (*dict_entry).value,
        val,
        0,
        string::size(&raw const (*dict_entry).value),
        position_hint,
        max_size,
    )
}

pub unsafe fn CopyFromDictionaryEntry_0_vector_i32(
    dict_entry: *const DictionaryEntry_vector_i32,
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
    dict_entry: *const DictionaryEntry_vector_u8,
    prng: BitGenRef,
    val: *mut vector_u8,
    max_size: usize,
) -> bool {
    if vector_u8::size(&raw const (*dict_entry).value) > max_size {
        return false;
    }
    let position_hint = GetOrGuessPositionHint(
        (*dict_entry).position_hint,
        vector_u8::size(val).min(max_size.wrapping_sub(vector_u8::size(&raw const (*dict_entry).value))),
        prng,
    );
    CopyPart_0_vector_u8(
        &raw const (*dict_entry).value,
        val,
        0,
        vector_u8::size(&raw const (*dict_entry).value),
        position_hint,
        max_size,
    )
}

pub unsafe fn CopyFromDictionaryEntry_0_vector_u16(
    dict_entry: *const DictionaryEntry_vector_u16,
    prng: BitGenRef,
    val: *mut __Cr_vector_u16_afb8d,
    max_size: usize,
) -> bool {
    if __Cr_vector_u16_afb8d::size(&raw const (*dict_entry).value) > max_size {
        return false;
    }
    let position_hint = GetOrGuessPositionHint(
        (*dict_entry).position_hint,
        __Cr_vector_u16_afb8d::size(val)
            .min(max_size.wrapping_sub(__Cr_vector_u16_afb8d::size(&raw const (*dict_entry).value))),
        prng,
    );
    CopyPart_0_vector_u16(
        &raw const (*dict_entry).value,
        val,
        0,
        __Cr_vector_u16_afb8d::size(&raw const (*dict_entry).value),
        position_hint,
        max_size,
    )
}

// The same as above, but set `permanent_dict_candidate` iff successfully
// mutated.
pub unsafe fn CopyFromDictionaryEntry_0_string_optional_DictionaryEntry_string_ref(
    dict_entry: *const DictionaryEntry_string,
    prng: BitGenRef,
    val: *mut string,
    max_size: usize,
    permanent_dict_candidate: *mut optional_DictionaryEntry_string,
) -> bool {
    if string::size(&raw const (*dict_entry).value) > max_size {
        return false;
    }
    let position_hint = GetOrGuessPositionHint(
        (*dict_entry).position_hint,
        string::size(val).min(max_size.wrapping_sub(string::size(&raw const (*dict_entry).value))),
        prng,
    );
    let mutated = CopyPart_0_string(
        &raw const (*dict_entry).value,
        val,
        0,
        string::size(&raw const (*dict_entry).value),
        position_hint,
        max_size,
    );
    if mutated {
        {
            rt::temp!(t_1, DictionaryEntry_string);
            let v_2 = t_1.p();
            (*v_2).position_hint = optional_usize::__Cr_new_usize_ref_0_usize_ref_389_976c8(position_hint);
            string::__Cr_ctor_string_ref_366d5(&raw mut (*v_2).value, val);
            optional_DictionaryEntry_string::op_assign_DictionaryEntry_string_0(permanent_dict_candidate, t_1.live())
        };
    }
    mutated
}

pub unsafe fn CopyFromDictionaryEntry_0_vector_i32_optional_DictionaryEntry_vector_i32_ref(
    dict_entry: *const DictionaryEntry_vector_i32,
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
            rt::temp!(t_1, DictionaryEntry_vector_i32);
            let v_2 = t_1.p();
            (*v_2).position_hint = optional_usize::__Cr_new_usize_ref_0_usize_ref_389_976c8(position_hint);
            vector_i32::ctor_vector_i32_ref(&raw mut (*v_2).value, val);
            optional_DictionaryEntry_vector_i32::op_assign_DictionaryEntry_vector_i32_0(
                permanent_dict_candidate,
                t_1.live(),
            )
        };
    }
    mutated
}

pub unsafe fn CopyFromDictionaryEntry_0_vector_u8_optional_DictionaryEntry_vector_u8_ref(
    dict_entry: *const DictionaryEntry_vector_u8,
    prng: BitGenRef,
    val: *mut vector_u8,
    max_size: usize,
    permanent_dict_candidate: *mut optional_DictionaryEntry_vector_u8,
) -> bool {
    if vector_u8::size(&raw const (*dict_entry).value) > max_size {
        return false;
    }
    let position_hint = GetOrGuessPositionHint(
        (*dict_entry).position_hint,
        vector_u8::size(val).min(max_size.wrapping_sub(vector_u8::size(&raw const (*dict_entry).value))),
        prng,
    );
    let mutated = CopyPart_0_vector_u8(
        &raw const (*dict_entry).value,
        val,
        0,
        vector_u8::size(&raw const (*dict_entry).value),
        position_hint,
        max_size,
    );
    if mutated {
        {
            rt::temp!(t_1, DictionaryEntry_vector_u8);
            let v_2 = t_1.p();
            (*v_2).position_hint = optional_usize::__Cr_new_usize_ref_0_usize_ref_389_976c8(position_hint);
            vector_u8::ctor_vector_u8_ref(&raw mut (*v_2).value, val);
            optional_DictionaryEntry_vector_u8::op_assign_DictionaryEntry_vector_u8_0(
                permanent_dict_candidate,
                t_1.live(),
            )
        };
    }
    mutated
}

pub unsafe fn CopyFromDictionaryEntry_0_vector_u16_optional_DictionaryEntry_vector_u16_ref(
    dict_entry: *const DictionaryEntry_vector_u16,
    prng: BitGenRef,
    val: *mut __Cr_vector_u16_afb8d,
    max_size: usize,
    permanent_dict_candidate: *mut optional_DictionaryEntry_vector_u16,
) -> bool {
    if __Cr_vector_u16_afb8d::size(&raw const (*dict_entry).value) > max_size {
        return false;
    }
    let position_hint = GetOrGuessPositionHint(
        (*dict_entry).position_hint,
        __Cr_vector_u16_afb8d::size(val)
            .min(max_size.wrapping_sub(__Cr_vector_u16_afb8d::size(&raw const (*dict_entry).value))),
        prng,
    );
    let mutated = CopyPart_0_vector_u16(
        &raw const (*dict_entry).value,
        val,
        0,
        __Cr_vector_u16_afb8d::size(&raw const (*dict_entry).value),
        position_hint,
        max_size,
    );
    if mutated {
        {
            rt::temp!(t_1, DictionaryEntry_vector_u16);
            let v_2 = t_1.p();
            (*v_2).position_hint = optional_usize::__Cr_new_usize_ref_0_usize_ref_389_976c8(position_hint);
            __Cr_vector_u16_afb8d::ctor_vector_u16_ref(&raw mut (*v_2).value, val);
            optional_DictionaryEntry_vector_u16::op_assign_DictionaryEntry_vector_u16_0(
                permanent_dict_candidate,
                t_1.live(),
            )
        };
    }
    mutated
}

// Try to insert `dict_entry.value` to `val`:
// If `dict_entry` has a position hint, copy to that offset; otherwise,
// guess a position hint. Return the inserted-to position if mutation succeed,
// otherwise std::nullopt. Return true iff successfully mutated.
pub unsafe fn InsertFromDictionaryEntry_0_string(
    dict_entry: *const DictionaryEntry_string,
    prng: BitGenRef,
    val: *mut string,
    max_size: usize,
) -> bool {
    if string::size(val).wrapping_add(string::size(&raw const (*dict_entry).value)) > max_size {
        return false;
    }
    let position_hint = GetOrGuessPositionHint((*dict_entry).position_hint, string::size(val), prng);
    InsertPart_0_string(
        &raw const (*dict_entry).value,
        val,
        0,
        string::size(&raw const (*dict_entry).value),
        position_hint,
        max_size,
    )
}

pub unsafe fn InsertFromDictionaryEntry_0_vector_i32(
    dict_entry: *const DictionaryEntry_vector_i32,
    prng: BitGenRef,
    val: *mut vector_i32,
    max_size: usize,
) -> bool {
    if vector_i32::size(val).wrapping_add(vector_i32::size(&raw const (*dict_entry).value)) > max_size {
        return false;
    }
    let position_hint = GetOrGuessPositionHint((*dict_entry).position_hint, vector_i32::size(val), prng);
    InsertPart_0_vector_i32(
        &raw const (*dict_entry).value,
        val,
        0,
        vector_i32::size(&raw const (*dict_entry).value),
        position_hint,
        max_size,
    )
}

pub unsafe fn InsertFromDictionaryEntry_0_vector_u8(
    dict_entry: *const DictionaryEntry_vector_u8,
    prng: BitGenRef,
    val: *mut vector_u8,
    max_size: usize,
) -> bool {
    if vector_u8::size(val).wrapping_add(vector_u8::size(&raw const (*dict_entry).value)) > max_size {
        return false;
    }
    let position_hint = GetOrGuessPositionHint((*dict_entry).position_hint, vector_u8::size(val), prng);
    InsertPart_0_vector_u8(
        &raw const (*dict_entry).value,
        val,
        0,
        vector_u8::size(&raw const (*dict_entry).value),
        position_hint,
        max_size,
    )
}

pub unsafe fn InsertFromDictionaryEntry_0_vector_u16(
    dict_entry: *const DictionaryEntry_vector_u16,
    prng: BitGenRef,
    val: *mut __Cr_vector_u16_afb8d,
    max_size: usize,
) -> bool {
    if __Cr_vector_u16_afb8d::size(val).wrapping_add(__Cr_vector_u16_afb8d::size(&raw const (*dict_entry).value))
        > max_size
    {
        return false;
    }
    let position_hint = GetOrGuessPositionHint((*dict_entry).position_hint, __Cr_vector_u16_afb8d::size(val), prng);
    InsertPart_0_vector_u16(
        &raw const (*dict_entry).value,
        val,
        0,
        __Cr_vector_u16_afb8d::size(&raw const (*dict_entry).value),
        position_hint,
        max_size,
    )
}

// The same as above, but set `permanent_dict_candidate` iff successfully
// mutated.
pub unsafe fn InsertFromDictionaryEntry_0_string_optional_DictionaryEntry_string_ref(
    dict_entry: *const DictionaryEntry_string,
    prng: BitGenRef,
    val: *mut string,
    max_size: usize,
    permanent_dict_candidate: *mut optional_DictionaryEntry_string,
) -> bool {
    if string::size(val).wrapping_add(string::size(&raw const (*dict_entry).value)) > max_size {
        return false;
    }
    let position_hint = GetOrGuessPositionHint((*dict_entry).position_hint, string::size(val), prng);
    let mutated = InsertPart_0_string(
        &raw const (*dict_entry).value,
        val,
        0,
        string::size(&raw const (*dict_entry).value),
        position_hint,
        max_size,
    );
    if mutated {
        {
            rt::temp!(t_1, DictionaryEntry_string);
            let v_2 = t_1.p();
            (*v_2).position_hint = optional_usize::__Cr_new_usize_ref_0_usize_ref_389_976c8(position_hint);
            string::__Cr_ctor_string_ref_366d5(&raw mut (*v_2).value, val);
            optional_DictionaryEntry_string::op_assign_DictionaryEntry_string_0(permanent_dict_candidate, t_1.live())
        };
    }
    mutated
}

pub unsafe fn InsertFromDictionaryEntry_0_vector_i32_optional_DictionaryEntry_vector_i32_ref(
    dict_entry: *const DictionaryEntry_vector_i32,
    prng: BitGenRef,
    val: *mut vector_i32,
    max_size: usize,
    permanent_dict_candidate: *mut optional_DictionaryEntry_vector_i32,
) -> bool {
    if vector_i32::size(val).wrapping_add(vector_i32::size(&raw const (*dict_entry).value)) > max_size {
        return false;
    }
    let position_hint = GetOrGuessPositionHint((*dict_entry).position_hint, vector_i32::size(val), prng);
    let mutated = InsertPart_0_vector_i32(
        &raw const (*dict_entry).value,
        val,
        0,
        vector_i32::size(&raw const (*dict_entry).value),
        position_hint,
        max_size,
    );
    if mutated {
        {
            rt::temp!(t_1, DictionaryEntry_vector_i32);
            let v_2 = t_1.p();
            (*v_2).position_hint = optional_usize::__Cr_new_usize_ref_0_usize_ref_389_976c8(position_hint);
            vector_i32::ctor_vector_i32_ref(&raw mut (*v_2).value, val);
            optional_DictionaryEntry_vector_i32::op_assign_DictionaryEntry_vector_i32_0(
                permanent_dict_candidate,
                t_1.live(),
            )
        };
    }
    mutated
}

pub unsafe fn InsertFromDictionaryEntry_0_vector_u8_optional_DictionaryEntry_vector_u8_ref(
    dict_entry: *const DictionaryEntry_vector_u8,
    prng: BitGenRef,
    val: *mut vector_u8,
    max_size: usize,
    permanent_dict_candidate: *mut optional_DictionaryEntry_vector_u8,
) -> bool {
    if vector_u8::size(val).wrapping_add(vector_u8::size(&raw const (*dict_entry).value)) > max_size {
        return false;
    }
    let position_hint = GetOrGuessPositionHint((*dict_entry).position_hint, vector_u8::size(val), prng);
    let mutated = InsertPart_0_vector_u8(
        &raw const (*dict_entry).value,
        val,
        0,
        vector_u8::size(&raw const (*dict_entry).value),
        position_hint,
        max_size,
    );
    if mutated {
        {
            rt::temp!(t_1, DictionaryEntry_vector_u8);
            let v_2 = t_1.p();
            (*v_2).position_hint = optional_usize::__Cr_new_usize_ref_0_usize_ref_389_976c8(position_hint);
            vector_u8::ctor_vector_u8_ref(&raw mut (*v_2).value, val);
            optional_DictionaryEntry_vector_u8::op_assign_DictionaryEntry_vector_u8_0(
                permanent_dict_candidate,
                t_1.live(),
            )
        };
    }
    mutated
}

pub unsafe fn InsertFromDictionaryEntry_0_vector_u16_optional_DictionaryEntry_vector_u16_ref(
    dict_entry: *const DictionaryEntry_vector_u16,
    prng: BitGenRef,
    val: *mut __Cr_vector_u16_afb8d,
    max_size: usize,
    permanent_dict_candidate: *mut optional_DictionaryEntry_vector_u16,
) -> bool {
    if __Cr_vector_u16_afb8d::size(val).wrapping_add(__Cr_vector_u16_afb8d::size(&raw const (*dict_entry).value))
        > max_size
    {
        return false;
    }
    let position_hint = GetOrGuessPositionHint((*dict_entry).position_hint, __Cr_vector_u16_afb8d::size(val), prng);
    let mutated = InsertPart_0_vector_u16(
        &raw const (*dict_entry).value,
        val,
        0,
        __Cr_vector_u16_afb8d::size(&raw const (*dict_entry).value),
        position_hint,
        max_size,
    );
    if mutated {
        {
            rt::temp!(t_1, DictionaryEntry_vector_u16);
            let v_2 = t_1.p();
            (*v_2).position_hint = optional_usize::__Cr_new_usize_ref_0_usize_ref_389_976c8(position_hint);
            __Cr_vector_u16_afb8d::ctor_vector_u16_ref(&raw mut (*v_2).value, val);
            optional_DictionaryEntry_vector_u16::op_assign_DictionaryEntry_vector_u16_0(
                permanent_dict_candidate,
                t_1.live(),
            )
        };
    }
    mutated
}

pub unsafe fn ApplyDictionaryMutationAndSavePermanentCandidate_string(
    val: *mut string,
    entry: *const DictionaryEntry_string,
    mut prng: BitGenRef,
    permanent_dict_candidate: *mut optional_DictionaryEntry_string,
    mut max_size: usize,
) -> bool {
    let mut mutated: bool = false;
    internal_RunOne_Lambda_Lambda_BitGenRef_Lambda_Lambda_59_a0668(
        prng,
        ApplyDictionaryMutationAndSavePermanentCandidate_string_Lambda_191 {
            mutated: &raw mut mutated,
            entry,
            prng: &raw mut prng,
            val,
            max_size: &raw mut max_size,
            permanent_dict_candidate,
        },
        ApplyDictionaryMutationAndSavePermanentCandidate_string_Lambda_196 {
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
    entry: *const DictionaryEntry_vector_i32,
    mut prng: BitGenRef,
    permanent_dict_candidate: *mut optional_DictionaryEntry_vector_i32,
    mut max_size: usize,
) -> bool {
    let mut mutated: bool = false;
    internal_RunOne_Lambda_Lambda_BitGenRef_Lambda_Lambda_59_edc4d(
        prng,
        ApplyDictionaryMutationAndSavePermanentCandidate_vector_i32_Lambda_191 {
            mutated: &raw mut mutated,
            entry,
            prng: &raw mut prng,
            val,
            max_size: &raw mut max_size,
            permanent_dict_candidate,
        },
        ApplyDictionaryMutationAndSavePermanentCandidate_vector_i32_Lambda_196 {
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
    val: *mut vector_u8,
    entry: *const DictionaryEntry_vector_u8,
    mut prng: BitGenRef,
    permanent_dict_candidate: *mut optional_DictionaryEntry_vector_u8,
    mut max_size: usize,
) -> bool {
    let mut mutated: bool = false;
    internal_RunOne_Lambda_Lambda_BitGenRef_Lambda_Lambda_59_f83ac(
        prng,
        ApplyDictionaryMutationAndSavePermanentCandidate_vector_u8_Lambda_191 {
            mutated: &raw mut mutated,
            entry,
            prng: &raw mut prng,
            val,
            max_size: &raw mut max_size,
            permanent_dict_candidate,
        },
        ApplyDictionaryMutationAndSavePermanentCandidate_vector_u8_Lambda_196 {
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
    val: *mut __Cr_vector_u16_afb8d,
    entry: *const DictionaryEntry_vector_u16,
    mut prng: BitGenRef,
    permanent_dict_candidate: *mut optional_DictionaryEntry_vector_u16,
    mut max_size: usize,
) -> bool {
    let mut mutated: bool = false;
    internal_RunOne_Lambda_Lambda_BitGenRef_Lambda_Lambda_59_10b96(
        prng,
        ApplyDictionaryMutationAndSavePermanentCandidate_vector_u16_Lambda_191 {
            mutated: &raw mut mutated,
            entry,
            prng: &raw mut prng,
            val,
            max_size: &raw mut max_size,
            permanent_dict_candidate,
        },
        ApplyDictionaryMutationAndSavePermanentCandidate_vector_u16_Lambda_196 {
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
pub struct ApplyDictionaryMutationAndSavePermanentCandidate_vector_u8_Lambda_191 {
    pub mutated: *mut bool,
    pub entry: *const DictionaryEntry_vector_u8,
    pub prng: *mut BitGenRef,
    pub val: *mut vector_u8,
    pub max_size: *mut usize,
    pub permanent_dict_candidate: *mut optional_DictionaryEntry_vector_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApplyDictionaryMutationAndSavePermanentCandidate_vector_i32_Lambda_191 {
    pub mutated: *mut bool,
    pub entry: *const DictionaryEntry_vector_i32,
    pub prng: *mut BitGenRef,
    pub val: *mut vector_i32,
    pub max_size: *mut usize,
    pub permanent_dict_candidate: *mut optional_DictionaryEntry_vector_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApplyDictionaryMutationAndSavePermanentCandidate_vector_u16_Lambda_191 {
    pub mutated: *mut bool,
    pub entry: *const DictionaryEntry_vector_u16,
    pub prng: *mut BitGenRef,
    pub val: *mut __Cr_vector_u16_afb8d,
    pub max_size: *mut usize,
    pub permanent_dict_candidate: *mut optional_DictionaryEntry_vector_u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApplyDictionaryMutationAndSavePermanentCandidate_string_Lambda_191 {
    pub mutated: *mut bool,
    pub entry: *const DictionaryEntry_string,
    pub prng: *mut BitGenRef,
    pub val: *mut string,
    pub max_size: *mut usize,
    pub permanent_dict_candidate: *mut optional_DictionaryEntry_string,
}

impl ApplyDictionaryMutationAndSavePermanentCandidate_string_Lambda_191 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).mutated = CopyFromDictionaryEntry_0_string_optional_DictionaryEntry_string_ref(
            (*this).entry,
            *(*this).prng,
            (*this).val,
            *(*this).max_size,
            (*this).permanent_dict_candidate,
        );
    }
}

impl ApplyDictionaryMutationAndSavePermanentCandidate_vector_i32_Lambda_191 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).mutated = CopyFromDictionaryEntry_0_vector_i32_optional_DictionaryEntry_vector_i32_ref(
            (*this).entry,
            *(*this).prng,
            (*this).val,
            *(*this).max_size,
            (*this).permanent_dict_candidate,
        );
    }
}

impl ApplyDictionaryMutationAndSavePermanentCandidate_vector_u8_Lambda_191 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).mutated = CopyFromDictionaryEntry_0_vector_u8_optional_DictionaryEntry_vector_u8_ref(
            (*this).entry,
            *(*this).prng,
            (*this).val,
            *(*this).max_size,
            (*this).permanent_dict_candidate,
        );
    }
}

impl ApplyDictionaryMutationAndSavePermanentCandidate_vector_u16_Lambda_191 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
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
pub struct ApplyDictionaryMutationAndSavePermanentCandidate_vector_u8_Lambda_196 {
    pub mutated: *mut bool,
    pub entry: *const DictionaryEntry_vector_u8,
    pub prng: *mut BitGenRef,
    pub val: *mut vector_u8,
    pub max_size: *mut usize,
    pub permanent_dict_candidate: *mut optional_DictionaryEntry_vector_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApplyDictionaryMutationAndSavePermanentCandidate_vector_i32_Lambda_196 {
    pub mutated: *mut bool,
    pub entry: *const DictionaryEntry_vector_i32,
    pub prng: *mut BitGenRef,
    pub val: *mut vector_i32,
    pub max_size: *mut usize,
    pub permanent_dict_candidate: *mut optional_DictionaryEntry_vector_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApplyDictionaryMutationAndSavePermanentCandidate_vector_u16_Lambda_196 {
    pub mutated: *mut bool,
    pub entry: *const DictionaryEntry_vector_u16,
    pub prng: *mut BitGenRef,
    pub val: *mut __Cr_vector_u16_afb8d,
    pub max_size: *mut usize,
    pub permanent_dict_candidate: *mut optional_DictionaryEntry_vector_u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApplyDictionaryMutationAndSavePermanentCandidate_string_Lambda_196 {
    pub mutated: *mut bool,
    pub entry: *const DictionaryEntry_string,
    pub prng: *mut BitGenRef,
    pub val: *mut string,
    pub max_size: *mut usize,
    pub permanent_dict_candidate: *mut optional_DictionaryEntry_string,
}

impl ApplyDictionaryMutationAndSavePermanentCandidate_string_Lambda_196 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).mutated = InsertFromDictionaryEntry_0_string_optional_DictionaryEntry_string_ref(
            (*this).entry,
            *(*this).prng,
            (*this).val,
            *(*this).max_size,
            (*this).permanent_dict_candidate,
        );
    }
}

impl ApplyDictionaryMutationAndSavePermanentCandidate_vector_i32_Lambda_196 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).mutated = InsertFromDictionaryEntry_0_vector_i32_optional_DictionaryEntry_vector_i32_ref(
            (*this).entry,
            *(*this).prng,
            (*this).val,
            *(*this).max_size,
            (*this).permanent_dict_candidate,
        );
    }
}

impl ApplyDictionaryMutationAndSavePermanentCandidate_vector_u8_Lambda_196 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).mutated = InsertFromDictionaryEntry_0_vector_u8_optional_DictionaryEntry_vector_u8_ref(
            (*this).entry,
            *(*this).prng,
            (*this).val,
            *(*this).max_size,
            (*this).permanent_dict_candidate,
        );
    }
}

impl ApplyDictionaryMutationAndSavePermanentCandidate_vector_u16_Lambda_196 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).mutated = InsertFromDictionaryEntry_0_vector_u16_optional_DictionaryEntry_vector_u16_ref(
            (*this).entry,
            *(*this).prng,
            (*this).val,
            *(*this).max_size,
            (*this).permanent_dict_candidate,
        );
    }
}

// Replace or insert the dictionary contents to position hints.
pub unsafe fn MemoryDictionaryMutation_string(
    val: *mut string,
    mut prng: BitGenRef,
    cmp_tables: *const TablesOfRecentCompares,
    temporary_dict: *mut ContainerDictionary_string,
    manual_dict: *mut ContainerDictionary_string,
    permanent_dict: *mut ContainerDictionary_string,
    permanent_dict_candidate: *mut optional_DictionaryEntry_string,
    mut max_size: usize,
) -> bool {
    let mut mutated: bool = false;
    let can_use_manual_dictionary: bool = !ContainerDictionary_string::IsEmpty(manual_dict);
    let can_use_temporary_dictionary: bool = !ContainerDictionary_string::IsEmpty(temporary_dict);
    let can_use_permanent_dictionary: bool = !ContainerDictionary_string::IsEmpty(permanent_dict);
    let dictionary_action_count: i32 = (can_use_manual_dictionary as i32)
        .wrapping_add(can_use_temporary_dictionary as i32)
        .wrapping_add(can_use_permanent_dictionary as i32)
        .wrapping_add(if cmp_tables.is_null() { 0 } else { 1 });
    let mut dictionary_action = Uniform_i32_BitGenRef_ref(&raw mut prng, 0, dictionary_action_count);
    if can_use_temporary_dictionary && {
        let v_1 = dictionary_action;
        dictionary_action = v_1.wrapping_sub(1);
        v_1
    } == 0
    {
        mutated = ApplyDictionaryMutationAndSavePermanentCandidate_string(
            val,
            ContainerDictionary_string::GetRandomSavedEntry(temporary_dict, prng),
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
            ContainerDictionary_string::GetRandomSavedEntry(manual_dict, prng),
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
        internal_RunOne_Lambda_Lambda_BitGenRef_Lambda_Lambda_59_5c936(
            prng,
            MemoryDictionaryMutation_string_Lambda_235 {
                mutated: &raw mut mutated,
                permanent_dict,
                prng: &raw mut prng,
                val,
                max_size: &raw mut max_size,
            },
            MemoryDictionaryMutation_string_Lambda_240 {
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
        ContainerDictionary_string::GetRandomTORCEntry(&raw mut dictionary_entry, val, prng, cmp_tables);
        let _dictionary_entry = rt::guard(&raw mut dictionary_entry);
        if __optional_storage_base_DictionaryEntry_string::has_value(
            &raw const dictionary_entry.base.base.base.base.base,
        ) {
            mutated = ApplyDictionaryMutationAndSavePermanentCandidate_string(
                val,
                optional_DictionaryEntry_string::op_deref(&raw mut dictionary_entry),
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
    temporary_dict: *mut ContainerDictionary_vector_i32,
    manual_dict: *mut ContainerDictionary_vector_i32,
    permanent_dict: *mut ContainerDictionary_vector_i32,
    permanent_dict_candidate: *mut optional_DictionaryEntry_vector_i32,
    mut max_size: usize,
) -> bool {
    let mut mutated: bool = false;
    let can_use_manual_dictionary: bool = !ContainerDictionary_vector_i32::IsEmpty(manual_dict);
    let can_use_temporary_dictionary: bool = !ContainerDictionary_vector_i32::IsEmpty(temporary_dict);
    let can_use_permanent_dictionary: bool = !ContainerDictionary_vector_i32::IsEmpty(permanent_dict);
    let dictionary_action_count: i32 = (can_use_manual_dictionary as i32)
        .wrapping_add(can_use_temporary_dictionary as i32)
        .wrapping_add(can_use_permanent_dictionary as i32)
        .wrapping_add(if cmp_tables.is_null() { 0 } else { 1 });
    let mut dictionary_action = Uniform_i32_BitGenRef_ref(&raw mut prng, 0, dictionary_action_count);
    if can_use_temporary_dictionary && {
        let v_1 = dictionary_action;
        dictionary_action = v_1.wrapping_sub(1);
        v_1
    } == 0
    {
        mutated = ApplyDictionaryMutationAndSavePermanentCandidate_vector_i32(
            val,
            ContainerDictionary_vector_i32::GetRandomSavedEntry(temporary_dict, prng),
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
            ContainerDictionary_vector_i32::GetRandomSavedEntry(manual_dict, prng),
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
        internal_RunOne_Lambda_Lambda_BitGenRef_Lambda_Lambda_59_cb9b6(
            prng,
            MemoryDictionaryMutation_vector_i32_Lambda_235 {
                mutated: &raw mut mutated,
                permanent_dict,
                prng: &raw mut prng,
                val,
                max_size: &raw mut max_size,
            },
            MemoryDictionaryMutation_vector_i32_Lambda_240 {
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
        ContainerDictionary_vector_i32::GetRandomTORCEntry(&raw mut dictionary_entry, val, prng, cmp_tables);
        let _dictionary_entry = rt::guard(&raw mut dictionary_entry);
        if __optional_storage_base_DictionaryEntry_vector_i32::has_value(
            &raw const dictionary_entry.base.base.base.base.base,
        ) {
            mutated = ApplyDictionaryMutationAndSavePermanentCandidate_vector_i32(
                val,
                optional_DictionaryEntry_vector_i32::op_deref(&raw mut dictionary_entry),
                prng,
                permanent_dict_candidate,
                max_size,
            );
        }
    }
    mutated
}

pub unsafe fn MemoryDictionaryMutation_vector_u8(
    val: *mut vector_u8,
    mut prng: BitGenRef,
    cmp_tables: *const TablesOfRecentCompares,
    temporary_dict: *mut ContainerDictionary_vector_u8,
    manual_dict: *mut ContainerDictionary_vector_u8,
    permanent_dict: *mut ContainerDictionary_vector_u8,
    permanent_dict_candidate: *mut optional_DictionaryEntry_vector_u8,
    mut max_size: usize,
) -> bool {
    let mut mutated: bool = false;
    let can_use_manual_dictionary: bool = !ContainerDictionary_vector_u8::IsEmpty(manual_dict);
    let can_use_temporary_dictionary: bool = !ContainerDictionary_vector_u8::IsEmpty(temporary_dict);
    let can_use_permanent_dictionary: bool = !ContainerDictionary_vector_u8::IsEmpty(permanent_dict);
    let dictionary_action_count: i32 = (can_use_manual_dictionary as i32)
        .wrapping_add(can_use_temporary_dictionary as i32)
        .wrapping_add(can_use_permanent_dictionary as i32)
        .wrapping_add(if cmp_tables.is_null() { 0 } else { 1 });
    let mut dictionary_action = Uniform_i32_BitGenRef_ref(&raw mut prng, 0, dictionary_action_count);
    if can_use_temporary_dictionary && {
        let v_1 = dictionary_action;
        dictionary_action = v_1.wrapping_sub(1);
        v_1
    } == 0
    {
        mutated = ApplyDictionaryMutationAndSavePermanentCandidate_vector_u8(
            val,
            ContainerDictionary_vector_u8::GetRandomSavedEntry(temporary_dict, prng),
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
            ContainerDictionary_vector_u8::GetRandomSavedEntry(manual_dict, prng),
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
        internal_RunOne_Lambda_Lambda_BitGenRef_Lambda_Lambda_59_2f932(
            prng,
            MemoryDictionaryMutation_vector_u8_Lambda_235 {
                mutated: &raw mut mutated,
                permanent_dict,
                prng: &raw mut prng,
                val,
                max_size: &raw mut max_size,
            },
            MemoryDictionaryMutation_vector_u8_Lambda_240 {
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
        ContainerDictionary_vector_u8::GetRandomTORCEntry(&raw mut dictionary_entry, val, prng, cmp_tables);
        let _dictionary_entry = rt::guard(&raw mut dictionary_entry);
        if __optional_storage_base_DictionaryEntry_vector_u8::has_value(
            &raw const dictionary_entry.base.base.base.base.base,
        ) {
            mutated = ApplyDictionaryMutationAndSavePermanentCandidate_vector_u8(
                val,
                optional_DictionaryEntry_vector_u8::op_deref(&raw mut dictionary_entry),
                prng,
                permanent_dict_candidate,
                max_size,
            );
        }
    }
    mutated
}

pub unsafe fn MemoryDictionaryMutation_vector_u16(
    val: *mut __Cr_vector_u16_afb8d,
    mut prng: BitGenRef,
    cmp_tables: *const TablesOfRecentCompares,
    temporary_dict: *mut ContainerDictionary_vector_u16,
    manual_dict: *mut ContainerDictionary_vector_u16,
    permanent_dict: *mut ContainerDictionary_vector_u16,
    permanent_dict_candidate: *mut optional_DictionaryEntry_vector_u16,
    mut max_size: usize,
) -> bool {
    let mut mutated: bool = false;
    let can_use_manual_dictionary: bool = !ContainerDictionary_vector_u16::IsEmpty(manual_dict);
    let can_use_temporary_dictionary: bool = !ContainerDictionary_vector_u16::IsEmpty(temporary_dict);
    let can_use_permanent_dictionary: bool = !ContainerDictionary_vector_u16::IsEmpty(permanent_dict);
    let dictionary_action_count: i32 = (can_use_manual_dictionary as i32)
        .wrapping_add(can_use_temporary_dictionary as i32)
        .wrapping_add(can_use_permanent_dictionary as i32)
        .wrapping_add(if cmp_tables.is_null() { 0 } else { 1 });
    let mut dictionary_action = Uniform_i32_BitGenRef_ref(&raw mut prng, 0, dictionary_action_count);
    if can_use_temporary_dictionary && {
        let v_1 = dictionary_action;
        dictionary_action = v_1.wrapping_sub(1);
        v_1
    } == 0
    {
        mutated = ApplyDictionaryMutationAndSavePermanentCandidate_vector_u16(
            val,
            ContainerDictionary_vector_u16::GetRandomSavedEntry(temporary_dict, prng),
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
            ContainerDictionary_vector_u16::GetRandomSavedEntry(manual_dict, prng),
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
        internal_RunOne_Lambda_Lambda_BitGenRef_Lambda_Lambda_59_6c49a(
            prng,
            MemoryDictionaryMutation_vector_u16_Lambda_235 {
                mutated: &raw mut mutated,
                permanent_dict,
                prng: &raw mut prng,
                val,
                max_size: &raw mut max_size,
            },
            MemoryDictionaryMutation_vector_u16_Lambda_240 {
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
        ContainerDictionary_vector_u16::GetRandomTORCEntry(&raw mut dictionary_entry, val, prng, cmp_tables);
        let _dictionary_entry = rt::guard(&raw mut dictionary_entry);
        if __optional_storage_base_DictionaryEntry_vector_u16::has_value(
            &raw const dictionary_entry.base.base.base.base.base,
        ) {
            mutated = ApplyDictionaryMutationAndSavePermanentCandidate_vector_u16(
                val,
                optional_DictionaryEntry_vector_u16::op_deref(&raw mut dictionary_entry),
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
pub struct MemoryDictionaryMutation_vector_u8_Lambda_235 {
    pub mutated: *mut bool,
    pub permanent_dict: *mut ContainerDictionary_vector_u8,
    pub prng: *mut BitGenRef,
    pub val: *mut vector_u8,
    pub max_size: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryDictionaryMutation_string_Lambda_235 {
    pub mutated: *mut bool,
    pub permanent_dict: *mut ContainerDictionary_string,
    pub prng: *mut BitGenRef,
    pub val: *mut string,
    pub max_size: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryDictionaryMutation_vector_u16_Lambda_235 {
    pub mutated: *mut bool,
    pub permanent_dict: *mut ContainerDictionary_vector_u16,
    pub prng: *mut BitGenRef,
    pub val: *mut __Cr_vector_u16_afb8d,
    pub max_size: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryDictionaryMutation_vector_i32_Lambda_235 {
    pub mutated: *mut bool,
    pub permanent_dict: *mut ContainerDictionary_vector_i32,
    pub prng: *mut BitGenRef,
    pub val: *mut vector_i32,
    pub max_size: *mut usize,
}

impl MemoryDictionaryMutation_string_Lambda_235 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).mutated = CopyFromDictionaryEntry_0_string(
            ContainerDictionary_string::GetRandomSavedEntry((*this).permanent_dict, *(*this).prng),
            *(*this).prng,
            (*this).val,
            *(*this).max_size,
        );
    }
}

impl MemoryDictionaryMutation_vector_i32_Lambda_235 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).mutated = CopyFromDictionaryEntry_0_vector_i32(
            ContainerDictionary_vector_i32::GetRandomSavedEntry((*this).permanent_dict, *(*this).prng),
            *(*this).prng,
            (*this).val,
            *(*this).max_size,
        );
    }
}

impl MemoryDictionaryMutation_vector_u8_Lambda_235 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).mutated = CopyFromDictionaryEntry_0_vector_u8(
            ContainerDictionary_vector_u8::GetRandomSavedEntry((*this).permanent_dict, *(*this).prng),
            *(*this).prng,
            (*this).val,
            *(*this).max_size,
        );
    }
}

impl MemoryDictionaryMutation_vector_u16_Lambda_235 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).mutated = CopyFromDictionaryEntry_0_vector_u16(
            ContainerDictionary_vector_u16::GetRandomSavedEntry((*this).permanent_dict, *(*this).prng),
            *(*this).prng,
            (*this).val,
            *(*this).max_size,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryDictionaryMutation_vector_u8_Lambda_240 {
    pub mutated: *mut bool,
    pub permanent_dict: *mut ContainerDictionary_vector_u8,
    pub prng: *mut BitGenRef,
    pub val: *mut vector_u8,
    pub max_size: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryDictionaryMutation_string_Lambda_240 {
    pub mutated: *mut bool,
    pub permanent_dict: *mut ContainerDictionary_string,
    pub prng: *mut BitGenRef,
    pub val: *mut string,
    pub max_size: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryDictionaryMutation_vector_u16_Lambda_240 {
    pub mutated: *mut bool,
    pub permanent_dict: *mut ContainerDictionary_vector_u16,
    pub prng: *mut BitGenRef,
    pub val: *mut __Cr_vector_u16_afb8d,
    pub max_size: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryDictionaryMutation_vector_i32_Lambda_240 {
    pub mutated: *mut bool,
    pub permanent_dict: *mut ContainerDictionary_vector_i32,
    pub prng: *mut BitGenRef,
    pub val: *mut vector_i32,
    pub max_size: *mut usize,
}

impl MemoryDictionaryMutation_string_Lambda_240 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).mutated = InsertFromDictionaryEntry_0_string(
            ContainerDictionary_string::GetRandomSavedEntry((*this).permanent_dict, *(*this).prng),
            *(*this).prng,
            (*this).val,
            *(*this).max_size,
        );
    }
}

impl MemoryDictionaryMutation_vector_i32_Lambda_240 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).mutated = InsertFromDictionaryEntry_0_vector_i32(
            ContainerDictionary_vector_i32::GetRandomSavedEntry((*this).permanent_dict, *(*this).prng),
            *(*this).prng,
            (*this).val,
            *(*this).max_size,
        );
    }
}

impl MemoryDictionaryMutation_vector_u8_Lambda_240 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).mutated = InsertFromDictionaryEntry_0_vector_u8(
            ContainerDictionary_vector_u8::GetRandomSavedEntry((*this).permanent_dict, *(*this).prng),
            *(*this).prng,
            (*this).val,
            *(*this).max_size,
        );
    }
}

impl MemoryDictionaryMutation_vector_u16_Lambda_240 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).mutated = InsertFromDictionaryEntry_0_vector_u16(
            ContainerDictionary_vector_u16::GetRandomSavedEntry((*this).permanent_dict, *(*this).prng),
            *(*this).prng,
            (*this).val,
            *(*this).max_size,
        );
    }
}

// Randomly erases a contiguous chunk of at least 1 and at most half the
// elements in `val`. The chunk's size is sampled from a distribution that makes
// smaller chunks more likely. The final size of `val` will be at least
// `min_size`.
pub unsafe fn EraseRandomChunk_string(val: *mut string, mut prng: BitGenRef, min_size: usize) {
    if string::size(val) <= min_size {
        return;
    }
    let min_final_size: usize = min_size.max(string::size(val) / 2);
    let chunk_size: usize = if min_final_size.wrapping_add(1) == string::size(val) {
        1
    } else {
        1usize.wrapping_add(Zipf_usize_BitGenRef_ref(
            &raw mut prng,
            string::size(val).wrapping_sub(min_final_size).wrapping_sub(1),
            2.0,
            1.0,
        ))
    };
    let chunk_offset = ChooseOffset(string::size(val).wrapping_sub(chunk_size).wrapping_add(1), prng);
    let it_start = next___wrap_iter_i8_ptr_0(string::begin(val), chunk_offset as isize);
    let it_end = next___wrap_iter_i8_ptr_0(it_start, chunk_size as isize);
    string::erase___wrap_iter_const_i8_ptr(
        val,
        __wrap_iter_const_i8_ptr::new_i8_ptr_0(it_start),
        __wrap_iter_const_i8_ptr::new_i8_ptr_0(it_end),
    );
}

pub unsafe fn EraseRandomChunk_vector_i32(val: *mut vector_i32, mut prng: BitGenRef, min_size: usize) {
    if vector_i32::size(val) <= min_size {
        return;
    }
    let min_final_size: usize = min_size.max(vector_i32::size(val) / 2);
    let chunk_size: usize = if min_final_size.wrapping_add(1) == vector_i32::size(val) {
        1
    } else {
        1usize.wrapping_add(Zipf_usize_BitGenRef_ref(
            &raw mut prng,
            vector_i32::size(val).wrapping_sub(min_final_size).wrapping_sub(1),
            2.0,
            1.0,
        ))
    };
    let chunk_offset = ChooseOffset(vector_i32::size(val).wrapping_sub(chunk_size).wrapping_add(1), prng);
    let it_start = next___wrap_iter_i32_ptr_0(vector_i32::begin(val), chunk_offset as isize);
    let it_end = next___wrap_iter_i32_ptr_0(it_start, chunk_size as isize);
    vector_i32::erase___wrap_iter_const_i32_ptr(
        val,
        __wrap_iter_const_i32_ptr::new_i32_ptr_0(it_start),
        __wrap_iter_const_i32_ptr::new_i32_ptr_0(it_end),
    );
}

pub unsafe fn EraseRandomChunk_vector_u8(val: *mut vector_u8, mut prng: BitGenRef, min_size: usize) {
    if vector_u8::size(val) <= min_size {
        return;
    }
    let min_final_size: usize = min_size.max(vector_u8::size(val) / 2);
    let chunk_size: usize = if min_final_size.wrapping_add(1) == vector_u8::size(val) {
        1
    } else {
        1usize.wrapping_add(Zipf_usize_BitGenRef_ref(
            &raw mut prng,
            vector_u8::size(val).wrapping_sub(min_final_size).wrapping_sub(1),
            2.0,
            1.0,
        ))
    };
    let chunk_offset = ChooseOffset(vector_u8::size(val).wrapping_sub(chunk_size).wrapping_add(1), prng);
    let it_start = next___wrap_iter_u8_ptr_0(vector_u8::begin(val), chunk_offset as isize);
    let it_end = next___wrap_iter_u8_ptr_0(it_start, chunk_size as isize);
    vector_u8::erase(
        val,
        __wrap_iter_const_u8_ptr::new_u8_ptr_0(it_start),
        __wrap_iter_const_u8_ptr::new_u8_ptr_0(it_end),
    );
}

pub unsafe fn EraseRandomChunk_vector_u16(val: *mut __Cr_vector_u16_afb8d, mut prng: BitGenRef, min_size: usize) {
    if __Cr_vector_u16_afb8d::size(val) <= min_size {
        return;
    }
    let min_final_size: usize = min_size.max(__Cr_vector_u16_afb8d::size(val) / 2);
    let chunk_size: usize = if min_final_size.wrapping_add(1) == __Cr_vector_u16_afb8d::size(val) {
        1
    } else {
        1usize.wrapping_add(Zipf_usize_BitGenRef_ref(
            &raw mut prng,
            __Cr_vector_u16_afb8d::size(val).wrapping_sub(min_final_size).wrapping_sub(1),
            2.0,
            1.0,
        ))
    };
    let chunk_offset = ChooseOffset(__Cr_vector_u16_afb8d::size(val).wrapping_sub(chunk_size).wrapping_add(1), prng);
    let it_start = next___wrap_iter_u16_ptr_0(__Cr_vector_u16_afb8d::begin(val), chunk_offset as isize);
    let it_end = next___wrap_iter_u16_ptr_0(it_start, chunk_size as isize);
    __Cr_vector_u16_afb8d::erase(
        val,
        __Cr___wrap_iter_const_u16_ptr_b8fd7::new_u16_ptr_0(it_start),
        __Cr___wrap_iter_const_u16_ptr_b8fd7::new_u16_ptr_0(it_end),
    );
}

// Inserts a chunk consisting of `new_element_val` at a random position in
// `val`. The chunk's size is sampled from a distribution so that the
// final size of `val` is between `val.size() + 1` and `max_size`, with smaller
// chunks being more likely.
pub unsafe fn InsertRandomChunk_string_i8(val: *mut string, mut prng: BitGenRef, max_size: usize, new_element_val: i8) {
    if string::size(val) >= max_size {
        return;
    }
    let mut chunk_size: usize = if string::size(val).wrapping_add(1) == max_size {
        1
    } else {
        1usize.wrapping_add(Zipf_usize_BitGenRef_ref(
            &raw mut prng,
            max_size.wrapping_sub(string::size(val)).wrapping_sub(1),
            2.0,
            1.0,
        ))
    };
    let chunk_offset = ChooseOffset(string::size(val).wrapping_add(1), prng);
    while {
        let v_1 = chunk_size;
        chunk_size = v_1.wrapping_sub(1);
        v_1
    } != 0
    {
        string::insert___wrap_iter_const_i8_ptr(
            val,
            __wrap_iter_const_i8_ptr::new_i8_ptr_0(next___wrap_iter_i8_ptr_0(
                string::begin(val),
                chunk_offset as isize,
            )),
            new_element_val,
        );
    }
}

pub unsafe fn InsertRandomChunk_vector_i32_i32(
    val: *mut vector_i32,
    mut prng: BitGenRef,
    max_size: usize,
    new_element_val: i32,
) {
    if vector_i32::size(val) >= max_size {
        return;
    }
    let mut chunk_size: usize = if vector_i32::size(val).wrapping_add(1) == max_size {
        1
    } else {
        1usize.wrapping_add(Zipf_usize_BitGenRef_ref(
            &raw mut prng,
            max_size.wrapping_sub(vector_i32::size(val)).wrapping_sub(1),
            2.0,
            1.0,
        ))
    };
    let chunk_offset = ChooseOffset(vector_i32::size(val).wrapping_add(1), prng);
    while {
        let v_1 = chunk_size;
        chunk_size = v_1.wrapping_sub(1);
        v_1
    } != 0
    {
        vector_i32::__Cr_insert___wrap_iter_const_i32_ptr_i32_ref_7bb72(
            val,
            __wrap_iter_const_i32_ptr::new_i32_ptr_0(next___wrap_iter_i32_ptr_0(
                vector_i32::begin(val),
                chunk_offset as isize,
            )),
            &raw const new_element_val,
        );
    }
}

pub unsafe fn InsertRandomChunk_vector_u8_u8(
    val: *mut vector_u8,
    mut prng: BitGenRef,
    max_size: usize,
    new_element_val: u8,
) {
    if vector_u8::size(val) >= max_size {
        return;
    }
    let mut chunk_size: usize = if vector_u8::size(val).wrapping_add(1) == max_size {
        1
    } else {
        1usize.wrapping_add(Zipf_usize_BitGenRef_ref(
            &raw mut prng,
            max_size.wrapping_sub(vector_u8::size(val)).wrapping_sub(1),
            2.0,
            1.0,
        ))
    };
    let chunk_offset = ChooseOffset(vector_u8::size(val).wrapping_add(1), prng);
    while {
        let v_1 = chunk_size;
        chunk_size = v_1.wrapping_sub(1);
        v_1
    } != 0
    {
        vector_u8::__Cr_insert___wrap_iter_const_u8_ptr_u8_ref_ec824(
            val,
            __wrap_iter_const_u8_ptr::new_u8_ptr_0(next___wrap_iter_u8_ptr_0(
                vector_u8::begin(val),
                chunk_offset as isize,
            )),
            &raw const new_element_val,
        );
    }
}

pub unsafe fn InsertRandomChunk_vector_u16_u16(
    val: *mut __Cr_vector_u16_afb8d,
    mut prng: BitGenRef,
    max_size: usize,
    new_element_val: u16,
) {
    if __Cr_vector_u16_afb8d::size(val) >= max_size {
        return;
    }
    let mut chunk_size: usize = if __Cr_vector_u16_afb8d::size(val).wrapping_add(1) == max_size {
        1
    } else {
        1usize.wrapping_add(Zipf_usize_BitGenRef_ref(
            &raw mut prng,
            max_size.wrapping_sub(__Cr_vector_u16_afb8d::size(val)).wrapping_sub(1),
            2.0,
            1.0,
        ))
    };
    let chunk_offset = ChooseOffset(__Cr_vector_u16_afb8d::size(val).wrapping_add(1), prng);
    while {
        let v_1 = chunk_size;
        chunk_size = v_1.wrapping_sub(1);
        v_1
    } != 0
    {
        __Cr_vector_u16_afb8d::__Cr_insert___wrap_iter_const_u16_ptr_u16_ref_c2b17(
            val,
            __Cr___wrap_iter_const_u16_ptr_b8fd7::new_u16_ptr_0(next___wrap_iter_u16_ptr_0(
                __Cr_vector_u16_afb8d::begin(val),
                chunk_offset as isize,
            )),
            &raw const new_element_val,
        );
    }
}
