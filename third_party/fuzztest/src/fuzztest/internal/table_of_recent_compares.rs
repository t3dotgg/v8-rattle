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

use crate::lib::__iterator::wrap_iter::{__wrap_iter_const_i8_ptr, op_eq___wrap_iter_const_i8_ptr_ref};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{optional_i32, optional_usize};
use crate::lib::__vector::vector::vector_usize;
use crate::lib::string::{op_eq_i8_char_traits_i8_allocator_i8_string_ref, string};
use crate::lib::third_party::abseil_cpp::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::third_party::abseil_cpp::absl::random::distributions::{
    Bernoulli_BitGenRef_ref, Uniform_i32_BitGenRef_ref, Uniform_usize_BitGenRef_ref,
};
use crate::src::copies::lib::__iterator::back_insert_iterator::back_inserter_string;
use crate::src::copies::lib::__iterator::wrap_iter::{
    __Cr___wrap_iter_const_u16_ptr_b8fd7, __Cr_op_eq___wrap_iter_const_u16_ptr_ref___wrap_iter_const_8addc,
    __wrap_iter_const_i32_ptr, __wrap_iter_const_u8_ptr, op_eq___wrap_iter_const_i32_ptr_ref,
    op_eq___wrap_iter_const_u8_ptr_ref, op_sub_const_i32_ptr, op_sub_const_i8_ptr, op_sub_const_u16_ptr,
    op_sub_const_u8_ptr,
};
use crate::src::copies::lib::__optional::optional::{optional_u16, optional_u32, optional_u8};
use crate::src::copies::lib::__vector::vector::{__Cr_vector_u16_afb8d, vector_i32, vector_i8, vector_u32, vector_u8};
use crate::src::copies::lib::initializer_list::initializer_list_bool;
use crate::test_::unittests::copies::lib::__algorithm::copy::{
    copy_const_i32_ptr_db37, copy_const_i8_ptr_dcd2, copy_const_u16_ptr_15a5, copy_const_u8_ptr_8c4c,
};
use crate::test_::unittests::copies::lib::__algorithm::search::{search_295e, search_554e, search_c547, search_d87c};
use crate::test_::unittests::copies::lib::__iterator::back_insert_iterator::{
    back_inserter_vector_i32, back_inserter_vector_u16, back_inserter_vector_u8,
};
use crate::test_::unittests::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_37a1, __wrap_iter_761e, __wrap_iter_85cb, __wrap_iter_const_DictionaryEntry_string_ptr,
};
use crate::test_::unittests::copies::lib::__optional::comparison::op_eq_usize_usize_0_optional_usize_ref;
use crate::test_::unittests::copies::lib::__optional::optional::{
    optional_DictionaryEntry_string, optional_DictionaryEntry_vector_i32, optional_DictionaryEntry_vector_u16,
    optional_DictionaryEntry_vector_u8, optional_i8,
};
use crate::test_::unittests::copies::lib::__vector::comparison::{
    op_eq_i32_allocator_i32, op_eq_u16_allocator_u16, op_eq_u8_allocator_u8,
};
use crate::test_::unittests::copies::lib::__vector::vector::{
    vector_DictionaryEntry_string, vector_DictionaryEntry_vector_i32, vector_DictionaryEntry_vector_u16,
    vector_DictionaryEntry_vector_u8,
};
use crate::test_::unittests::copies::lib::array::{
    array_CompareEntry_1024, array_CompareEntry_2048, array_CompareEntry_4096, array_CompareEntry_512,
    array_ComparedBufferEntry_128, array_u8_128,
};
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::container::flat_hash_set::{
    flat_hash_set_1d07, flat_hash_set_a819, flat_hash_set_c918, flat_hash_set_d0ad, flat_hash_set_u16_Hash_u16_5a9f,
    flat_hash_set_u32_Hash_u32_99f8, flat_hash_set_u8_Hash_u8_e5c9,
};
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    raw_hash_set_2a54, raw_hash_set_939e, raw_hash_set_9456, raw_hash_set_FlatHashSetPolicy_u16,
    raw_hash_set_FlatHashSetPolicy_u32, raw_hash_set_FlatHashSetPolicy_u8, raw_hash_set_ea0c,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{HashStateBase_MixingHashState, MixingHashState};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryEntry_string {
    // Index to insert this entry.
    pub position_hint: optional_usize,
    // Entry content.
    pub value: string,
}

impl rt::Destroy for DictionaryEntry_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut DictionaryEntry_string) { DictionaryEntry_string::dtor(this) }
}

impl DictionaryEntry_string {
    #[inline]
    pub unsafe fn internal_ctor_DictionaryEntry_string_ref_ae5bf(this: *mut Self, p1: *const Self) {
        (*this).position_hint = (*p1).position_hint;
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).value, &raw const (*p1).value);
    }

    #[inline]
    pub unsafe fn internal_ctor_DictionaryEntry_string_ref_722f1(this: *mut Self, p1: *mut Self) {
        (*this).position_hint = (*p1).position_hint;
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).value, &raw mut (*p1).value);
    }

    #[inline]
    pub unsafe fn internal_op_assign_DictionaryEntry_string_ref_61846(this: *mut Self, p1: *const Self) -> *mut Self {
        (*this).position_hint = (*p1).position_hint;
        string::__Cr_op_assign_string_ref_d0e05(&raw mut (*this).value, &raw const (*p1).value);
        this
    }

    #[inline]
    pub unsafe fn internal_op_assign_DictionaryEntry_string_ref_ce695(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).position_hint = (*p1).position_hint;
        string::__Cr_op_assign_string_ref_7549b(&raw mut (*this).value, &raw mut (*p1).value);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).value); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryEntry_vector_i32 {
    // Index to insert this entry.
    pub position_hint: optional_usize,
    // Entry content.
    pub value: vector_i32,
}

impl rt::Destroy for DictionaryEntry_vector_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut DictionaryEntry_vector_i32) { DictionaryEntry_vector_i32::dtor(this) }
}

impl DictionaryEntry_vector_i32 {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self { position_hint: (*p1).position_hint, value: vector_i32::new_vector_i32_ref(&raw mut (*p1).value) }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        (*this).position_hint = (*p1).position_hint;
        vector_i32::ctor_vector_i32_ref(&raw mut (*this).value, &raw const (*p1).value);
    }

    #[inline]
    pub unsafe fn internal_op_assign_DictionaryEntry_vector_i32_ref_89918(
        this: *mut Self,
        p1: *const Self,
    ) -> *mut Self {
        (*this).position_hint = (*p1).position_hint;
        vector_i32::__Cr_op_assign_vector_i32_ref_1d2b6(&raw mut (*this).value, &raw const (*p1).value);
        this
    }

    #[inline]
    pub unsafe fn internal_op_assign_DictionaryEntry_vector_i32_ref_444e2(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).position_hint = (*p1).position_hint;
        vector_i32::__Cr_op_assign_vector_i32_ref_ff64a(&raw mut (*this).value, &raw mut (*p1).value);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_i32::dtor(&raw mut (*this).value); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryEntry_vector_u8 {
    // Index to insert this entry.
    pub position_hint: optional_usize,
    // Entry content.
    pub value: vector_u8,
}

impl rt::Destroy for DictionaryEntry_vector_u8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut DictionaryEntry_vector_u8) { DictionaryEntry_vector_u8::dtor(this) }
}

impl DictionaryEntry_vector_u8 {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self { position_hint: (*p1).position_hint, value: vector_u8::new_vector_u8_ref(&raw mut (*p1).value) }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        (*this).position_hint = (*p1).position_hint;
        vector_u8::ctor_vector_u8_ref(&raw mut (*this).value, &raw const (*p1).value);
    }

    #[inline]
    pub unsafe fn internal_op_assign_DictionaryEntry_vector_u8_ref_84f2b(
        this: *mut Self,
        p1: *const Self,
    ) -> *mut Self {
        (*this).position_hint = (*p1).position_hint;
        vector_u8::__Cr_op_assign_vector_u8_ref_dc176(&raw mut (*this).value, &raw const (*p1).value);
        this
    }

    #[inline]
    pub unsafe fn internal_op_assign_DictionaryEntry_vector_u8_ref_9a361(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).position_hint = (*p1).position_hint;
        vector_u8::__Cr_op_assign_vector_u8_ref_1d503(&raw mut (*this).value, &raw mut (*p1).value);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_u8::dtor(&raw mut (*this).value); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryEntry_vector_u16 {
    // Index to insert this entry.
    pub position_hint: optional_usize,
    // Entry content.
    pub value: __Cr_vector_u16_afb8d,
}

impl rt::Destroy for DictionaryEntry_vector_u16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut DictionaryEntry_vector_u16) { DictionaryEntry_vector_u16::dtor(this) }
}

impl DictionaryEntry_vector_u16 {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            position_hint: (*p1).position_hint,
            value: __Cr_vector_u16_afb8d::new_vector_u16_ref(&raw mut (*p1).value),
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        (*this).position_hint = (*p1).position_hint;
        __Cr_vector_u16_afb8d::ctor_vector_u16_ref(&raw mut (*this).value, &raw const (*p1).value);
    }

    #[inline]
    pub unsafe fn internal_op_assign_DictionaryEntry_vector_u16_ref_c19dc(
        this: *mut Self,
        p1: *const Self,
    ) -> *mut Self {
        (*this).position_hint = (*p1).position_hint;
        __Cr_vector_u16_afb8d::__Cr_op_assign_vector_u16_ref_4b5fd(&raw mut (*this).value, &raw const (*p1).value);
        this
    }

    #[inline]
    pub unsafe fn internal_op_assign_DictionaryEntry_vector_u16_ref_9f581(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).position_hint = (*p1).position_hint;
        __Cr_vector_u16_afb8d::__Cr_op_assign_vector_u16_ref_f2823(&raw mut (*this).value, &raw mut (*p1).value);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_vector_u16_afb8d::dtor(&raw mut (*this).value); }
}

pub unsafe fn SwapByteOrder_u32(x: u32) -> u32 { x.swap_bytes() }

pub unsafe fn SwapByteOrder_usize(x: usize) -> usize { x.swap_bytes() }

pub unsafe fn op_eq_string(lhs: *const DictionaryEntry_string, rhs: *const DictionaryEntry_string) -> bool {
    op_eq_usize_usize_0_optional_usize_ref(&raw const (*lhs).position_hint, &raw const (*rhs).position_hint)
        && op_eq_i8_char_traits_i8_allocator_i8_string_ref(&raw const (*lhs).value, &raw const (*rhs).value)
}

pub unsafe fn op_eq_vector_i32(lhs: *const DictionaryEntry_vector_i32, rhs: *const DictionaryEntry_vector_i32) -> bool {
    op_eq_usize_usize_0_optional_usize_ref(&raw const (*lhs).position_hint, &raw const (*rhs).position_hint)
        && op_eq_i32_allocator_i32(&raw const (*lhs).value, &raw const (*rhs).value)
}

pub unsafe fn op_eq_vector_u8(lhs: *const DictionaryEntry_vector_u8, rhs: *const DictionaryEntry_vector_u8) -> bool {
    op_eq_usize_usize_0_optional_usize_ref(&raw const (*lhs).position_hint, &raw const (*rhs).position_hint)
        && op_eq_u8_allocator_u8(&raw const (*lhs).value, &raw const (*rhs).value)
}

pub unsafe fn op_eq_vector_u16(lhs: *const DictionaryEntry_vector_u16, rhs: *const DictionaryEntry_vector_u16) -> bool {
    op_eq_usize_usize_0_optional_usize_ref(&raw const (*lhs).position_hint, &raw const (*rhs).position_hint)
        && op_eq_u16_allocator_u16(&raw const (*lhs).value, &raw const (*rhs).value)
}

pub unsafe fn AbslHashValue_MixingHashState_string(
    h: MixingHashState,
    m: *const DictionaryEntry_string,
) -> MixingHashState {
    HashStateBase_MixingHashState::combine_optional_usize_string(h, (*m).position_hint, &raw const (*m).value)
}

pub unsafe fn AbslHashValue_MixingHashState_vector_i32(
    h: MixingHashState,
    m: *const DictionaryEntry_vector_i32,
) -> MixingHashState {
    HashStateBase_MixingHashState::combine_optional_usize_vector_i32(h, (*m).position_hint, &raw const (*m).value)
}

pub unsafe fn AbslHashValue_MixingHashState_vector_u8(
    h: MixingHashState,
    m: *const DictionaryEntry_vector_u8,
) -> MixingHashState {
    HashStateBase_MixingHashState::combine_optional_usize_vector_u8(h, (*m).position_hint, &raw const (*m).value)
}

pub unsafe fn AbslHashValue_MixingHashState_vector_u16(
    h: MixingHashState,
    m: *const DictionaryEntry_vector_u16,
) -> MixingHashState {
    HashStateBase_MixingHashState::combine_optional_usize_vector_u16(h, (*m).position_hint, &raw const (*m).value)
}

#[inline]
pub unsafe fn ChooseOffset(size: usize, mut prng: BitGenRef) -> usize {
    Uniform_usize_BitGenRef_ref(&raw mut prng, 0, size)
}

#[inline]
pub unsafe fn RandomBool(mut prng: BitGenRef) -> bool { Bernoulli_BitGenRef_ref(&raw mut prng, 0.5) }

