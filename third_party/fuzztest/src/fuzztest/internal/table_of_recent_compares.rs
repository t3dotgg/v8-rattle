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
// From third_party/fuzztest/src/fuzztest/internal/table_of_recent_compares.h

use crate::lib::__algorithm::copy::__Cr_copy_T_T_T_128_8d363;
use crate::lib::__iterator::back_insert_iterator::back_inserter;
use crate::lib::__iterator::wrap_iter::{
    __Cr_op_eq_T_T_1f82b, __Cr_op_sub_T_T_218_d2053, __wrap_iter, __wrap_iter_const_DictionaryEntry_string_ptr,
};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{
    __Cr___optional_destruct_base_85709, __Cr___optional_move_base_b371d, __Cr_optional_15d95, __Cr_optional_695cf,
    optional_DictionaryEntry_string, optional_DictionaryEntry_vector_i32, optional_DictionaryEntry_vector_u16,
    optional_DictionaryEntry_vector_u8,
};
use crate::lib::__split_buffer::__Cr___split_buffer_03b59;
use crate::lib::__vector::vector::{
    __Cr_vector_a38e9, vector_BigO, vector_DictionaryEntry_string, vector_DictionaryEntry_vector_i32,
    vector_DictionaryEntry_vector_u16, vector_DictionaryEntry_vector_u8, vector_ElementOfImplCorpusType, vector_JsType,
    vector__ConstructTransaction, vector_i32, vector_i8, vector_u16,
};
use crate::lib::array::{
    __Cr_array_b7f31, array_CompareEntry_1024, array_CompareEntry_2048, array_CompareEntry_4096, array_CompareEntry_512,
};
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::{basic_string, op_eq_i8_char_traits_i8_allocator_i8_string_ref};
use crate::lib::third_party::abseil_cpp::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::third_party::abseil_cpp::absl::random::distributions::{
    Bernoulli_BitGenRef_ref, Uniform_i32_BitGenRef_ref, Uniform_usize_BitGenRef_ref,
};
use crate::test_::unittests::copies::lib::__algorithm::copy::{copy_const_i8_ptr_dcd2, copy_const_u8_ptr_8c4c};
use crate::test_::unittests::copies::lib::__algorithm::search::{search_295e, search_554e, search_c547, search_d87c};
use crate::test_::unittests::copies::lib::__optional::comparison::op_eq_usize_usize_0_optional_usize_ref;
use crate::test_::unittests::copies::lib::__vector::comparison::op_eq_u8_allocator_u8;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{
    FlatHashSetPolicy, FlatHashSetPolicy_DictionaryEntry_string, flat_hash_set_1d07, flat_hash_set_a819,
    flat_hash_set_c918, flat_hash_set_d0ad, flat_hash_set_u16_Hash_u16_5a9f, flat_hash_set_u32_Hash_u32_99f8,
    flat_hash_set_u8_Hash_u8_e5c9,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_raw_hash_set_60269, raw_hash_set_939e, raw_hash_set_9456, raw_hash_set_ea0c,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{HashStateBase_MixingHashState, MixingHashState};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryEntry<ContainerT> {
    /// Index to insert this entry.
    pub position_hint: __Cr_optional_15d95<usize>,
    /// Entry content.
    pub value: ContainerT,
}

impl rt::Destroy for DictionaryEntry<basic_string<i8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut DictionaryEntry<basic_string<i8>>) {
        DictionaryEntry::<basic_string<i8>>::internal_dtor_a576f(this)
    }
}

impl DictionaryEntry<basic_string<i8>> {
    #[inline]
    pub unsafe fn internal_ctor_DictionaryEntry_string_ref_ae5bf(this: *mut Self, p1: *const Self) {
        (*this).position_hint = (*p1).position_hint;
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).value, &raw const (*p1).value);
    }

    #[inline]
    pub unsafe fn internal_ctor_DictionaryEntry_string_ref_722f1(this: *mut Self, p1: *mut Self) {
        (*this).position_hint = (*p1).position_hint;
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).value, &raw mut (*p1).value);
    }

    #[inline]
    pub unsafe fn internal_op_assign_DictionaryEntry_string_ref_61846(this: *mut Self, p1: *const Self) -> *mut Self {
        (*this).position_hint = (*p1).position_hint;
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*this).value, &raw const (*p1).value);
        this
    }

    #[inline]
    pub unsafe fn internal_op_assign_DictionaryEntry_string_ref_ce695(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).position_hint = (*p1).position_hint;
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*this).value, &raw mut (*p1).value);
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_a576f(this: *mut Self) { <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).value); }
}

impl rt::Destroy for DictionaryEntry<vector_i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut DictionaryEntry<vector_i32>) {
        DictionaryEntry::<vector_i32>::internal_dtor_bced5(this)
    }
}

impl<T: Copy> DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>> {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            position_hint: (*p1).position_hint,
            value: __Cr_vector_a38e9::<T, allocator<T>>::__Cr_new_T_8c437(&raw mut (*p1).value),
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self)
    where
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
    {
        (*this).position_hint = (*p1).position_hint;
        __Cr_vector_a38e9::<T, allocator<T>>::__Cr_ctor_T_b7b0f(&raw mut (*this).value, &raw const (*p1).value);
    }

    #[inline]
    pub unsafe fn internal_op_assign_T_fefcd(this: *mut Self, p1: *const Self) -> *mut Self
    where
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
    {
        (*this).position_hint = (*p1).position_hint;
        __Cr_vector_a38e9::<T, allocator<T>>::__Cr_op_assign_T_d372b(&raw mut (*this).value, &raw const (*p1).value);
        this
    }

    #[inline]
    pub unsafe fn internal_op_assign_T_03acb(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).position_hint = (*p1).position_hint;
        __Cr_vector_a38e9::<T, allocator<T>>::__Cr_op_assign_T_3184f(&raw mut (*this).value, &raw mut (*p1).value);
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_bced5(this: *mut Self) {
        __Cr_vector_a38e9::<T, allocator<T>>::__Cr_dtor_6810b(&raw mut (*this).value);
    }
}

impl rt::Destroy for DictionaryEntry<vector_JsType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut DictionaryEntry<vector_JsType>) {
        DictionaryEntry::<vector_JsType>::internal_dtor_bced5(this)
    }
}

impl DictionaryEntry<vector_JsType> {
    #[inline]
    pub unsafe fn ctor_DictionaryEntry_vector_u8_ref(this: *mut Self, p1: *const Self) {
        (*this).position_hint = (*p1).position_hint;
        vector_JsType::__Cr_ctor_T_02379(&raw mut (*this).value, &raw const (*p1).value);
    }

    #[inline]
    pub unsafe fn op_assign_DictionaryEntry_vector_u8_ref(this: *mut Self, p1: *const Self) -> *mut Self {
        (*this).position_hint = (*p1).position_hint;
        vector_JsType::__Cr_op_assign_T_13919(&raw mut (*this).value, &raw const (*p1).value);
        this
    }
}

impl rt::Destroy for DictionaryEntry<vector_u16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut DictionaryEntry<vector_u16>) {
        DictionaryEntry::<vector_u16>::internal_dtor_bced5(this)
    }
}

pub unsafe fn SwapByteOrder_u32(x: u32) -> u32 { x.swap_bytes() }

pub unsafe fn SwapByteOrder_usize(x: usize) -> usize { x.swap_bytes() }

pub unsafe fn op_eq_string(
    lhs: *const DictionaryEntry<basic_string<i8>>,
    rhs: *const DictionaryEntry<basic_string<i8>>,
) -> bool {
    op_eq_usize_usize_0_optional_usize_ref(&raw const (*lhs).position_hint, &raw const (*rhs).position_hint)
        && op_eq_i8_char_traits_i8_allocator_i8_string_ref(&raw const (*lhs).value, &raw const (*rhs).value)
}

pub unsafe fn op_eq<T: Copy>(
    lhs: *const DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    rhs: *const DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
) -> bool {
    op_eq_usize_usize_0_optional_usize_ref(&raw const (*lhs).position_hint, &raw const (*rhs).position_hint)
        && crate::lib::__vector::comparison::op_eq::<T>(&raw const (*lhs).value, &raw const (*rhs).value)
}

pub unsafe fn op_eq_vector_u8(
    lhs: *const DictionaryEntry<vector_JsType>,
    rhs: *const DictionaryEntry<vector_JsType>,
) -> bool {
    op_eq_usize_usize_0_optional_usize_ref(&raw const (*lhs).position_hint, &raw const (*rhs).position_hint)
        && op_eq_u8_allocator_u8(&raw const (*lhs).value, &raw const (*rhs).value)
}

pub unsafe fn AbslHashValue_MixingHashState_string(
    h: MixingHashState,
    m: *const DictionaryEntry<basic_string<i8>>,
) -> MixingHashState {
    HashStateBase_MixingHashState::combine_optional_usize_string(h, (*m).position_hint, &raw const (*m).value)
}

pub unsafe fn AbslHashValue<T: Copy>(
    h: MixingHashState,
    m: *const DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
) -> MixingHashState {
    HashStateBase_MixingHashState::combine_optional_usize_ref::<T>(h, (*m).position_hint, &raw const (*m).value)
}

pub unsafe fn AbslHashValue_MixingHashState_vector_u8(
    h: MixingHashState,
    m: *const DictionaryEntry<vector_JsType>,
) -> MixingHashState {
    HashStateBase_MixingHashState::combine_optional_usize_vector_u8(h, (*m).position_hint, &raw const (*m).value)
}

#[inline]
pub unsafe fn ChooseOffset(size: usize, mut prng: BitGenRef) -> usize {
    Uniform_usize_BitGenRef_ref(&raw mut prng, 0, size)
}

#[inline]
pub unsafe fn RandomBool(mut prng: BitGenRef) -> bool { Bernoulli_BitGenRef_ref(&raw mut prng, 0.5) }

/// A fixed-sized table to store integer comparison arguments.
/// Note that this is lossy as we randomly hash elements into a fixed
/// table, without handling collisions.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TableOfRecentCompares<T, const N: usize> {
    /// We compute the next index based on the previous one, so
    /// we need to store it here.
    pub insert_index_: usize,
    pub compact_: bool,
    pub table_: __Cr_array_b7f31<TableOfRecentCompares_CompareEntry<T>, N>,
}

impl TableOfRecentCompares<u8, 4096> {
    /// Use mask to calculate modulo, avoid % overflow.
    pub const internal_kTableSize_8ba0f: usize = 4096 / size_of::<u8>();

    /// Returns values from the table that were compared to `val`.
    /// `min` and `max` are the range limit for returned values.
    #[inline]
    pub unsafe fn GetMatchingIntegerDictionaryEntries_i8(
        ret: *mut vector_i8,
        this: *const Self,
        val: i8,
        min: i8,
        max: i8,
    ) {
        let mut dictionary_set = flat_hash_set_u8_Hash_u8_e5c9::absl_new_5aaa5();
        let _dictionary_set = rt::guard(&raw mut dictionary_set);
        // Some simple optimization.
        if min == i8::MIN && max == i8::MAX {
            let mut i: usize = 0;
            while i < Self::GetSize::<{ Self::internal_kTableSize_8ba0f }>(this) {
                let mut dict_entry = Self::GetMatchingIntegerDictionaryEntry_i8(this, val, i);
                if dict_entry.base.base.base.base.base.__Cr_has_value_const_bef97() {
                    container_internal_raw_hash_set_60269::<FlatHashSetPolicy<u8>>::insert_i8_0(
                        &raw mut dictionary_set.base,
                        __Cr_optional_15d95::<i8>::__Cr_op_deref_67575(&raw mut dict_entry),
                    );
                }
                i += 1;
            }
        } else {
            let mut i: usize = 0;
            while i < Self::GetSize::<{ Self::internal_kTableSize_8ba0f }>(this) {
                let mut dict_entry = Self::GetMatchingIntegerDictionaryEntry_i8_i8(this, val, i, min, max);
                if dict_entry.base.base.base.base.base.__Cr_has_value_const_bef97() {
                    container_internal_raw_hash_set_60269::<FlatHashSetPolicy<u8>>::insert_i8_0(
                        &raw mut dictionary_set.base,
                        __Cr_optional_15d95::<i8>::__Cr_op_deref_67575(&raw mut dict_entry),
                    );
                }
                i += 1;
            }
        }
        vector_i8::__Cr_ctor_iterator_0_iterator_iterator_211_d971c(
            ret,
            container_internal_raw_hash_set_60269::<FlatHashSetPolicy<u8>>::begin::<u8>(&raw mut dictionary_set.base),
            container_internal_raw_hash_set_60269::<FlatHashSetPolicy<u8>>::end::<u8>(&raw mut dictionary_set.base),
        );
    }

    #[inline]
    pub unsafe fn GetMatchingIntegerDictionaryEntries_u8(
        ret: *mut vector_JsType,
        this: *const Self,
        val: u8,
        min: u8,
        max: u8,
    ) {
        let mut dictionary_set = flat_hash_set_u8_Hash_u8_e5c9::absl_new_5aaa5();
        let _dictionary_set = rt::guard(&raw mut dictionary_set);
        // Some simple optimization.
        if min == u8::MIN && max == u8::MAX {
            let mut i: usize = 0;
            while i < Self::GetSize::<{ Self::internal_kTableSize_8ba0f }>(this) {
                let mut dict_entry = Self::GetMatchingIntegerDictionaryEntry_u8(this, val, i);
                if dict_entry.base.base.base.base.base.__Cr_has_value_const_bef97() {
                    container_internal_raw_hash_set_60269::<FlatHashSetPolicy<u8>>::insert(
                        &raw mut dictionary_set.base,
                        *__Cr_optional_15d95::<u8>::__Cr_op_deref_67575(&raw mut dict_entry),
                    );
                }
                i += 1;
            }
        } else {
            let mut i: usize = 0;
            while i < Self::GetSize::<{ Self::internal_kTableSize_8ba0f }>(this) {
                let mut dict_entry = Self::GetMatchingIntegerDictionaryEntry_u8_u8(this, val, i, min, max);
                if dict_entry.base.base.base.base.base.__Cr_has_value_const_bef97() {
                    container_internal_raw_hash_set_60269::<FlatHashSetPolicy<u8>>::insert(
                        &raw mut dictionary_set.base,
                        *__Cr_optional_15d95::<u8>::__Cr_op_deref_67575(&raw mut dict_entry),
                    );
                }
                i += 1;
            }
        }
        vector_JsType::__Cr_ctor_iterator_0_iterator_iterator_211_c3676(
            ret,
            container_internal_raw_hash_set_60269::<FlatHashSetPolicy<u8>>::begin::<u8>(&raw mut dictionary_set.base),
            container_internal_raw_hash_set_60269::<FlatHashSetPolicy<u8>>::end::<u8>(&raw mut dictionary_set.base),
        );
    }

    /// Returns the matched other-side of a comparison pair:
    ///    val = 5, for comparison pair [5, 10], returns 10.
    ///    if no match, returns std::nullopt.
    #[inline]
    pub unsafe fn GetMatchingIntegerDictionaryEntry_i8(
        this: *const Self,
        val: i8,
        idx: usize,
    ) -> __Cr_optional_15d95<i8> {
        let mut result = __Cr_optional_15d95::<i8>::__Cr_new_nullopt_t_06fbd(nullopt);
        if (*array_CompareEntry_4096::op_index_const(&raw const (*this).table_, idx)).lhs as i8 == val {
            result = __Cr_optional_15d95::<i8>::__Cr_new_T_389_124fd(
                (*array_CompareEntry_4096::op_index_const(&raw const (*this).table_, idx)).rhs as i8,
            );
        } else if (*array_CompareEntry_4096::op_index_const(&raw const (*this).table_, idx)).rhs as i8 == val {
            result = __Cr_optional_15d95::<i8>::__Cr_new_T_389_124fd(
                (*array_CompareEntry_4096::op_index_const(&raw const (*this).table_, idx)).lhs as i8,
            );
        }
        result
    }

    #[inline]
    pub unsafe fn GetMatchingIntegerDictionaryEntry_u8(
        this: *const Self,
        val: u8,
        idx: usize,
    ) -> __Cr_optional_15d95<u8> {
        let mut result = __Cr_optional_15d95::<u8>::__Cr_new_nullopt_t_f03a1(nullopt);
        if (*array_CompareEntry_4096::op_index_const(&raw const (*this).table_, idx)).lhs == val {
            result = __Cr_optional_15d95::<u8>::__Cr_new_T_389_124fd(
                (*array_CompareEntry_4096::op_index_const(&raw const (*this).table_, idx)).rhs,
            );
        } else if (*array_CompareEntry_4096::op_index_const(&raw const (*this).table_, idx)).rhs == val {
            result = __Cr_optional_15d95::<u8>::__Cr_new_T_389_124fd(
                (*array_CompareEntry_4096::op_index_const(&raw const (*this).table_, idx)).lhs,
            );
        }
        result
    }

    /// Returns the matched other-side in [min, max] or std::nullopt.
    #[inline]
    pub unsafe fn GetMatchingIntegerDictionaryEntry_i8_i8(
        this: *const Self,
        val: i8,
        idx: usize,
        min: i8,
        max: i8,
    ) -> __Cr_optional_15d95<i8> {
        let mut result = Self::GetMatchingIntegerDictionaryEntry_i8(this, val, idx);
        if result.base.base.base.base.base.__Cr_has_value_const_bef97() {
            if *__Cr_optional_15d95::<i8>::__Cr_op_deref_67575(&raw mut result) < min
                || *__Cr_optional_15d95::<i8>::__Cr_op_deref_67575(&raw mut result) > max
            {
                __Cr_optional_15d95::<i8>::op_assign_nullopt_t(&raw mut result, nullopt);
            }
        }
        result
    }

    #[inline]
    pub unsafe fn GetMatchingIntegerDictionaryEntry_u8_u8(
        this: *const Self,
        val: u8,
        idx: usize,
        min: u8,
        max: u8,
    ) -> __Cr_optional_15d95<u8> {
        let mut result = Self::GetMatchingIntegerDictionaryEntry_u8(this, val, idx);
        if result.base.base.base.base.base.__Cr_has_value_const_bef97() {
            if *__Cr_optional_15d95::<u8>::__Cr_op_deref_67575(&raw mut result) < min
                || *__Cr_optional_15d95::<u8>::__Cr_op_deref_67575(&raw mut result) > max
            {
                __Cr_optional_15d95::<u8>::op_assign_nullopt_t(&raw mut result, nullopt);
            }
        }
        result
    }

    #[inline]
    pub unsafe fn GetRandomSide_i8(
        this: *const Self,
        prng: BitGenRef,
        idx: usize,
        min: i8,
        max: i8,
    ) -> __Cr_optional_15d95<i8> {
        let mut result = __Cr_optional_15d95::<i8>::__Cr_new_nullopt_t_06fbd(nullopt);
        let entry = array_CompareEntry_4096::op_index_const(&raw const (*this).table_, idx);
        if RandomBool(prng) {
            let val = (*entry).lhs as i8;
            if min <= val && val <= max {
                result = __Cr_optional_15d95::<i8>::__Cr_new_T_389_124fd(val);
            }
        } else {
            let val = (*entry).rhs as i8;
            if min <= val && val <= max {
                result = __Cr_optional_15d95::<i8>::__Cr_new_T_389_124fd(val);
            }
        }
        result
    }

    #[inline]
    pub unsafe fn GetRandomSide_u8(
        this: *const Self,
        prng: BitGenRef,
        idx: usize,
        min: u8,
        max: u8,
    ) -> __Cr_optional_15d95<u8> {
        let mut result = __Cr_optional_15d95::<u8>::__Cr_new_nullopt_t_f03a1(nullopt);
        let entry = array_CompareEntry_4096::op_index_const(&raw const (*this).table_, idx);
        if RandomBool(prng) {
            let val = (*entry).lhs;
            if min <= val && val <= max {
                result = __Cr_optional_15d95::<u8>::__Cr_new_T_389_124fd(val);
            }
        } else {
            let val = (*entry).rhs;
            if min <= val && val <= max {
                result = __Cr_optional_15d95::<u8>::__Cr_new_T_389_124fd(val);
            }
        }
        result
    }
}

impl TableOfRecentCompares<u32, 1024> {
    pub const internal_kTableSize_c776e: usize = 4096 / size_of::<u32>();

    #[inline]
    pub unsafe fn GetMatchingIntegerDictionaryEntries_i32(
        ret: *mut vector_i32,
        this: *const Self,
        val: i32,
        min: i32,
        max: i32,
    ) {
        let mut dictionary_set = flat_hash_set_u32_Hash_u32_99f8::absl_new_5aaa5();
        let _dictionary_set = rt::guard(&raw mut dictionary_set);
        // Some simple optimization.
        if min == i32::MIN && max == i32::MAX {
            let mut i: usize = 0;
            while i < Self::GetSize::<{ Self::internal_kTableSize_c776e }>(this) {
                let mut dict_entry = Self::GetMatchingIntegerDictionaryEntry_i32(this, val, i);
                if dict_entry.base.base.base.base.base.__Cr_has_value_const_bef97() {
                    container_internal_raw_hash_set_60269::<FlatHashSetPolicy<u32>>::insert_i32_0(
                        &raw mut dictionary_set.base,
                        __Cr_optional_15d95::<i32>::__Cr_op_deref_67575(&raw mut dict_entry),
                    );
                }
                i += 1;
            }
        } else {
            let mut i: usize = 0;
            while i < Self::GetSize::<{ Self::internal_kTableSize_c776e }>(this) {
                let mut dict_entry = Self::GetMatchingIntegerDictionaryEntry_i32_i32(this, val, i, min, max);
                if dict_entry.base.base.base.base.base.__Cr_has_value_const_bef97() {
                    container_internal_raw_hash_set_60269::<FlatHashSetPolicy<u32>>::insert_i32_0(
                        &raw mut dictionary_set.base,
                        __Cr_optional_15d95::<i32>::__Cr_op_deref_67575(&raw mut dict_entry),
                    );
                }
                i += 1;
            }
        }
        vector_i32::__Cr_ctor_iterator_0_iterator_iterator_211_39a8f(
            ret,
            container_internal_raw_hash_set_60269::<FlatHashSetPolicy<u32>>::begin::<u32>(&raw mut dictionary_set.base),
            container_internal_raw_hash_set_60269::<FlatHashSetPolicy<u32>>::end::<u32>(&raw mut dictionary_set.base),
        );
    }

    #[inline]
    pub unsafe fn GetMatchingIntegerDictionaryEntries_u32(
        ret: *mut vector_BigO,
        this: *const Self,
        val: u32,
        min: u32,
        max: u32,
    ) {
        let mut dictionary_set = flat_hash_set_u32_Hash_u32_99f8::absl_new_5aaa5();
        let _dictionary_set = rt::guard(&raw mut dictionary_set);
        // Some simple optimization.
        if min == u32::MIN && max == u32::MAX {
            let mut i: usize = 0;
            while i < Self::GetSize::<{ Self::internal_kTableSize_c776e }>(this) {
                let mut dict_entry = Self::GetMatchingIntegerDictionaryEntry_u32(this, val, i);
                if dict_entry.base.base.base.base.base.__Cr_has_value_const_bef97() {
                    container_internal_raw_hash_set_60269::<FlatHashSetPolicy<u32>>::insert_u32(
                        &raw mut dictionary_set.base,
                        *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut dict_entry),
                    );
                }
                i += 1;
            }
        } else {
            let mut i: usize = 0;
            while i < Self::GetSize::<{ Self::internal_kTableSize_c776e }>(this) {
                let mut dict_entry = Self::GetMatchingIntegerDictionaryEntry_u32_u32(this, val, i, min, max);
                if dict_entry.base.base.base.base.base.__Cr_has_value_const_bef97() {
                    container_internal_raw_hash_set_60269::<FlatHashSetPolicy<u32>>::insert_u32(
                        &raw mut dictionary_set.base,
                        *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut dict_entry),
                    );
                }
                i += 1;
            }
        }
        vector_BigO::__Cr_ctor_iterator_iterator_211_4067b(
            ret,
            container_internal_raw_hash_set_60269::<FlatHashSetPolicy<u32>>::begin::<u32>(&raw mut dictionary_set.base),
            container_internal_raw_hash_set_60269::<FlatHashSetPolicy<u32>>::end::<u32>(&raw mut dictionary_set.base),
        );
    }

    #[inline]
    pub unsafe fn GetMatchingIntegerDictionaryEntry_i32(
        this: *const Self,
        val: i32,
        idx: usize,
    ) -> __Cr_optional_15d95<i32> {
        let mut result = __Cr_optional_15d95::<i32>::__Cr_new_nullopt_t_f52e7(nullopt);
        if (*array_CompareEntry_1024::op_index_const(&raw const (*this).table_, idx)).lhs as i32 == val {
            result = __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(
                (*array_CompareEntry_1024::op_index_const(&raw const (*this).table_, idx)).rhs as i32,
            );
        } else if (*array_CompareEntry_1024::op_index_const(&raw const (*this).table_, idx)).rhs as i32 == val {
            result = __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(
                (*array_CompareEntry_1024::op_index_const(&raw const (*this).table_, idx)).lhs as i32,
            );
        }
        result
    }

    #[inline]
    pub unsafe fn GetMatchingIntegerDictionaryEntry_u32(
        this: *const Self,
        val: u32,
        idx: usize,
    ) -> __Cr_optional_15d95<u32> {
        let mut result = __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt);
        if (*array_CompareEntry_1024::op_index_const(&raw const (*this).table_, idx)).lhs == val {
            result = __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(
                (*array_CompareEntry_1024::op_index_const(&raw const (*this).table_, idx)).rhs,
            );
        } else if (*array_CompareEntry_1024::op_index_const(&raw const (*this).table_, idx)).rhs == val {
            result = __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(
                (*array_CompareEntry_1024::op_index_const(&raw const (*this).table_, idx)).lhs,
            );
        }
        result
    }

    #[inline]
    pub unsafe fn GetMatchingIntegerDictionaryEntry_i32_i32(
        this: *const Self,
        val: i32,
        idx: usize,
        min: i32,
        max: i32,
    ) -> __Cr_optional_15d95<i32> {
        let mut result = Self::GetMatchingIntegerDictionaryEntry_i32(this, val, idx);
        if result.base.base.base.base.base.__Cr_has_value_const_bef97() {
            if *__Cr_optional_15d95::<i32>::__Cr_op_deref_67575(&raw mut result) < min
                || *__Cr_optional_15d95::<i32>::__Cr_op_deref_67575(&raw mut result) > max
            {
                __Cr_optional_15d95::<i32>::op_assign_nullopt_t(&raw mut result, nullopt);
            }
        }
        result
    }

    #[inline]
    pub unsafe fn GetMatchingIntegerDictionaryEntry_u32_u32(
        this: *const Self,
        val: u32,
        idx: usize,
        min: u32,
        max: u32,
    ) -> __Cr_optional_15d95<u32> {
        let mut result = Self::GetMatchingIntegerDictionaryEntry_u32(this, val, idx);
        if result.base.base.base.base.base.__Cr_has_value_const_bef97() {
            if *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut result) < min
                || *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut result) > max
            {
                __Cr_optional_15d95::<u32>::op_assign_nullopt_t(&raw mut result, nullopt);
            }
        }
        result
    }

    #[inline]
    pub unsafe fn GetRandomSide_i32(
        this: *const Self,
        prng: BitGenRef,
        idx: usize,
        min: i32,
        max: i32,
    ) -> __Cr_optional_15d95<i32> {
        let mut result = __Cr_optional_15d95::<i32>::__Cr_new_nullopt_t_f52e7(nullopt);
        let entry = array_CompareEntry_1024::op_index_const(&raw const (*this).table_, idx);
        if RandomBool(prng) {
            let val = (*entry).lhs as i32;
            if min <= val && val <= max {
                result = __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(val);
            }
        } else {
            let val = (*entry).rhs as i32;
            if min <= val && val <= max {
                result = __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(val);
            }
        }
        result
    }

    #[inline]
    pub unsafe fn GetRandomSide_u32(
        this: *const Self,
        prng: BitGenRef,
        idx: usize,
        min: u32,
        max: u32,
    ) -> __Cr_optional_15d95<u32> {
        let mut result = __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt);
        let entry = array_CompareEntry_1024::op_index_const(&raw const (*this).table_, idx);
        if RandomBool(prng) {
            let val = (*entry).lhs;
            if min <= val && val <= max {
                result = __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(val);
            }
        } else {
            let val = (*entry).rhs;
            if min <= val && val <= max {
                result = __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(val);
            }
        }
        result
    }
}

impl TableOfRecentCompares<usize, 512> {
    pub const internal_kTableSize_5aa4d: usize = 4096 / size_of::<usize>();
}

impl TableOfRecentCompares<u16, 2048> {
    pub const internal_kTableSize_f06b0: usize = 4096 / size_of::<u16>();

    #[inline]
    pub unsafe fn GetMatchingIntegerDictionaryEntries_u16(
        ret: *mut vector_u16,
        this: *const Self,
        val: u16,
        min: u16,
        max: u16,
    ) {
        let mut dictionary_set = flat_hash_set_u16_Hash_u16_5a9f::absl_new_5aaa5();
        let _dictionary_set = rt::guard(&raw mut dictionary_set);
        // Some simple optimization.
        if min == u16::MIN && max == u16::MAX {
            let mut i: usize = 0;
            while i < Self::GetSize::<{ Self::internal_kTableSize_f06b0 }>(this) {
                let mut dict_entry = Self::GetMatchingIntegerDictionaryEntry_u16(this, val, i);
                if dict_entry.base.base.base.base.base.__Cr_has_value_const_bef97() {
                    container_internal_raw_hash_set_60269::<FlatHashSetPolicy<u16>>::insert_u16(
                        &raw mut dictionary_set.base,
                        *__Cr_optional_15d95::<u16>::__Cr_op_deref_67575(&raw mut dict_entry),
                    );
                }
                i += 1;
            }
        } else {
            let mut i: usize = 0;
            while i < Self::GetSize::<{ Self::internal_kTableSize_f06b0 }>(this) {
                let mut dict_entry = Self::GetMatchingIntegerDictionaryEntry_u16_u16(this, val, i, min, max);
                if dict_entry.base.base.base.base.base.__Cr_has_value_const_bef97() {
                    container_internal_raw_hash_set_60269::<FlatHashSetPolicy<u16>>::insert_u16(
                        &raw mut dictionary_set.base,
                        *__Cr_optional_15d95::<u16>::__Cr_op_deref_67575(&raw mut dict_entry),
                    );
                }
                i += 1;
            }
        }
        vector_u16::__Cr_ctor_iterator_iterator_211_4067b(
            ret,
            container_internal_raw_hash_set_60269::<FlatHashSetPolicy<u16>>::begin::<u16>(&raw mut dictionary_set.base),
            container_internal_raw_hash_set_60269::<FlatHashSetPolicy<u16>>::end::<u16>(&raw mut dictionary_set.base),
        );
    }

    #[inline]
    pub unsafe fn GetMatchingIntegerDictionaryEntry_u16(
        this: *const Self,
        val: u16,
        idx: usize,
    ) -> __Cr_optional_15d95<u16> {
        let mut result = __Cr_optional_15d95::<u16>::__Cr_new_nullopt_t_10467(nullopt);
        if (*array_CompareEntry_2048::op_index_const(&raw const (*this).table_, idx)).lhs == val {
            result = __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(
                (*array_CompareEntry_2048::op_index_const(&raw const (*this).table_, idx)).rhs,
            );
        } else if (*array_CompareEntry_2048::op_index_const(&raw const (*this).table_, idx)).rhs == val {
            result = __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(
                (*array_CompareEntry_2048::op_index_const(&raw const (*this).table_, idx)).lhs,
            );
        }
        result
    }

    #[inline]
    pub unsafe fn GetMatchingIntegerDictionaryEntry_u16_u16(
        this: *const Self,
        val: u16,
        idx: usize,
        min: u16,
        max: u16,
    ) -> __Cr_optional_15d95<u16> {
        let mut result = Self::GetMatchingIntegerDictionaryEntry_u16(this, val, idx);
        if result.base.base.base.base.base.__Cr_has_value_const_bef97() {
            if *__Cr_optional_15d95::<u16>::__Cr_op_deref_67575(&raw mut result) < min
                || *__Cr_optional_15d95::<u16>::__Cr_op_deref_67575(&raw mut result) > max
            {
                __Cr_optional_15d95::<u16>::op_assign_nullopt_t(&raw mut result, nullopt);
            }
        }
        result
    }

    #[inline]
    pub unsafe fn GetRandomSide_u16(
        this: *const Self,
        prng: BitGenRef,
        idx: usize,
        min: u16,
        max: u16,
    ) -> __Cr_optional_15d95<u16> {
        let mut result = __Cr_optional_15d95::<u16>::__Cr_new_nullopt_t_10467(nullopt);
        let entry = array_CompareEntry_2048::op_index_const(&raw const (*this).table_, idx);
        if RandomBool(prng) {
            let val = (*entry).lhs;
            if min <= val && val <= max {
                result = __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(val);
            }
        } else {
            let val = (*entry).rhs;
            if min <= val && val <= max {
                result = __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(val);
            }
        }
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TableOfRecentCompares_CompareEntry<T> {
    pub lhs: T,
    pub rhs: T,
}

impl<T: Copy, const N: usize> TableOfRecentCompares<T, N> {
    #[inline]
    pub unsafe fn GetTable(this: *const Self) -> *const __Cr_array_b7f31<TableOfRecentCompares_CompareEntry<T>, N> {
        &raw const (*this).table_
    }

    #[inline]
    pub unsafe fn GetSize<const M: usize>(this: *const Self) -> usize {
        if (*this).compact_ { (*this).insert_index_ } else { M }
    }

    #[inline]
    pub unsafe fn GetRandomOffset<const M: usize>(this: *const Self, prng: BitGenRef) -> usize {
        let size = Self::GetSize::<M>(this);
        if size == 0 { 0 } else { ChooseOffset(size, prng) }
    }

    #[inline]
    pub unsafe fn GetRandomEntry<const M: usize>(
        this: *const Self,
        prng: BitGenRef,
    ) -> TableOfRecentCompares_CompareEntry<T> {
        *__Cr_array_b7f31::<TableOfRecentCompares_CompareEntry<T>, N>::op_index_const(
            &raw const (*this).table_,
            Self::GetRandomOffset::<M>(this, prng),
        )
    }
}

/// A fixed-sized table to store buffer comparison arguments.
/// I.e., arguments of memcmp, strcmp, strncmp, etc. Note that this
/// is lossy as we randomly hash elements into a fixed table, without handling
/// collisions. The elements may also be corrupted when it's accessed
/// concurrently, but the only effect is to make this table lossy and we
/// can accept that. Making this atomic will make the sancov part too heavy
/// and not worth it.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TableOfRecentlyComparedBuffers {
    pub insert_index_: usize,
    pub compact_: bool,
    pub table_: __Cr_array_b7f31<TableOfRecentlyComparedBuffers_ComparedBufferEntry, 128>,
}

impl TableOfRecentlyComparedBuffers {
    // Use mask to calculate modulo, avoid % overflow.