// A fixed-sized table to store integer comparison arguments.
// Note that this is lossy as we randomly hash elements into a fixed
// table, without handling collisions.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TableOfRecentCompares_u8 {
    // We compute the next index based on the previous one, so
    // we need to store it here.
    pub insert_index_: usize,
    pub compact_: bool,
    pub table_: array_CompareEntry_4096,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TableOfRecentCompares_u32 {
    // We compute the next index based on the previous one, so
    // we need to store it here.
    pub insert_index_: usize,
    pub compact_: bool,
    pub table_: array_CompareEntry_1024,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TableOfRecentCompares_usize {
    // We compute the next index based on the previous one, so
    // we need to store it here.
    pub insert_index_: usize,
    pub compact_: bool,
    pub table_: array_CompareEntry_512,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TableOfRecentCompares_u16 {
    // We compute the next index based on the previous one, so
    // we need to store it here.
    pub insert_index_: usize,
    pub compact_: bool,
    pub table_: array_CompareEntry_2048,
}

impl TableOfRecentCompares_u8 {
    // Use mask to calculate modulo, avoid % overflow.
    pub const kTableSize: usize = 4096 / size_of::<u8>();
}

impl TableOfRecentCompares_u32 {
    pub const kTableSize: usize = 4096 / size_of::<u32>();
}

impl TableOfRecentCompares_usize {
    pub const kTableSize: usize = 4096 / size_of::<usize>();
}

impl TableOfRecentCompares_u16 {
    pub const kTableSize: usize = 4096 / size_of::<u16>();
}

impl TableOfRecentCompares_u8 {
    // Returns values from the table that were compared to `val`.
    // `min` and `max` are the range limit for returned values.
    #[inline]
    pub unsafe fn GetMatchingIntegerDictionaryEntries_i8(
        ret: *mut vector_i8,
        this: *const Self,
        val: i8,
        min: i8,
        max: i8,
    ) {
        let mut dictionary_set = flat_hash_set_u8_Hash_u8_e5c9::new();
        let _dictionary_set = rt::guard(&raw mut dictionary_set);
        // Some simple optimization.
        if min == i8::MIN && max == i8::MAX {
            let mut i: usize = 0;
            while i < Self::GetSize(this) {
                let mut dict_entry = Self::GetMatchingIntegerDictionaryEntry_i8(this, val, i);
                if dict_entry.base.base.base.base.base.has_value() {
                    raw_hash_set_FlatHashSetPolicy_u8::insert_i8_0(
                        &raw mut dictionary_set.base,
                        optional_i8::__Cr_op_deref_8fbf7(&raw mut dict_entry),
                    );
                }
                i = i.wrapping_add(1);
            }
        } else {
            let mut i: usize = 0;
            while i < Self::GetSize(this) {
                let mut dict_entry = Self::GetMatchingIntegerDictionaryEntry_i8_i8(this, val, i, min, max);
                if dict_entry.base.base.base.base.base.has_value() {
                    raw_hash_set_FlatHashSetPolicy_u8::insert_i8_0(
                        &raw mut dictionary_set.base,
                        optional_i8::__Cr_op_deref_8fbf7(&raw mut dict_entry),
                    );
                }
                i = i.wrapping_add(1);
            }
        }
        vector_i8::ctor_iterator_0(
            ret,
            raw_hash_set_FlatHashSetPolicy_u8::begin(&raw mut dictionary_set.base),
            raw_hash_set_FlatHashSetPolicy_u8::end(&raw mut dictionary_set.base),
        );
    }

    #[inline]
    pub unsafe fn GetMatchingIntegerDictionaryEntries_u8(
        ret: *mut vector_u8,
        this: *const Self,
        val: u8,
        min: u8,
        max: u8,
    ) {
        let mut dictionary_set = flat_hash_set_u8_Hash_u8_e5c9::new();
        let _dictionary_set = rt::guard(&raw mut dictionary_set);
        // Some simple optimization.
        if min == u8::MIN && max == u8::MAX {
            let mut i: usize = 0;
            while i < Self::GetSize(this) {
                let mut dict_entry = Self::GetMatchingIntegerDictionaryEntry_u8(this, val, i);
                if dict_entry.base.base.base.base.base.has_value() {
                    raw_hash_set_FlatHashSetPolicy_u8::insert(
                        &raw mut dictionary_set.base,
                        *optional_u8::__Cr_op_deref_3a985(&raw mut dict_entry),
                    );
                }
                i = i.wrapping_add(1);
            }
        } else {
            let mut i: usize = 0;
            while i < Self::GetSize(this) {
                let mut dict_entry = Self::GetMatchingIntegerDictionaryEntry_u8_u8(this, val, i, min, max);
                if dict_entry.base.base.base.base.base.has_value() {
                    raw_hash_set_FlatHashSetPolicy_u8::insert(
                        &raw mut dictionary_set.base,
                        *optional_u8::__Cr_op_deref_3a985(&raw mut dict_entry),
                    );
                }
                i = i.wrapping_add(1);
            }
        }
        vector_u8::ctor_iterator_0(
            ret,
            raw_hash_set_FlatHashSetPolicy_u8::begin(&raw mut dictionary_set.base),
            raw_hash_set_FlatHashSetPolicy_u8::end(&raw mut dictionary_set.base),
        );
    }
}

impl TableOfRecentCompares_u32 {
    #[inline]
    pub unsafe fn GetMatchingIntegerDictionaryEntries_i32(
        ret: *mut vector_i32,
        this: *const Self,
        val: i32,
        min: i32,
        max: i32,
    ) {
        let mut dictionary_set = flat_hash_set_u32_Hash_u32_99f8::new();
        let _dictionary_set = rt::guard(&raw mut dictionary_set);
        // Some simple optimization.
        if min == i32::MIN && max == i32::MAX {
            let mut i: usize = 0;
            while i < Self::GetSize(this) {
                let mut dict_entry = Self::GetMatchingIntegerDictionaryEntry_i32(this, val, i);
                if dict_entry.base.base.base.base.base.__Cr_has_value_const_aec2f() {
                    raw_hash_set_FlatHashSetPolicy_u32::insert_i32_0(
                        &raw mut dictionary_set.base,
                        optional_i32::__Cr_op_deref_ddeea(&raw mut dict_entry),
                    );
                }
                i = i.wrapping_add(1);
            }
        } else {
            let mut i: usize = 0;
            while i < Self::GetSize(this) {
                let mut dict_entry = Self::GetMatchingIntegerDictionaryEntry_i32_i32(this, val, i, min, max);
                if dict_entry.base.base.base.base.base.__Cr_has_value_const_aec2f() {
                    raw_hash_set_FlatHashSetPolicy_u32::insert_i32_0(
                        &raw mut dictionary_set.base,
                        optional_i32::__Cr_op_deref_ddeea(&raw mut dict_entry),
                    );
                }
                i = i.wrapping_add(1);
            }
        }
        vector_i32::ctor_iterator_0(
            ret,
            raw_hash_set_FlatHashSetPolicy_u32::begin(&raw mut dictionary_set.base),
            raw_hash_set_FlatHashSetPolicy_u32::end(&raw mut dictionary_set.base),
        );
    }

    #[inline]
    pub unsafe fn GetMatchingIntegerDictionaryEntries_u32(
        ret: *mut vector_u32,
        this: *const Self,
        val: u32,
        min: u32,
        max: u32,
    ) {
        let mut dictionary_set = flat_hash_set_u32_Hash_u32_99f8::new();
        let _dictionary_set = rt::guard(&raw mut dictionary_set);
        // Some simple optimization.
        if min == u32::MIN && max == u32::MAX {
            let mut i: usize = 0;
            while i < Self::GetSize(this) {
                let mut dict_entry = Self::GetMatchingIntegerDictionaryEntry_u32(this, val, i);
                if dict_entry.base.base.base.base.base.has_value() {
                    raw_hash_set_FlatHashSetPolicy_u32::insert(
                        &raw mut dictionary_set.base,
                        *optional_u32::__Cr_op_deref_7b1ba(&raw mut dict_entry),
                    );
                }
                i = i.wrapping_add(1);
            }
        } else {
            let mut i: usize = 0;
            while i < Self::GetSize(this) {
                let mut dict_entry = Self::GetMatchingIntegerDictionaryEntry_u32_u32(this, val, i, min, max);
                if dict_entry.base.base.base.base.base.has_value() {
                    raw_hash_set_FlatHashSetPolicy_u32::insert(
                        &raw mut dictionary_set.base,
                        *optional_u32::__Cr_op_deref_7b1ba(&raw mut dict_entry),
                    );
                }
                i = i.wrapping_add(1);
            }
        }
        vector_u32::ctor_iterator_0(
            ret,
            raw_hash_set_FlatHashSetPolicy_u32::begin(&raw mut dictionary_set.base),
            raw_hash_set_FlatHashSetPolicy_u32::end(&raw mut dictionary_set.base),
        );
    }
}

impl TableOfRecentCompares_u16 {
    #[inline]
    pub unsafe fn GetMatchingIntegerDictionaryEntries_u16(
        ret: *mut __Cr_vector_u16_afb8d,
        this: *const Self,
        val: u16,
        min: u16,
        max: u16,
    ) {
        let mut dictionary_set = flat_hash_set_u16_Hash_u16_5a9f::new();
        let _dictionary_set = rt::guard(&raw mut dictionary_set);
        // Some simple optimization.
        if min == u16::MIN && max == u16::MAX {
            let mut i: usize = 0;
            while i < Self::GetSize(this) {
                let mut dict_entry = Self::GetMatchingIntegerDictionaryEntry_u16(this, val, i);
                if dict_entry.base.base.base.base.base.has_value() {
                    raw_hash_set_FlatHashSetPolicy_u16::insert(
                        &raw mut dictionary_set.base,
                        *optional_u16::__Cr_op_deref_0606a(&raw mut dict_entry),
                    );
                }
                i = i.wrapping_add(1);
            }
        } else {
            let mut i: usize = 0;
            while i < Self::GetSize(this) {
                let mut dict_entry = Self::GetMatchingIntegerDictionaryEntry_u16_u16(this, val, i, min, max);
                if dict_entry.base.base.base.base.base.has_value() {
                    raw_hash_set_FlatHashSetPolicy_u16::insert(
                        &raw mut dictionary_set.base,
                        *optional_u16::__Cr_op_deref_0606a(&raw mut dict_entry),
                    );
                }
                i = i.wrapping_add(1);
            }
        }
        __Cr_vector_u16_afb8d::ctor_iterator_0(
            ret,
            raw_hash_set_FlatHashSetPolicy_u16::begin(&raw mut dictionary_set.base),
            raw_hash_set_FlatHashSetPolicy_u16::end(&raw mut dictionary_set.base),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TableOfRecentCompares_u8_CompareEntry {
    pub lhs: u8,
    pub rhs: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TableOfRecentCompares_u32_CompareEntry {
    pub lhs: u32,
    pub rhs: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TableOfRecentCompares_usize_CompareEntry {
    pub lhs: usize,
    pub rhs: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TableOfRecentCompares_u16_CompareEntry {
    pub lhs: u16,
    pub rhs: u16,
}

impl TableOfRecentCompares_u8 {
    // Returns the matched other-side of a comparison pair:
    //    val = 5, for comparison pair [5, 10], returns 10.
    //    if no match, returns std::nullopt.
    #[inline]
    pub unsafe fn GetMatchingIntegerDictionaryEntry_i8(this: *const Self, val: i8, idx: usize) -> optional_i8 {
        let mut result = optional_i8::new_nullopt_t(nullopt);
        if (*array_CompareEntry_4096::op_index(&raw const (*this).table_, idx)).lhs as i8 == val {
            result =
                optional_i8::new_i8_0((*array_CompareEntry_4096::op_index(&raw const (*this).table_, idx)).rhs as i8);
        } else if (*array_CompareEntry_4096::op_index(&raw const (*this).table_, idx)).rhs as i8 == val {
            result =
                optional_i8::new_i8_0((*array_CompareEntry_4096::op_index(&raw const (*this).table_, idx)).lhs as i8);
        }
        result
    }

    #[inline]
    pub unsafe fn GetMatchingIntegerDictionaryEntry_u8(this: *const Self, val: u8, idx: usize) -> optional_u8 {
        let mut result = optional_u8::new_nullopt_t(nullopt);
        if (*array_CompareEntry_4096::op_index(&raw const (*this).table_, idx)).lhs == val {
            result = optional_u8::new_u8_0((*array_CompareEntry_4096::op_index(&raw const (*this).table_, idx)).rhs);
        } else if (*array_CompareEntry_4096::op_index(&raw const (*this).table_, idx)).rhs == val {
            result = optional_u8::new_u8_0((*array_CompareEntry_4096::op_index(&raw const (*this).table_, idx)).lhs);
        }
        result
    }
}

impl TableOfRecentCompares_u32 {
    #[inline]
    pub unsafe fn GetMatchingIntegerDictionaryEntry_i32(this: *const Self, val: i32, idx: usize) -> optional_i32 {
        let mut result = optional_i32::__Cr_new_nullopt_t_c84d6(nullopt);
        if (*array_CompareEntry_1024::op_index(&raw const (*this).table_, idx)).lhs as i32 == val {
            result = optional_i32::__Cr_new_i32_0_i32_ref_389_cba67(
                (*array_CompareEntry_1024::op_index(&raw const (*this).table_, idx)).rhs as i32,
            );
        } else if (*array_CompareEntry_1024::op_index(&raw const (*this).table_, idx)).rhs as i32 == val {
            result = optional_i32::__Cr_new_i32_0_i32_ref_389_cba67(
                (*array_CompareEntry_1024::op_index(&raw const (*this).table_, idx)).lhs as i32,
            );
        }
        result
    }

    #[inline]
    pub unsafe fn GetMatchingIntegerDictionaryEntry_u32(this: *const Self, val: u32, idx: usize) -> optional_u32 {
        let mut result = optional_u32::new_nullopt_t(nullopt);
        if (*array_CompareEntry_1024::op_index(&raw const (*this).table_, idx)).lhs == val {
            result = optional_u32::new_u32_0((*array_CompareEntry_1024::op_index(&raw const (*this).table_, idx)).rhs);
        } else if (*array_CompareEntry_1024::op_index(&raw const (*this).table_, idx)).rhs == val {
            result = optional_u32::new_u32_0((*array_CompareEntry_1024::op_index(&raw const (*this).table_, idx)).lhs);
        }
        result
    }
}

impl TableOfRecentCompares_u16 {
    #[inline]
    pub unsafe fn GetMatchingIntegerDictionaryEntry_u16(this: *const Self, val: u16, idx: usize) -> optional_u16 {
        let mut result = optional_u16::new_nullopt_t(nullopt);
        if (*array_CompareEntry_2048::op_index(&raw const (*this).table_, idx)).lhs == val {
            result = optional_u16::new_u16_0((*array_CompareEntry_2048::op_index(&raw const (*this).table_, idx)).rhs);
        } else if (*array_CompareEntry_2048::op_index(&raw const (*this).table_, idx)).rhs == val {
            result = optional_u16::new_u16_0((*array_CompareEntry_2048::op_index(&raw const (*this).table_, idx)).lhs);
        }
        result
    }
}

impl TableOfRecentCompares_u8 {
    // Returns the matched other-side in [min, max] or std::nullopt.
    #[inline]
    pub unsafe fn GetMatchingIntegerDictionaryEntry_i8_i8(
        this: *const Self,
        val: i8,
        idx: usize,
        min: i8,
        max: i8,
    ) -> optional_i8 {
        let mut result = Self::GetMatchingIntegerDictionaryEntry_i8(this, val, idx);
        if result.base.base.base.base.base.has_value() {
            if *optional_i8::__Cr_op_deref_8fbf7(&raw mut result) < min
                || *optional_i8::__Cr_op_deref_8fbf7(&raw mut result) > max
            {
                optional_i8::op_assign(&raw mut result, nullopt);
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
    ) -> optional_u8 {
        let mut result = Self::GetMatchingIntegerDictionaryEntry_u8(this, val, idx);
        if result.base.base.base.base.base.has_value() {
            if *optional_u8::__Cr_op_deref_3a985(&raw mut result) < min
                || *optional_u8::__Cr_op_deref_3a985(&raw mut result) > max
            {
                optional_u8::op_assign(&raw mut result, nullopt);
            }
        }
        result
    }
}

impl TableOfRecentCompares_u32 {
    #[inline]
    pub unsafe fn GetMatchingIntegerDictionaryEntry_i32_i32(
        this: *const Self,
        val: i32,
        idx: usize,
        min: i32,
        max: i32,
    ) -> optional_i32 {
        let mut result = Self::GetMatchingIntegerDictionaryEntry_i32(this, val, idx);
        if result.base.base.base.base.base.__Cr_has_value_const_aec2f() {
            if *optional_i32::__Cr_op_deref_ddeea(&raw mut result) < min
                || *optional_i32::__Cr_op_deref_ddeea(&raw mut result) > max
            {
                optional_i32::op_assign(&raw mut result, nullopt);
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
    ) -> optional_u32 {
        let mut result = Self::GetMatchingIntegerDictionaryEntry_u32(this, val, idx);
        if result.base.base.base.base.base.has_value() {
            if *optional_u32::__Cr_op_deref_7b1ba(&raw mut result) < min
                || *optional_u32::__Cr_op_deref_7b1ba(&raw mut result) > max
            {
                optional_u32::op_assign(&raw mut result, nullopt);
            }
        }
        result
    }
}

impl TableOfRecentCompares_u16 {
    #[inline]
    pub unsafe fn GetMatchingIntegerDictionaryEntry_u16_u16(
        this: *const Self,
        val: u16,
        idx: usize,
        min: u16,
        max: u16,
    ) -> optional_u16 {
        let mut result = Self::GetMatchingIntegerDictionaryEntry_u16(this, val, idx);
        if result.base.base.base.base.base.has_value() {
            if *optional_u16::__Cr_op_deref_0606a(&raw mut result) < min
                || *optional_u16::__Cr_op_deref_0606a(&raw mut result) > max
            {
                optional_u16::op_assign(&raw mut result, nullopt);
            }
        }
        result
    }
}

impl TableOfRecentCompares_u32 {
    #[inline]
    pub unsafe fn GetTable(this: *const Self) -> *const array_CompareEntry_1024 { &raw const (*this).table_ }
}

impl TableOfRecentCompares_usize {
    #[inline]
    pub unsafe fn GetTable(this: *const Self) -> *const array_CompareEntry_512 { &raw const (*this).table_ }
}

impl TableOfRecentCompares_u8 {
    #[inline]
    pub unsafe fn GetSize(this: *const Self) -> usize {
        if (*this).compact_ { (*this).insert_index_ } else { Self::kTableSize }
    }
}

impl TableOfRecentCompares_u32 {
    #[inline]
    pub unsafe fn GetSize(this: *const Self) -> usize {
        if (*this).compact_ { (*this).insert_index_ } else { Self::kTableSize }
    }
}

impl TableOfRecentCompares_usize {
    #[inline]
    pub unsafe fn GetSize(this: *const Self) -> usize {
        if (*this).compact_ { (*this).insert_index_ } else { Self::kTableSize }
    }
}

impl TableOfRecentCompares_u16 {
    #[inline]
    pub unsafe fn GetSize(this: *const Self) -> usize {
        if (*this).compact_ { (*this).insert_index_ } else { Self::kTableSize }
    }
}

impl TableOfRecentCompares_u8 {
    #[inline]
    pub unsafe fn GetRandomOffset(this: *const Self, prng: BitGenRef) -> usize {
        let size = Self::GetSize(this);
        if size == 0 { 0 } else { ChooseOffset(size, prng) }
    }
}

impl TableOfRecentCompares_u32 {
    #[inline]
    pub unsafe fn GetRandomOffset(this: *const Self, prng: BitGenRef) -> usize {
        let size = Self::GetSize(this);
        if size == 0 { 0 } else { ChooseOffset(size, prng) }
    }
}

impl TableOfRecentCompares_usize {
    #[inline]
    pub unsafe fn GetRandomOffset(this: *const Self, prng: BitGenRef) -> usize {
        let size = Self::GetSize(this);
        if size == 0 { 0 } else { ChooseOffset(size, prng) }
    }
}

impl TableOfRecentCompares_u16 {
    #[inline]
    pub unsafe fn GetRandomOffset(this: *const Self, prng: BitGenRef) -> usize {
        let size = Self::GetSize(this);
        if size == 0 { 0 } else { ChooseOffset(size, prng) }
    }
}

impl TableOfRecentCompares_u32 {
    #[inline]
    pub unsafe fn GetRandomEntry(this: *const Self, prng: BitGenRef) -> TableOfRecentCompares_u32_CompareEntry {
        *array_CompareEntry_1024::op_index(&raw const (*this).table_, Self::GetRandomOffset(this, prng))
    }
}

impl TableOfRecentCompares_usize {
    #[inline]
    pub unsafe fn GetRandomEntry(this: *const Self, prng: BitGenRef) -> TableOfRecentCompares_usize_CompareEntry {
        *array_CompareEntry_512::op_index(&raw const (*this).table_, Self::GetRandomOffset(this, prng))
    }
}

impl TableOfRecentCompares_u8 {
    #[inline]
    pub unsafe fn GetRandomSide_i8(this: *const Self, prng: BitGenRef, idx: usize, min: i8, max: i8) -> optional_i8 {
        let mut result = optional_i8::new_nullopt_t(nullopt);
        let entry: *const TableOfRecentCompares_u8_CompareEntry =
            array_CompareEntry_4096::op_index(&raw const (*this).table_, idx);
        if RandomBool(prng) {
            let val = (*entry).lhs as i8;
            if min <= val && val <= max {
                result = optional_i8::__Cr_new_i8_ref_0_i8_ref_389_590cf(val);
            }
        } else {
            let val = (*entry).rhs as i8;
            if min <= val && val <= max {
                result = optional_i8::__Cr_new_i8_ref_0_i8_ref_389_590cf(val);
            }
        }
        result
    }

    #[inline]
    pub unsafe fn GetRandomSide_u8(this: *const Self, prng: BitGenRef, idx: usize, min: u8, max: u8) -> optional_u8 {
        let mut result = optional_u8::new_nullopt_t(nullopt);
        let entry: *const TableOfRecentCompares_u8_CompareEntry =
            array_CompareEntry_4096::op_index(&raw const (*this).table_, idx);
        if RandomBool(prng) {
            let val = (*entry).lhs;
            if min <= val && val <= max {
                result = optional_u8::__Cr_new_u8_ref_0_u8_ref_389_f5e4b(val);
            }
        } else {
            let val = (*entry).rhs;
            if min <= val && val <= max {
                result = optional_u8::__Cr_new_u8_ref_0_u8_ref_389_f5e4b(val);
            }
        }
        result
    }
}

impl TableOfRecentCompares_u32 {
    #[inline]
    pub unsafe fn GetRandomSide_i32(
        this: *const Self,
        prng: BitGenRef,
        idx: usize,
        min: i32,
        max: i32,
    ) -> optional_i32 {
        let mut result = optional_i32::__Cr_new_nullopt_t_c84d6(nullopt);
        let entry: *const TableOfRecentCompares_u32_CompareEntry =
            array_CompareEntry_1024::op_index(&raw const (*this).table_, idx);
        if RandomBool(prng) {
            let val = (*entry).lhs as i32;
            if min <= val && val <= max {
                result = optional_i32::__Cr_new_i32_ref_0_i32_ref_389_b1f9e(val);
            }
        } else {
            let val = (*entry).rhs as i32;
            if min <= val && val <= max {
                result = optional_i32::__Cr_new_i32_ref_0_i32_ref_389_b1f9e(val);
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
    ) -> optional_u32 {
        let mut result = optional_u32::new_nullopt_t(nullopt);
        let entry: *const TableOfRecentCompares_u32_CompareEntry =
            array_CompareEntry_1024::op_index(&raw const (*this).table_, idx);
        if RandomBool(prng) {
            let val = (*entry).lhs;
            if min <= val && val <= max {
                result = optional_u32::__Cr_new_u32_ref_0_u32_ref_389_9ce98(val);
            }
        } else {
            let val = (*entry).rhs;
            if min <= val && val <= max {
                result = optional_u32::__Cr_new_u32_ref_0_u32_ref_389_9ce98(val);
            }
        }
        result
    }
}

impl TableOfRecentCompares_u16 {
    #[inline]
    pub unsafe fn GetRandomSide_u16(
        this: *const Self,
        prng: BitGenRef,
        idx: usize,
        min: u16,
        max: u16,
    ) -> optional_u16 {
        let mut result = optional_u16::new_nullopt_t(nullopt);
        let entry: *const TableOfRecentCompares_u16_CompareEntry =
            array_CompareEntry_2048::op_index(&raw const (*this).table_, idx);
        if RandomBool(prng) {
            let val = (*entry).lhs;
            if min <= val && val <= max {
                result = optional_u16::__Cr_new_u16_ref_0_u16_ref_389_cca33(val);
            }
        } else {
            let val = (*entry).rhs;
            if min <= val && val <= max {
                result = optional_u16::__Cr_new_u16_ref_0_u16_ref_389_cca33(val);
            }
        }
        result
    }
}

// A fixed-sized table to store buffer comparison arguments.
// I.e., arguments of memcmp, strcmp, strncmp, etc. Note that this
// is lossy as we randomly hash elements into a fixed table, without handling
// collisions. The elements may also be corrupted when it's accessed
// concurrently, but the only effect is to make this table lossy and we
// can accept that. Making this atomic will make the sancov part too heavy
// and not worth it.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TableOfRecentlyComparedBuffers {
    pub insert_index_: usize,
    pub compact_: bool,
    pub table_: array_ComparedBufferEntry_128,
}

impl TableOfRecentlyComparedBuffers {
    pub const kTableSize: usize = 128;

    // Returns entries from the table that were compared to `val`.
    #[inline]
    pub unsafe fn GetMatchingContainerDictionaryEntries_string(
        ret: *mut vector_DictionaryEntry_string,
        this: *const Self,
        val: *const string,
    ) {
        let mut dictionary = flat_hash_set_1d07::new();
        let _dictionary = rt::guard(&raw mut dictionary);
        let mut i: usize = 0;
        while i < Self::GetSize(this) {
            {
                let table_entry: *const TableOfRecentlyComparedBuffers_ComparedBufferEntry =
                    array_ComparedBufferEntry_128::op_index(&raw const (*this).table_, i);
                let mut dict_entries = rt::room!(vector_DictionaryEntry_string);
                Self::GetMatchingContainerDictionaryEntries_string_u8_ptr(
                    &raw mut dict_entries,
                    val,
                    array_u8_128::data(&raw const (*table_entry).buf1),
                    array_u8_128::data(&raw const (*table_entry).buf2),
                    (*table_entry).buf_size,
                );
                let _dict_entries = rt::guard(&raw mut dict_entries);
                raw_hash_set_2a54::insert_3749(
                    &raw mut dictionary.base,
                    vector_DictionaryEntry_string::begin_const(&raw const dict_entries),
                    vector_DictionaryEntry_string::end_const(&raw const dict_entries),
                );
            }
            i = i.wrapping_add(1);
        }
        vector_DictionaryEntry_string::ctor_iterator_0(
            ret,
            raw_hash_set_2a54::begin(&raw mut dictionary.base),
            raw_hash_set_2a54::end(&raw mut dictionary.base),
        );
    }

    #[inline]
    pub unsafe fn GetMatchingContainerDictionaryEntries_vector_i32(
        ret: *mut vector_DictionaryEntry_vector_i32,
        this: *const Self,
        val: *const vector_i32,
    ) {
        let mut dictionary = flat_hash_set_a819::new();
        let _dictionary = rt::guard(&raw mut dictionary);
        let mut i: usize = 0;
        while i < Self::GetSize(this) {
            {
                let table_entry: *const TableOfRecentlyComparedBuffers_ComparedBufferEntry =
                    array_ComparedBufferEntry_128::op_index(&raw const (*this).table_, i);
                let mut dict_entries = rt::room!(vector_DictionaryEntry_vector_i32);
                Self::GetMatchingContainerDictionaryEntries_vector_i32_u8_ptr(
                    &raw mut dict_entries,
                    val,
                    array_u8_128::data(&raw const (*table_entry).buf1),
                    array_u8_128::data(&raw const (*table_entry).buf2),
                    (*table_entry).buf_size,
                );
                let _dict_entries = rt::guard(&raw mut dict_entries);
                raw_hash_set_9456::insert_5997(
                    &raw mut dictionary.base,
                    vector_DictionaryEntry_vector_i32::begin_const(&raw const dict_entries),
                    vector_DictionaryEntry_vector_i32::end_const(&raw const dict_entries),
                );
            }
            i = i.wrapping_add(1);
        }
        vector_DictionaryEntry_vector_i32::ctor_iterator_0(
            ret,
            raw_hash_set_9456::begin(&raw mut dictionary.base),
            raw_hash_set_9456::end(&raw mut dictionary.base),
        );
    }

    #[inline]
    pub unsafe fn GetMatchingContainerDictionaryEntries_vector_u8(
        ret: *mut vector_DictionaryEntry_vector_u8,
        this: *const Self,
        val: *const vector_u8,
    ) {
        let mut dictionary = flat_hash_set_d0ad::new();
        let _dictionary = rt::guard(&raw mut dictionary);
        let mut i: usize = 0;
        while i < Self::GetSize(this) {
            {
                let table_entry: *const TableOfRecentlyComparedBuffers_ComparedBufferEntry =
                    array_ComparedBufferEntry_128::op_index(&raw const (*this).table_, i);
                let mut dict_entries = rt::room!(vector_DictionaryEntry_vector_u8);
                Self::GetMatchingContainerDictionaryEntries_vector_u8_u8_ptr(
                    &raw mut dict_entries,
                    val,
                    array_u8_128::data(&raw const (*table_entry).buf1),
                    array_u8_128::data(&raw const (*table_entry).buf2),
                    (*table_entry).buf_size,
                );
                let _dict_entries = rt::guard(&raw mut dict_entries);
                raw_hash_set_939e::insert_0ab4(
                    &raw mut dictionary.base,
                    vector_DictionaryEntry_vector_u8::begin_const(&raw const dict_entries),
                    vector_DictionaryEntry_vector_u8::end_const(&raw const dict_entries),
                );
            }
            i = i.wrapping_add(1);
        }
        vector_DictionaryEntry_vector_u8::ctor_iterator_0(
            ret,
            raw_hash_set_939e::begin(&raw mut dictionary.base),
            raw_hash_set_939e::end(&raw mut dictionary.base),
        );
    }

    #[inline]
    pub unsafe fn GetMatchingContainerDictionaryEntries_vector_u16(
        ret: *mut vector_DictionaryEntry_vector_u16,
        this: *const Self,
        val: *const __Cr_vector_u16_afb8d,
    ) {
        let mut dictionary = flat_hash_set_c918::new();
        let _dictionary = rt::guard(&raw mut dictionary);
        let mut i: usize = 0;
        while i < Self::GetSize(this) {
            {
                let table_entry: *const TableOfRecentlyComparedBuffers_ComparedBufferEntry =
                    array_ComparedBufferEntry_128::op_index(&raw const (*this).table_, i);
                let mut dict_entries = rt::room!(vector_DictionaryEntry_vector_u16);
                Self::GetMatchingContainerDictionaryEntries_vector_u16_u8_ptr(
                    &raw mut dict_entries,
                    val,
                    array_u8_128::data(&raw const (*table_entry).buf1),
                    array_u8_128::data(&raw const (*table_entry).buf2),
                    (*table_entry).buf_size,
                );
                let _dict_entries = rt::guard(&raw mut dict_entries);
                raw_hash_set_ea0c::insert_8917(
                    &raw mut dictionary.base,
                    vector_DictionaryEntry_vector_u16::begin_const(&raw const dict_entries),
                    vector_DictionaryEntry_vector_u16::end_const(&raw const dict_entries),
                );
            }
            i = i.wrapping_add(1);
        }
        vector_DictionaryEntry_vector_u16::ctor_iterator_0(
            ret,
            raw_hash_set_ea0c::begin(&raw mut dictionary.base),
            raw_hash_set_ea0c::end(&raw mut dictionary.base),
        );
    }
}

// Align the buffer to make sure deferencing reinterpret_cast buf1/buf2
// can read the expected value.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TableOfRecentlyComparedBuffers_ComparedBufferEntry {
    pub buf_size: usize,
    pub buf1: array_u8_128,
    pub buf2: array_u8_128,
}

impl TableOfRecentlyComparedBuffers {
    #[inline]
    pub unsafe fn GetMatchingContainerDictionaryEntries_string_u8_ptr(
        ret: *mut vector_DictionaryEntry_string,
        val: *const string,
        buf1: *const u8,
        buf2: *const u8,
        buf_size: usize,
    ) {
        let val_size: usize = string::size(val).wrapping_mul(size_of::<i8>());
        // Filter out some impossible to match cases.
        if (buf_size & TableOfRecentlyComparedBuffers_GetMatchingContainerDictionaryEntries_string_kBufSizeValueMask)
            != 0
            || val_size < buf_size
            || buf_size == 0
        {
            *ret = vector_DictionaryEntry_string::new();
            return;
        }
        let get_offsets = TableOfRecentlyComparedBuffers_GetMatchingContainerDictionaryEntries_string_Lambda { val };
        *ret = vector_DictionaryEntry_string::new();
        let _entries = rt::guard(ret);
        {
            let mut range_1 = rt::room!(vector_usize);
            TableOfRecentlyComparedBuffers_GetMatchingContainerDictionaryEntries_string_Lambda::call(
                &raw mut range_1,
                &raw const get_offsets,
                buf1,
                buf_size,
            );
            let ___range3 = rt::guard(&raw mut range_1);
            for offset in rt::values(
                vector_usize::__Cr_begin_0d1a4(&raw mut range_1).__i_,
                vector_usize::__Cr_end_cc3a1(&raw mut range_1).__i_,
            ) {
                {
                    rt::temp!(t_1, DictionaryEntry_string);
                    let v_2 = t_1.p();
                    (*v_2).position_hint = optional_usize::__Cr_new_usize_ref_0_usize_ref_389_3b9da(offset);
                    Self::MakeContainer_string_i8(&raw mut (*v_2).value, buf2, buf_size);
                    vector_DictionaryEntry_string::push_back(ret, t_1.live());
                }
            }
        }
        {
            let mut range_2 = rt::room!(vector_usize);
            TableOfRecentlyComparedBuffers_GetMatchingContainerDictionaryEntries_string_Lambda::call(
                &raw mut range_2,
                &raw const get_offsets,
                buf2,
                buf_size,
            );
            let ___range3_2 = rt::guard(&raw mut range_2);
            for offset in rt::values(
                vector_usize::__Cr_begin_0d1a4(&raw mut range_2).__i_,
                vector_usize::__Cr_end_cc3a1(&raw mut range_2).__i_,
            ) {
                {
                    rt::temp!(t_3, DictionaryEntry_string);
                    let v_4 = t_3.p();
                    (*v_4).position_hint = optional_usize::__Cr_new_usize_ref_0_usize_ref_389_3b9da(offset);
                    Self::MakeContainer_string_i8(&raw mut (*v_4).value, buf1, buf_size);
                    vector_DictionaryEntry_string::push_back(ret, t_3.live());
                }
            }
        }
        _entries.forget();
    }

    #[inline]
    pub unsafe fn GetMatchingContainerDictionaryEntries_vector_i32_u8_ptr(
        ret: *mut vector_DictionaryEntry_vector_i32,
        val: *const vector_i32,
        buf1: *const u8,
        buf2: *const u8,
        buf_size: usize,
    ) {
        let val_size: usize = vector_i32::size(val).wrapping_mul(size_of::<i32>());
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
            TableOfRecentlyComparedBuffers_GetMatchingContainerDictionaryEntries_vector_i32_Lambda { val };
        *ret = vector_DictionaryEntry_vector_i32::new();
        let _entries = rt::guard(ret);
        {
            let mut range_1 = rt::room!(vector_usize);
            TableOfRecentlyComparedBuffers_GetMatchingContainerDictionaryEntries_vector_i32_Lambda::call(
                &raw mut range_1,
                &raw const get_offsets,
                buf1,
                buf_size,
            );
            let ___range3 = rt::guard(&raw mut range_1);
            for offset in rt::values(
                vector_usize::__Cr_begin_0d1a4(&raw mut range_1).__i_,
                vector_usize::__Cr_end_cc3a1(&raw mut range_1).__i_,
            ) {
                {
                    rt::temp!(t_1, DictionaryEntry_vector_i32);
                    let v_2 = t_1.p();
                    (*v_2).position_hint = optional_usize::__Cr_new_usize_ref_0_usize_ref_389_3b9da(offset);
                    Self::MakeContainer_vector_i32_i32(&raw mut (*v_2).value, buf2, buf_size);
                    vector_DictionaryEntry_vector_i32::push_back(ret, t_1.live());
                }
            }
        }
        {
            let mut range_2 = rt::room!(vector_usize);
            TableOfRecentlyComparedBuffers_GetMatchingContainerDictionaryEntries_vector_i32_Lambda::call(
                &raw mut range_2,
                &raw const get_offsets,
                buf2,
                buf_size,
            );
            let ___range3_2 = rt::guard(&raw mut range_2);
            for offset in rt::values(
                vector_usize::__Cr_begin_0d1a4(&raw mut range_2).__i_,
                vector_usize::__Cr_end_cc3a1(&raw mut range_2).__i_,
            ) {
                {
                    rt::temp!(t_3, DictionaryEntry_vector_i32);
                    let v_4 = t_3.p();
                    (*v_4).position_hint = optional_usize::__Cr_new_usize_ref_0_usize_ref_389_3b9da(offset);
                    Self::MakeContainer_vector_i32_i32(&raw mut (*v_4).value, buf1, buf_size);
                    vector_DictionaryEntry_vector_i32::push_back(ret, t_3.live());
                }
            }
        }
        _entries.forget();
    }

    #[inline]
    pub unsafe fn GetMatchingContainerDictionaryEntries_vector_u8_u8_ptr(
        ret: *mut vector_DictionaryEntry_vector_u8,
        val: *const vector_u8,
        buf1: *const u8,
        buf2: *const u8,
        buf_size: usize,
    ) {
        let val_size: usize = vector_u8::size(val).wrapping_mul(size_of::<u8>());
        // Filter out some impossible to match cases.
        if (buf_size & TableOfRecentlyComparedBuffers_GetMatchingContainerDictionaryEntries_vector_u8_kBufSizeValueMask)
            != 0
            || val_size < buf_size
            || buf_size == 0
        {
            *ret = vector_DictionaryEntry_vector_u8::new();
            return;
        }
        let get_offsets = TableOfRecentlyComparedBuffers_GetMatchingContainerDictionaryEntries_vector_u8_Lambda { val };
        *ret = vector_DictionaryEntry_vector_u8::new();
        let _entries = rt::guard(ret);
        {
            let mut range_1 = rt::room!(vector_usize);
            TableOfRecentlyComparedBuffers_GetMatchingContainerDictionaryEntries_vector_u8_Lambda::call(
                &raw mut range_1,
                &raw const get_offsets,
                buf1,
                buf_size,
            );
            let ___range3 = rt::guard(&raw mut range_1);
            for offset in rt::values(
                vector_usize::__Cr_begin_0d1a4(&raw mut range_1).__i_,
                vector_usize::__Cr_end_cc3a1(&raw mut range_1).__i_,
            ) {
                {
                    rt::temp!(t_1, DictionaryEntry_vector_u8);
                    let v_2 = t_1.p();
                    (*v_2).position_hint = optional_usize::__Cr_new_usize_ref_0_usize_ref_389_3b9da(offset);
                    Self::MakeContainer_vector_u8_u8(&raw mut (*v_2).value, buf2, buf_size);
                    vector_DictionaryEntry_vector_u8::push_back(ret, t_1.live());
                }
            }
        }
        {
            let mut range_2 = rt::room!(vector_usize);
            TableOfRecentlyComparedBuffers_GetMatchingContainerDictionaryEntries_vector_u8_Lambda::call(
                &raw mut range_2,
                &raw const get_offsets,
                buf2,
                buf_size,
            );
            let ___range3_2 = rt::guard(&raw mut range_2);
            for offset in rt::values(
                vector_usize::__Cr_begin_0d1a4(&raw mut range_2).__i_,
                vector_usize::__Cr_end_cc3a1(&raw mut range_2).__i_,
            ) {
                {
                    rt::temp!(t_3, DictionaryEntry_vector_u8);
                    let v_4 = t_3.p();
                    (*v_4).position_hint = optional_usize::__Cr_new_usize_ref_0_usize_ref_389_3b9da(offset);
                    Self::MakeContainer_vector_u8_u8(&raw mut (*v_4).value, buf1, buf_size);
                    vector_DictionaryEntry_vector_u8::push_back(ret, t_3.live());
                }
            }
        }
        _entries.forget();
    }

    #[inline]
    pub unsafe fn GetMatchingContainerDictionaryEntries_vector_u16_u8_ptr(
        ret: *mut vector_DictionaryEntry_vector_u16,
        val: *const __Cr_vector_u16_afb8d,
        buf1: *const u8,
        buf2: *const u8,
        buf_size: usize,
    ) {
        let val_size: usize = __Cr_vector_u16_afb8d::size(val).wrapping_mul(size_of::<u16>());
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
            TableOfRecentlyComparedBuffers_GetMatchingContainerDictionaryEntries_vector_u16_Lambda { val };
        *ret = vector_DictionaryEntry_vector_u16::new();
        let _entries = rt::guard(ret);
        {
            let mut range_1 = rt::room!(vector_usize);
            TableOfRecentlyComparedBuffers_GetMatchingContainerDictionaryEntries_vector_u16_Lambda::call(
                &raw mut range_1,
                &raw const get_offsets,
                buf1,
                buf_size,
            );
            let ___range3 = rt::guard(&raw mut range_1);
            for offset in rt::values(
                vector_usize::__Cr_begin_0d1a4(&raw mut range_1).__i_,
                vector_usize::__Cr_end_cc3a1(&raw mut range_1).__i_,
            ) {
                {
                    rt::temp!(t_1, DictionaryEntry_vector_u16);
                    let v_2 = t_1.p();
                    (*v_2).position_hint = optional_usize::__Cr_new_usize_ref_0_usize_ref_389_3b9da(offset);
                    Self::MakeContainer_vector_u16_u16(&raw mut (*v_2).value, buf2, buf_size);
                    vector_DictionaryEntry_vector_u16::push_back(ret, t_1.live());
                }
            }
        }
        {
            let mut range_2 = rt::room!(vector_usize);
            TableOfRecentlyComparedBuffers_GetMatchingContainerDictionaryEntries_vector_u16_Lambda::call(
                &raw mut range_2,
                &raw const get_offsets,
                buf2,
                buf_size,
            );
            let ___range3_2 = rt::guard(&raw mut range_2);
            for offset in rt::values(
                vector_usize::__Cr_begin_0d1a4(&raw mut range_2).__i_,
                vector_usize::__Cr_end_cc3a1(&raw mut range_2).__i_,
            ) {
                {
                    rt::temp!(t_3, DictionaryEntry_vector_u16);
                    let v_4 = t_3.p();
                    (*v_4).position_hint = optional_usize::__Cr_new_usize_ref_0_usize_ref_389_3b9da(offset);
                    Self::MakeContainer_vector_u16_u16(&raw mut (*v_4).value, buf1, buf_size);
                    vector_DictionaryEntry_vector_u16::push_back(ret, t_3.live());
                }
            }
        }
        _entries.forget();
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
pub struct TableOfRecentlyComparedBuffers_GetMatchingContainerDictionaryEntries_vector_i32_Lambda {
    pub val: *const vector_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TableOfRecentlyComparedBuffers_GetMatchingContainerDictionaryEntries_vector_u16_Lambda {
    pub val: *const __Cr_vector_u16_afb8d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TableOfRecentlyComparedBuffers_GetMatchingContainerDictionaryEntries_vector_u8_Lambda {
    pub val: *const vector_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TableOfRecentlyComparedBuffers_GetMatchingContainerDictionaryEntries_string_Lambda {
    pub val: *const string,
}

impl TableOfRecentlyComparedBuffers_GetMatchingContainerDictionaryEntries_string_Lambda {
    #[inline]
    pub unsafe fn call(ret: *mut vector_usize, this: *const Self, s: *const u8, size: usize) {
        *ret = vector_usize::__Cr_new_ed013();
        let _offsets = rt::guard(ret);
        let mut it = string::begin_const((*this).val);
        while !{
            it = search_554e(it, string::end_const((*this).val), s as *const i8, s.add(size) as *const i8);
            let p_1 = &raw mut it as *const __wrap_iter_const_i8_ptr;
            let a_2 = string::end_const((*this).val);
            op_eq___wrap_iter_const_i8_ptr_ref(*p_1, a_2)
        } {
            vector_usize::__Cr_push_back_usize_ref_dc848(
                ret,
                &mut (op_sub_const_i8_ptr(it, string::begin_const((*this).val)) as usize),
            );
            __wrap_iter_const_i8_ptr::__Cr_op_inc_3af31(&raw mut it);
        }
        _offsets.forget();
    }
}

impl TableOfRecentlyComparedBuffers_GetMatchingContainerDictionaryEntries_vector_i32_Lambda {
    #[inline]
    pub unsafe fn call(ret: *mut vector_usize, this: *const Self, s: *const u8, size: usize) {
        *ret = vector_usize::__Cr_new_ed013();
        let _offsets = rt::guard(ret);
        let mut it = vector_i32::begin_const((*this).val);
        while !{
            it = search_c547(it, vector_i32::end_const((*this).val), s as *const i32, s.add(size) as *const i32);
            let p_1 = &raw mut it as *const __wrap_iter_const_i32_ptr;
            let a_2 = vector_i32::end_const((*this).val);
            op_eq___wrap_iter_const_i32_ptr_ref(*p_1, a_2)
        } {
            vector_usize::__Cr_push_back_usize_ref_dc848(
                ret,
                &mut (op_sub_const_i32_ptr(it, vector_i32::begin_const((*this).val)) as usize),
            );
            __wrap_iter_const_i32_ptr::op_inc(&raw mut it);
        }
        _offsets.forget();
    }
}

impl TableOfRecentlyComparedBuffers_GetMatchingContainerDictionaryEntries_vector_u8_Lambda {
    #[inline]
    pub unsafe fn call(ret: *mut vector_usize, this: *const Self, s: *const u8, size: usize) {
        *ret = vector_usize::__Cr_new_ed013();
        let _offsets = rt::guard(ret);
        let mut it = vector_u8::begin_const((*this).val);
        while !{
            it = search_295e(it, vector_u8::end_const((*this).val), s, s.add(size));
            let p_1 = &raw mut it as *const __wrap_iter_const_u8_ptr;
            let a_2 = vector_u8::end_const((*this).val);
            op_eq___wrap_iter_const_u8_ptr_ref(*p_1, a_2)
        } {
            vector_usize::__Cr_push_back_usize_ref_dc848(
                ret,
                &mut (op_sub_const_u8_ptr(it, vector_u8::begin_const((*this).val)) as usize),
            );
            __wrap_iter_const_u8_ptr::op_inc(&raw mut it);
        }
        _offsets.forget();
    }
}

impl TableOfRecentlyComparedBuffers_GetMatchingContainerDictionaryEntries_vector_u16_Lambda {
    #[inline]
    pub unsafe fn call(ret: *mut vector_usize, this: *const Self, s: *const u8, size: usize) {
        *ret = vector_usize::__Cr_new_ed013();
        let _offsets = rt::guard(ret);
        let mut it = __Cr_vector_u16_afb8d::begin_const((*this).val);
        while !{
            it = search_d87c(
                it,
                __Cr_vector_u16_afb8d::end_const((*this).val),
                s as *const u16,
                s.add(size) as *const u16,
            );
            let p_1 = &raw mut it as *const __Cr___wrap_iter_const_u16_ptr_b8fd7;
            let a_2 = __Cr_vector_u16_afb8d::end_const((*this).val);
            __Cr_op_eq___wrap_iter_const_u16_ptr_ref___wrap_iter_const_8addc(*p_1, a_2)
        } {
            vector_usize::__Cr_push_back_usize_ref_dc848(
                ret,
                &mut (op_sub_const_u16_ptr(it, __Cr_vector_u16_afb8d::begin_const((*this).val)) as usize),
            );
            __Cr___wrap_iter_const_u16_ptr_b8fd7::op_inc(&raw mut it);
        }
        _offsets.forget();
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
        array_ComparedBufferEntry_128::op_index(&raw const (*this).table_, Self::GetRandomOffset(this, prng))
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
            *ret = optional_DictionaryEntry_string::new(nullopt);
            return;
        }
        if RandomBool(prng) {
            {
                rt::temp!(t_1, DictionaryEntry_string);
                let v_2 = t_1.p();
                (*v_2).position_hint = optional_usize::__Cr_new_nullopt_t_5a8fc(nullopt);
                Self::MakeContainer_string_i8(&raw mut (*v_2).value, buf1, buf_size);
                optional_DictionaryEntry_string::ctor_DictionaryEntry_string_0(ret, t_1.live());
            }
        } else {
            {
                rt::temp!(t_3, DictionaryEntry_string);
                let v_4 = t_3.p();
                (*v_4).position_hint = optional_usize::__Cr_new_nullopt_t_5a8fc(nullopt);
                Self::MakeContainer_string_i8(&raw mut (*v_4).value, buf2, buf_size);
                optional_DictionaryEntry_string::ctor_DictionaryEntry_string_0(ret, t_3.live());
            }
        }
    }

    #[inline]
    pub unsafe fn GetRandomSide_vector_i32(
        ret: *mut optional_DictionaryEntry_vector_i32,
        prng: BitGenRef,
        buf1: *const u8,
        buf2: *const u8,
        buf_size: usize,
    ) {
        if (buf_size & TableOfRecentlyComparedBuffers_GetRandomSide_vector_i32_kBufSizeValueMask) != 0 || buf_size == 0
        {
            *ret = optional_DictionaryEntry_vector_i32::new(nullopt);
            return;
        }
        if RandomBool(prng) {
            *ret = {
                rt::temp!(t_1, DictionaryEntry_vector_i32);
                let v_2 = t_1.p();
                (*v_2).position_hint = optional_usize::__Cr_new_nullopt_t_5a8fc(nullopt);
                Self::MakeContainer_vector_i32_i32(&raw mut (*v_2).value, buf1, buf_size);
                optional_DictionaryEntry_vector_i32::new_DictionaryEntry_vector_i32_0(t_1.live())
            };
        } else {
            *ret = {
                rt::temp!(t_3, DictionaryEntry_vector_i32);
                let v_4 = t_3.p();
                (*v_4).position_hint = optional_usize::__Cr_new_nullopt_t_5a8fc(nullopt);
                Self::MakeContainer_vector_i32_i32(&raw mut (*v_4).value, buf2, buf_size);
                optional_DictionaryEntry_vector_i32::new_DictionaryEntry_vector_i32_0(t_3.live())
            };
        }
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
            *ret = optional_DictionaryEntry_vector_u8::new(nullopt);
            return;
        }
        if RandomBool(prng) {
            *ret = {
                rt::temp!(t_1, DictionaryEntry_vector_u8);
                let v_2 = t_1.p();
                (*v_2).position_hint = optional_usize::__Cr_new_nullopt_t_5a8fc(nullopt);
                Self::MakeContainer_vector_u8_u8(&raw mut (*v_2).value, buf1, buf_size);
                optional_DictionaryEntry_vector_u8::new_DictionaryEntry_vector_u8_0(t_1.live())
            };
        } else {
            *ret = {
                rt::temp!(t_3, DictionaryEntry_vector_u8);
                let v_4 = t_3.p();
                (*v_4).position_hint = optional_usize::__Cr_new_nullopt_t_5a8fc(nullopt);
                Self::MakeContainer_vector_u8_u8(&raw mut (*v_4).value, buf2, buf_size);
                optional_DictionaryEntry_vector_u8::new_DictionaryEntry_vector_u8_0(t_3.live())
            };
        }
    }

    #[inline]
    pub unsafe fn GetRandomSide_vector_u16(
        ret: *mut optional_DictionaryEntry_vector_u16,
        prng: BitGenRef,
        buf1: *const u8,
        buf2: *const u8,
        buf_size: usize,
    ) {
        if (buf_size & TableOfRecentlyComparedBuffers_GetRandomSide_vector_u16_kBufSizeValueMask) != 0 || buf_size == 0
        {
            *ret = optional_DictionaryEntry_vector_u16::new(nullopt);
            return;
        }
        if RandomBool(prng) {
            *ret = {
                rt::temp!(t_1, DictionaryEntry_vector_u16);
                let v_2 = t_1.p();
                (*v_2).position_hint = optional_usize::__Cr_new_nullopt_t_5a8fc(nullopt);
                Self::MakeContainer_vector_u16_u16(&raw mut (*v_2).value, buf1, buf_size);
                optional_DictionaryEntry_vector_u16::new_DictionaryEntry_vector_u16_0(t_1.live())
            };
        } else {
            *ret = {
                rt::temp!(t_3, DictionaryEntry_vector_u16);
                let v_4 = t_3.p();
                (*v_4).position_hint = optional_usize::__Cr_new_nullopt_t_5a8fc(nullopt);
                Self::MakeContainer_vector_u16_u16(&raw mut (*v_4).value, buf2, buf_size);
                optional_DictionaryEntry_vector_u16::new_DictionaryEntry_vector_u16_0(t_3.live())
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
    pub unsafe fn MakeContainer_string_i8(ret: *mut string, buf: *const u8, buf_size: usize) {
        string::ctor(ret);
        let _result = rt::guard(ret);
        copy_const_i8_ptr_dcd2(buf as *const i8, buf.add(buf_size) as *const i8, back_inserter_string(ret));
        _result.forget();
    }

    #[inline]
    pub unsafe fn MakeContainer_vector_i32_i32(ret: *mut vector_i32, buf: *const u8, buf_size: usize) {
        *ret = vector_i32::new();
        let _result = rt::guard(ret);
        copy_const_i32_ptr_db37(buf as *const i32, buf.add(buf_size) as *const i32, back_inserter_vector_i32(ret));
        _result.forget();
    }

    #[inline]
    pub unsafe fn MakeContainer_vector_u8_u8(ret: *mut vector_u8, buf: *const u8, buf_size: usize) {
        *ret = vector_u8::new();
        let _result = rt::guard(ret);
        copy_const_u8_ptr_8c4c(buf, buf.add(buf_size), back_inserter_vector_u8(ret));
        _result.forget();
    }

    #[inline]
    pub unsafe fn MakeContainer_vector_u16_u16(ret: *mut __Cr_vector_u16_afb8d, buf: *const u8, buf_size: usize) {
        *ret = __Cr_vector_u16_afb8d::new();
        let _result = rt::guard(ret);
        copy_const_u16_ptr_15a5(buf as *const u16, buf.add(buf_size) as *const u16, back_inserter_vector_u16(ret));
        _result.forget();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TablesOfRecentCompares {
    pub i8_cmp_table: TableOfRecentCompares_u8,
    pub i16_cmp_table: TableOfRecentCompares_u16,
    pub i32_cmp_table: TableOfRecentCompares_u32,
    pub i64_cmp_table: TableOfRecentCompares_usize,
    pub mem_cmp_table: TableOfRecentlyComparedBuffers,
}

impl TablesOfRecentCompares {
    #[inline]
    pub unsafe fn Get_0(this: *const Self) -> *const TableOfRecentlyComparedBuffers { &raw const (*this).mem_cmp_table }

    #[inline]
    pub unsafe fn Get_1(this: *const Self) -> *const TableOfRecentCompares_u8 { &raw const (*this).i8_cmp_table }

    #[inline]
    pub unsafe fn Get_2(this: *const Self) -> *const TableOfRecentCompares_u16 { &raw const (*this).i16_cmp_table }

    #[inline]
    pub unsafe fn Get_4(this: *const Self) -> *const TableOfRecentCompares_u32 { &raw const (*this).i32_cmp_table }

    #[inline]
    pub unsafe fn Get_8(this: *const Self) -> *const TableOfRecentCompares_usize { &raw const (*this).i64_cmp_table }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntegerDictionary_i8 {
    pub dictionary_: vector_i8,
}

impl IntegerDictionary_i8 {
    #[inline]
    pub unsafe fn new() -> Self { Self { dictionary_: vector_i8::new() } }

    #[inline]
    pub unsafe fn new_IntegerDictionary_i8_ref(p1: *mut Self) -> Self {
        Self { dictionary_: vector_i8::new_vector_i8_ref(&raw mut (*p1).dictionary_) }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        vector_i8::ctor_vector_i8_ref(&raw mut (*this).dictionary_, &raw const (*p1).dictionary_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_i8::dtor(&raw mut (*this).dictionary_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntegerDictionary_i32 {
    pub dictionary_: vector_i32,
}

impl IntegerDictionary_i32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { dictionary_: vector_i32::new() } }

    #[inline]
    pub unsafe fn new_IntegerDictionary_i32_ref(p1: *mut Self) -> Self {
        Self { dictionary_: vector_i32::new_vector_i32_ref(&raw mut (*p1).dictionary_) }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        vector_i32::ctor_vector_i32_ref(&raw mut (*this).dictionary_, &raw const (*p1).dictionary_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_i32::dtor(&raw mut (*this).dictionary_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntegerDictionary_u8 {
    pub dictionary_: vector_u8,
}

impl IntegerDictionary_u8 {
    #[inline]
    pub unsafe fn new() -> Self { Self { dictionary_: vector_u8::new() } }

    #[inline]
    pub unsafe fn new_IntegerDictionary_u8_ref(p1: *mut Self) -> Self {
        Self { dictionary_: vector_u8::new_vector_u8_ref(&raw mut (*p1).dictionary_) }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        vector_u8::ctor_vector_u8_ref(&raw mut (*this).dictionary_, &raw const (*p1).dictionary_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_u8::dtor(&raw mut (*this).dictionary_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntegerDictionary_u32 {
    pub dictionary_: vector_u32,
}

impl IntegerDictionary_u32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { dictionary_: vector_u32::new() } }

    #[inline]
    pub unsafe fn new_IntegerDictionary_u32_ref(p1: *mut Self) -> Self {
        Self { dictionary_: vector_u32::new_vector_u32_ref(&raw mut (*p1).dictionary_) }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        vector_u32::ctor_vector_u32_ref(&raw mut (*this).dictionary_, &raw const (*p1).dictionary_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_u32::dtor(&raw mut (*this).dictionary_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntegerDictionary_u16 {
    pub dictionary_: __Cr_vector_u16_afb8d,
}

impl IntegerDictionary_u16 {
    #[inline]
    pub unsafe fn new() -> Self { Self { dictionary_: __Cr_vector_u16_afb8d::new() } }

    #[inline]
    pub unsafe fn new_IntegerDictionary_u16_ref(p1: *mut Self) -> Self {
        Self { dictionary_: __Cr_vector_u16_afb8d::new_vector_u16_ref(&raw mut (*p1).dictionary_) }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        __Cr_vector_u16_afb8d::ctor_vector_u16_ref(&raw mut (*this).dictionary_, &raw const (*p1).dictionary_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_vector_u16_afb8d::dtor(&raw mut (*this).dictionary_); }
}

impl IntegerDictionary_i8 {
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
            TableOfRecentCompares_u8::GetMatchingIntegerDictionaryEntries_i8(
                t_1.p(),
                TablesOfRecentCompares::Get_1(torc),
                val,
                min,
                max,
            );
            vector_i8::op_assign(&raw mut (*this).dictionary_, t_1.live());
        }
    }
}

impl IntegerDictionary_i32 {
    #[inline]
    pub unsafe fn MatchEntriesFromTableOfRecentCompares(
        this: *mut Self,
        val: i32,
        torc: *const TablesOfRecentCompares,
        min: i32,
        max: i32,
    ) {
        {
            rt::temp!(t_1, vector_i32);
            TableOfRecentCompares_u32::GetMatchingIntegerDictionaryEntries_i32(
                t_1.p(),
                TablesOfRecentCompares::Get_4(torc),
                val,
                min,
                max,
            );
            vector_i32::__Cr_op_assign_vector_i32_ref_ff64a(&raw mut (*this).dictionary_, t_1.live());
        }
    }
}

impl IntegerDictionary_u8 {
    #[inline]
    pub unsafe fn MatchEntriesFromTableOfRecentCompares(
        this: *mut Self,
        val: u8,
        torc: *const TablesOfRecentCompares,
        min: u8,
        max: u8,
    ) {
        {
            rt::temp!(t_1, vector_u8);
            TableOfRecentCompares_u8::GetMatchingIntegerDictionaryEntries_u8(
                t_1.p(),
                TablesOfRecentCompares::Get_1(torc),
                val,
                min,
                max,
            );
            vector_u8::__Cr_op_assign_vector_u8_ref_1d503(&raw mut (*this).dictionary_, t_1.live());
        }
    }
}

impl IntegerDictionary_u32 {
    #[inline]
    pub unsafe fn MatchEntriesFromTableOfRecentCompares(
        this: *mut Self,
        val: u32,
        torc: *const TablesOfRecentCompares,
        min: u32,
        max: u32,
    ) {
        {
            rt::temp!(t_1, vector_u32);
            TableOfRecentCompares_u32::GetMatchingIntegerDictionaryEntries_u32(
                t_1.p(),
                TablesOfRecentCompares::Get_4(torc),
                val,
                min,
                max,
            );
            vector_u32::__Cr_op_assign_vector_u32_ref_1d971(&raw mut (*this).dictionary_, t_1.live());
        }
    }
}

impl IntegerDictionary_u16 {
    #[inline]
    pub unsafe fn MatchEntriesFromTableOfRecentCompares(
        this: *mut Self,
        val: u16,
        torc: *const TablesOfRecentCompares,
        min: u16,
        max: u16,
    ) {
        {
            rt::temp!(t_1, __Cr_vector_u16_afb8d);
            TableOfRecentCompares_u16::GetMatchingIntegerDictionaryEntries_u16(
                t_1.p(),
                TablesOfRecentCompares::Get_2(torc),
                val,
                min,
                max,
            );
            __Cr_vector_u16_afb8d::__Cr_op_assign_vector_u16_ref_f2823(&raw mut (*this).dictionary_, t_1.live());
        }
    }
}

impl IntegerDictionary_i8 {
    #[inline]
    pub unsafe fn AddEntry(this: *mut Self, val: i8) {
        vector_i8::__Cr_push_back_i8_ref_a5027(&raw mut (*this).dictionary_, &raw const val);
    }
}

impl IntegerDictionary_i32 {
    #[inline]
    pub unsafe fn AddEntry(this: *mut Self, val: i32) {
        vector_i32::__Cr_push_back_i32_ref_d2721(&raw mut (*this).dictionary_, &raw const val);
    }
}

impl IntegerDictionary_u8 {
    #[inline]
    pub unsafe fn AddEntry(this: *mut Self, val: u8) {
        vector_u8::__Cr_push_back_u8_ref_b487e(&raw mut (*this).dictionary_, &raw const val);
    }
}

impl IntegerDictionary_u32 {
    #[inline]
    pub unsafe fn AddEntry(this: *mut Self, val: u32) {
        vector_u32::__Cr_push_back_u32_ref_333f9(&raw mut (*this).dictionary_, &raw const val);
    }
}

impl IntegerDictionary_u16 {
    #[inline]
    pub unsafe fn AddEntry(this: *mut Self, val: u16) {
        __Cr_vector_u16_afb8d::__Cr_push_back_u16_ref_701cc(&raw mut (*this).dictionary_, &raw const val);
    }
}

impl IntegerDictionary_i8 {
    #[inline]
    pub unsafe fn IsEmpty(this: *const Self) -> bool { vector_i8::empty(&raw const (*this).dictionary_) }
}

impl IntegerDictionary_i32 {
    #[inline]
    pub unsafe fn IsEmpty(this: *const Self) -> bool { vector_i32::empty(&raw const (*this).dictionary_) }
}

impl IntegerDictionary_u8 {
    #[inline]
    pub unsafe fn IsEmpty(this: *const Self) -> bool { vector_u8::empty(&raw const (*this).dictionary_) }
}

impl IntegerDictionary_u32 {
    #[inline]
    pub unsafe fn IsEmpty(this: *const Self) -> bool { vector_u32::empty(&raw const (*this).dictionary_) }
}

impl IntegerDictionary_u16 {
    #[inline]
    pub unsafe fn IsEmpty(this: *const Self) -> bool { __Cr_vector_u16_afb8d::empty(&raw const (*this).dictionary_) }
}

impl IntegerDictionary_i8 {
    #[inline]
    pub unsafe fn GetRandomSavedEntry(this: *const Self, prng: BitGenRef) -> i8 {
        *vector_i8::op_index_const(
            &raw const (*this).dictionary_,
            ChooseOffset(vector_i8::size(&raw const (*this).dictionary_), prng),
        )
    }
}

impl IntegerDictionary_i32 {
    #[inline]
    pub unsafe fn GetRandomSavedEntry(this: *const Self, prng: BitGenRef) -> i32 {
        *vector_i32::op_index_const(
            &raw const (*this).dictionary_,
            ChooseOffset(vector_i32::size(&raw const (*this).dictionary_), prng),
        )
    }
}

impl IntegerDictionary_u8 {
    #[inline]
    pub unsafe fn GetRandomSavedEntry(this: *const Self, prng: BitGenRef) -> u8 {
        *vector_u8::op_index_const(
            &raw const (*this).dictionary_,
            ChooseOffset(vector_u8::size(&raw const (*this).dictionary_), prng),
        )
    }
}

impl IntegerDictionary_u32 {
    #[inline]
    pub unsafe fn GetRandomSavedEntry(this: *const Self, prng: BitGenRef) -> u32 {
        *vector_u32::op_index_const(
            &raw const (*this).dictionary_,
            ChooseOffset(vector_u32::size(&raw const (*this).dictionary_), prng),
        )
    }
}

impl IntegerDictionary_u16 {
    #[inline]
    pub unsafe fn GetRandomSavedEntry(this: *const Self, prng: BitGenRef) -> u16 {
        *__Cr_vector_u16_afb8d::op_index_const(
            &raw const (*this).dictionary_,
            ChooseOffset(__Cr_vector_u16_afb8d::size(&raw const (*this).dictionary_), prng),
        )
    }
}

impl IntegerDictionary_i8 {
    #[inline]
    pub unsafe fn GetRandomTORCEntry(
        val: i8,
        prng: BitGenRef,
        torc: *const TablesOfRecentCompares,
        min: i8,
        max: i8,
    ) -> optional_i8 {
        let table: *const TableOfRecentCompares_u8 = TablesOfRecentCompares::Get_1(torc);
        let random_offset = TableOfRecentCompares_u8::GetRandomOffset(table, prng);
        let mut result =
            TableOfRecentCompares_u8::GetMatchingIntegerDictionaryEntry_i8_i8(table, val, random_offset, min, max);
        if !result.base.base.base.base.base.has_value() {
            result = TableOfRecentCompares_u8::GetRandomSide_i8(table, prng, random_offset, min, max);
        }
        result
    }
}

impl IntegerDictionary_i32 {
    #[inline]
    pub unsafe fn GetRandomTORCEntry(
        val: i32,
        prng: BitGenRef,
        torc: *const TablesOfRecentCompares,
        min: i32,
        max: i32,
    ) -> optional_i32 {
        let table: *const TableOfRecentCompares_u32 = TablesOfRecentCompares::Get_4(torc);
        let random_offset = TableOfRecentCompares_u32::GetRandomOffset(table, prng);
        let mut result =
            TableOfRecentCompares_u32::GetMatchingIntegerDictionaryEntry_i32_i32(table, val, random_offset, min, max);
        if !result.base.base.base.base.base.__Cr_has_value_const_aec2f() {
            result = TableOfRecentCompares_u32::GetRandomSide_i32(table, prng, random_offset, min, max);
        }
        result
    }
}

impl IntegerDictionary_u8 {
    #[inline]
    pub unsafe fn GetRandomTORCEntry(
        val: u8,
        prng: BitGenRef,
        torc: *const TablesOfRecentCompares,
        min: u8,
        max: u8,
    ) -> optional_u8 {
        let table: *const TableOfRecentCompares_u8 = TablesOfRecentCompares::Get_1(torc);
        let random_offset = TableOfRecentCompares_u8::GetRandomOffset(table, prng);
        let mut result =
            TableOfRecentCompares_u8::GetMatchingIntegerDictionaryEntry_u8_u8(table, val, random_offset, min, max);
        if !result.base.base.base.base.base.has_value() {
            result = TableOfRecentCompares_u8::GetRandomSide_u8(table, prng, random_offset, min, max);
        }
        result
    }
}

impl IntegerDictionary_u32 {
    #[inline]
    pub unsafe fn GetRandomTORCEntry(
        val: u32,
        prng: BitGenRef,
        torc: *const TablesOfRecentCompares,
        min: u32,
        max: u32,
    ) -> optional_u32 {
        let table: *const TableOfRecentCompares_u32 = TablesOfRecentCompares::Get_4(torc);
        let random_offset = TableOfRecentCompares_u32::GetRandomOffset(table, prng);
        let mut result =
            TableOfRecentCompares_u32::GetMatchingIntegerDictionaryEntry_u32_u32(table, val, random_offset, min, max);
        if !result.base.base.base.base.base.has_value() {
            result = TableOfRecentCompares_u32::GetRandomSide_u32(table, prng, random_offset, min, max);
        }
        result
    }
}

impl IntegerDictionary_u16 {
    #[inline]
    pub unsafe fn GetRandomTORCEntry(
        val: u16,
        prng: BitGenRef,
        torc: *const TablesOfRecentCompares,
        min: u16,
        max: u16,
    ) -> optional_u16 {
        let table: *const TableOfRecentCompares_u16 = TablesOfRecentCompares::Get_2(torc);
        let random_offset = TableOfRecentCompares_u16::GetRandomOffset(table, prng);
        let mut result =
            TableOfRecentCompares_u16::GetMatchingIntegerDictionaryEntry_u16_u16(table, val, random_offset, min, max);
        if !result.base.base.base.base.base.has_value() {
            result = TableOfRecentCompares_u16::GetRandomSide_u16(table, prng, random_offset, min, max);
        }
        result
    }
}

impl IntegerDictionary_i8 {
    #[inline]
    pub unsafe fn Size(this: *const Self) -> usize { vector_i8::size(&raw const (*this).dictionary_) }
}

impl IntegerDictionary_i32 {
    #[inline]
    pub unsafe fn Size(this: *const Self) -> usize { vector_i32::size(&raw const (*this).dictionary_) }
}

impl IntegerDictionary_u8 {
    #[inline]
    pub unsafe fn Size(this: *const Self) -> usize { vector_u8::size(&raw const (*this).dictionary_) }
}

impl IntegerDictionary_u32 {
    #[inline]
    pub unsafe fn Size(this: *const Self) -> usize { vector_u32::size(&raw const (*this).dictionary_) }
}

impl IntegerDictionary_u16 {
    #[inline]
    pub unsafe fn Size(this: *const Self) -> usize { __Cr_vector_u16_afb8d::size(&raw const (*this).dictionary_) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainerDictionary_string {
    pub dictionary_: vector_DictionaryEntry_string,
}

impl ContainerDictionary_string {
    #[inline]
    pub unsafe fn new() -> Self { Self { dictionary_: vector_DictionaryEntry_string::new() } }

    #[inline]
    pub unsafe fn new_ContainerDictionary_string_ref(p1: *mut Self) -> Self {
        Self {
            dictionary_: vector_DictionaryEntry_string::new_vector_DictionaryEntry_string_ref(
                &raw mut (*p1).dictionary_,
            ),
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        vector_DictionaryEntry_string::ctor(&raw mut (*this).dictionary_, &raw const (*p1).dictionary_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_DictionaryEntry_string::dtor(&raw mut (*this).dictionary_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainerDictionary_vector_i32 {
    pub dictionary_: vector_DictionaryEntry_vector_i32,
}

impl ContainerDictionary_vector_i32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { dictionary_: vector_DictionaryEntry_vector_i32::new() } }

    #[inline]
    pub unsafe fn new_ContainerDictionary_vector_i32_ref(p1: *mut Self) -> Self {
        Self {
            dictionary_: vector_DictionaryEntry_vector_i32::new_vector_DictionaryEntry_vector_i32_ref(
                &raw mut (*p1).dictionary_,
            ),
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        vector_DictionaryEntry_vector_i32::ctor(&raw mut (*this).dictionary_, &raw const (*p1).dictionary_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_DictionaryEntry_vector_i32::dtor(&raw mut (*this).dictionary_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainerDictionary_vector_u8 {
    pub dictionary_: vector_DictionaryEntry_vector_u8,
}

impl ContainerDictionary_vector_u8 {
    #[inline]
    pub unsafe fn new() -> Self { Self { dictionary_: vector_DictionaryEntry_vector_u8::new() } }

    #[inline]
    pub unsafe fn new_ContainerDictionary_vector_u8_ref(p1: *mut Self) -> Self {
        Self {
            dictionary_: vector_DictionaryEntry_vector_u8::new_vector_DictionaryEntry_vector_u8_ref(
                &raw mut (*p1).dictionary_,
            ),
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        vector_DictionaryEntry_vector_u8::ctor(&raw mut (*this).dictionary_, &raw const (*p1).dictionary_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_DictionaryEntry_vector_u8::dtor(&raw mut (*this).dictionary_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainerDictionary_vector_u16 {
    pub dictionary_: vector_DictionaryEntry_vector_u16,
}

impl ContainerDictionary_vector_u16 {
    #[inline]
    pub unsafe fn new() -> Self { Self { dictionary_: vector_DictionaryEntry_vector_u16::new() } }

    #[inline]
    pub unsafe fn new_ContainerDictionary_vector_u16_ref(p1: *mut Self) -> Self {
        Self {
            dictionary_: vector_DictionaryEntry_vector_u16::new_vector_DictionaryEntry_vector_u16_ref(
                &raw mut (*p1).dictionary_,
            ),
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        vector_DictionaryEntry_vector_u16::ctor(&raw mut (*this).dictionary_, &raw const (*p1).dictionary_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_DictionaryEntry_vector_u16::dtor(&raw mut (*this).dictionary_); }
}

impl ContainerDictionary_string {
    #[inline]
    pub unsafe fn MatchEntriesFromTableOfRecentCompares(
        this: *mut Self,
        val: *const string,
        torc: *const TablesOfRecentCompares,
    ) {
        {
            rt::temp!(t_1, vector_DictionaryEntry_string);
            TableOfRecentlyComparedBuffers::GetMatchingContainerDictionaryEntries_string(
                t_1.p(),
                TablesOfRecentCompares::Get_0(torc),
                val,
            );
            vector_DictionaryEntry_string::op_assign(&raw mut (*this).dictionary_, t_1.live());
        }
        // we also try to find entries from TableOfRecentCompares.i32/i64.
        Self::AddMatchingIntegerDictionaryEntriesFromTORC(this, val, torc);
    }
}

impl ContainerDictionary_vector_i32 {
    #[inline]
    pub unsafe fn MatchEntriesFromTableOfRecentCompares(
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
            vector_DictionaryEntry_vector_i32::op_assign(&raw mut (*this).dictionary_, t_1.live());
        }
        // we also try to find entries from TableOfRecentCompares.i32/i64.
        Self::AddMatchingIntegerDictionaryEntriesFromTORC(this, val, torc);
    }
}

impl ContainerDictionary_vector_u8 {
    #[inline]
    pub unsafe fn MatchEntriesFromTableOfRecentCompares(
        this: *mut Self,
        val: *const vector_u8,
        torc: *const TablesOfRecentCompares,
    ) {
        {
            rt::temp!(t_1, vector_DictionaryEntry_vector_u8);
            TableOfRecentlyComparedBuffers::GetMatchingContainerDictionaryEntries_vector_u8(
                t_1.p(),
                TablesOfRecentCompares::Get_0(torc),
                val,
            );
            vector_DictionaryEntry_vector_u8::op_assign(&raw mut (*this).dictionary_, t_1.live());
        }
        // we also try to find entries from TableOfRecentCompares.i32/i64.
        Self::AddMatchingIntegerDictionaryEntriesFromTORC(this, val, torc);
    }
}

impl ContainerDictionary_vector_u16 {
    #[inline]
    pub unsafe fn MatchEntriesFromTableOfRecentCompares(
        this: *mut Self,
        val: *const __Cr_vector_u16_afb8d,
        torc: *const TablesOfRecentCompares,
    ) {
        {
            rt::temp!(t_1, vector_DictionaryEntry_vector_u16);
            TableOfRecentlyComparedBuffers::GetMatchingContainerDictionaryEntries_vector_u16(
                t_1.p(),
                TablesOfRecentCompares::Get_0(torc),
                val,
            );
            vector_DictionaryEntry_vector_u16::op_assign(&raw mut (*this).dictionary_, t_1.live());
        }
        // we also try to find entries from TableOfRecentCompares.i32/i64.
        Self::AddMatchingIntegerDictionaryEntriesFromTORC(this, val, torc);
    }
}

impl ContainerDictionary_string {
    #[inline]
    pub unsafe fn IsEmpty(this: *const Self) -> bool {
        vector_DictionaryEntry_string::empty(&raw const (*this).dictionary_)
    }
}

impl ContainerDictionary_vector_i32 {
    #[inline]
    pub unsafe fn IsEmpty(this: *const Self) -> bool {
        vector_DictionaryEntry_vector_i32::empty(&raw const (*this).dictionary_)
    }
}

impl ContainerDictionary_vector_u8 {
    #[inline]
    pub unsafe fn IsEmpty(this: *const Self) -> bool {
        vector_DictionaryEntry_vector_u8::empty(&raw const (*this).dictionary_)
    }
}

impl ContainerDictionary_vector_u16 {
    #[inline]
    pub unsafe fn IsEmpty(this: *const Self) -> bool {
        vector_DictionaryEntry_vector_u16::empty(&raw const (*this).dictionary_)
    }
}

impl ContainerDictionary_string {
    #[inline]
    pub unsafe fn AddEntry(this: *mut Self, val: *mut DictionaryEntry_string) {
        vector_DictionaryEntry_string::push_back(&raw mut (*this).dictionary_, val);
    }
}

impl ContainerDictionary_vector_i32 {
    #[inline]
    pub unsafe fn AddEntry(this: *mut Self, val: *mut DictionaryEntry_vector_i32) {
        vector_DictionaryEntry_vector_i32::push_back(&raw mut (*this).dictionary_, val);
    }
}

impl ContainerDictionary_vector_u8 {
    #[inline]
    pub unsafe fn AddEntry(this: *mut Self, val: *mut DictionaryEntry_vector_u8) {
        vector_DictionaryEntry_vector_u8::push_back(&raw mut (*this).dictionary_, val);
    }
}

impl ContainerDictionary_vector_u16 {
    #[inline]
    pub unsafe fn AddEntry(this: *mut Self, val: *mut DictionaryEntry_vector_u16) {
        vector_DictionaryEntry_vector_u16::push_back(&raw mut (*this).dictionary_, val);
    }
}

impl ContainerDictionary_string {
    #[inline]
    pub unsafe fn GetRandomSavedEntry(this: *const Self, prng: BitGenRef) -> *const DictionaryEntry_string {
        vector_DictionaryEntry_string::op_index(
            &raw const (*this).dictionary_,
            ChooseOffset(vector_DictionaryEntry_string::size(&raw const (*this).dictionary_), prng),
        )
    }
}

impl ContainerDictionary_vector_i32 {
    #[inline]
    pub unsafe fn GetRandomSavedEntry(this: *const Self, prng: BitGenRef) -> *const DictionaryEntry_vector_i32 {
        vector_DictionaryEntry_vector_i32::op_index(
            &raw const (*this).dictionary_,
            ChooseOffset(vector_DictionaryEntry_vector_i32::size(&raw const (*this).dictionary_), prng),
        )
    }
}

impl ContainerDictionary_vector_u8 {
    #[inline]
    pub unsafe fn GetRandomSavedEntry(this: *const Self, prng: BitGenRef) -> *const DictionaryEntry_vector_u8 {
        vector_DictionaryEntry_vector_u8::op_index(
            &raw const (*this).dictionary_,
            ChooseOffset(vector_DictionaryEntry_vector_u8::size(&raw const (*this).dictionary_), prng),
        )
    }
}

impl ContainerDictionary_vector_u16 {
    #[inline]
    pub unsafe fn GetRandomSavedEntry(this: *const Self, prng: BitGenRef) -> *const DictionaryEntry_vector_u16 {
        vector_DictionaryEntry_vector_u16::op_index(
            &raw const (*this).dictionary_,
            ChooseOffset(vector_DictionaryEntry_vector_u16::size(&raw const (*this).dictionary_), prng),
        )
    }
}

impl ContainerDictionary_string {
    #[inline]
    pub unsafe fn GetRandomTORCEntry(
        ret: *mut optional_DictionaryEntry_string,
        val: *const string,
        mut prng: BitGenRef,
        torc: *const TablesOfRecentCompares,
    ) {
        *ret = optional_DictionaryEntry_string::new(nullopt);
        let _result = rt::guard(ret);
        // Get from mem_cmp_table or i*_cmp_table with 50/50 probability.
        if RandomBool(prng) {
            let memcmp_entry: *const TableOfRecentlyComparedBuffers_ComparedBufferEntry =
                TableOfRecentlyComparedBuffers::GetRandomEntry(TablesOfRecentCompares::Get_0(torc), prng);
            let mut matches = rt::room!(vector_DictionaryEntry_string);
            TableOfRecentlyComparedBuffers::GetMatchingContainerDictionaryEntries_string_u8_ptr(
                &raw mut matches,
                val,
                array_u8_128::data(&raw const (*memcmp_entry).buf1),
                array_u8_128::data(&raw const (*memcmp_entry).buf2),
                (*memcmp_entry).buf_size,
            );
            let _matches = rt::guard(&raw mut matches);
            if !vector_DictionaryEntry_string::empty(&raw const matches) {
                optional_DictionaryEntry_string::op_assign_DictionaryEntry_string_ref_0(
                    ret,
                    vector_DictionaryEntry_string::op_index(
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
                        array_u8_128::data(&raw const (*memcmp_entry).buf1),
                        array_u8_128::data(&raw const (*memcmp_entry).buf2),
                        (*memcmp_entry).buf_size,
                    );
                    optional_DictionaryEntry_string::op_assign_optional_DictionaryEntry_string_ref(ret, t_1.live());
                }
            }
        } else {
            let swap_byte_order = RandomBool(prng);
            match Uniform_i32_BitGenRef_ref(&raw mut prng, 0, 3) {
                0 => {
                    let i32_entry =
                        TableOfRecentCompares_u32::GetRandomEntry(TablesOfRecentCompares::Get_4(torc), prng);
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
                            vector_DictionaryEntry_string::op_index(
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
                    let i64_entry =
                        TableOfRecentCompares_usize::GetRandomEntry(TablesOfRecentCompares::Get_8(torc), prng);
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
                            vector_DictionaryEntry_string::op_index(
                                &raw const matches,
                                ChooseOffset(vector_DictionaryEntry_string::size(&raw const matches), prng),
                            ),
                        );
                    }
                }
                2 => {
                    let i64_entry =
                        TableOfRecentCompares_usize::GetRandomEntry(TablesOfRecentCompares::Get_8(torc), prng);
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
                            vector_DictionaryEntry_string::op_index(
                                &raw const matches,
                                ChooseOffset(vector_DictionaryEntry_string::size(&raw const matches), prng),
                            ),
                        );
                    }
                }
                _ => {}
            }
        }
        _result.forget();
    }
}

impl ContainerDictionary_vector_i32 {
    #[inline]
    pub unsafe fn GetRandomTORCEntry(
        ret: *mut optional_DictionaryEntry_vector_i32,
        val: *const vector_i32,
        mut prng: BitGenRef,
        torc: *const TablesOfRecentCompares,
    ) {
        *ret = optional_DictionaryEntry_vector_i32::new(nullopt);
        let _result = rt::guard(ret);
        // Get from mem_cmp_table or i*_cmp_table with 50/50 probability.
        if RandomBool(prng) {
            let memcmp_entry: *const TableOfRecentlyComparedBuffers_ComparedBufferEntry =
                TableOfRecentlyComparedBuffers::GetRandomEntry(TablesOfRecentCompares::Get_0(torc), prng);
            let mut matches = rt::room!(vector_DictionaryEntry_vector_i32);
            TableOfRecentlyComparedBuffers::GetMatchingContainerDictionaryEntries_vector_i32_u8_ptr(
                &raw mut matches,
                val,
                array_u8_128::data(&raw const (*memcmp_entry).buf1),
                array_u8_128::data(&raw const (*memcmp_entry).buf2),
                (*memcmp_entry).buf_size,
            );
            let _matches = rt::guard(&raw mut matches);
            if !vector_DictionaryEntry_vector_i32::empty(&raw const matches) {
                optional_DictionaryEntry_vector_i32::op_assign_DictionaryEntry_vector_i32_ref_0(
                    ret,
                    vector_DictionaryEntry_vector_i32::op_index(
                        &raw const matches,
                        ChooseOffset(vector_DictionaryEntry_vector_i32::size(&raw const matches), prng),
                    ),
                );
            } else {
                {
                    rt::temp!(t_1, optional_DictionaryEntry_vector_i32);
                    TableOfRecentlyComparedBuffers::GetRandomSide_vector_i32(
                        t_1.p(),
                        prng,
                        array_u8_128::data(&raw const (*memcmp_entry).buf1),
                        array_u8_128::data(&raw const (*memcmp_entry).buf2),
                        (*memcmp_entry).buf_size,
                    );
                    optional_DictionaryEntry_vector_i32::op_assign_optional_DictionaryEntry_vector_i32_ref(
                        ret,
                        t_1.live(),
                    );
                }
            }
        } else {
            let swap_byte_order = RandomBool(prng);
            match Uniform_i32_BitGenRef_ref(&raw mut prng, 0, 3) {
                0 => {
                    let i32_entry =
                        TableOfRecentCompares_u32::GetRandomEntry(TablesOfRecentCompares::Get_4(torc), prng);
                    let mut matches = rt::room!(vector_DictionaryEntry_vector_i32);
                    Self::GetMatchingContainerDictionaryEntriesFromInteger_u32(
                        &raw mut matches,
                        val,
                        i32_entry.lhs,
                        i32_entry.rhs,
                        swap_byte_order,
                    );
                    let _matches_2 = rt::guard(&raw mut matches);
                    if !vector_DictionaryEntry_vector_i32::empty(&raw const matches) {
                        optional_DictionaryEntry_vector_i32::op_assign_DictionaryEntry_vector_i32_ref_0(
                            ret,
                            vector_DictionaryEntry_vector_i32::op_index(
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
                    let i64_entry =
                        TableOfRecentCompares_usize::GetRandomEntry(TablesOfRecentCompares::Get_8(torc), prng);
                    let mut matches = rt::room!(vector_DictionaryEntry_vector_i32);
                    Self::GetMatchingContainerDictionaryEntriesFromIntegerWithCastTo_u32_usize(
                        &raw mut matches,
                        val,
                        i64_entry.lhs,
                        i64_entry.rhs,
                        swap_byte_order,
                    );
                    let _matches_3 = rt::guard(&raw mut matches);
                    if !vector_DictionaryEntry_vector_i32::empty(&raw const matches) {
                        optional_DictionaryEntry_vector_i32::op_assign_DictionaryEntry_vector_i32_ref_0(
                            ret,
                            vector_DictionaryEntry_vector_i32::op_index(
                                &raw const matches,
                                ChooseOffset(vector_DictionaryEntry_vector_i32::size(&raw const matches), prng),
                            ),
                        );
                    }
                }
                2 => {
                    let i64_entry =
                        TableOfRecentCompares_usize::GetRandomEntry(TablesOfRecentCompares::Get_8(torc), prng);
                    let mut matches = rt::room!(vector_DictionaryEntry_vector_i32);
                    Self::GetMatchingContainerDictionaryEntriesFromInteger_usize(
                        &raw mut matches,
                        val,
                        i64_entry.lhs,
                        i64_entry.rhs,
                        swap_byte_order,
                    );
                    let _matches_4 = rt::guard(&raw mut matches);
                    if !vector_DictionaryEntry_vector_i32::empty(&raw const matches) {
                        optional_DictionaryEntry_vector_i32::op_assign_DictionaryEntry_vector_i32_ref_0(
                            ret,
                            vector_DictionaryEntry_vector_i32::op_index(
                                &raw const matches,
                                ChooseOffset(vector_DictionaryEntry_vector_i32::size(&raw const matches), prng),
                            ),
                        );
                    }
                }
                _ => {}
            }
        }
        _result.forget();
    }
}

impl ContainerDictionary_vector_u8 {
    #[inline]
    pub unsafe fn GetRandomTORCEntry(
        ret: *mut optional_DictionaryEntry_vector_u8,
        val: *const vector_u8,
        mut prng: BitGenRef,
        torc: *const TablesOfRecentCompares,
    ) {
        *ret = optional_DictionaryEntry_vector_u8::new(nullopt);
        let _result = rt::guard(ret);
        // Get from mem_cmp_table or i*_cmp_table with 50/50 probability.
        if RandomBool(prng) {
            let memcmp_entry: *const TableOfRecentlyComparedBuffers_ComparedBufferEntry =
                TableOfRecentlyComparedBuffers::GetRandomEntry(TablesOfRecentCompares::Get_0(torc), prng);
            let mut matches = rt::room!(vector_DictionaryEntry_vector_u8);
            TableOfRecentlyComparedBuffers::GetMatchingContainerDictionaryEntries_vector_u8_u8_ptr(
                &raw mut matches,
                val,
                array_u8_128::data(&raw const (*memcmp_entry).buf1),
                array_u8_128::data(&raw const (*memcmp_entry).buf2),
                (*memcmp_entry).buf_size,
            );
            let _matches = rt::guard(&raw mut matches);
            if !vector_DictionaryEntry_vector_u8::empty(&raw const matches) {
                optional_DictionaryEntry_vector_u8::op_assign_DictionaryEntry_vector_u8_ref_0(
                    ret,
                    vector_DictionaryEntry_vector_u8::op_index(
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
                        array_u8_128::data(&raw const (*memcmp_entry).buf1),
                        array_u8_128::data(&raw const (*memcmp_entry).buf2),
                        (*memcmp_entry).buf_size,
                    );
                    optional_DictionaryEntry_vector_u8::op_assign_optional_DictionaryEntry_vector_u8_ref(
                        ret,
                        t_1.live(),
                    );
                }
            }
        } else {
            let swap_byte_order = RandomBool(prng);
            match Uniform_i32_BitGenRef_ref(&raw mut prng, 0, 3) {
                0 => {
                    let i32_entry =
                        TableOfRecentCompares_u32::GetRandomEntry(TablesOfRecentCompares::Get_4(torc), prng);
                    let mut matches = rt::room!(vector_DictionaryEntry_vector_u8);
                    Self::GetMatchingContainerDictionaryEntriesFromInteger_u32(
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
                            vector_DictionaryEntry_vector_u8::op_index(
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
                    let i64_entry =
                        TableOfRecentCompares_usize::GetRandomEntry(TablesOfRecentCompares::Get_8(torc), prng);
                    let mut matches = rt::room!(vector_DictionaryEntry_vector_u8);
                    Self::GetMatchingContainerDictionaryEntriesFromIntegerWithCastTo_u32_usize(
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
                            vector_DictionaryEntry_vector_u8::op_index(
                                &raw const matches,
                                ChooseOffset(vector_DictionaryEntry_vector_u8::size(&raw const matches), prng),
                            ),
                        );
                    }
                }
                2 => {
                    let i64_entry =
                        TableOfRecentCompares_usize::GetRandomEntry(TablesOfRecentCompares::Get_8(torc), prng);
                    let mut matches = rt::room!(vector_DictionaryEntry_vector_u8);
                    Self::GetMatchingContainerDictionaryEntriesFromInteger_usize(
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
                            vector_DictionaryEntry_vector_u8::op_index(
                                &raw const matches,
                                ChooseOffset(vector_DictionaryEntry_vector_u8::size(&raw const matches), prng),
                            ),
                        );
                    }
                }
                _ => {}
            }
        }
        _result.forget();
    }
}

impl ContainerDictionary_vector_u16 {
    #[inline]
    pub unsafe fn GetRandomTORCEntry(
        ret: *mut optional_DictionaryEntry_vector_u16,
        val: *const __Cr_vector_u16_afb8d,
        mut prng: BitGenRef,
        torc: *const TablesOfRecentCompares,
    ) {
        *ret = optional_DictionaryEntry_vector_u16::new(nullopt);
        let _result = rt::guard(ret);
        // Get from mem_cmp_table or i*_cmp_table with 50/50 probability.
        if RandomBool(prng) {
            let memcmp_entry: *const TableOfRecentlyComparedBuffers_ComparedBufferEntry =
                TableOfRecentlyComparedBuffers::GetRandomEntry(TablesOfRecentCompares::Get_0(torc), prng);
            let mut matches = rt::room!(vector_DictionaryEntry_vector_u16);
            TableOfRecentlyComparedBuffers::GetMatchingContainerDictionaryEntries_vector_u16_u8_ptr(
                &raw mut matches,
                val,
                array_u8_128::data(&raw const (*memcmp_entry).buf1),
                array_u8_128::data(&raw const (*memcmp_entry).buf2),
                (*memcmp_entry).buf_size,
            );
            let _matches = rt::guard(&raw mut matches);
            if !vector_DictionaryEntry_vector_u16::empty(&raw const matches) {
                optional_DictionaryEntry_vector_u16::op_assign_DictionaryEntry_vector_u16_ref_0(
                    ret,
                    vector_DictionaryEntry_vector_u16::op_index(
                        &raw const matches,
                        ChooseOffset(vector_DictionaryEntry_vector_u16::size(&raw const matches), prng),
                    ),
                );
            } else {
                {
                    rt::temp!(t_1, optional_DictionaryEntry_vector_u16);
                    TableOfRecentlyComparedBuffers::GetRandomSide_vector_u16(
                        t_1.p(),
                        prng,
                        array_u8_128::data(&raw const (*memcmp_entry).buf1),
                        array_u8_128::data(&raw const (*memcmp_entry).buf2),
                        (*memcmp_entry).buf_size,
                    );
                    optional_DictionaryEntry_vector_u16::op_assign_optional_DictionaryEntry_vector_u16_ref(
                        ret,
                        t_1.live(),
                    );
                }
            }
        } else {
            let swap_byte_order = RandomBool(prng);
            match Uniform_i32_BitGenRef_ref(&raw mut prng, 0, 3) {
                0 => {
                    let i32_entry =
                        TableOfRecentCompares_u32::GetRandomEntry(TablesOfRecentCompares::Get_4(torc), prng);
                    let mut matches = rt::room!(vector_DictionaryEntry_vector_u16);
                    Self::GetMatchingContainerDictionaryEntriesFromInteger_u32(
                        &raw mut matches,
                        val,
                        i32_entry.lhs,
                        i32_entry.rhs,
                        swap_byte_order,
                    );
                    let _matches_2 = rt::guard(&raw mut matches);
                    if !vector_DictionaryEntry_vector_u16::empty(&raw const matches) {
                        optional_DictionaryEntry_vector_u16::op_assign_DictionaryEntry_vector_u16_ref_0(
                            ret,
                            vector_DictionaryEntry_vector_u16::op_index(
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
                    let i64_entry =
                        TableOfRecentCompares_usize::GetRandomEntry(TablesOfRecentCompares::Get_8(torc), prng);
                    let mut matches = rt::room!(vector_DictionaryEntry_vector_u16);
                    Self::GetMatchingContainerDictionaryEntriesFromIntegerWithCastTo_u32_usize(
                        &raw mut matches,
                        val,
                        i64_entry.lhs,
                        i64_entry.rhs,
                        swap_byte_order,
                    );
                    let _matches_3 = rt::guard(&raw mut matches);
                    if !vector_DictionaryEntry_vector_u16::empty(&raw const matches) {
                        optional_DictionaryEntry_vector_u16::op_assign_DictionaryEntry_vector_u16_ref_0(
                            ret,
                            vector_DictionaryEntry_vector_u16::op_index(
                                &raw const matches,
                                ChooseOffset(vector_DictionaryEntry_vector_u16::size(&raw const matches), prng),
                            ),
                        );
                    }
                }
                2 => {
                    let i64_entry =
                        TableOfRecentCompares_usize::GetRandomEntry(TablesOfRecentCompares::Get_8(torc), prng);
                    let mut matches = rt::room!(vector_DictionaryEntry_vector_u16);
                    Self::GetMatchingContainerDictionaryEntriesFromInteger_usize(
                        &raw mut matches,
                        val,
                        i64_entry.lhs,
                        i64_entry.rhs,
                        swap_byte_order,
                    );
                    let _matches_4 = rt::guard(&raw mut matches);
                    if !vector_DictionaryEntry_vector_u16::empty(&raw const matches) {
                        optional_DictionaryEntry_vector_u16::op_assign_DictionaryEntry_vector_u16_ref_0(
                            ret,
                            vector_DictionaryEntry_vector_u16::op_index(
                                &raw const matches,
                                ChooseOffset(vector_DictionaryEntry_vector_u16::size(&raw const matches), prng),
                            ),
                        );
                    }
                }
                _ => {}
            }
        }
        _result.forget();
    }
}

impl ContainerDictionary_string {
    #[inline]
    pub unsafe fn Size(this: *const Self) -> usize {
        vector_DictionaryEntry_string::size(&raw const (*this).dictionary_)
    }
}

impl ContainerDictionary_vector_i32 {
    #[inline]
    pub unsafe fn Size(this: *const Self) -> usize {
        vector_DictionaryEntry_vector_i32::size(&raw const (*this).dictionary_)
    }
}

impl ContainerDictionary_vector_u8 {
    #[inline]
    pub unsafe fn Size(this: *const Self) -> usize {
        vector_DictionaryEntry_vector_u8::size(&raw const (*this).dictionary_)
    }
}

impl ContainerDictionary_vector_u16 {
    #[inline]
    pub unsafe fn Size(this: *const Self) -> usize {
        vector_DictionaryEntry_vector_u16::size(&raw const (*this).dictionary_)
    }
}

impl ContainerDictionary_string {
    // Assuming the format and the system running this fuzzer has the
    // same endian.
    #[inline]
    pub unsafe fn GetMatchingContainerDictionaryEntriesFromInteger_u32(
        ret: *mut vector_DictionaryEntry_string,
        val: *const string,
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
        val: *const string,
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
}

impl ContainerDictionary_vector_i32 {
    #[inline]
    pub unsafe fn GetMatchingContainerDictionaryEntriesFromInteger_u32(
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
    pub unsafe fn GetMatchingContainerDictionaryEntriesFromInteger_usize(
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
}

impl ContainerDictionary_vector_u8 {
    #[inline]
    pub unsafe fn GetMatchingContainerDictionaryEntriesFromInteger_u32(
        ret: *mut vector_DictionaryEntry_vector_u8,
        val: *const vector_u8,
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
    pub unsafe fn GetMatchingContainerDictionaryEntriesFromInteger_usize(
        ret: *mut vector_DictionaryEntry_vector_u8,
        val: *const vector_u8,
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
}

impl ContainerDictionary_vector_u16 {
    #[inline]
    pub unsafe fn GetMatchingContainerDictionaryEntriesFromInteger_u32(
        ret: *mut vector_DictionaryEntry_vector_u16,
        val: *const __Cr_vector_u16_afb8d,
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
    pub unsafe fn GetMatchingContainerDictionaryEntriesFromInteger_usize(
        ret: *mut vector_DictionaryEntry_vector_u16,
        val: *const __Cr_vector_u16_afb8d,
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
}

impl ContainerDictionary_string {
    #[inline]
    pub unsafe fn GetMatchingContainerDictionaryEntriesFromIntegerWithCastTo_u32_usize(
        ret: *mut vector_DictionaryEntry_string,
        val: *const string,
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
}

impl ContainerDictionary_vector_i32 {
    #[inline]
    pub unsafe fn GetMatchingContainerDictionaryEntriesFromIntegerWithCastTo_u32_usize(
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
}

impl ContainerDictionary_vector_u8 {
    #[inline]
    pub unsafe fn GetMatchingContainerDictionaryEntriesFromIntegerWithCastTo_u32_usize(
        ret: *mut vector_DictionaryEntry_vector_u8,
        val: *const vector_u8,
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
}

impl ContainerDictionary_vector_u16 {
    #[inline]
    pub unsafe fn GetMatchingContainerDictionaryEntriesFromIntegerWithCastTo_u32_usize(
        ret: *mut vector_DictionaryEntry_vector_u16,
        val: *const __Cr_vector_u16_afb8d,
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
}

impl ContainerDictionary_string {
    // Cast integer types into byte arrays and use
    // `GetMatchingContainerDictionaryEntry` to find matches in `val`.
    #[inline]
    pub unsafe fn AddMatchingIntegerDictionaryEntriesFromTORC(
        this: *mut Self,
        val: *const string,
        torc: *const TablesOfRecentCompares,
    ) {
        {
            let mut t_1 = rt::room!([bool; 2]);
            *(&raw mut t_1 as *mut bool) = false;
            *(&raw mut t_1 as *mut bool).add(1) = true;
            let range_1 = initializer_list_bool { __begin_: &raw mut t_1 as *const bool, __size_: 2 };
            for swap_byte_order in rt::values(range_1.begin(), range_1.end()) {
                if string::size(val) >= 4 {
                    let range_2: *const array_CompareEntry_1024 =
                        TableOfRecentCompares_u32::GetTable(TablesOfRecentCompares::Get_4(torc));
                    for i in rt::each(
                        array_CompareEntry_1024::begin(range_2).__i_,
                        array_CompareEntry_1024::end(range_2).__i_,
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
                            __wrap_iter_const_DictionaryEntry_string_ptr::new_DictionaryEntry_string_ptr_0(
                                vector_DictionaryEntry_string::end(&raw mut (*this).dictionary_),
                            ),
                            vector_DictionaryEntry_string::begin_const(&raw const dict_entries_32),
                            vector_DictionaryEntry_string::end_const(&raw const dict_entries_32),
                        );
                    }
                    let range_3: *const array_CompareEntry_512 =
                        TableOfRecentCompares_usize::GetTable(TablesOfRecentCompares::Get_8(torc));
                    for i in
                        rt::each(array_CompareEntry_512::begin(range_3).__i_, array_CompareEntry_512::end(range_3).__i_)
                    {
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
                            __wrap_iter_const_DictionaryEntry_string_ptr::new_DictionaryEntry_string_ptr_0(
                                vector_DictionaryEntry_string::end(&raw mut (*this).dictionary_),
                            ),
                            vector_DictionaryEntry_string::begin_const(&raw const dict_entries_32),
                            vector_DictionaryEntry_string::end_const(&raw const dict_entries_32),
                        );
                    }
                }
                if string::size(val) >= 8 {
                    let range_4: *const array_CompareEntry_512 =
                        TableOfRecentCompares_usize::GetTable(TablesOfRecentCompares::Get_8(torc));
                    for i in
                        rt::each(array_CompareEntry_512::begin(range_4).__i_, array_CompareEntry_512::end(range_4).__i_)
                    {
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
                            __wrap_iter_const_DictionaryEntry_string_ptr::new_DictionaryEntry_string_ptr_0(
                                vector_DictionaryEntry_string::end(&raw mut (*this).dictionary_),
                            ),
                            vector_DictionaryEntry_string::begin_const(&raw const dict_entries_64),
                            vector_DictionaryEntry_string::end_const(&raw const dict_entries_64),
                        );
                    }
                }
            }
        }
    }
}

impl ContainerDictionary_vector_i32 {
    #[inline]
    pub unsafe fn AddMatchingIntegerDictionaryEntriesFromTORC(
        this: *mut Self,
        val: *const vector_i32,
        torc: *const TablesOfRecentCompares,
    ) {
        {
            let mut t_1 = rt::room!([bool; 2]);
            *(&raw mut t_1 as *mut bool) = false;
            *(&raw mut t_1 as *mut bool).add(1) = true;
            let range_1 = initializer_list_bool { __begin_: &raw mut t_1 as *const bool, __size_: 2 };
            for swap_byte_order in rt::values(range_1.begin(), range_1.end()) {
                if vector_i32::size(val) >= 4 {
                    let range_2: *const array_CompareEntry_1024 =
                        TableOfRecentCompares_u32::GetTable(TablesOfRecentCompares::Get_4(torc));
                    for i in rt::each(
                        array_CompareEntry_1024::begin(range_2).__i_,
                        array_CompareEntry_1024::end(range_2).__i_,
                    ) {
                        let mut dict_entries_32 = rt::room!(vector_DictionaryEntry_vector_i32);
                        Self::GetMatchingContainerDictionaryEntriesFromInteger_u32(
                            &raw mut dict_entries_32,
                            val,
                            (*i).lhs,
                            (*i).rhs,
                            swap_byte_order,
                        );
                        let _dict_entries_32 = rt::guard(&raw mut dict_entries_32);
                        vector_DictionaryEntry_vector_i32::insert_cbda(
                            &raw mut (*this).dictionary_,
                            __wrap_iter_761e::new_DictionaryEntry_vector_i32_ptr_0(
                                vector_DictionaryEntry_vector_i32::end(&raw mut (*this).dictionary_),
                            ),
                            vector_DictionaryEntry_vector_i32::begin_const(&raw const dict_entries_32),
                            vector_DictionaryEntry_vector_i32::end_const(&raw const dict_entries_32),
                        );
                    }
                    let range_3: *const array_CompareEntry_512 =
                        TableOfRecentCompares_usize::GetTable(TablesOfRecentCompares::Get_8(torc));
                    for i in
                        rt::each(array_CompareEntry_512::begin(range_3).__i_, array_CompareEntry_512::end(range_3).__i_)
                    {
                        let mut dict_entries_32 = rt::room!(vector_DictionaryEntry_vector_i32);
                        Self::GetMatchingContainerDictionaryEntriesFromIntegerWithCastTo_u32_usize(
                            &raw mut dict_entries_32,
                            val,
                            (*i).lhs,
                            (*i).rhs,
                            swap_byte_order,
                        );
                        let _dict_entries_32_2 = rt::guard(&raw mut dict_entries_32);
                        vector_DictionaryEntry_vector_i32::insert_cbda(
                            &raw mut (*this).dictionary_,
                            __wrap_iter_761e::new_DictionaryEntry_vector_i32_ptr_0(
                                vector_DictionaryEntry_vector_i32::end(&raw mut (*this).dictionary_),
                            ),
                            vector_DictionaryEntry_vector_i32::begin_const(&raw const dict_entries_32),
                            vector_DictionaryEntry_vector_i32::end_const(&raw const dict_entries_32),
                        );
                    }
                }
                if vector_i32::size(val) >= 8 {
                    let range_4: *const array_CompareEntry_512 =
                        TableOfRecentCompares_usize::GetTable(TablesOfRecentCompares::Get_8(torc));
                    for i in
                        rt::each(array_CompareEntry_512::begin(range_4).__i_, array_CompareEntry_512::end(range_4).__i_)
                    {
                        let mut dict_entries_64 = rt::room!(vector_DictionaryEntry_vector_i32);
                        Self::GetMatchingContainerDictionaryEntriesFromInteger_usize(
                            &raw mut dict_entries_64,
                            val,
                            (*i).lhs,
                            (*i).rhs,
                            swap_byte_order,
                        );
                        let _dict_entries_64 = rt::guard(&raw mut dict_entries_64);
                        vector_DictionaryEntry_vector_i32::insert_cbda(
                            &raw mut (*this).dictionary_,
                            __wrap_iter_761e::new_DictionaryEntry_vector_i32_ptr_0(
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

impl ContainerDictionary_vector_u8 {
    #[inline]
    pub unsafe fn AddMatchingIntegerDictionaryEntriesFromTORC(
        this: *mut Self,
        val: *const vector_u8,
        torc: *const TablesOfRecentCompares,
    ) {
        {
            let mut t_1 = rt::room!([bool; 2]);
            *(&raw mut t_1 as *mut bool) = false;
            *(&raw mut t_1 as *mut bool).add(1) = true;
            let range_1 = initializer_list_bool { __begin_: &raw mut t_1 as *const bool, __size_: 2 };
            for swap_byte_order in rt::values(range_1.begin(), range_1.end()) {
                if vector_u8::size(val) >= 4 {
                    let range_2: *const array_CompareEntry_1024 =
                        TableOfRecentCompares_u32::GetTable(TablesOfRecentCompares::Get_4(torc));
                    for i in rt::each(
                        array_CompareEntry_1024::begin(range_2).__i_,
                        array_CompareEntry_1024::end(range_2).__i_,
                    ) {
                        let mut dict_entries_32 = rt::room!(vector_DictionaryEntry_vector_u8);
                        Self::GetMatchingContainerDictionaryEntriesFromInteger_u32(
                            &raw mut dict_entries_32,
                            val,
                            (*i).lhs,
                            (*i).rhs,
                            swap_byte_order,
                        );
                        let _dict_entries_32 = rt::guard(&raw mut dict_entries_32);
                        vector_DictionaryEntry_vector_u8::insert_0394(
                            &raw mut (*this).dictionary_,
                            __wrap_iter_37a1::new_DictionaryEntry_vector_u8_ptr_0(
                                vector_DictionaryEntry_vector_u8::end(&raw mut (*this).dictionary_),
                            ),
                            vector_DictionaryEntry_vector_u8::begin_const(&raw const dict_entries_32),
                            vector_DictionaryEntry_vector_u8::end_const(&raw const dict_entries_32),
                        );
                    }
                    let range_3: *const array_CompareEntry_512 =
                        TableOfRecentCompares_usize::GetTable(TablesOfRecentCompares::Get_8(torc));
                    for i in
                        rt::each(array_CompareEntry_512::begin(range_3).__i_, array_CompareEntry_512::end(range_3).__i_)
                    {
                        let mut dict_entries_32 = rt::room!(vector_DictionaryEntry_vector_u8);
                        Self::GetMatchingContainerDictionaryEntriesFromIntegerWithCastTo_u32_usize(
                            &raw mut dict_entries_32,
                            val,
                            (*i).lhs,
                            (*i).rhs,
                            swap_byte_order,
                        );
                        let _dict_entries_32_2 = rt::guard(&raw mut dict_entries_32);
                        vector_DictionaryEntry_vector_u8::insert_0394(
                            &raw mut (*this).dictionary_,
                            __wrap_iter_37a1::new_DictionaryEntry_vector_u8_ptr_0(
                                vector_DictionaryEntry_vector_u8::end(&raw mut (*this).dictionary_),
                            ),
                            vector_DictionaryEntry_vector_u8::begin_const(&raw const dict_entries_32),
                            vector_DictionaryEntry_vector_u8::end_const(&raw const dict_entries_32),
                        );
                    }
                }
                if vector_u8::size(val) >= 8 {
                    let range_4: *const array_CompareEntry_512 =
                        TableOfRecentCompares_usize::GetTable(TablesOfRecentCompares::Get_8(torc));
                    for i in
                        rt::each(array_CompareEntry_512::begin(range_4).__i_, array_CompareEntry_512::end(range_4).__i_)
                    {
                        let mut dict_entries_64 = rt::room!(vector_DictionaryEntry_vector_u8);
                        Self::GetMatchingContainerDictionaryEntriesFromInteger_usize(
                            &raw mut dict_entries_64,
                            val,
                            (*i).lhs,
                            (*i).rhs,
                            swap_byte_order,
                        );
                        let _dict_entries_64 = rt::guard(&raw mut dict_entries_64);
                        vector_DictionaryEntry_vector_u8::insert_0394(
                            &raw mut (*this).dictionary_,
                            __wrap_iter_37a1::new_DictionaryEntry_vector_u8_ptr_0(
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

impl ContainerDictionary_vector_u16 {
    #[inline]
    pub unsafe fn AddMatchingIntegerDictionaryEntriesFromTORC(
        this: *mut Self,
        val: *const __Cr_vector_u16_afb8d,
        torc: *const TablesOfRecentCompares,
    ) {
        {
            let mut t_1 = rt::room!([bool; 2]);
            *(&raw mut t_1 as *mut bool) = false;
            *(&raw mut t_1 as *mut bool).add(1) = true;
            let range_1 = initializer_list_bool { __begin_: &raw mut t_1 as *const bool, __size_: 2 };
            for swap_byte_order in rt::values(range_1.begin(), range_1.end()) {
                if __Cr_vector_u16_afb8d::size(val) >= 4 {
                    let range_2: *const array_CompareEntry_1024 =
                        TableOfRecentCompares_u32::GetTable(TablesOfRecentCompares::Get_4(torc));
                    for i in rt::each(
                        array_CompareEntry_1024::begin(range_2).__i_,
                        array_CompareEntry_1024::end(range_2).__i_,
                    ) {
                        let mut dict_entries_32 = rt::room!(vector_DictionaryEntry_vector_u16);
                        Self::GetMatchingContainerDictionaryEntriesFromInteger_u32(
                            &raw mut dict_entries_32,
                            val,
                            (*i).lhs,
                            (*i).rhs,
                            swap_byte_order,
                        );
                        let _dict_entries_32 = rt::guard(&raw mut dict_entries_32);
                        vector_DictionaryEntry_vector_u16::insert_75e6(
                            &raw mut (*this).dictionary_,
                            __wrap_iter_85cb::new_DictionaryEntry_vector_u16_ptr_0(
                                vector_DictionaryEntry_vector_u16::end(&raw mut (*this).dictionary_),
                            ),
                            vector_DictionaryEntry_vector_u16::begin_const(&raw const dict_entries_32),
                            vector_DictionaryEntry_vector_u16::end_const(&raw const dict_entries_32),
                        );
                    }
                    let range_3: *const array_CompareEntry_512 =
                        TableOfRecentCompares_usize::GetTable(TablesOfRecentCompares::Get_8(torc));
                    for i in
                        rt::each(array_CompareEntry_512::begin(range_3).__i_, array_CompareEntry_512::end(range_3).__i_)
                    {
                        let mut dict_entries_32 = rt::room!(vector_DictionaryEntry_vector_u16);
                        Self::GetMatchingContainerDictionaryEntriesFromIntegerWithCastTo_u32_usize(
                            &raw mut dict_entries_32,
                            val,
                            (*i).lhs,
                            (*i).rhs,
                            swap_byte_order,
                        );
                        let _dict_entries_32_2 = rt::guard(&raw mut dict_entries_32);
                        vector_DictionaryEntry_vector_u16::insert_75e6(
                            &raw mut (*this).dictionary_,
                            __wrap_iter_85cb::new_DictionaryEntry_vector_u16_ptr_0(
                                vector_DictionaryEntry_vector_u16::end(&raw mut (*this).dictionary_),
                            ),
                            vector_DictionaryEntry_vector_u16::begin_const(&raw const dict_entries_32),
                            vector_DictionaryEntry_vector_u16::end_const(&raw const dict_entries_32),
                        );
                    }
                }
                if __Cr_vector_u16_afb8d::size(val) >= 8 {
                    let range_4: *const array_CompareEntry_512 =
                        TableOfRecentCompares_usize::GetTable(TablesOfRecentCompares::Get_8(torc));
                    for i in
                        rt::each(array_CompareEntry_512::begin(range_4).__i_, array_CompareEntry_512::end(range_4).__i_)
                    {
                        let mut dict_entries_64 = rt::room!(vector_DictionaryEntry_vector_u16);
                        Self::GetMatchingContainerDictionaryEntriesFromInteger_usize(
                            &raw mut dict_entries_64,
                            val,
                            (*i).lhs,
                            (*i).rhs,
                            swap_byte_order,
                        );
                        let _dict_entries_64 = rt::guard(&raw mut dict_entries_64);
                        vector_DictionaryEntry_vector_u16::insert_75e6(
                            &raw mut (*this).dictionary_,
                            __wrap_iter_85cb::new_DictionaryEntry_vector_u16_ptr_0(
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