    pub const kTableSize: usize = 128;

    /// Returns entries from the table that were compared to `val`.
    #[inline]
    pub unsafe fn GetMatchingContainerDictionaryEntries_string(
        ret: *mut vector_DictionaryEntry_string,
        this: *const Self,
        val: *const basic_string<i8>,
    ) {
        let mut dictionary = flat_hash_set_1d07::absl_new_4ccbb();
        let _dictionary = rt::guard(&raw mut dictionary);
        let mut i: usize = 0;
        while i < Self::GetSize(this) {
            {
                let table_entry =
                    __Cr_array_b7f31::<TableOfRecentlyComparedBuffers_ComparedBufferEntry, 128>::op_index_const(
                        &raw const (*this).table_,
                        i,
                    );
                let mut dict_entries = rt::room!(vector_DictionaryEntry_string);
                Self::GetMatchingContainerDictionaryEntries_string_u8_ptr(
                    &raw mut dict_entries,
                    val,
                    __Cr_array_b7f31::<u8, 128>::data_const(&raw const (*table_entry).buf1),
                    __Cr_array_b7f31::<u8, 128>::data_const(&raw const (*table_entry).buf2),
                    (*table_entry).buf_size,
                );
                let _dict_entries = rt::guard(&raw mut dict_entries);
                container_internal_raw_hash_set_60269::<FlatHashSetPolicy_DictionaryEntry_string>::insert_3749(
                    &raw mut dictionary.base,
                    vector_DictionaryEntry_string::begin_const(&raw const dict_entries),
                    vector_DictionaryEntry_string::end_const(&raw const dict_entries),
                );
            }
            i += 1;
        }
        vector_DictionaryEntry_string::__Cr_ctor_iterator_0_iterator_iterator_211_399b2(
            ret,
            container_internal_raw_hash_set_60269::<FlatHashSetPolicy_DictionaryEntry_string>::begin::<
                DictionaryEntry<basic_string<i8>>,
            >(&raw mut dictionary.base),
            container_internal_raw_hash_set_60269::<FlatHashSetPolicy_DictionaryEntry_string>::end::<
                DictionaryEntry<basic_string<i8>>,
            >(&raw mut dictionary.base),
        );
    }

    #[inline]
    pub unsafe fn GetMatchingContainerDictionaryEntries_vector_i32(
        ret: *mut vector_DictionaryEntry_vector_i32,
        this: *const Self,
        val: *const vector_i32,
    ) {
        let mut dictionary = flat_hash_set_a819::absl_new_4ccbb();
        let _dictionary = rt::guard(&raw mut dictionary);
        let mut i: usize = 0;
        while i < Self::GetSize(this) {
            {
                let table_entry =
                    __Cr_array_b7f31::<TableOfRecentlyComparedBuffers_ComparedBufferEntry, 128>::op_index_const(
                        &raw const (*this).table_,
                        i,
                    );
                let mut dict_entries = rt::room!(vector_DictionaryEntry_vector_i32);
                Self::GetMatchingContainerDictionaryEntries_vector_i32_u8_ptr(
                    &raw mut dict_entries,
                    val,
                    __Cr_array_b7f31::<u8, 128>::data_const(&raw const (*table_entry).buf1),
                    __Cr_array_b7f31::<u8, 128>::data_const(&raw const (*table_entry).buf2),
                    (*table_entry).buf_size,
                );
                let _dict_entries = rt::guard(&raw mut dict_entries);
                raw_hash_set_9456::insert_5997(
                    &raw mut dictionary.base,
                    vector_DictionaryEntry_vector_i32::begin_const(&raw const dict_entries),
                    vector_DictionaryEntry_vector_i32::end_const(&raw const dict_entries),
                );
            }
            i += 1;
        }
        vector_DictionaryEntry_vector_i32::__Cr_ctor_iterator_iterator_211_8dd11(
            ret,
            raw_hash_set_9456::begin::<DictionaryEntry<vector_i32>>(&raw mut dictionary.base),
            raw_hash_set_9456::end::<DictionaryEntry<vector_i32>>(&raw mut dictionary.base),
        );
    }

    #[inline]
    pub unsafe fn GetMatchingContainerDictionaryEntries_vector_u8(
        ret: *mut vector_DictionaryEntry_vector_u8,
        this: *const Self,
        val: *const vector_JsType,
    ) {
        let mut dictionary = flat_hash_set_d0ad::absl_new_4ccbb();
        let _dictionary = rt::guard(&raw mut dictionary);
        let mut i: usize = 0;
        while i < Self::GetSize(this) {
            {
                let table_entry =
                    __Cr_array_b7f31::<TableOfRecentlyComparedBuffers_ComparedBufferEntry, 128>::op_index_const(
                        &raw const (*this).table_,
                        i,
                    );
                let mut dict_entries = rt::room!(vector_DictionaryEntry_vector_u8);
                Self::GetMatchingContainerDictionaryEntries_vector_u8_u8_ptr(
                    &raw mut dict_entries,
                    val,
                    __Cr_array_b7f31::<u8, 128>::data_const(&raw const (*table_entry).buf1),
                    __Cr_array_b7f31::<u8, 128>::data_const(&raw const (*table_entry).buf2),
                    (*table_entry).buf_size,
                );
                let _dict_entries = rt::guard(&raw mut dict_entries);
                raw_hash_set_939e::insert_0ab4(
                    &raw mut dictionary.base,
                    vector_DictionaryEntry_vector_u8::begin_const(&raw const dict_entries),
                    vector_DictionaryEntry_vector_u8::end_const(&raw const dict_entries),
                );
            }
            i += 1;
        }
        vector_DictionaryEntry_vector_u8::__Cr_ctor_iterator_0_iterator_iterator_211_94239(
            ret,
            raw_hash_set_939e::begin::<DictionaryEntry<vector_JsType>>(&raw mut dictionary.base),
            raw_hash_set_939e::end::<DictionaryEntry<vector_JsType>>(&raw mut dictionary.base),
        );
    }

    #[inline]
    pub unsafe fn GetMatchingContainerDictionaryEntries_vector_u16(
        ret: *mut vector_DictionaryEntry_vector_u16,
        this: *const Self,
        val: *const vector_u16,
    ) {
        let mut dictionary = flat_hash_set_c918::absl_new_4ccbb();
        let _dictionary = rt::guard(&raw mut dictionary);
        let mut i: usize = 0;
        while i < Self::GetSize(this) {
            {
                let table_entry =
                    __Cr_array_b7f31::<TableOfRecentlyComparedBuffers_ComparedBufferEntry, 128>::op_index_const(
                        &raw const (*this).table_,
                        i,
                    );
                let mut dict_entries = rt::room!(vector_DictionaryEntry_vector_u16);
                Self::GetMatchingContainerDictionaryEntries_vector_u16_u8_ptr(
                    &raw mut dict_entries,
                    val,
                    __Cr_array_b7f31::<u8, 128>::data_const(&raw const (*table_entry).buf1),
                    __Cr_array_b7f31::<u8, 128>::data_const(&raw const (*table_entry).buf2),
                    (*table_entry).buf_size,
                );
                let _dict_entries = rt::guard(&raw mut dict_entries);
                raw_hash_set_ea0c::insert_8917(
                    &raw mut dictionary.base,
                    vector_DictionaryEntry_vector_u16::begin_const(&raw const dict_entries),
                    vector_DictionaryEntry_vector_u16::end_const(&raw const dict_entries),
                );
            }
            i += 1;
        }
        vector_DictionaryEntry_vector_u16::__Cr_ctor_iterator_iterator_211_8dd11(
            ret,
            raw_hash_set_ea0c::begin::<DictionaryEntry<vector_u16>>(&raw mut dictionary.base),
            raw_hash_set_ea0c::end::<DictionaryEntry<vector_u16>>(&raw mut dictionary.base),
        );
    }
}

/// Align the buffer to make sure deferencing reinterpret_cast buf1/buf2
/// can read the expected value.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TableOfRecentlyComparedBuffers_ComparedBufferEntry {
    pub buf_size: usize,
    pub buf1: __Cr_array_b7f31<u8, 128>,
    pub buf2: __Cr_array_b7f31<u8, 128>,
}

impl TableOfRecentlyComparedBuffers {
    #[inline]
    pub unsafe fn GetMatchingContainerDictionaryEntries_string_u8_ptr(
        ret: *mut vector_DictionaryEntry_string,
        val: *const basic_string<i8>,
        buf1: *const u8,
        buf2: *const u8,
        buf_size: usize,
    ) {
        let val_size = <basic_string<i8>>::__Cr_size_const_a6eef(val) * size_of::<i8>();
        // Filter out some impossible to match cases.
        if (buf_size & TableOfRecentlyComparedBuffers_GetMatchingContainerDictionaryEntries_string_kBufSizeValueMask)
            != 0
            || val_size < buf_size
            || buf_size == 0
        {
            *ret = vector_DictionaryEntry_string::new();
            return;
        }
        let get_offsets =
            TableOfRecentlyComparedBuffers_GetMatchingContainerDictionaryEntries_Lambda::<basic_string<i8>> { val };
        *ret = vector_DictionaryEntry_string::new();
        let _entries = rt::guard(ret);
        {
            let mut range_1 = rt::room!(vector_ElementOfImplCorpusType);
            TableOfRecentlyComparedBuffers_GetMatchingContainerDictionaryEntries_Lambda::<basic_string<i8>>::internal_call_u8_ptr_usize_const_bc8bc(&raw mut range_1, &raw const get_offsets, buf1, buf_size);
            let _range_1 = rt::guard(&raw mut range_1);
            for offset in rt::values(
                vector_ElementOfImplCorpusType::begin(&raw mut range_1).__i_,
                vector_ElementOfImplCorpusType::end(&raw mut range_1).__i_,
            ) {
                {
                    rt::temp!(t_1, DictionaryEntry<basic_string<i8>>);
                    let v_2 = t_1.p();
                    (*v_2).position_hint = __Cr_optional_15d95::<usize>::__Cr_new_T_389_124fd(offset);
                    Self::MakeContainer_string_i8(&raw mut (*v_2).value, buf2, buf_size);
                    vector_DictionaryEntry_string::push_back_DictionaryEntry_string_ref(ret, t_1.live());
                }
            }
        }
        {
            let mut range_2 = rt::room!(vector_ElementOfImplCorpusType);
            TableOfRecentlyComparedBuffers_GetMatchingContainerDictionaryEntries_Lambda::<basic_string<i8>>::internal_call_u8_ptr_usize_const_bc8bc(&raw mut range_2, &raw const get_offsets, buf2, buf_size);
            let _range_2 = rt::guard(&raw mut range_2);
            for offset in rt::values(
                vector_ElementOfImplCorpusType::begin(&raw mut range_2).__i_,
                vector_ElementOfImplCorpusType::end(&raw mut range_2).__i_,
            ) {
                {
                    rt::temp!(t_3, DictionaryEntry<basic_string<i8>>);
                    let v_4 = t_3.p();
                    (*v_4).position_hint = __Cr_optional_15d95::<usize>::__Cr_new_T_389_124fd(offset);
                    Self::MakeContainer_string_i8(&raw mut (*v_4).value, buf1, buf_size);
                    vector_DictionaryEntry_string::push_back_DictionaryEntry_string_ref(ret, t_3.live());
                }
            }
        }
        core::mem::forget(_entries);
    }

    #[inline]
    pub unsafe fn GetMatchingContainerDictionaryEntries_vector_i32_u8_ptr(
        ret: *mut vector_DictionaryEntry_vector_i32,
        val: *const vector_i32,
        buf1: *const u8,
        buf2: *const u8,
        buf_size: usize,
    ) {
        let val_size = vector_i32::size(val).wrapping_mul(size_of::<i32>());
        // Filter out some impossible to match cases.
        if (buf_size
            & TableOfRecentlyComparedBuffers_GetMatchingContainerDictionaryEntries_vector_i32_kBufSizeValueMask)
            != 0
            || val_size < buf_size
            || buf_size == 0
        {
            *ret = vector_DictionaryEntry_vector_i32::new();
            return;
        }
        let get_offsets =
            TableOfRecentlyComparedBuffers_GetMatchingContainerDictionaryEntries_Lambda::<vector_i32> { val };
        *ret = vector_DictionaryEntry_vector_i32::new();
        let _entries = rt::guard(ret);
        {
            let mut range_1 = rt::room!(vector_ElementOfImplCorpusType);
            TableOfRecentlyComparedBuffers_GetMatchingContainerDictionaryEntries_Lambda::<vector_i32>::internal_call_u8_ptr_usize_const_ccc3e(&raw mut range_1, &raw const get_offsets, buf1, buf_size);
            let _range_1 = rt::guard(&raw mut range_1);
            for offset in rt::values(
                vector_ElementOfImplCorpusType::begin(&raw mut range_1).__i_,
                vector_ElementOfImplCorpusType::end(&raw mut range_1).__i_,
            ) {
                {
                    rt::temp!(t_1, DictionaryEntry<vector_i32>);
                    let v_2 = t_1.p();
                    (*v_2).position_hint = __Cr_optional_15d95::<usize>::__Cr_new_T_389_124fd(offset);
                    Self::MakeContainer::<i32>(&raw mut (*v_2).value, buf2, buf_size);
                    vector_DictionaryEntry_vector_i32::__Cr_push_back_T_65ee3(ret, t_1.live());
                }
            }
        }
        {
            let mut range_2 = rt::room!(vector_ElementOfImplCorpusType);
            TableOfRecentlyComparedBuffers_GetMatchingContainerDictionaryEntries_Lambda::<vector_i32>::internal_call_u8_ptr_usize_const_ccc3e(&raw mut range_2, &raw const get_offsets, buf2, buf_size);
            let _range_2 = rt::guard(&raw mut range_2);
            for offset in rt::values(
                vector_ElementOfImplCorpusType::begin(&raw mut range_2).__i_,
                vector_ElementOfImplCorpusType::end(&raw mut range_2).__i_,
            ) {
                {
                    rt::temp!(t_3, DictionaryEntry<vector_i32>);
                    let v_4 = t_3.p();
                    (*v_4).position_hint = __Cr_optional_15d95::<usize>::__Cr_new_T_389_124fd(offset);
                    Self::MakeContainer::<i32>(&raw mut (*v_4).value, buf1, buf_size);
                    vector_DictionaryEntry_vector_i32::__Cr_push_back_T_65ee3(ret, t_3.live());
                }
            }
        }
        core::mem::forget(_entries);
    }

    #[inline]
    pub unsafe fn GetMatchingContainerDictionaryEntries_vector_u8_u8_ptr(
        ret: *mut vector_DictionaryEntry_vector_u8,
        val: *const vector_JsType,
        buf1: *const u8,
        buf2: *const u8,
        buf_size: usize,
    ) {
        let val_size = vector_JsType::size(val) * size_of::<u8>();
        // Filter out some impossible to match cases.
        if (buf_size & TableOfRecentlyComparedBuffers_GetMatchingContainerDictionaryEntries_vector_u8_kBufSizeValueMask)
            != 0
            || val_size < buf_size
            || buf_size == 0
        {
            *ret = vector_DictionaryEntry_vector_u8::new();
            return;
        }
        let get_offsets =
            TableOfRecentlyComparedBuffers_GetMatchingContainerDictionaryEntries_Lambda::<vector_JsType> { val };
        *ret = vector_DictionaryEntry_vector_u8::new();
        let _entries = rt::guard(ret);
        {
            let mut range_1 = rt::room!(vector_ElementOfImplCorpusType);
            TableOfRecentlyComparedBuffers_GetMatchingContainerDictionaryEntries_Lambda::<vector_JsType>::internal_call_u8_ptr_usize_const_e6c61(&raw mut range_1, &raw const get_offsets, buf1, buf_size);
            let _range_1 = rt::guard(&raw mut range_1);
            for offset in rt::values(
                vector_ElementOfImplCorpusType::begin(&raw mut range_1).__i_,
                vector_ElementOfImplCorpusType::end(&raw mut range_1).__i_,
            ) {
                {
                    rt::temp!(t_1, DictionaryEntry<vector_JsType>);
                    let v_2 = t_1.p();
                    (*v_2).position_hint = __Cr_optional_15d95::<usize>::__Cr_new_T_389_124fd(offset);
                    Self::MakeContainer_vector_u8_u8(&raw mut (*v_2).value, buf2, buf_size);
                    vector_DictionaryEntry_vector_u8::__Cr_push_back_T_65ee3(ret, t_1.live());
                }
            }
        }
        {
            let mut range_2 = rt::room!(vector_ElementOfImplCorpusType);
            TableOfRecentlyComparedBuffers_GetMatchingContainerDictionaryEntries_Lambda::<vector_JsType>::internal_call_u8_ptr_usize_const_e6c61(&raw mut range_2, &raw const get_offsets, buf2, buf_size);
            let _range_2 = rt::guard(&raw mut range_2);
            for offset in rt::values(
                vector_ElementOfImplCorpusType::begin(&raw mut range_2).__i_,
                vector_ElementOfImplCorpusType::end(&raw mut range_2).__i_,
            ) {
                {
                    rt::temp!(t_3, DictionaryEntry<vector_JsType>);
                    let v_4 = t_3.p();
                    (*v_4).position_hint = __Cr_optional_15d95::<usize>::__Cr_new_T_389_124fd(offset);
                    Self::MakeContainer_vector_u8_u8(&raw mut (*v_4).value, buf1, buf_size);
                    vector_DictionaryEntry_vector_u8::__Cr_push_back_T_65ee3(ret, t_3.live());
                }
            }
        }
        core::mem::forget(_entries);
    }

    #[inline]
    pub unsafe fn GetMatchingContainerDictionaryEntries_vector_u16_u8_ptr(
        ret: *mut vector_DictionaryEntry_vector_u16,
        val: *const vector_u16,
        buf1: *const u8,
        buf2: *const u8,
        buf_size: usize,
    ) {
        let val_size = vector_u16::size(val).wrapping_mul(size_of::<u16>());
        // Filter out some impossible to match cases.
        if (buf_size
            & TableOfRecentlyComparedBuffers_GetMatchingContainerDictionaryEntries_vector_u16_kBufSizeValueMask)
            != 0
            || val_size < buf_size
            || buf_size == 0
        {
            *ret = vector_DictionaryEntry_vector_u16::new();
            return;
        }
        let get_offsets =
            TableOfRecentlyComparedBuffers_GetMatchingContainerDictionaryEntries_Lambda::<vector_u16> { val };
        *ret = vector_DictionaryEntry_vector_u16::new();
        let _entries = rt::guard(ret);
        {
            let mut range_1 = rt::room!(vector_ElementOfImplCorpusType);
            TableOfRecentlyComparedBuffers_GetMatchingContainerDictionaryEntries_Lambda::<vector_u16>::internal_call_u8_ptr_usize_const_c8925(&raw mut range_1, &raw const get_offsets, buf1, buf_size);
            let _range_1 = rt::guard(&raw mut range_1);
            for offset in rt::values(
                vector_ElementOfImplCorpusType::begin(&raw mut range_1).__i_,
                vector_ElementOfImplCorpusType::end(&raw mut range_1).__i_,
            ) {
                {
                    rt::temp!(t_1, DictionaryEntry<vector_u16>);
                    let v_2 = t_1.p();
                    (*v_2).position_hint = __Cr_optional_15d95::<usize>::__Cr_new_T_389_124fd(offset);
                    Self::MakeContainer::<u16>(&raw mut (*v_2).value, buf2, buf_size);
                    vector_DictionaryEntry_vector_u16::__Cr_push_back_T_65ee3(ret, t_1.live());
                }
            }
        }
        {
            let mut range_2 = rt::room!(vector_ElementOfImplCorpusType);
            TableOfRecentlyComparedBuffers_GetMatchingContainerDictionaryEntries_Lambda::<vector_u16>::internal_call_u8_ptr_usize_const_c8925(&raw mut range_2, &raw const get_offsets, buf2, buf_size);
            let _range_2 = rt::guard(&raw mut range_2);
            for offset in rt::values(
                vector_ElementOfImplCorpusType::begin(&raw mut range_2).__i_,
                vector_ElementOfImplCorpusType::end(&raw mut range_2).__i_,
            ) {
                {
                    rt::temp!(t_3, DictionaryEntry<vector_u16>);
                    let v_4 = t_3.p();
                    (*v_4).position_hint = __Cr_optional_15d95::<usize>::__Cr_new_T_389_124fd(offset);
                    Self::MakeContainer::<u16>(&raw mut (*v_4).value, buf1, buf_size);
                    vector_DictionaryEntry_vector_u16::__Cr_push_back_T_65ee3(ret, t_3.live());
                }
            }
        }
        core::mem::forget(_entries);
    }
}

pub const TableOfRecentlyComparedBuffers_GetMatchingContainerDictionaryEntries_vector_i32_kBufSizeValueMask: usize =
    size_of::<i32>() - 1;

pub const TableOfRecentlyComparedBuffers_GetMatchingContainerDictionaryEntries_string_kBufSizeValueMask: usize =
    size_of::<i8>() - 1;

pub const TableOfRecentlyComparedBuffers_GetMatchingContainerDictionaryEntries_vector_u16_kBufSizeValueMask: usize =
    size_of::<u16>() - 1;

pub const TableOfRecentlyComparedBuffers_GetMatchingContainerDictionaryEntries_vector_u8_kBufSizeValueMask: usize =
    size_of::<u8>() - 1;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TableOfRecentlyComparedBuffers_GetMatchingContainerDictionaryEntries_Lambda<ContainerT> {
    pub val: *const ContainerT,
}

impl TableOfRecentlyComparedBuffers_GetMatchingContainerDictionaryEntries_Lambda<basic_string<i8>> {
    #[inline]
    pub unsafe fn internal_call_u8_ptr_usize_const_bc8bc(
        ret: *mut vector_ElementOfImplCorpusType,
        this: *const Self,
        s: *const u8,
        size: usize,
    ) {
        *ret = vector_ElementOfImplCorpusType::new();
        let _offsets = rt::guard(ret);
        let mut it = <basic_string<i8>>::__Cr_begin_const_a7072((*this).val);
        while !{
            it = search_554e(
                it,
                <basic_string<i8>>::__Cr_end_const_83253((*this).val),
                s as *const i8,
                s.add(size) as *const i8,
            );
            let p_1 = &raw mut it as *const __wrap_iter<*const i8>;
            let a_2 = <basic_string<i8>>::__Cr_end_const_83253((*this).val);
            __Cr_op_eq_T_T_1f82b::<i8>(*p_1, a_2)
        } {
            vector_ElementOfImplCorpusType::__Cr_push_back_usize_ref_dc848(
                ret,
                __Cr_op_sub_T_T_218_d2053::<i8>(it, <basic_string<i8>>::__Cr_begin_const_a7072((*this).val)) as usize,
            );
            __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut it);
        }
        core::mem::forget(_offsets);
    }
}

impl TableOfRecentlyComparedBuffers_GetMatchingContainerDictionaryEntries_Lambda<vector_i32> {
    #[inline]
    pub unsafe fn internal_call_u8_ptr_usize_const_ccc3e(
        ret: *mut vector_ElementOfImplCorpusType,
        this: *const Self,
        s: *const u8,
        size: usize,
    ) {
        *ret = vector_ElementOfImplCorpusType::new();
        let _offsets = rt::guard(ret);
        let mut it = vector_i32::begin_const((*this).val);
        while !{
            it = search_c547(it, vector_i32::end_const((*this).val), s as *const i32, s.add(size) as *const i32);
            let p_1 = &raw mut it as *const __wrap_iter<*const i32>;
            let a_2 = vector_i32::end_const((*this).val);
            __Cr_op_eq_T_T_1f82b::<i32>(*p_1, a_2)
        } {
            vector_ElementOfImplCorpusType::__Cr_push_back_usize_ref_dc848(
                ret,
                __Cr_op_sub_T_T_218_d2053::<i32>(it, vector_i32::begin_const((*this).val)) as usize,
            );
            __wrap_iter::<*const i32>::__Cr_op_inc_9f5ff(&raw mut it);
        }
        core::mem::forget(_offsets);
    }
}

impl TableOfRecentlyComparedBuffers_GetMatchingContainerDictionaryEntries_Lambda<vector_JsType> {
    #[inline]
    pub unsafe fn internal_call_u8_ptr_usize_const_e6c61(
        ret: *mut vector_ElementOfImplCorpusType,
        this: *const Self,
        s: *const u8,
        size: usize,
    ) {
        *ret = vector_ElementOfImplCorpusType::new();
        let _offsets = rt::guard(ret);
        let mut it = vector_JsType::begin_const((*this).val);
        while !{
            it = search_295e(it, vector_JsType::end_const((*this).val), s, s.add(size));
            let p_1 = &raw mut it as *const __wrap_iter<*const u8>;
            let a_2 = vector_JsType::end_const((*this).val);
            __Cr_op_eq_T_T_1f82b::<u8>(*p_1, a_2)
        } {
            vector_ElementOfImplCorpusType::__Cr_push_back_usize_ref_dc848(
                ret,
                __Cr_op_sub_T_T_218_d2053::<u8>(it, vector_JsType::begin_const((*this).val)) as usize,
            );
            __wrap_iter::<*const u8>::__Cr_op_inc_9f5ff(&raw mut it);
        }
        core::mem::forget(_offsets);
    }
}

impl TableOfRecentlyComparedBuffers_GetMatchingContainerDictionaryEntries_Lambda<vector_u16> {
    #[inline]
    pub unsafe fn internal_call_u8_ptr_usize_const_c8925(
        ret: *mut vector_ElementOfImplCorpusType,
        this: *const Self,
        s: *const u8,
        size: usize,
    ) {
        *ret = vector_ElementOfImplCorpusType::new();
        let _offsets = rt::guard(ret);
        let mut it = vector_u16::begin_const((*this).val);
        while !{
            it = search_d87c(it, vector_u16::end_const((*this).val), s as *const u16, s.add(size) as *const u16);
            let p_1 = &raw mut it as *const __wrap_iter<*const u16>;
            let a_2 = vector_u16::end_const((*this).val);
            __Cr_op_eq_T_T_1f82b::<u16>(*p_1, a_2)
        } {
            vector_ElementOfImplCorpusType::__Cr_push_back_usize_ref_dc848(
                ret,
                __Cr_op_sub_T_T_218_d2053::<u16>(it, vector_u16::begin_const((*this).val)) as usize,
            );
            __wrap_iter::<*const u16>::__Cr_op_inc_9f5ff(&raw mut it);
        }
        core::mem::forget(_offsets);
    }
}

impl TableOfRecentlyComparedBuffers {
    #[inline]
    pub unsafe fn GetSize(this: *const Self) -> usize {
        if (*this).compact_ { (*this).insert_index_ } else { Self::kTableSize }
    }

    #[inline]
    pub unsafe fn GetRandomOffset(this: *const Self, prng: BitGenRef) -> usize {
        let size = Self::GetSize(this);
        if size == 0 { 0 } else { ChooseOffset(size, prng) }
    }

    #[inline]
    pub unsafe fn GetRandomEntry(
        this: *const Self,
        prng: BitGenRef,
    ) -> *const TableOfRecentlyComparedBuffers_ComparedBufferEntry {
        __Cr_array_b7f31::<TableOfRecentlyComparedBuffers_ComparedBufferEntry, 128>::op_index_const(
            &raw const (*this).table_,
            Self::GetRandomOffset(this, prng),
        )
    }

    #[inline]
    pub unsafe fn GetRandomSide_string(
        ret: *mut optional_DictionaryEntry_string,
        prng: BitGenRef,
        buf1: *const u8,
        buf2: *const u8,
        buf_size: usize,
    ) {
        if (buf_size & TableOfRecentlyComparedBuffers_GetRandomSide_string_kBufSizeValueMask) != 0 || buf_size == 0 {
            *ret = optional_DictionaryEntry_string::__Cr_new_nullopt_t_77985(nullopt);
            return;
        }
        if RandomBool(prng) {
            {
                rt::temp!(t_1, DictionaryEntry<basic_string<i8>>);
                let v_2 = t_1.p();
                (*v_2).position_hint = __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt);
                Self::MakeContainer_string_i8(&raw mut (*v_2).value, buf1, buf_size);
                optional_DictionaryEntry_string::ctor_DictionaryEntry_string_0(ret, t_1.live());
            }
        } else {
            {
                rt::temp!(t_3, DictionaryEntry<basic_string<i8>>);
                let v_4 = t_3.p();
                (*v_4).position_hint = __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt);
                Self::MakeContainer_string_i8(&raw mut (*v_4).value, buf2, buf_size);
                optional_DictionaryEntry_string::ctor_DictionaryEntry_string_0(ret, t_3.live());
            }
        }
    }

    #[inline]
    pub unsafe fn GetRandomSide<T: Copy, const N: usize>(
        ret: *mut __Cr_optional_695cf<
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            __Cr___optional_move_base_b371d<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                __Cr___optional_destruct_base_85709<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            >,
        >,
        prng: BitGenRef,
        buf1: *const u8,
        buf2: *const u8,
        buf_size: usize,
    ) where
        DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
        __Cr_vector_a38e9<T, allocator<T>>: rt::Destroy,
        __Cr___split_buffer_03b59<T>: rt::Destroy,
    {
        if (buf_size & N) != 0 || buf_size == 0 {
            *ret = __Cr_optional_695cf::<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                __Cr___optional_move_base_b371d<
                    DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                    __Cr___optional_destruct_base_85709<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
                >,
            >::__Cr_new_nullopt_t_77985(nullopt);
            return;
        }
        if RandomBool(prng) {
            *ret = {
                rt::temp!(t_1, DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>);
                let v_2 = t_1.p();
                (*v_2).position_hint = __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt);
                Self::MakeContainer::<T>(&raw mut (*v_2).value, buf1, buf_size);
                __Cr_optional_695cf::<
                    DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                    __Cr___optional_move_base_b371d<
                        DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                        __Cr___optional_destruct_base_85709<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
                    >,
                >::__Cr_new_T_389_3066f(t_1.live())
            };
        } else {
            *ret = {
                rt::temp!(t_3, DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>);
                let v_4 = t_3.p();
                (*v_4).position_hint = __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt);
                Self::MakeContainer::<T>(&raw mut (*v_4).value, buf2, buf_size);
                __Cr_optional_695cf::<
                    DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                    __Cr___optional_move_base_b371d<
                        DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                        __Cr___optional_destruct_base_85709<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
                    >,
                >::__Cr_new_T_389_3066f(t_3.live())
            };
        }
    }

    #[inline]
    pub unsafe fn MakeContainer<T: Copy>(ret: *mut __Cr_vector_a38e9<T, allocator<T>>, buf: *const u8, buf_size: usize)
    where
        __Cr_vector_a38e9<T, allocator<T>>: rt::Destroy,
        __Cr___split_buffer_03b59<T>: rt::Destroy,
    {
        *ret = __Cr_vector_a38e9::<T, allocator<T>>::new();
        let _result = rt::guard(ret);
        __Cr_copy_T_T_T_128_8d363::<T>(
            buf as *const T,
            buf.add(buf_size) as *const T,
            back_inserter::<__Cr_vector_a38e9<T, allocator<T>>>(ret),
        );
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn GetRandomSide_vector_u8(
        ret: *mut optional_DictionaryEntry_vector_u8,
        prng: BitGenRef,
        buf1: *const u8,
        buf2: *const u8,
        buf_size: usize,
    ) {
        if (buf_size & TableOfRecentlyComparedBuffers_GetRandomSide_vector_u8_kBufSizeValueMask) != 0 || buf_size == 0 {
            *ret = optional_DictionaryEntry_vector_u8::__Cr_new_nullopt_t_77985(nullopt);
            return;
        }
        if RandomBool(prng) {
            *ret = {
                rt::temp!(t_1, DictionaryEntry<vector_JsType>);
                let v_2 = t_1.p();
                (*v_2).position_hint = __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt);
                Self::MakeContainer_vector_u8_u8(&raw mut (*v_2).value, buf1, buf_size);
                optional_DictionaryEntry_vector_u8::__Cr_new_T_389_3066f(t_1.live())
            };
        } else {
            *ret = {
                rt::temp!(t_3, DictionaryEntry<vector_JsType>);
                let v_4 = t_3.p();
                (*v_4).position_hint = __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt);
                Self::MakeContainer_vector_u8_u8(&raw mut (*v_4).value, buf2, buf_size);
                optional_DictionaryEntry_vector_u8::__Cr_new_T_389_3066f(t_3.live())
            };
        }
    }
}

pub const TableOfRecentlyComparedBuffers_GetRandomSide_vector_i32_kBufSizeValueMask: usize = size_of::<i32>() - 1;

pub const TableOfRecentlyComparedBuffers_GetRandomSide_string_kBufSizeValueMask: usize = size_of::<i8>() - 1;

pub const TableOfRecentlyComparedBuffers_GetRandomSide_vector_u16_kBufSizeValueMask: usize = size_of::<u16>() - 1;

pub const TableOfRecentlyComparedBuffers_GetRandomSide_vector_u8_kBufSizeValueMask: usize = size_of::<u8>() - 1;

impl TableOfRecentlyComparedBuffers {
    #[inline]
    pub unsafe fn MakeContainer_string_i8(ret: *mut basic_string<i8>, buf: *const u8, buf_size: usize) {
        <basic_string<i8>>::ctor(ret);
        let _result = rt::guard(ret);
        copy_const_i8_ptr_dcd2(
            buf as *const i8,
            buf.add(buf_size) as *const i8,
            back_inserter::<basic_string<i8>>(ret),
        );
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn MakeContainer_vector_u8_u8(ret: *mut vector_JsType, buf: *const u8, buf_size: usize) {
        *ret = vector_JsType::new();
        let _result = rt::guard(ret);
        copy_const_u8_ptr_8c4c(buf, buf.add(buf_size), back_inserter::<vector_JsType>(ret));
        core::mem::forget(_result);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TablesOfRecentCompares {
    pub i8_cmp_table: TableOfRecentCompares<u8, 4096>,
    pub i16_cmp_table: TableOfRecentCompares<u16, 2048>,
    pub i32_cmp_table: TableOfRecentCompares<u32, 1024>,
    pub i64_cmp_table: TableOfRecentCompares<usize, 512>,
    pub mem_cmp_table: TableOfRecentlyComparedBuffers,
}

impl TablesOfRecentCompares {
    #[inline]
    pub unsafe fn Get_0(this: *const Self) -> *const TableOfRecentlyComparedBuffers { &raw const (*this).mem_cmp_table }

    #[inline]
    pub unsafe fn Get_1(this: *const Self) -> *const TableOfRecentCompares<u8, 4096> { &raw const (*this).i8_cmp_table }

    #[inline]
    pub unsafe fn Get_2(this: *const Self) -> *const TableOfRecentCompares<u16, 2048> {
        &raw const (*this).i16_cmp_table
    }

    #[inline]
    pub unsafe fn Get_4(this: *const Self) -> *const TableOfRecentCompares<u32, 1024> {
        &raw const (*this).i32_cmp_table
    }

    #[inline]
    pub unsafe fn Get_8(this: *const Self) -> *const TableOfRecentCompares<usize, 512> {
        &raw const (*this).i64_cmp_table
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntegerDictionary<T> {
    pub dictionary_: __Cr_vector_a38e9<T, allocator<T>>,
}

impl<T: Copy> IntegerDictionary<T> {
    #[inline]
    pub unsafe fn new() -> Self { Self { dictionary_: __Cr_vector_a38e9::<T, allocator<T>>::new() } }

    #[inline]
    pub unsafe fn new_T(p1: *mut Self) -> Self {
        Self { dictionary_: __Cr_vector_a38e9::<T, allocator<T>>::__Cr_new_T_8c437(&raw mut (*p1).dictionary_) }
    }

    #[inline]
    pub unsafe fn internal_ctor_T_c418b(this: *mut Self, p1: *const Self)
    where
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
    {
        __Cr_vector_a38e9::<T, allocator<T>>::__Cr_ctor_T_02379(
            &raw mut (*this).dictionary_,
            &raw const (*p1).dictionary_,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_vector_a38e9::<T, allocator<T>>::__Cr_dtor_6810b(&raw mut (*this).dictionary_);
    }

    #[inline]
    pub unsafe fn internal_ctor_T_1fc7f(this: *mut Self, p1: *const Self)
    where
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
    {
        __Cr_vector_a38e9::<T, allocator<T>>::__Cr_ctor_T_b7b0f(
            &raw mut (*this).dictionary_,
            &raw const (*p1).dictionary_,
        );
    }

    #[inline]
    pub unsafe fn internal_AddEntry_T_91923(this: *mut Self, val: T)
    where
        __Cr___split_buffer_03b59<T>: rt::Destroy,
    {
        __Cr_vector_a38e9::<T, allocator<T>>::__Cr_push_back_T_6a5d9(&raw mut (*this).dictionary_, val);
    }

    #[inline]
    pub unsafe fn internal_AddEntry_T_f1b51(this: *mut Self, val: T)
    where
        __Cr___split_buffer_03b59<T>: rt::Destroy,
    {
        __Cr_vector_a38e9::<T, allocator<T>>::__Cr_push_back_T_7444b(&raw mut (*this).dictionary_, val);
    }

    #[inline]
    pub unsafe fn IsEmpty(this: *const Self) -> bool {
        __Cr_vector_a38e9::<T, allocator<T>>::empty(&raw const (*this).dictionary_)
    }

    #[inline]
    pub unsafe fn GetRandomSavedEntry(this: *const Self, prng: BitGenRef) -> T {
        *__Cr_vector_a38e9::<T, allocator<T>>::op_index_const(
            &raw const (*this).dictionary_,
            ChooseOffset(__Cr_vector_a38e9::<T, allocator<T>>::size(&raw const (*this).dictionary_), prng),
        )
    }

    #[inline]
    pub unsafe fn Size(this: *const Self) -> usize {
        __Cr_vector_a38e9::<T, allocator<T>>::size(&raw const (*this).dictionary_)
    }
}

impl IntegerDictionary<i8> {
    #[inline]
    pub unsafe fn MatchEntriesFromTableOfRecentCompares(
        this: *mut Self,
        val: i8,
        torc: *const TablesOfRecentCompares,
        min: i8,
        max: i8,
    ) {
        {
            rt::temp!(t_1, vector_i8);
            TableOfRecentCompares::<u8, 4096>::GetMatchingIntegerDictionaryEntries_i8(
                t_1.p(),
                TablesOfRecentCompares::Get_1(torc),
                val,
                min,
                max,
            );
            vector_i8::__Cr_op_assign_T_3184f(&raw mut (*this).dictionary_, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn GetRandomTORCEntry(
        val: i8,
        prng: BitGenRef,
        torc: *const TablesOfRecentCompares,
        min: i8,
        max: i8,
    ) -> __Cr_optional_15d95<i8> {
        let table = TablesOfRecentCompares::Get_1(torc);
        let random_offset = TableOfRecentCompares::<u8, 4096>::GetRandomOffset::<
            { TableOfRecentCompares::<u8, 4096>::internal_kTableSize_8ba0f },
        >(table, prng);
        let mut result = TableOfRecentCompares::<u8, 4096>::GetMatchingIntegerDictionaryEntry_i8_i8(
            table,
            val,
            random_offset,
            min,
            max,
        );
        if !result.base.base.base.base.base.__Cr_has_value_const_bef97() {
            result = TableOfRecentCompares::<u8, 4096>::GetRandomSide_i8(table, prng, random_offset, min, max);
        }
        result
    }
}

impl IntegerDictionary<i32> {
    #[inline]
    pub unsafe fn MatchEntriesFromTableOfRecentCompares_i32(
        this: *mut Self,
        val: i32,
        torc: *const TablesOfRecentCompares,
        min: i32,
        max: i32,
    ) {
        {
            rt::temp!(t_1, vector_i32);
            TableOfRecentCompares::<u32, 1024>::GetMatchingIntegerDictionaryEntries_i32(
                t_1.p(),
                TablesOfRecentCompares::Get_4(torc),
                val,
                min,
                max,
            );
            vector_i32::__Cr_op_assign_T_3184f(&raw mut (*this).dictionary_, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn GetRandomTORCEntry_i32(
        val: i32,
        prng: BitGenRef,
        torc: *const TablesOfRecentCompares,
        min: i32,
        max: i32,
    ) -> __Cr_optional_15d95<i32> {
        let table = TablesOfRecentCompares::Get_4(torc);
        let random_offset = TableOfRecentCompares::<u32, 1024>::GetRandomOffset::<
            { TableOfRecentCompares::<u32, 1024>::internal_kTableSize_c776e },
        >(table, prng);
        let mut result = TableOfRecentCompares::<u32, 1024>::GetMatchingIntegerDictionaryEntry_i32_i32(
            table,
            val,
            random_offset,
            min,
            max,
        );
        if !result.base.base.base.base.base.__Cr_has_value_const_bef97() {
            result = TableOfRecentCompares::<u32, 1024>::GetRandomSide_i32(table, prng, random_offset, min, max);
        }
        result
    }
}

impl IntegerDictionary<u8> {
    #[inline]
    pub unsafe fn MatchEntriesFromTableOfRecentCompares_u8(
        this: *mut Self,
        val: u8,
        torc: *const TablesOfRecentCompares,
        min: u8,
        max: u8,
    ) {
        {
            rt::temp!(t_1, vector_JsType);
            TableOfRecentCompares::<u8, 4096>::GetMatchingIntegerDictionaryEntries_u8(
                t_1.p(),
                TablesOfRecentCompares::Get_1(torc),
                val,
                min,
                max,
            );
            vector_JsType::__Cr_op_assign_T_3184f(&raw mut (*this).dictionary_, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn GetRandomTORCEntry_u8(
        val: u8,
        prng: BitGenRef,
        torc: *const TablesOfRecentCompares,
        min: u8,
        max: u8,
    ) -> __Cr_optional_15d95<u8> {
        let table = TablesOfRecentCompares::Get_1(torc);
        let random_offset = TableOfRecentCompares::<u8, 4096>::GetRandomOffset::<
            { TableOfRecentCompares::<u8, 4096>::internal_kTableSize_8ba0f },
        >(table, prng);
        let mut result = TableOfRecentCompares::<u8, 4096>::GetMatchingIntegerDictionaryEntry_u8_u8(
            table,
            val,
            random_offset,
            min,
            max,
        );
        if !result.base.base.base.base.base.__Cr_has_value_const_bef97() {
            result = TableOfRecentCompares::<u8, 4096>::GetRandomSide_u8(table, prng, random_offset, min, max);
        }
        result
    }
}

impl IntegerDictionary<u32> {
    #[inline]
    pub unsafe fn MatchEntriesFromTableOfRecentCompares_u32(
        this: *mut Self,
        val: u32,
        torc: *const TablesOfRecentCompares,
        min: u32,
        max: u32,
    ) {
        {
            rt::temp!(t_1, vector_BigO);
            TableOfRecentCompares::<u32, 1024>::GetMatchingIntegerDictionaryEntries_u32(
                t_1.p(),
                TablesOfRecentCompares::Get_4(torc),
                val,
                min,
                max,
            );
            vector_BigO::__Cr_op_assign_T_3184f(&raw mut (*this).dictionary_, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn GetRandomTORCEntry_u32(
        val: u32,
        prng: BitGenRef,
        torc: *const TablesOfRecentCompares,
        min: u32,
        max: u32,
    ) -> __Cr_optional_15d95<u32> {
        let table = TablesOfRecentCompares::Get_4(torc);
        let random_offset = TableOfRecentCompares::<u32, 1024>::GetRandomOffset::<
            { TableOfRecentCompares::<u32, 1024>::internal_kTableSize_c776e },
        >(table, prng);
        let mut result = TableOfRecentCompares::<u32, 1024>::GetMatchingIntegerDictionaryEntry_u32_u32(
            table,
            val,
            random_offset,
            min,
            max,
        );
        if !result.base.base.base.base.base.__Cr_has_value_const_bef97() {
            result = TableOfRecentCompares::<u32, 1024>::GetRandomSide_u32(table, prng, random_offset, min, max);
        }
        result
    }
}

impl IntegerDictionary<u16> {
    #[inline]
    pub unsafe fn MatchEntriesFromTableOfRecentCompares_u16(
        this: *mut Self,
        val: u16,
        torc: *const TablesOfRecentCompares,
        min: u16,
        max: u16,
    ) {
        {
            rt::temp!(t_1, vector_u16);
            TableOfRecentCompares::<u16, 2048>::GetMatchingIntegerDictionaryEntries_u16(
                t_1.p(),
                TablesOfRecentCompares::Get_2(torc),
                val,
                min,
                max,
            );
            vector_u16::__Cr_op_assign_T_3184f(&raw mut (*this).dictionary_, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn GetRandomTORCEntry_u16(
        val: u16,
        prng: BitGenRef,
        torc: *const TablesOfRecentCompares,
        min: u16,
        max: u16,
    ) -> __Cr_optional_15d95<u16> {
        let table = TablesOfRecentCompares::Get_2(torc);
        let random_offset = TableOfRecentCompares::<u16, 2048>::GetRandomOffset::<
            { TableOfRecentCompares::<u16, 2048>::internal_kTableSize_f06b0 },
        >(table, prng);
        let mut result = TableOfRecentCompares::<u16, 2048>::GetMatchingIntegerDictionaryEntry_u16_u16(
            table,
            val,
            random_offset,
            min,
            max,
        );
        if !result.base.base.base.base.base.__Cr_has_value_const_bef97() {
            result = TableOfRecentCompares::<u16, 2048>::GetRandomSide_u16(table, prng, random_offset, min, max);
        }
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainerDictionary<ContainerT> {
    pub dictionary_: __Cr_vector_a38e9<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>,
}

impl<ContainerT: Copy> ContainerDictionary<ContainerT> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            dictionary_: __Cr_vector_a38e9::<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>::new(
            ),
        }
    }

    #[inline]
    pub unsafe fn new_T(p1: *mut Self) -> Self {
        Self { dictionary_: __Cr_vector_a38e9::<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>::__Cr_new_T_8c437(&raw mut (*p1).dictionary_) }
    }

    #[inline]
    pub unsafe fn IsEmpty(this: *const Self) -> bool {
        __Cr_vector_a38e9::<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>::empty(
            &raw const (*this).dictionary_,
        )
    }

    #[inline]
    pub unsafe fn GetRandomSavedEntry(this: *const Self, prng: BitGenRef) -> *const DictionaryEntry<ContainerT> {
        __Cr_vector_a38e9::<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>::op_index_const(
            &raw const (*this).dictionary_,
            ChooseOffset(
                __Cr_vector_a38e9::<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>::size(
                    &raw const (*this).dictionary_,
                ),
                prng,
            ),
        )
    }

    #[inline]
    pub unsafe fn Size(this: *const Self) -> usize {
        __Cr_vector_a38e9::<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>::size(
            &raw const (*this).dictionary_,
        )
    }
}

impl ContainerDictionary<basic_string<i8>> {
    #[inline]
    pub unsafe fn ctor_ContainerDictionary_string_ref(this: *mut Self, p1: *const Self) {
        vector_DictionaryEntry_string::ctor_vector_DictionaryEntry_string_ref(
            &raw mut (*this).dictionary_,
            &raw const (*p1).dictionary_,
        );
    }

    #[inline]
    pub unsafe fn internal_dtor_f2847(this: *mut Self) {
        vector_DictionaryEntry_string::__Cr_dtor_19ebe(&raw mut (*this).dictionary_);
    }

    #[inline]
    pub unsafe fn MatchEntriesFromTableOfRecentCompares(
        this: *mut Self,
        val: *const basic_string<i8>,
        torc: *const TablesOfRecentCompares,
    ) {
        {
            rt::temp!(t_1, vector_DictionaryEntry_string);
            TableOfRecentlyComparedBuffers::GetMatchingContainerDictionaryEntries_string(
                t_1.p(),
                TablesOfRecentCompares::Get_0(torc),
                val,
            );
            vector_DictionaryEntry_string::op_assign_vector_DictionaryEntry_string_ref(
                &raw mut (*this).dictionary_,
                t_1.live(),
            );
        }
        // we also try to find entries from TableOfRecentCompares.i32/i64.
        Self::AddMatchingIntegerDictionaryEntriesFromTORC(this, val, torc);
    }

    #[inline]
    pub unsafe fn AddEntry_DictionaryEntry_string_ref(this: *mut Self, val: *mut DictionaryEntry<basic_string<i8>>) {
        vector_DictionaryEntry_string::push_back_DictionaryEntry_string_ref(&raw mut (*this).dictionary_, val);
    }

    #[inline]
    pub unsafe fn GetRandomTORCEntry(
        ret: *mut optional_DictionaryEntry_string,
        val: *const basic_string<i8>,
        mut prng: BitGenRef,
        torc: *const TablesOfRecentCompares,
    ) {
        *ret = optional_DictionaryEntry_string::__Cr_new_nullopt_t_77985(nullopt);
        let _result = rt::guard(ret);
        // Get from mem_cmp_table or i*_cmp_table with 50/50 probability.
        if RandomBool(prng) {
            let memcmp_entry =
                TableOfRecentlyComparedBuffers::GetRandomEntry(TablesOfRecentCompares::Get_0(torc), prng);
            let mut matches = rt::room!(vector_DictionaryEntry_string);
            TableOfRecentlyComparedBuffers::GetMatchingContainerDictionaryEntries_string_u8_ptr(
                &raw mut matches,
                val,
                __Cr_array_b7f31::<u8, 128>::data_const(&raw const (*memcmp_entry).buf1),
                __Cr_array_b7f31::<u8, 128>::data_const(&raw const (*memcmp_entry).buf2),
                (*memcmp_entry).buf_size,
            );
            let _matches = rt::guard(&raw mut matches);
            if !vector_DictionaryEntry_string::empty(&raw const matches) {
                optional_DictionaryEntry_string::op_assign_DictionaryEntry_string_ref_0(
                    ret,
                    vector_DictionaryEntry_string::op_index_const(
                        &raw const matches,
                        ChooseOffset(vector_DictionaryEntry_string::size(&raw const matches), prng),
                    ),
                );
            } else {
                {
                    rt::temp!(t_1, optional_DictionaryEntry_string);
                    TableOfRecentlyComparedBuffers::GetRandomSide_string(
                        t_1.p(),
                        prng,
                        __Cr_array_b7f31::<u8, 128>::data_const(&raw const (*memcmp_entry).buf1),
                        __Cr_array_b7f31::<u8, 128>::data_const(&raw const (*memcmp_entry).buf2),
                        (*memcmp_entry).buf_size,
                    );
                    optional_DictionaryEntry_string::op_assign_optional_DictionaryEntry_string_ref(ret, t_1.live());
                }
            }
        } else {
            let swap_byte_order = RandomBool(prng);
            match Uniform_i32_BitGenRef_ref(&raw mut prng, 0, 3) {
                0 => {
                    let i32_entry = TableOfRecentCompares::<u32, 1024>::GetRandomEntry::<
                        { TableOfRecentCompares::<u32, 1024>::internal_kTableSize_c776e },
                    >(TablesOfRecentCompares::Get_4(torc), prng);
                    let mut matches = rt::room!(vector_DictionaryEntry_string);
                    Self::GetMatchingContainerDictionaryEntriesFromInteger_u32(
                        &raw mut matches,
                        val,
                        i32_entry.lhs,
                        i32_entry.rhs,
                        swap_byte_order,
                    );
                    let _matches_2 = rt::guard(&raw mut matches);
                    if !vector_DictionaryEntry_string::empty(&raw const matches) {
                        optional_DictionaryEntry_string::op_assign_DictionaryEntry_string_ref_0(
                            ret,
                            vector_DictionaryEntry_string::op_index_const(
                                &raw const matches,
                                ChooseOffset(vector_DictionaryEntry_string::size(&raw const matches), prng),
                            ),
                        );
                    }
                }
                1 => {
                    // Somewhere in the past we observe that some implicit type
                    // promotion will lead to no match found. So we try to cast 64bit
                    // types to 32bit types and find matches. Demotion is explicit so we
                    // do not consider that here.
                    let i64_entry = TableOfRecentCompares::<usize, 512>::GetRandomEntry::<
                        { TableOfRecentCompares::<usize, 512>::internal_kTableSize_5aa4d },
                    >(TablesOfRecentCompares::Get_8(torc), prng);
                    let mut matches = rt::room!(vector_DictionaryEntry_string);
                    Self::GetMatchingContainerDictionaryEntriesFromIntegerWithCastTo_u32_usize(
                        &raw mut matches,
                        val,
                        i64_entry.lhs,
                        i64_entry.rhs,
                        swap_byte_order,
                    );
                    let _matches_3 = rt::guard(&raw mut matches);
                    if !vector_DictionaryEntry_string::empty(&raw const matches) {
                        optional_DictionaryEntry_string::op_assign_DictionaryEntry_string_ref_0(
                            ret,
                            vector_DictionaryEntry_string::op_index_const(
                                &raw const matches,
                                ChooseOffset(vector_DictionaryEntry_string::size(&raw const matches), prng),
                            ),
                        );
                    }
                }
                2 => {
                    let i64_entry = TableOfRecentCompares::<usize, 512>::GetRandomEntry::<
                        { TableOfRecentCompares::<usize, 512>::internal_kTableSize_5aa4d },
                    >(TablesOfRecentCompares::Get_8(torc), prng);
                    let mut matches = rt::room!(vector_DictionaryEntry_string);
                    Self::GetMatchingContainerDictionaryEntriesFromInteger_usize(
                        &raw mut matches,
                        val,
                        i64_entry.lhs,
                        i64_entry.rhs,
                        swap_byte_order,
                    );
                    let _matches_4 = rt::guard(&raw mut matches);
                    if !vector_DictionaryEntry_string::empty(&raw const matches) {
                        optional_DictionaryEntry_string::op_assign_DictionaryEntry_string_ref_0(
                            ret,
                            vector_DictionaryEntry_string::op_index_const(
                                &raw const matches,
                                ChooseOffset(vector_DictionaryEntry_string::size(&raw const matches), prng),
                            ),
                        );
                    }
                }
                _ => {}
            }
        }
        core::mem::forget(_result);
    }

    /// Assuming the format and the system running this fuzzer has the
    /// same endian.
    #[inline]
    pub unsafe fn GetMatchingContainerDictionaryEntriesFromInteger_u32(
        ret: *mut vector_DictionaryEntry_string,
        val: *const basic_string<i8>,
        mut lhs: u32,
        mut rhs: u32,
        swap_byte_order: bool,
    ) {
        if swap_byte_order {
            lhs = SwapByteOrder_u32(lhs);
            rhs = SwapByteOrder_u32(rhs);
        }
        TableOfRecentlyComparedBuffers::GetMatchingContainerDictionaryEntries_string_u8_ptr(
            ret,
            val,
            &raw mut lhs as *const u8,
            &raw mut rhs as *const u8,
            size_of::<u32>(),
        );
    }

    #[inline]
    pub unsafe fn GetMatchingContainerDictionaryEntriesFromInteger_usize(
        ret: *mut vector_DictionaryEntry_string,
        val: *const basic_string<i8>,
        mut lhs: usize,
        mut rhs: usize,
        swap_byte_order: bool,
    ) {
        if swap_byte_order {
            lhs = SwapByteOrder_usize(lhs);
            rhs = SwapByteOrder_usize(rhs);
        }
        TableOfRecentlyComparedBuffers::GetMatchingContainerDictionaryEntries_string_u8_ptr(
            ret,
            val,
            &raw mut lhs as *const u8,
            &raw mut rhs as *const u8,
            size_of::<usize>(),
        );
    }

    #[inline]
    pub unsafe fn GetMatchingContainerDictionaryEntriesFromIntegerWithCastTo_u32_usize(
        ret: *mut vector_DictionaryEntry_string,
        val: *const basic_string<i8>,
        lhs: usize,
        rhs: usize,
        swap_byte_order: bool,
    ) {
        // Ignore overflows.
        let mut lhs_cast_to = lhs as u32;
        let mut rhs_cast_to = rhs as u32;
        if swap_byte_order {
            lhs_cast_to = SwapByteOrder_u32(lhs_cast_to);
            rhs_cast_to = SwapByteOrder_u32(rhs_cast_to);
        }
        TableOfRecentlyComparedBuffers::GetMatchingContainerDictionaryEntries_string_u8_ptr(
            ret,
            val,
            &raw mut lhs_cast_to as *const u8,
            &raw mut rhs_cast_to as *const u8,
            size_of::<u32>(),
        );
    }

    /// Cast integer types into byte arrays and use
    /// `GetMatchingContainerDictionaryEntry` to find matches in `val`.
    #[inline]
    pub unsafe fn AddMatchingIntegerDictionaryEntriesFromTORC(
        this: *mut Self,
        val: *const basic_string<i8>,
        torc: *const TablesOfRecentCompares,
    ) {
        {
            let mut t_1 = rt::room!([bool; 2]);
            *(&raw mut t_1 as *mut bool) = false;
            *(&raw mut t_1 as *mut bool).add(1) = true;
            let range_1 = initializer_list::<bool> { __begin_: &raw mut t_1 as *const bool, __size_: 2 };
            for swap_byte_order in rt::values(range_1.begin(), range_1.end()) {
                if <basic_string<i8>>::__Cr_size_const_a6eef(val) >= 4 {
                    let range_2 = TableOfRecentCompares::<u32, 1024>::GetTable(TablesOfRecentCompares::Get_4(torc));
                    for i in rt::each(
                        array_CompareEntry_1024::begin_const(range_2).__i_,
                        array_CompareEntry_1024::end_const(range_2).__i_,
                    ) {
                        let mut dict_entries_32 = rt::room!(vector_DictionaryEntry_string);
                        Self::GetMatchingContainerDictionaryEntriesFromInteger_u32(
                            &raw mut dict_entries_32,
                            val,
                            (*i).lhs,
                            (*i).rhs,
                            swap_byte_order,
                        );
                        let _dict_entries_32 = rt::guard(&raw mut dict_entries_32);
                        vector_DictionaryEntry_string::insert_9df3(
                            &raw mut (*this).dictionary_,
                            __wrap_iter_const_DictionaryEntry_string_ptr::new_T_56(vector_DictionaryEntry_string::end(
                                &raw mut (*this).dictionary_,
                            )),
                            vector_DictionaryEntry_string::begin_const(&raw const dict_entries_32),
                            vector_DictionaryEntry_string::end_const(&raw const dict_entries_32),
                        );
                    }
                    let range_3 = TableOfRecentCompares::<usize, 512>::GetTable(TablesOfRecentCompares::Get_8(torc));
                    for i in rt::each(
                        array_CompareEntry_512::begin_const(range_3).__i_,
                        array_CompareEntry_512::end_const(range_3).__i_,
                    ) {
                        let mut dict_entries_32 = rt::room!(vector_DictionaryEntry_string);
                        Self::GetMatchingContainerDictionaryEntriesFromIntegerWithCastTo_u32_usize(
                            &raw mut dict_entries_32,
                            val,
                            (*i).lhs,
                            (*i).rhs,
                            swap_byte_order,
                        );
                        let _dict_entries_32_2 = rt::guard(&raw mut dict_entries_32);
                        vector_DictionaryEntry_string::insert_9df3(
                            &raw mut (*this).dictionary_,
                            __wrap_iter_const_DictionaryEntry_string_ptr::new_T_56(vector_DictionaryEntry_string::end(
                                &raw mut (*this).dictionary_,
                            )),
                            vector_DictionaryEntry_string::begin_const(&raw const dict_entries_32),
                            vector_DictionaryEntry_string::end_const(&raw const dict_entries_32),
                        );
                    }
                }
                if <basic_string<i8>>::__Cr_size_const_a6eef(val) >= 8 {
                    let range_4 = TableOfRecentCompares::<usize, 512>::GetTable(TablesOfRecentCompares::Get_8(torc));
                    for i in rt::each(
                        array_CompareEntry_512::begin_const(range_4).__i_,
                        array_CompareEntry_512::end_const(range_4).__i_,
                    ) {
                        let mut dict_entries_64 = rt::room!(vector_DictionaryEntry_string);
                        Self::GetMatchingContainerDictionaryEntriesFromInteger_usize(
                            &raw mut dict_entries_64,
                            val,
                            (*i).lhs,
                            (*i).rhs,
                            swap_byte_order,
                        );
                        let _dict_entries_64 = rt::guard(&raw mut dict_entries_64);
                        vector_DictionaryEntry_string::insert_9df3(
                            &raw mut (*this).dictionary_,
                            __wrap_iter_const_DictionaryEntry_string_ptr::new_T_56(vector_DictionaryEntry_string::end(
                                &raw mut (*this).dictionary_,
                            )),
                            vector_DictionaryEntry_string::begin_const(&raw const dict_entries_64),
                            vector_DictionaryEntry_string::end_const(&raw const dict_entries_64),
                        );
                    }
                }
            }
        }
    }
}

impl<T: Copy> ContainerDictionary<__Cr_vector_a38e9<T, allocator<T>>> {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self)
    where
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
        vector__ConstructTransaction<
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            __Cr_vector_a38e9<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            >,
        >: rt::Destroy,
    {
        __Cr_vector_a38e9::<
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
        >::__Cr_ctor_T_cd193(&raw mut (*this).dictionary_, &raw const (*p1).dictionary_);
    }

    #[inline]
    pub unsafe fn internal_dtor_b50af(this: *mut Self) {
        __Cr_vector_a38e9::<
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
        >::__Cr_dtor_2ce33(&raw mut (*this).dictionary_);
    }

    #[inline]
    pub unsafe fn AddEntry(this: *mut Self, val: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>)
    where
        __Cr___split_buffer_03b59<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>: rt::Destroy,
    {
        __Cr_vector_a38e9::<
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
        >::__Cr_push_back_T_65ee3(&raw mut (*this).dictionary_, val);
    }
}

impl ContainerDictionary<vector_JsType> {
    #[inline]
    pub unsafe fn ctor_ContainerDictionary_vector_u8_ref(this: *mut Self, p1: *const Self) {
        vector_DictionaryEntry_vector_u8::ctor_vector_DictionaryEntry_vector_u8_ref(
            &raw mut (*this).dictionary_,
            &raw const (*p1).dictionary_,
        );
    }

    #[inline]
    pub unsafe fn MatchEntriesFromTableOfRecentCompares_vector_u8_ref(
        this: *mut Self,
        val: *const vector_JsType,
        torc: *const TablesOfRecentCompares,
    ) {
        {
            rt::temp!(t_1, vector_DictionaryEntry_vector_u8);
            TableOfRecentlyComparedBuffers::GetMatchingContainerDictionaryEntries_vector_u8(
                t_1.p(),
                TablesOfRecentCompares::Get_0(torc),
                val,
            );
            vector_DictionaryEntry_vector_u8::__Cr_op_assign_T_ae72b(&raw mut (*this).dictionary_, t_1.live());
        }
        // we also try to find entries from TableOfRecentCompares.i32/i64.
        Self::AddMatchingIntegerDictionaryEntriesFromTORC_vector_u8_ref(this, val, torc);
    }

    #[inline]
    pub unsafe fn GetRandomTORCEntry_vector_u8_ref(
        ret: *mut optional_DictionaryEntry_vector_u8,
        val: *const vector_JsType,
        mut prng: BitGenRef,
        torc: *const TablesOfRecentCompares,
    ) {
        *ret = optional_DictionaryEntry_vector_u8::__Cr_new_nullopt_t_77985(nullopt);
        let _result = rt::guard(ret);
        // Get from mem_cmp_table or i*_cmp_table with 50/50 probability.
        if RandomBool(prng) {
            let memcmp_entry =
                TableOfRecentlyComparedBuffers::GetRandomEntry(TablesOfRecentCompares::Get_0(torc), prng);
            let mut matches = rt::room!(vector_DictionaryEntry_vector_u8);
            TableOfRecentlyComparedBuffers::GetMatchingContainerDictionaryEntries_vector_u8_u8_ptr(
                &raw mut matches,
                val,
                __Cr_array_b7f31::<u8, 128>::data_const(&raw const (*memcmp_entry).buf1),
                __Cr_array_b7f31::<u8, 128>::data_const(&raw const (*memcmp_entry).buf2),
                (*memcmp_entry).buf_size,
            );
            let _matches = rt::guard(&raw mut matches);
            if !vector_DictionaryEntry_vector_u8::empty(&raw const matches) {
                optional_DictionaryEntry_vector_u8::op_assign_DictionaryEntry_vector_u8_ref_0(
                    ret,
                    vector_DictionaryEntry_vector_u8::op_index_const(
                        &raw const matches,
                        ChooseOffset(vector_DictionaryEntry_vector_u8::size(&raw const matches), prng),
                    ),
                );
            } else {
                {
                    rt::temp!(t_1, optional_DictionaryEntry_vector_u8);
                    TableOfRecentlyComparedBuffers::GetRandomSide_vector_u8(
                        t_1.p(),
                        prng,
                        __Cr_array_b7f31::<u8, 128>::data_const(&raw const (*memcmp_entry).buf1),
                        __Cr_array_b7f31::<u8, 128>::data_const(&raw const (*memcmp_entry).buf2),
                        (*memcmp_entry).buf_size,
                    );
                    optional_DictionaryEntry_vector_u8::__Cr_op_assign_T_95e0b(ret, t_1.live());
                }
            }
        } else {
            let swap_byte_order = RandomBool(prng);
            match Uniform_i32_BitGenRef_ref(&raw mut prng, 0, 3) {
                0 => {
                    let i32_entry = TableOfRecentCompares::<u32, 1024>::GetRandomEntry::<
                        { TableOfRecentCompares::<u32, 1024>::internal_kTableSize_c776e },
                    >(TablesOfRecentCompares::Get_4(torc), prng);
                    let mut matches = rt::room!(vector_DictionaryEntry_vector_u8);
                    Self::GetMatchingContainerDictionaryEntriesFromInteger_u32_vector_u8_ref(
                        &raw mut matches,
                        val,
                        i32_entry.lhs,
                        i32_entry.rhs,
                        swap_byte_order,
                    );
                    let _matches_2 = rt::guard(&raw mut matches);
                    if !vector_DictionaryEntry_vector_u8::empty(&raw const matches) {
                        optional_DictionaryEntry_vector_u8::op_assign_DictionaryEntry_vector_u8_ref_0(
                            ret,
                            vector_DictionaryEntry_vector_u8::op_index_const(
                                &raw const matches,
                                ChooseOffset(vector_DictionaryEntry_vector_u8::size(&raw const matches), prng),
                            ),
                        );
                    }
                }
                1 => {
                    // Somewhere in the past we observe that some implicit type
                    // promotion will lead to no match found. So we try to cast 64bit
                    // types to 32bit types and find matches. Demotion is explicit so we
                    // do not consider that here.
                    let i64_entry = TableOfRecentCompares::<usize, 512>::GetRandomEntry::<
                        { TableOfRecentCompares::<usize, 512>::internal_kTableSize_5aa4d },
                    >(TablesOfRecentCompares::Get_8(torc), prng);
                    let mut matches = rt::room!(vector_DictionaryEntry_vector_u8);
                    Self::GetMatchingContainerDictionaryEntriesFromIntegerWithCastTo_u32_usize_vector_u8_ref(
                        &raw mut matches,
                        val,
                        i64_entry.lhs,
                        i64_entry.rhs,
                        swap_byte_order,
                    );
                    let _matches_3 = rt::guard(&raw mut matches);
                    if !vector_DictionaryEntry_vector_u8::empty(&raw const matches) {
                        optional_DictionaryEntry_vector_u8::op_assign_DictionaryEntry_vector_u8_ref_0(
                            ret,
                            vector_DictionaryEntry_vector_u8::op_index_const(
                                &raw const matches,
                                ChooseOffset(vector_DictionaryEntry_vector_u8::size(&raw const matches), prng),
                            ),
                        );
                    }
                }
                2 => {
                    let i64_entry = TableOfRecentCompares::<usize, 512>::GetRandomEntry::<
                        { TableOfRecentCompares::<usize, 512>::internal_kTableSize_5aa4d },
                    >(TablesOfRecentCompares::Get_8(torc), prng);
                    let mut matches = rt::room!(vector_DictionaryEntry_vector_u8);
                    Self::GetMatchingContainerDictionaryEntriesFromInteger_usize_vector_u8_ref(
                        &raw mut matches,
                        val,
                        i64_entry.lhs,
                        i64_entry.rhs,
                        swap_byte_order,
                    );
                    let _matches_4 = rt::guard(&raw mut matches);
                    if !vector_DictionaryEntry_vector_u8::empty(&raw const matches) {
                        optional_DictionaryEntry_vector_u8::op_assign_DictionaryEntry_vector_u8_ref_0(
                            ret,
                            vector_DictionaryEntry_vector_u8::op_index_const(
                                &raw const matches,
                                ChooseOffset(vector_DictionaryEntry_vector_u8::size(&raw const matches), prng),
                            ),
                        );
                    }
                }
                _ => {}
            }
        }
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn GetMatchingContainerDictionaryEntriesFromInteger_u32_vector_u8_ref(
        ret: *mut vector_DictionaryEntry_vector_u8,
        val: *const vector_JsType,
        mut lhs: u32,
        mut rhs: u32,
        swap_byte_order: bool,
    ) {
        if swap_byte_order {
            lhs = SwapByteOrder_u32(lhs);
            rhs = SwapByteOrder_u32(rhs);
        }
        TableOfRecentlyComparedBuffers::GetMatchingContainerDictionaryEntries_vector_u8_u8_ptr(
            ret,
            val,
            &raw mut lhs as *const u8,
            &raw mut rhs as *const u8,
            size_of::<u32>(),
        );
    }

    #[inline]
    pub unsafe fn GetMatchingContainerDictionaryEntriesFromInteger_usize_vector_u8_ref(
        ret: *mut vector_DictionaryEntry_vector_u8,
        val: *const vector_JsType,
        mut lhs: usize,
        mut rhs: usize,
        swap_byte_order: bool,
    ) {
        if swap_byte_order {
            lhs = SwapByteOrder_usize(lhs);
            rhs = SwapByteOrder_usize(rhs);
        }
        TableOfRecentlyComparedBuffers::GetMatchingContainerDictionaryEntries_vector_u8_u8_ptr(
            ret,
            val,
            &raw mut lhs as *const u8,
            &raw mut rhs as *const u8,
            size_of::<usize>(),
        );
    }

    #[inline]
    pub unsafe fn GetMatchingContainerDictionaryEntriesFromIntegerWithCastTo_u32_usize_vector_u8_ref(
        ret: *mut vector_DictionaryEntry_vector_u8,
        val: *const vector_JsType,
        lhs: usize,
        rhs: usize,
        swap_byte_order: bool,
    ) {
        // Ignore overflows.
        let mut lhs_cast_to = lhs as u32;
        let mut rhs_cast_to = rhs as u32;
        if swap_byte_order {
            lhs_cast_to = SwapByteOrder_u32(lhs_cast_to);
            rhs_cast_to = SwapByteOrder_u32(rhs_cast_to);
        }
        TableOfRecentlyComparedBuffers::GetMatchingContainerDictionaryEntries_vector_u8_u8_ptr(
            ret,
            val,
            &raw mut lhs_cast_to as *const u8,
            &raw mut rhs_cast_to as *const u8,
            size_of::<u32>(),
        );
    }

    #[inline]
    pub unsafe fn AddMatchingIntegerDictionaryEntriesFromTORC_vector_u8_ref(
        this: *mut Self,
        val: *const vector_JsType,
        torc: *const TablesOfRecentCompares,
    ) {
        {
            let mut t_1 = rt::room!([bool; 2]);
            *(&raw mut t_1 as *mut bool) = false;
            *(&raw mut t_1 as *mut bool).add(1) = true;
            let range_1 = initializer_list::<bool> { __begin_: &raw mut t_1 as *const bool, __size_: 2 };
            for swap_byte_order in rt::values(range_1.begin(), range_1.end()) {
                if vector_JsType::size(val) >= 4 {
                    let range_2 = TableOfRecentCompares::<u32, 1024>::GetTable(TablesOfRecentCompares::Get_4(torc));
                    for i in rt::each(
                        array_CompareEntry_1024::begin_const(range_2).__i_,
                        array_CompareEntry_1024::end_const(range_2).__i_,
                    ) {
                        let mut dict_entries_32 = rt::room!(vector_DictionaryEntry_vector_u8);
                        Self::GetMatchingContainerDictionaryEntriesFromInteger_u32_vector_u8_ref(
                            &raw mut dict_entries_32,
                            val,
                            (*i).lhs,
                            (*i).rhs,
                            swap_byte_order,
                        );
                        let _dict_entries_32 = rt::guard(&raw mut dict_entries_32);
                        vector_DictionaryEntry_vector_u8::insert_0394(
                            &raw mut (*this).dictionary_,
                            __wrap_iter::<*const DictionaryEntry<vector_JsType>>::new_T_56(
                                vector_DictionaryEntry_vector_u8::end(&raw mut (*this).dictionary_),
                            ),
                            vector_DictionaryEntry_vector_u8::begin_const(&raw const dict_entries_32),
                            vector_DictionaryEntry_vector_u8::end_const(&raw const dict_entries_32),
                        );
                    }
                    let range_3 = TableOfRecentCompares::<usize, 512>::GetTable(TablesOfRecentCompares::Get_8(torc));
                    for i in rt::each(
                        array_CompareEntry_512::begin_const(range_3).__i_,
                        array_CompareEntry_512::end_const(range_3).__i_,
                    ) {
                        let mut dict_entries_32 = rt::room!(vector_DictionaryEntry_vector_u8);
                        Self::GetMatchingContainerDictionaryEntriesFromIntegerWithCastTo_u32_usize_vector_u8_ref(
                            &raw mut dict_entries_32,
                            val,
                            (*i).lhs,
                            (*i).rhs,
                            swap_byte_order,
                        );
                        let _dict_entries_32_2 = rt::guard(&raw mut dict_entries_32);
                        vector_DictionaryEntry_vector_u8::insert_0394(
                            &raw mut (*this).dictionary_,
                            __wrap_iter::<*const DictionaryEntry<vector_JsType>>::new_T_56(
                                vector_DictionaryEntry_vector_u8::end(&raw mut (*this).dictionary_),
                            ),
                            vector_DictionaryEntry_vector_u8::begin_const(&raw const dict_entries_32),
                            vector_DictionaryEntry_vector_u8::end_const(&raw const dict_entries_32),
                        );
                    }
                }
                if vector_JsType::size(val) >= 8 {
                    let range_4 = TableOfRecentCompares::<usize, 512>::GetTable(TablesOfRecentCompares::Get_8(torc));
                    for i in rt::each(
                        array_CompareEntry_512::begin_const(range_4).__i_,
                        array_CompareEntry_512::end_const(range_4).__i_,
                    ) {
                        let mut dict_entries_64 = rt::room!(vector_DictionaryEntry_vector_u8);
                        Self::GetMatchingContainerDictionaryEntriesFromInteger_usize_vector_u8_ref(
                            &raw mut dict_entries_64,
                            val,
                            (*i).lhs,
                            (*i).rhs,
                            swap_byte_order,
                        );
                        let _dict_entries_64 = rt::guard(&raw mut dict_entries_64);
                        vector_DictionaryEntry_vector_u8::insert_0394(
                            &raw mut (*this).dictionary_,
                            __wrap_iter::<*const DictionaryEntry<vector_JsType>>::new_T_56(
                                vector_DictionaryEntry_vector_u8::end(&raw mut (*this).dictionary_),
                            ),
                            vector_DictionaryEntry_vector_u8::begin_const(&raw const dict_entries_64),
                            vector_DictionaryEntry_vector_u8::end_const(&raw const dict_entries_64),
                        );
                    }
                }
            }
        }
    }
}

impl ContainerDictionary<vector_i32> {
    #[inline]
    pub unsafe fn MatchEntriesFromTableOfRecentCompares_vector_i32_ref(
        this: *mut Self,
        val: *const vector_i32,
        torc: *const TablesOfRecentCompares,
    ) {
        {
            rt::temp!(t_1, vector_DictionaryEntry_vector_i32);
            TableOfRecentlyComparedBuffers::GetMatchingContainerDictionaryEntries_vector_i32(
                t_1.p(),
                TablesOfRecentCompares::Get_0(torc),
                val,
            );
            vector_DictionaryEntry_vector_i32::__Cr_op_assign_T_ae72b(&raw mut (*this).dictionary_, t_1.live());
        }
        // we also try to find entries from TableOfRecentCompares.i32/i64.
        Self::AddMatchingIntegerDictionaryEntriesFromTORC_vector_i32_ref(this, val, torc);
    }

    #[inline]
    pub unsafe fn GetRandomTORCEntry_vector_i32_ref(
        ret: *mut optional_DictionaryEntry_vector_i32,
        val: *const vector_i32,
        mut prng: BitGenRef,
        torc: *const TablesOfRecentCompares,
    ) {
        *ret = optional_DictionaryEntry_vector_i32::__Cr_new_nullopt_t_77985(nullopt);
        let _result = rt::guard(ret);
        // Get from mem_cmp_table or i*_cmp_table with 50/50 probability.
        if RandomBool(prng) {
            let memcmp_entry =
                TableOfRecentlyComparedBuffers::GetRandomEntry(TablesOfRecentCompares::Get_0(torc), prng);
            let mut matches = rt::room!(vector_DictionaryEntry_vector_i32);
            TableOfRecentlyComparedBuffers::GetMatchingContainerDictionaryEntries_vector_i32_u8_ptr(
                &raw mut matches,
                val,
                __Cr_array_b7f31::<u8, 128>::data_const(&raw const (*memcmp_entry).buf1),
                __Cr_array_b7f31::<u8, 128>::data_const(&raw const (*memcmp_entry).buf2),
                (*memcmp_entry).buf_size,
            );
            let _matches = rt::guard(&raw mut matches);
            if !vector_DictionaryEntry_vector_i32::empty(&raw const matches) {
                optional_DictionaryEntry_vector_i32::__Cr_op_assign_T_444_7d38f(
                    ret,
                    vector_DictionaryEntry_vector_i32::op_index_const(
                        &raw const matches,
                        ChooseOffset(vector_DictionaryEntry_vector_i32::size(&raw const matches), prng),
                    ),
                );
            } else {
                {
                    rt::temp!(t_1, optional_DictionaryEntry_vector_i32);
                    TableOfRecentlyComparedBuffers::GetRandomSide::<
                        i32,
                        { TableOfRecentlyComparedBuffers_GetRandomSide_vector_i32_kBufSizeValueMask },
                    >(
                        t_1.p(),
                        prng,
                        __Cr_array_b7f31::<u8, 128>::data_const(&raw const (*memcmp_entry).buf1),
                        __Cr_array_b7f31::<u8, 128>::data_const(&raw const (*memcmp_entry).buf2),
                        (*memcmp_entry).buf_size,
                    );
                    optional_DictionaryEntry_vector_i32::__Cr_op_assign_T_95e0b(ret, t_1.live());
                }
            }
        } else {
            let swap_byte_order = RandomBool(prng);
            match Uniform_i32_BitGenRef_ref(&raw mut prng, 0, 3) {
                0 => {
                    let i32_entry = TableOfRecentCompares::<u32, 1024>::GetRandomEntry::<
                        { TableOfRecentCompares::<u32, 1024>::internal_kTableSize_c776e },
                    >(TablesOfRecentCompares::Get_4(torc), prng);
                    let mut matches = rt::room!(vector_DictionaryEntry_vector_i32);
                    Self::GetMatchingContainerDictionaryEntriesFromInteger_u32_vector_i32_ref(
                        &raw mut matches,
                        val,
                        i32_entry.lhs,
                        i32_entry.rhs,
                        swap_byte_order,
                    );
                    let _matches_2 = rt::guard(&raw mut matches);
                    if !vector_DictionaryEntry_vector_i32::empty(&raw const matches) {
                        optional_DictionaryEntry_vector_i32::__Cr_op_assign_T_444_7d38f(
                            ret,
                            vector_DictionaryEntry_vector_i32::op_index_const(
                                &raw const matches,
                                ChooseOffset(vector_DictionaryEntry_vector_i32::size(&raw const matches), prng),
                            ),
                        );
                    }
                }
                1 => {
                    // Somewhere in the past we observe that some implicit type
                    // promotion will lead to no match found. So we try to cast 64bit
                    // types to 32bit types and find matches. Demotion is explicit so we
                    // do not consider that here.
                    let i64_entry = TableOfRecentCompares::<usize, 512>::GetRandomEntry::<
                        { TableOfRecentCompares::<usize, 512>::internal_kTableSize_5aa4d },
                    >(TablesOfRecentCompares::Get_8(torc), prng);
                    let mut matches = rt::room!(vector_DictionaryEntry_vector_i32);
                    Self::GetMatchingContainerDictionaryEntriesFromIntegerWithCastTo_u32_usize_vector_i32_ref(
                        &raw mut matches,
                        val,
                        i64_entry.lhs,
                        i64_entry.rhs,
                        swap_byte_order,
                    );
                    let _matches_3 = rt::guard(&raw mut matches);
                    if !vector_DictionaryEntry_vector_i32::empty(&raw const matches) {
                        optional_DictionaryEntry_vector_i32::__Cr_op_assign_T_444_7d38f(
                            ret,
                            vector_DictionaryEntry_vector_i32::op_index_const(
                                &raw const matches,
                                ChooseOffset(vector_DictionaryEntry_vector_i32::size(&raw const matches), prng),
                            ),
                        );
                    }
                }
                2 => {
                    let i64_entry = TableOfRecentCompares::<usize, 512>::GetRandomEntry::<
                        { TableOfRecentCompares::<usize, 512>::internal_kTableSize_5aa4d },
                    >(TablesOfRecentCompares::Get_8(torc), prng);
                    let mut matches = rt::room!(vector_DictionaryEntry_vector_i32);
                    Self::GetMatchingContainerDictionaryEntriesFromInteger_usize_vector_i32_ref(
                        &raw mut matches,
                        val,
                        i64_entry.lhs,
                        i64_entry.rhs,
                        swap_byte_order,
                    );
                    let _matches_4 = rt::guard(&raw mut matches);
                    if !vector_DictionaryEntry_vector_i32::empty(&raw const matches) {
                        optional_DictionaryEntry_vector_i32::__Cr_op_assign_T_444_7d38f(
                            ret,
                            vector_DictionaryEntry_vector_i32::op_index_const(
                                &raw const matches,
                                ChooseOffset(vector_DictionaryEntry_vector_i32::size(&raw const matches), prng),
                            ),
                        );
                    }
                }
                _ => {}
            }
        }
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn GetMatchingContainerDictionaryEntriesFromInteger_u32_vector_i32_ref(
        ret: *mut vector_DictionaryEntry_vector_i32,
        val: *const vector_i32,
        mut lhs: u32,
        mut rhs: u32,
        swap_byte_order: bool,
    ) {
        if swap_byte_order {
            lhs = SwapByteOrder_u32(lhs);
            rhs = SwapByteOrder_u32(rhs);
        }
        TableOfRecentlyComparedBuffers::GetMatchingContainerDictionaryEntries_vector_i32_u8_ptr(
            ret,
            val,
            &raw mut lhs as *const u8,
            &raw mut rhs as *const u8,
            size_of::<u32>(),
        );
    }

    #[inline]
    pub unsafe fn GetMatchingContainerDictionaryEntriesFromInteger_usize_vector_i32_ref(
        ret: *mut vector_DictionaryEntry_vector_i32,
        val: *const vector_i32,
        mut lhs: usize,
        mut rhs: usize,
        swap_byte_order: bool,
    ) {
        if swap_byte_order {
            lhs = SwapByteOrder_usize(lhs);
            rhs = SwapByteOrder_usize(rhs);
        }
        TableOfRecentlyComparedBuffers::GetMatchingContainerDictionaryEntries_vector_i32_u8_ptr(
            ret,
            val,
            &raw mut lhs as *const u8,
            &raw mut rhs as *const u8,
            size_of::<usize>(),
        );
    }

    #[inline]
    pub unsafe fn GetMatchingContainerDictionaryEntriesFromIntegerWithCastTo_u32_usize_vector_i32_ref(
        ret: *mut vector_DictionaryEntry_vector_i32,
        val: *const vector_i32,
        lhs: usize,
        rhs: usize,
        swap_byte_order: bool,
    ) {
        // Ignore overflows.
        let mut lhs_cast_to = lhs as u32;
        let mut rhs_cast_to = rhs as u32;
        if swap_byte_order {
            lhs_cast_to = SwapByteOrder_u32(lhs_cast_to);
            rhs_cast_to = SwapByteOrder_u32(rhs_cast_to);
        }
        TableOfRecentlyComparedBuffers::GetMatchingContainerDictionaryEntries_vector_i32_u8_ptr(
            ret,
            val,
            &raw mut lhs_cast_to as *const u8,
            &raw mut rhs_cast_to as *const u8,
            size_of::<u32>(),
        );
    }

    #[inline]
    pub unsafe fn AddMatchingIntegerDictionaryEntriesFromTORC_vector_i32_ref(
        this: *mut Self,
        val: *const vector_i32,
        torc: *const TablesOfRecentCompares,
    ) {
        {
            let mut t_1 = rt::room!([bool; 2]);
            *(&raw mut t_1 as *mut bool) = false;
            *(&raw mut t_1 as *mut bool).add(1) = true;
            let range_1 = initializer_list::<bool> { __begin_: &raw mut t_1 as *const bool, __size_: 2 };
            for swap_byte_order in rt::values(range_1.begin(), range_1.end()) {
                if vector_i32::size(val) >= 4 {
                    let range_2 = TableOfRecentCompares::<u32, 1024>::GetTable(TablesOfRecentCompares::Get_4(torc));
                    for i in rt::each(
                        array_CompareEntry_1024::begin_const(range_2).__i_,
                        array_CompareEntry_1024::end_const(range_2).__i_,
                    ) {
                        let mut dict_entries_32 = rt::room!(vector_DictionaryEntry_vector_i32);
                        Self::GetMatchingContainerDictionaryEntriesFromInteger_u32_vector_i32_ref(
                            &raw mut dict_entries_32,
                            val,
                            (*i).lhs,
                            (*i).rhs,
                            swap_byte_order,
                        );
                        let _dict_entries_32 = rt::guard(&raw mut dict_entries_32);
                        vector_DictionaryEntry_vector_i32::__Cr_insert_T_T_T_542_e05e3(
                            &raw mut (*this).dictionary_,
                            __wrap_iter::<*const DictionaryEntry<vector_i32>>::new_T_56(
                                vector_DictionaryEntry_vector_i32::end(&raw mut (*this).dictionary_),
                            ),
                            vector_DictionaryEntry_vector_i32::begin_const(&raw const dict_entries_32),
                            vector_DictionaryEntry_vector_i32::end_const(&raw const dict_entries_32),
                        );
                    }
                    let range_3 = TableOfRecentCompares::<usize, 512>::GetTable(TablesOfRecentCompares::Get_8(torc));
                    for i in rt::each(
                        array_CompareEntry_512::begin_const(range_3).__i_,
                        array_CompareEntry_512::end_const(range_3).__i_,
                    ) {
                        let mut dict_entries_32 = rt::room!(vector_DictionaryEntry_vector_i32);
                        Self::GetMatchingContainerDictionaryEntriesFromIntegerWithCastTo_u32_usize_vector_i32_ref(
                            &raw mut dict_entries_32,
                            val,
                            (*i).lhs,
                            (*i).rhs,
                            swap_byte_order,
                        );
                        let _dict_entries_32_2 = rt::guard(&raw mut dict_entries_32);
                        vector_DictionaryEntry_vector_i32::__Cr_insert_T_T_T_542_e05e3(
                            &raw mut (*this).dictionary_,
                            __wrap_iter::<*const DictionaryEntry<vector_i32>>::new_T_56(
                                vector_DictionaryEntry_vector_i32::end(&raw mut (*this).dictionary_),
                            ),
                            vector_DictionaryEntry_vector_i32::begin_const(&raw const dict_entries_32),
                            vector_DictionaryEntry_vector_i32::end_const(&raw const dict_entries_32),
                        );
                    }
                }
                if vector_i32::size(val) >= 8 {
                    let range_4 = TableOfRecentCompares::<usize, 512>::GetTable(TablesOfRecentCompares::Get_8(torc));
                    for i in rt::each(
                        array_CompareEntry_512::begin_const(range_4).__i_,
                        array_CompareEntry_512::end_const(range_4).__i_,
                    ) {
                        let mut dict_entries_64 = rt::room!(vector_DictionaryEntry_vector_i32);
                        Self::GetMatchingContainerDictionaryEntriesFromInteger_usize_vector_i32_ref(
                            &raw mut dict_entries_64,
                            val,
                            (*i).lhs,
                            (*i).rhs,
                            swap_byte_order,
                        );
                        let _dict_entries_64 = rt::guard(&raw mut dict_entries_64);
                        vector_DictionaryEntry_vector_i32::__Cr_insert_T_T_T_542_e05e3(
                            &raw mut (*this).dictionary_,
                            __wrap_iter::<*const DictionaryEntry<vector_i32>>::new_T_56(
                                vector_DictionaryEntry_vector_i32::end(&raw mut (*this).dictionary_),
                            ),
                            vector_DictionaryEntry_vector_i32::begin_const(&raw const dict_entries_64),
                            vector_DictionaryEntry_vector_i32::end_const(&raw const dict_entries_64),
                        );
                    }
                }
            }
        }
    }
}

impl ContainerDictionary<vector_u16> {
    #[inline]
    pub unsafe fn MatchEntriesFromTableOfRecentCompares_vector_u16_ref(
        this: *mut Self,
        val: *const vector_u16,
        torc: *const TablesOfRecentCompares,
    ) {
        {
            rt::temp!(t_1, vector_DictionaryEntry_vector_u16);
            TableOfRecentlyComparedBuffers::GetMatchingContainerDictionaryEntries_vector_u16(
                t_1.p(),
                TablesOfRecentCompares::Get_0(torc),
                val,
            );
            vector_DictionaryEntry_vector_u16::__Cr_op_assign_T_ae72b(&raw mut (*this).dictionary_, t_1.live());
        }
        // we also try to find entries from TableOfRecentCompares.i32/i64.
        Self::AddMatchingIntegerDictionaryEntriesFromTORC_vector_u16_ref(this, val, torc);
    }

    #[inline]
    pub unsafe fn GetRandomTORCEntry_vector_u16_ref(
        ret: *mut optional_DictionaryEntry_vector_u16,
        val: *const vector_u16,
        mut prng: BitGenRef,
        torc: *const TablesOfRecentCompares,
    ) {
        *ret = optional_DictionaryEntry_vector_u16::__Cr_new_nullopt_t_77985(nullopt);
        let _result = rt::guard(ret);
        // Get from mem_cmp_table or i*_cmp_table with 50/50 probability.
        if RandomBool(prng) {
            let memcmp_entry =
                TableOfRecentlyComparedBuffers::GetRandomEntry(TablesOfRecentCompares::Get_0(torc), prng);
            let mut matches = rt::room!(vector_DictionaryEntry_vector_u16);
            TableOfRecentlyComparedBuffers::GetMatchingContainerDictionaryEntries_vector_u16_u8_ptr(
                &raw mut matches,
                val,
                __Cr_array_b7f31::<u8, 128>::data_const(&raw const (*memcmp_entry).buf1),
                __Cr_array_b7f31::<u8, 128>::data_const(&raw const (*memcmp_entry).buf2),
                (*memcmp_entry).buf_size,
            );
            let _matches = rt::guard(&raw mut matches);
            if !vector_DictionaryEntry_vector_u16::empty(&raw const matches) {
                optional_DictionaryEntry_vector_u16::__Cr_op_assign_T_444_7d38f(
                    ret,
                    vector_DictionaryEntry_vector_u16::op_index_const(
                        &raw const matches,
                        ChooseOffset(vector_DictionaryEntry_vector_u16::size(&raw const matches), prng),
                    ),
                );
            } else {
                {
                    rt::temp!(t_1, optional_DictionaryEntry_vector_u16);
                    TableOfRecentlyComparedBuffers::GetRandomSide::<
                        u16,
                        { TableOfRecentlyComparedBuffers_GetRandomSide_vector_u16_kBufSizeValueMask },
                    >(
                        t_1.p(),
                        prng,
                        __Cr_array_b7f31::<u8, 128>::data_const(&raw const (*memcmp_entry).buf1),
                        __Cr_array_b7f31::<u8, 128>::data_const(&raw const (*memcmp_entry).buf2),
                        (*memcmp_entry).buf_size,
                    );
                    optional_DictionaryEntry_vector_u16::__Cr_op_assign_T_95e0b(ret, t_1.live());
                }
            }
        } else {
            let swap_byte_order = RandomBool(prng);
            match Uniform_i32_BitGenRef_ref(&raw mut prng, 0, 3) {
                0 => {
                    let i32_entry = TableOfRecentCompares::<u32, 1024>::GetRandomEntry::<
                        { TableOfRecentCompares::<u32, 1024>::internal_kTableSize_c776e },
                    >(TablesOfRecentCompares::Get_4(torc), prng);
                    let mut matches = rt::room!(vector_DictionaryEntry_vector_u16);
                    Self::GetMatchingContainerDictionaryEntriesFromInteger_u32_vector_u16_ref(
                        &raw mut matches,
                        val,
                        i32_entry.lhs,
                        i32_entry.rhs,
                        swap_byte_order,
                    );
                    let _matches_2 = rt::guard(&raw mut matches);
                    if !vector_DictionaryEntry_vector_u16::empty(&raw const matches) {
                        optional_DictionaryEntry_vector_u16::__Cr_op_assign_T_444_7d38f(
                            ret,
                            vector_DictionaryEntry_vector_u16::op_index_const(
                                &raw const matches,
                                ChooseOffset(vector_DictionaryEntry_vector_u16::size(&raw const matches), prng),
                            ),
                        );
                    }
                }
                1 => {
                    // Somewhere in the past we observe that some implicit type
                    // promotion will lead to no match found. So we try to cast 64bit
                    // types to 32bit types and find matches. Demotion is explicit so we
                    // do not consider that here.
                    let i64_entry = TableOfRecentCompares::<usize, 512>::GetRandomEntry::<
                        { TableOfRecentCompares::<usize, 512>::internal_kTableSize_5aa4d },
                    >(TablesOfRecentCompares::Get_8(torc), prng);
                    let mut matches = rt::room!(vector_DictionaryEntry_vector_u16);
                    Self::GetMatchingContainerDictionaryEntriesFromIntegerWithCastTo_u32_usize_vector_u16_ref(
                        &raw mut matches,
                        val,
                        i64_entry.lhs,
                        i64_entry.rhs,
                        swap_byte_order,
                    );
                    let _matches_3 = rt::guard(&raw mut matches);
                    if !vector_DictionaryEntry_vector_u16::empty(&raw const matches) {
                        optional_DictionaryEntry_vector_u16::__Cr_op_assign_T_444_7d38f(
                            ret,
                            vector_DictionaryEntry_vector_u16::op_index_const(
                                &raw const matches,
                                ChooseOffset(vector_DictionaryEntry_vector_u16::size(&raw const matches), prng),
                            ),
                        );
                    }
                }
                2 => {
                    let i64_entry = TableOfRecentCompares::<usize, 512>::GetRandomEntry::<
                        { TableOfRecentCompares::<usize, 512>::internal_kTableSize_5aa4d },
                    >(TablesOfRecentCompares::Get_8(torc), prng);
                    let mut matches = rt::room!(vector_DictionaryEntry_vector_u16);
                    Self::GetMatchingContainerDictionaryEntriesFromInteger_usize_vector_u16_ref(
                        &raw mut matches,
                        val,
                        i64_entry.lhs,
                        i64_entry.rhs,
                        swap_byte_order,
                    );
                    let _matches_4 = rt::guard(&raw mut matches);
                    if !vector_DictionaryEntry_vector_u16::empty(&raw const matches) {
                        optional_DictionaryEntry_vector_u16::__Cr_op_assign_T_444_7d38f(
                            ret,
                            vector_DictionaryEntry_vector_u16::op_index_const(
                                &raw const matches,
                                ChooseOffset(vector_DictionaryEntry_vector_u16::size(&raw const matches), prng),
                            ),
                        );
                    }
                }
                _ => {}
            }
        }
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn GetMatchingContainerDictionaryEntriesFromInteger_u32_vector_u16_ref(
        ret: *mut vector_DictionaryEntry_vector_u16,
        val: *const vector_u16,
        mut lhs: u32,
        mut rhs: u32,
        swap_byte_order: bool,
    ) {
        if swap_byte_order {
            lhs = SwapByteOrder_u32(lhs);
            rhs = SwapByteOrder_u32(rhs);
        }
        TableOfRecentlyComparedBuffers::GetMatchingContainerDictionaryEntries_vector_u16_u8_ptr(
            ret,
            val,
            &raw mut lhs as *const u8,
            &raw mut rhs as *const u8,
            size_of::<u32>(),
        );
    }

    #[inline]
    pub unsafe fn GetMatchingContainerDictionaryEntriesFromInteger_usize_vector_u16_ref(
        ret: *mut vector_DictionaryEntry_vector_u16,
        val: *const vector_u16,
        mut lhs: usize,
        mut rhs: usize,
        swap_byte_order: bool,
    ) {
        if swap_byte_order {
            lhs = SwapByteOrder_usize(lhs);
            rhs = SwapByteOrder_usize(rhs);
        }
        TableOfRecentlyComparedBuffers::GetMatchingContainerDictionaryEntries_vector_u16_u8_ptr(
            ret,
            val,
            &raw mut lhs as *const u8,
            &raw mut rhs as *const u8,
            size_of::<usize>(),
        );
    }

    #[inline]
    pub unsafe fn GetMatchingContainerDictionaryEntriesFromIntegerWithCastTo_u32_usize_vector_u16_ref(
        ret: *mut vector_DictionaryEntry_vector_u16,
        val: *const vector_u16,
        lhs: usize,
        rhs: usize,
        swap_byte_order: bool,
    ) {
        // Ignore overflows.
        let mut lhs_cast_to = lhs as u32;
        let mut rhs_cast_to = rhs as u32;
        if swap_byte_order {
            lhs_cast_to = SwapByteOrder_u32(lhs_cast_to);
            rhs_cast_to = SwapByteOrder_u32(rhs_cast_to);
        }
        TableOfRecentlyComparedBuffers::GetMatchingContainerDictionaryEntries_vector_u16_u8_ptr(
            ret,
            val,
            &raw mut lhs_cast_to as *const u8,
            &raw mut rhs_cast_to as *const u8,
            size_of::<u32>(),
        );
    }

    #[inline]
    pub unsafe fn AddMatchingIntegerDictionaryEntriesFromTORC_vector_u16_ref(
        this: *mut Self,
        val: *const vector_u16,
        torc: *const TablesOfRecentCompares,
    ) {
        {
            let mut t_1 = rt::room!([bool; 2]);
            *(&raw mut t_1 as *mut bool) = false;
            *(&raw mut t_1 as *mut bool).add(1) = true;
            let range_1 = initializer_list::<bool> { __begin_: &raw mut t_1 as *const bool, __size_: 2 };
            for swap_byte_order in rt::values(range_1.begin(), range_1.end()) {
                if vector_u16::size(val) >= 4 {
                    let range_2 = TableOfRecentCompares::<u32, 1024>::GetTable(TablesOfRecentCompares::Get_4(torc));
                    for i in rt::each(
                        array_CompareEntry_1024::begin_const(range_2).__i_,
                        array_CompareEntry_1024::end_const(range_2).__i_,
                    ) {
                        let mut dict_entries_32 = rt::room!(vector_DictionaryEntry_vector_u16);
                        Self::GetMatchingContainerDictionaryEntriesFromInteger_u32_vector_u16_ref(
                            &raw mut dict_entries_32,
                            val,
                            (*i).lhs,
                            (*i).rhs,
                            swap_byte_order,
                        );
                        let _dict_entries_32 = rt::guard(&raw mut dict_entries_32);
                        vector_DictionaryEntry_vector_u16::__Cr_insert_T_T_T_542_e05e3(
                            &raw mut (*this).dictionary_,
                            __wrap_iter::<*const DictionaryEntry<vector_u16>>::new_T_56(
                                vector_DictionaryEntry_vector_u16::end(&raw mut (*this).dictionary_),
                            ),
                            vector_DictionaryEntry_vector_u16::begin_const(&raw const dict_entries_32),
                            vector_DictionaryEntry_vector_u16::end_const(&raw const dict_entries_32),
                        );
                    }
                    let range_3 = TableOfRecentCompares::<usize, 512>::GetTable(TablesOfRecentCompares::Get_8(torc));
                    for i in rt::each(
                        array_CompareEntry_512::begin_const(range_3).__i_,
                        array_CompareEntry_512::end_const(range_3).__i_,
                    ) {
                        let mut dict_entries_32 = rt::room!(vector_DictionaryEntry_vector_u16);
                        Self::GetMatchingContainerDictionaryEntriesFromIntegerWithCastTo_u32_usize_vector_u16_ref(
                            &raw mut dict_entries_32,
                            val,
                            (*i).lhs,
                            (*i).rhs,
                            swap_byte_order,
                        );
                        let _dict_entries_32_2 = rt::guard(&raw mut dict_entries_32);
                        vector_DictionaryEntry_vector_u16::__Cr_insert_T_T_T_542_e05e3(
                            &raw mut (*this).dictionary_,
                            __wrap_iter::<*const DictionaryEntry<vector_u16>>::new_T_56(
                                vector_DictionaryEntry_vector_u16::end(&raw mut (*this).dictionary_),
                            ),
                            vector_DictionaryEntry_vector_u16::begin_const(&raw const dict_entries_32),
                            vector_DictionaryEntry_vector_u16::end_const(&raw const dict_entries_32),
                        );
                    }
                }
                if vector_u16::size(val) >= 8 {
                    let range_4 = TableOfRecentCompares::<usize, 512>::GetTable(TablesOfRecentCompares::Get_8(torc));
                    for i in rt::each(
                        array_CompareEntry_512::begin_const(range_4).__i_,
                        array_CompareEntry_512::end_const(range_4).__i_,
                    ) {
                        let mut dict_entries_64 = rt::room!(vector_DictionaryEntry_vector_u16);
                        Self::GetMatchingContainerDictionaryEntriesFromInteger_usize_vector_u16_ref(
                            &raw mut dict_entries_64,
                            val,
                            (*i).lhs,
                            (*i).rhs,
                            swap_byte_order,
                        );
                        let _dict_entries_64 = rt::guard(&raw mut dict_entries_64);
                        vector_DictionaryEntry_vector_u16::__Cr_insert_T_T_T_542_e05e3(
                            &raw mut (*this).dictionary_,
                            __wrap_iter::<*const DictionaryEntry<vector_u16>>::new_T_56(
                                vector_DictionaryEntry_vector_u16::end(&raw mut (*this).dictionary_),
                            ),
                            vector_DictionaryEntry_vector_u16::begin_const(&raw const dict_entries_64),
                            vector_DictionaryEntry_vector_u16::end_const(&raw const dict_entries_64),
                        );
                    }
                }
            }
        }
    }
}
