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

use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::algorithm::search;
use crate::lib::array::array;
use crate::lib::iterator::{__wrap_iter, back_inserter, eq_wrap_iter_wrap_iter, sub_wrap_iter};
use crate::lib::memory::allocator;
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::string::{eq, string};
use crate::lib::vector::{VectorStringDictionaryEntry, VectorU8DictionaryEntry, vector};
use crate::test_::unittests::copies::lib::algorithm::copy_u8_vector;
use crate::test_::unittests::copies::lib::optional::eq_usize;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{
    FlatHashSetPolicy, FlatHashSetU16Allocator, FlatHashSetU32Allocator, FlatHashSetU8Allocator,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::raw_hash_set_2;
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{HashStateBase, MixingHashState};
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    CompareEntry, ContainerDictionary, DictionaryEntry, TableOfRecentCompares, TableOfRecentlyComparedBuffers,
    TablesOfRecentCompares, random_bool,
};

impl DictionaryEntry<string> {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self { position_hint: (*other).position_hint, value: string::new_copy(&raw const (*other).value) }
    }
}

impl DictionaryEntry<vector<u8, allocator<u8>>> {
    #[inline]
    pub unsafe fn new_copy_u8(other: *const Self) -> Self {
        Self {
            position_hint: (*other).position_hint,
            value: vector::<u8, allocator<u8>>::new_copy_vector(&raw const (*other).value),
        }
    }

    #[inline]
    pub unsafe fn assign_u8(this: *mut Self, other: *const Self) -> *mut Self {
        (*this).position_hint = (*other).position_hint;
        vector::<u8, allocator<u8>>::assign_x_vector(&raw mut (*this).value, &raw const (*other).value);
        this
    }
}

pub unsafe fn swap_byte_order_u32(x: u32) -> u32 { x.swap_bytes() }

pub unsafe fn swap_byte_order_usize(x: usize) -> usize { x.swap_bytes() }

pub unsafe fn eq_string(lhs: *const DictionaryEntry<string>, rhs: *const DictionaryEntry<string>) -> bool {
    eq_usize(&raw const (*lhs).position_hint, &raw const (*rhs).position_hint)
        && eq(&raw const (*lhs).value, &raw const (*rhs).value)
}

pub unsafe fn eq_u8(
    lhs: *const DictionaryEntry<vector<u8, allocator<u8>>>,
    rhs: *const DictionaryEntry<vector<u8, allocator<u8>>>,
) -> bool {
    eq_usize(&raw const (*lhs).position_hint, &raw const (*rhs).position_hint)
        && crate::test_::unittests::copies::lib::vector::eq_u8(&raw const (*lhs).value, &raw const (*rhs).value)
}

pub unsafe fn absl_hash_value(
    h: MixingHashState,
    m: *const DictionaryEntry<vector<u8, allocator<u8>>>,
) -> MixingHashState {
    HashStateBase::combine_with_value_usize_optional_u8(h, (*m).position_hint, &raw const (*m).value)
}

impl TableOfRecentCompares<u8, 4096> {
    /// Use mask to calculate modulo, avoid % overflow.
    pub const TABLE_SIZE: usize = 4096 / size_of::<u8>();

    /// Returns values from the table that were compared to `val`.
    /// `min` and `max` are the range limit for returned values.
    #[inline]
    pub unsafe fn get_matching_integer_dictionary_entries_i8(
        ret: *mut vector<i8, allocator<i8>>,
        this: *const Self,
        val: i8,
        min: i8,
        max: i8,
    ) {
        rt::scoped!(FlatHashSetU8Allocator, dictionary_set = FlatHashSetU8Allocator::new());
        // Some simple optimization.
        if min == i8::MIN && max == i8::MAX {
            let mut i: usize = 0;
            while i < Self::get_size::<{ Self::TABLE_SIZE }>(this) {
                let mut dict_entry = Self::get_matching_integer_dictionary_entry_i8(this, val, i);
                if dict_entry.base.base.base.base.base.has_value() {
                    raw_hash_set_2::<FlatHashSetPolicy<u8>>::insert_0::<i8>(
                        &raw mut dictionary_set.base,
                        optional::<i8>::deref_mut(&raw mut dict_entry),
                    );
                }
                i += 1;
            }
        } else {
            let mut i: usize = 0;
            while i < Self::get_size::<{ Self::TABLE_SIZE }>(this) {
                let mut dict_entry = Self::get_matching_integer_dictionary_entry_with_min_i8(this, val, i, min, max);
                if dict_entry.base.base.base.base.base.has_value() {
                    raw_hash_set_2::<FlatHashSetPolicy<u8>>::insert_0::<i8>(
                        &raw mut dictionary_set.base,
                        optional::<i8>::deref_mut(&raw mut dict_entry),
                    );
                }
                i += 1;
            }
        }
        *ret = vector::<i8, allocator<i8>>::with_first_first_raw_hash_set_iterator_i8(
            raw_hash_set_2::<FlatHashSetPolicy<u8>>::begin_mut::<u8>(&raw mut dictionary_set.base),
            raw_hash_set_2::<FlatHashSetPolicy<u8>>::end_mut::<u8>(&raw mut dictionary_set.base),
        );
    }

    #[inline]
    pub unsafe fn get_matching_integer_dictionary_entries_u8(
        ret: *mut vector<u8, allocator<u8>>,
        this: *const Self,
        val: u8,
        min: u8,
        max: u8,
    ) {
        rt::scoped!(FlatHashSetU8Allocator, dictionary_set = FlatHashSetU8Allocator::new());
        // Some simple optimization.
        if min == u8::MIN && max == u8::MAX {
            let mut i: usize = 0;
            while i < Self::get_size::<{ Self::TABLE_SIZE }>(this) {
                let mut dict_entry = Self::get_matching_integer_dictionary_entry_u8(this, val, i);
                if dict_entry.base.base.base.base.base.has_value() {
                    raw_hash_set_2::<FlatHashSetPolicy<u8>>::insert(
                        &raw mut dictionary_set.base,
                        *optional::<u8>::deref_mut(&raw mut dict_entry),
                    );
                }
                i += 1;
            }
        } else {
            let mut i: usize = 0;
            while i < Self::get_size::<{ Self::TABLE_SIZE }>(this) {
                let mut dict_entry = Self::get_matching_integer_dictionary_entry_with_min_u8(this, val, i, min, max);
                if dict_entry.base.base.base.base.base.has_value() {
                    raw_hash_set_2::<FlatHashSetPolicy<u8>>::insert(
                        &raw mut dictionary_set.base,
                        *optional::<u8>::deref_mut(&raw mut dict_entry),
                    );
                }
                i += 1;
            }
        }
        *ret = vector::<u8, allocator<u8>>::with_first_first_raw_hash_set_iterator_u8(
            raw_hash_set_2::<FlatHashSetPolicy<u8>>::begin_mut::<u8>(&raw mut dictionary_set.base),
            raw_hash_set_2::<FlatHashSetPolicy<u8>>::end_mut::<u8>(&raw mut dictionary_set.base),
        );
    }

    /// Returns the matched other-side of a comparison pair:
    ///    val = 5, for comparison pair [5, 10], returns 10.
    ///    if no match, returns std::nullopt.
    #[inline]
    pub unsafe fn get_matching_integer_dictionary_entry_i8(this: *const Self, val: i8, idx: usize) -> optional<i8> {
        let mut result = optional::<i8>::from_nullopt_t_nullopt_t(NULLOPT);
        if (*array::<CompareEntry<u8>, 4096>::index(&raw const (*this).table, idx)).lhs as i8 == val {
            result = optional::<i8>::from_v(
                (*array::<CompareEntry<u8>, 4096>::index(&raw const (*this).table, idx)).rhs as i8,
            );
        } else if (*array::<CompareEntry<u8>, 4096>::index(&raw const (*this).table, idx)).rhs as i8 == val {
            result = optional::<i8>::from_v(
                (*array::<CompareEntry<u8>, 4096>::index(&raw const (*this).table, idx)).lhs as i8,
            );
        }
        result
    }

    #[inline]
    pub unsafe fn get_matching_integer_dictionary_entry_u8(this: *const Self, val: u8, idx: usize) -> optional<u8> {
        let mut result = optional::<u8>::from_nullopt_t_nullopt_t(NULLOPT);
        if (*array::<CompareEntry<u8>, 4096>::index(&raw const (*this).table, idx)).lhs == val {
            result =
                optional::<u8>::from_v((*array::<CompareEntry<u8>, 4096>::index(&raw const (*this).table, idx)).rhs);
        } else if (*array::<CompareEntry<u8>, 4096>::index(&raw const (*this).table, idx)).rhs == val {
            result =
                optional::<u8>::from_v((*array::<CompareEntry<u8>, 4096>::index(&raw const (*this).table, idx)).lhs);
        }
        result
    }

    /// Returns the matched other-side in [min, max] or std::nullopt.
    #[inline]
    pub unsafe fn get_matching_integer_dictionary_entry_with_min_i8(
        this: *const Self,
        val: i8,
        idx: usize,
        min: i8,
        max: i8,
    ) -> optional<i8> {
        let mut result = Self::get_matching_integer_dictionary_entry_i8(this, val, idx);
        if result.base.base.base.base.base.has_value() {
            if *optional::<i8>::deref_mut(&raw mut result) < min || *optional::<i8>::deref_mut(&raw mut result) > max {
                optional::<i8>::assign(&raw mut result, NULLOPT);
            }
        }
        result
    }

    #[inline]
    pub unsafe fn get_matching_integer_dictionary_entry_with_min_u8(
        this: *const Self,
        val: u8,
        idx: usize,
        min: u8,
        max: u8,
    ) -> optional<u8> {
        let mut result = Self::get_matching_integer_dictionary_entry_u8(this, val, idx);
        if result.base.base.base.base.base.has_value() {
            if *optional::<u8>::deref_mut(&raw mut result) < min || *optional::<u8>::deref_mut(&raw mut result) > max {
                optional::<u8>::assign(&raw mut result, NULLOPT);
            }
        }
        result
    }

    #[inline]
    pub unsafe fn get_random_side_i8(this: *const Self, prng: BitGenRef, idx: usize, min: i8, max: i8) -> optional<i8> {
        let mut result = optional::<i8>::from_nullopt_t_nullopt_t(NULLOPT);
        let entry = array::<CompareEntry<u8>, 4096>::index(&raw const (*this).table, idx);
        if random_bool(prng) {
            let val = (*entry).lhs as i8;
            if min <= val && val <= max {
                result = optional::<i8>::from_v_ref(val);
            }
        } else {
            let val = (*entry).rhs as i8;
            if min <= val && val <= max {
                result = optional::<i8>::from_v_ref(val);
            }
        }
        result
    }

    #[inline]
    pub unsafe fn get_random_side_u8(this: *const Self, prng: BitGenRef, idx: usize, min: u8, max: u8) -> optional<u8> {
        let mut result = optional::<u8>::from_nullopt_t_nullopt_t(NULLOPT);
        let entry = array::<CompareEntry<u8>, 4096>::index(&raw const (*this).table, idx);
        if random_bool(prng) {
            let val = (*entry).lhs;
            if min <= val && val <= max {
                result = optional::<u8>::from_v_ref(val);
            }
        } else {
            let val = (*entry).rhs;
            if min <= val && val <= max {
                result = optional::<u8>::from_v_ref(val);
            }
        }
        result
    }
}

impl TableOfRecentCompares<u32, 1024> {
    pub const TABLE_SIZE: usize = 4096 / size_of::<u32>();

    #[inline]
    pub unsafe fn get_matching_integer_dictionary_entries_i32(
        ret: *mut vector<i32, allocator<i32>>,
        this: *const Self,
        val: i32,
        min: i32,
        max: i32,
    ) {
        rt::scoped!(FlatHashSetU32Allocator, dictionary_set = FlatHashSetU32Allocator::new());
        // Some simple optimization.
        if min == i32::MIN && max == i32::MAX {
            let mut i: usize = 0;
            while i < Self::get_size::<{ Self::TABLE_SIZE }>(this) {
                let mut dict_entry = Self::get_matching_integer_dictionary_entry_i32(this, val, i);
                if dict_entry.base.base.base.base.base.has_value() {
                    raw_hash_set_2::<FlatHashSetPolicy<u32>>::insert_0::<i32>(
                        &raw mut dictionary_set.base,
                        optional::<i32>::deref_mut(&raw mut dict_entry),
                    );
                }
                i += 1;
            }
        } else {
            let mut i: usize = 0;
            while i < Self::get_size::<{ Self::TABLE_SIZE }>(this) {
                let mut dict_entry = Self::get_matching_integer_dictionary_entry_with_min_i32(this, val, i, min, max);
                if dict_entry.base.base.base.base.base.has_value() {
                    raw_hash_set_2::<FlatHashSetPolicy<u32>>::insert_0::<i32>(
                        &raw mut dictionary_set.base,
                        optional::<i32>::deref_mut(&raw mut dict_entry),
                    );
                }
                i += 1;
            }
        }
        *ret = vector::<i32, allocator<i32>>::with_first_first_raw_hash_set_iterator_i32(
            raw_hash_set_2::<FlatHashSetPolicy<u32>>::begin_mut::<u32>(&raw mut dictionary_set.base),
            raw_hash_set_2::<FlatHashSetPolicy<u32>>::end_mut::<u32>(&raw mut dictionary_set.base),
        );
    }

    #[inline]
    pub unsafe fn get_matching_integer_dictionary_entries_u32(
        ret: *mut vector<u32, allocator<u32>>,
        this: *const Self,
        val: u32,
        min: u32,
        max: u32,
    ) {
        rt::scoped!(FlatHashSetU32Allocator, dictionary_set = FlatHashSetU32Allocator::new());
        // Some simple optimization.
        if min == u32::MIN && max == u32::MAX {
            let mut i: usize = 0;
            while i < Self::get_size::<{ Self::TABLE_SIZE }>(this) {
                let mut dict_entry = Self::get_matching_integer_dictionary_entry_u32(this, val, i);
                if dict_entry.base.base.base.base.base.has_value() {
                    raw_hash_set_2::<FlatHashSetPolicy<u32>>::insert(
                        &raw mut dictionary_set.base,
                        *optional::<u32>::deref_mut(&raw mut dict_entry),
                    );
                }
                i += 1;
            }
        } else {
            let mut i: usize = 0;
            while i < Self::get_size::<{ Self::TABLE_SIZE }>(this) {
                let mut dict_entry = Self::get_matching_integer_dictionary_entry_with_min_u32(this, val, i, min, max);
                if dict_entry.base.base.base.base.base.has_value() {
                    raw_hash_set_2::<FlatHashSetPolicy<u32>>::insert(
                        &raw mut dictionary_set.base,
                        *optional::<u32>::deref_mut(&raw mut dict_entry),
                    );
                }
                i += 1;
            }
        }
        *ret = vector::<u32, allocator<u32>>::with_first_first_raw_hash_set_iterator_raw_hash_set_iterator_2(
            raw_hash_set_2::<FlatHashSetPolicy<u32>>::begin_mut::<u32>(&raw mut dictionary_set.base),
            raw_hash_set_2::<FlatHashSetPolicy<u32>>::end_mut::<u32>(&raw mut dictionary_set.base),
        );
    }

    #[inline]
    pub unsafe fn get_matching_integer_dictionary_entry_i32(this: *const Self, val: i32, idx: usize) -> optional<i32> {
        let mut result = optional::<i32>::from_nullopt_t_nullopt_t(NULLOPT);
        if (*array::<CompareEntry<u32>, 1024>::index(&raw const (*this).table, idx)).lhs as i32 == val {
            result = optional::<i32>::from_v(
                (*array::<CompareEntry<u32>, 1024>::index(&raw const (*this).table, idx)).rhs as i32,
            );
        } else if (*array::<CompareEntry<u32>, 1024>::index(&raw const (*this).table, idx)).rhs as i32 == val {
            result = optional::<i32>::from_v(
                (*array::<CompareEntry<u32>, 1024>::index(&raw const (*this).table, idx)).lhs as i32,
            );
        }
        result
    }

    #[inline]
    pub unsafe fn get_matching_integer_dictionary_entry_u32(this: *const Self, val: u32, idx: usize) -> optional<u32> {
        let mut result = optional::<u32>::from_nullopt_t_u32(NULLOPT);
        if (*array::<CompareEntry<u32>, 1024>::index(&raw const (*this).table, idx)).lhs == val {
            result =
                optional::<u32>::from_v((*array::<CompareEntry<u32>, 1024>::index(&raw const (*this).table, idx)).rhs);
        } else if (*array::<CompareEntry<u32>, 1024>::index(&raw const (*this).table, idx)).rhs == val {
            result =
                optional::<u32>::from_v((*array::<CompareEntry<u32>, 1024>::index(&raw const (*this).table, idx)).lhs);
        }
        result
    }

    #[inline]
    pub unsafe fn get_matching_integer_dictionary_entry_with_min_i32(
        this: *const Self,
        val: i32,
        idx: usize,
        min: i32,
        max: i32,
    ) -> optional<i32> {
        let mut result = Self::get_matching_integer_dictionary_entry_i32(this, val, idx);
        if result.base.base.base.base.base.has_value() {
            if *optional::<i32>::deref_mut(&raw mut result) < min || *optional::<i32>::deref_mut(&raw mut result) > max
            {
                optional::<i32>::assign(&raw mut result, NULLOPT);
            }
        }
        result
    }

    #[inline]
    pub unsafe fn get_matching_integer_dictionary_entry_with_min_u32(
        this: *const Self,
        val: u32,
        idx: usize,
        min: u32,
        max: u32,
    ) -> optional<u32> {
        let mut result = Self::get_matching_integer_dictionary_entry_u32(this, val, idx);
        if result.base.base.base.base.base.has_value() {
            if *optional::<u32>::deref_mut(&raw mut result) < min || *optional::<u32>::deref_mut(&raw mut result) > max
            {
                optional::<u32>::assign(&raw mut result, NULLOPT);
            }
        }
        result
    }

    #[inline]
    pub unsafe fn get_random_side_i32(
        this: *const Self,
        prng: BitGenRef,
        idx: usize,
        min: i32,
        max: i32,
    ) -> optional<i32> {
        let mut result = optional::<i32>::from_nullopt_t_nullopt_t(NULLOPT);
        let entry = array::<CompareEntry<u32>, 1024>::index(&raw const (*this).table, idx);
        if random_bool(prng) {
            let val = (*entry).lhs as i32;
            if min <= val && val <= max {
                result = optional::<i32>::from_v_ref(val);
            }
        } else {
            let val = (*entry).rhs as i32;
            if min <= val && val <= max {
                result = optional::<i32>::from_v_ref(val);
            }
        }
        result
    }

    #[inline]
    pub unsafe fn get_random_side_u32(
        this: *const Self,
        prng: BitGenRef,
        idx: usize,
        min: u32,
        max: u32,
    ) -> optional<u32> {
        let mut result = optional::<u32>::from_nullopt_t_u32(NULLOPT);
        let entry = array::<CompareEntry<u32>, 1024>::index(&raw const (*this).table, idx);
        if random_bool(prng) {
            let val = (*entry).lhs;
            if min <= val && val <= max {
                result = optional::<u32>::from_v_ref(val);
            }
        } else {
            let val = (*entry).rhs;
            if min <= val && val <= max {
                result = optional::<u32>::from_v_ref(val);
            }
        }
        result
    }
}

impl TableOfRecentCompares<usize, 512> {
    pub const TABLE_SIZE: usize = 4096 / size_of::<usize>();
}

impl TableOfRecentCompares<u16, 2048> {
    pub const TABLE_SIZE: usize = 4096 / size_of::<u16>();

    #[inline]
    pub unsafe fn get_matching_integer_dictionary_entries_u16(
        ret: *mut vector<u16, allocator<u16>>,
        this: *const Self,
        val: u16,
        min: u16,
        max: u16,
    ) {
        rt::scoped!(FlatHashSetU16Allocator, dictionary_set = FlatHashSetU16Allocator::new());
        // Some simple optimization.
        if min == u16::MIN && max == u16::MAX {
            let mut i: usize = 0;
            while i < Self::get_size::<{ Self::TABLE_SIZE }>(this) {
                let mut dict_entry = Self::get_matching_integer_dictionary_entry_u16(this, val, i);
                if dict_entry.base.base.base.base.base.has_value() {
                    raw_hash_set_2::<FlatHashSetPolicy<u16>>::insert(
                        &raw mut dictionary_set.base,
                        *optional::<u16>::deref_mut(&raw mut dict_entry),
                    );
                }
                i += 1;
            }
        } else {
            let mut i: usize = 0;
            while i < Self::get_size::<{ Self::TABLE_SIZE }>(this) {
                let mut dict_entry = Self::get_matching_integer_dictionary_entry_with_min_u16(this, val, i, min, max);
                if dict_entry.base.base.base.base.base.has_value() {
                    raw_hash_set_2::<FlatHashSetPolicy<u16>>::insert(
                        &raw mut dictionary_set.base,
                        *optional::<u16>::deref_mut(&raw mut dict_entry),
                    );
                }
                i += 1;
            }
        }
        *ret = vector::<u16, allocator<u16>>::with_first_first_raw_hash_set_iterator_raw_hash_set_iterator_2(
            raw_hash_set_2::<FlatHashSetPolicy<u16>>::begin_mut::<u16>(&raw mut dictionary_set.base),
            raw_hash_set_2::<FlatHashSetPolicy<u16>>::end_mut::<u16>(&raw mut dictionary_set.base),
        );
    }

    #[inline]
    pub unsafe fn get_matching_integer_dictionary_entry_u16(this: *const Self, val: u16, idx: usize) -> optional<u16> {
        let mut result = optional::<u16>::from_nullopt_t_u16(NULLOPT);
        if (*array::<CompareEntry<u16>, 2048>::index(&raw const (*this).table, idx)).lhs == val {
            result =
                optional::<u16>::from_v((*array::<CompareEntry<u16>, 2048>::index(&raw const (*this).table, idx)).rhs);
        } else if (*array::<CompareEntry<u16>, 2048>::index(&raw const (*this).table, idx)).rhs == val {
            result =
                optional::<u16>::from_v((*array::<CompareEntry<u16>, 2048>::index(&raw const (*this).table, idx)).lhs);
        }
        result
    }

    #[inline]
    pub unsafe fn get_matching_integer_dictionary_entry_with_min_u16(
        this: *const Self,
        val: u16,
        idx: usize,
        min: u16,
        max: u16,
    ) -> optional<u16> {
        let mut result = Self::get_matching_integer_dictionary_entry_u16(this, val, idx);
        if result.base.base.base.base.base.has_value() {
            if *optional::<u16>::deref_mut(&raw mut result) < min || *optional::<u16>::deref_mut(&raw mut result) > max
            {
                optional::<u16>::assign(&raw mut result, NULLOPT);
            }
        }
        result
    }

    #[inline]
    pub unsafe fn get_random_side_u16(
        this: *const Self,
        prng: BitGenRef,
        idx: usize,
        min: u16,
        max: u16,
    ) -> optional<u16> {
        let mut result = optional::<u16>::from_nullopt_t_u16(NULLOPT);
        let entry = array::<CompareEntry<u16>, 2048>::index(&raw const (*this).table, idx);
        if random_bool(prng) {
            let val = (*entry).lhs;
            if min <= val && val <= max {
                result = optional::<u16>::from_v_ref(val);
            }
        } else {
            let val = (*entry).rhs;
            if min <= val && val <= max {
                result = optional::<u16>::from_v_ref(val);
            }
        }
        result
    }
}

impl TableOfRecentlyComparedBuffers {
    #[inline]
    pub unsafe fn get_matching_container_dictionary_entries_with_buf1_string(
        ret: *mut VectorStringDictionaryEntry,
        val: *const string,
        buf1: *const u8,
        buf2: *const u8,
        buf_size: usize,
    ) {
        let val_size = string::size(val) * size_of::<i8>();
        // Filter out some impossible to match cases.
        if (buf_size & BUF_SIZE_VALUE_MASK_STRING) != 0 || val_size < buf_size || buf_size == 0 {
            *ret = VectorStringDictionaryEntry::new();
            return;
        }
        let get_offsets = move |ret: *mut vector<usize, allocator<usize>>, s: *const u8, size: usize| {
            *ret = vector::<usize, allocator<usize>>::new();
            let _offsets = rt::guard(ret);
            let mut it = string::begin(val);
            while !{
                it = search::<__wrap_iter<*const i8>, *const i8>(
                    it,
                    string::end(val),
                    s as *const i8,
                    s.add(size) as *const i8,
                );
                let p = &raw mut it as *const __wrap_iter<*const i8>;
                let a = string::end(val);
                eq_wrap_iter_wrap_iter::<i8>(*p, a)
            } {
                vector::<usize, allocator<usize>>::push_back_usize(
                    ret,
                    sub_wrap_iter::<i8>(it, string::begin(val)) as usize,
                );
                __wrap_iter::<*const i8>::inc(&raw mut it);
            }
            core::mem::forget(_offsets);
        };
        *ret = VectorStringDictionaryEntry::new();
        let _entries = rt::guard(ret);
        {
            let mut range = rt::room!(vector<usize, allocator<usize>>);
            get_offsets(&raw mut range, buf1, buf_size);
            let _range = rt::guard(&raw mut range);
            for offset in rt::values(
                vector::<usize, allocator<usize>>::begin_mut(&raw mut range).__i,
                vector::<usize, allocator<usize>>::end_mut(&raw mut range).__i,
            ) {
                {
                    rt::temp!(t, DictionaryEntry<string>);
                    let v = t.p();
                    (*v).position_hint = optional::<usize>::from_v_2(offset);
                    Self::make_container::<string, i8>(&raw mut (*v).value, buf2, buf_size);
                    VectorStringDictionaryEntry::push_back_move_6(ret, t.live());
                }
            }
        }
        {
            let mut range = rt::room!(vector<usize, allocator<usize>>);
            get_offsets(&raw mut range, buf2, buf_size);
            let _range = rt::guard(&raw mut range);
            for offset in rt::values(
                vector::<usize, allocator<usize>>::begin_mut(&raw mut range).__i,
                vector::<usize, allocator<usize>>::end_mut(&raw mut range).__i,
            ) {
                {
                    rt::temp!(t, DictionaryEntry<string>);
                    let v = t.p();
                    (*v).position_hint = optional::<usize>::from_v_2(offset);
                    Self::make_container::<string, i8>(&raw mut (*v).value, buf1, buf_size);
                    VectorStringDictionaryEntry::push_back_move_6(ret, t.live());
                }
            }
        }
        core::mem::forget(_entries);
    }

    #[inline]
    pub unsafe fn get_matching_container_dictionary_entries_with_buf1_u8(
        ret: *mut VectorU8DictionaryEntry,
        val: *const vector<u8, allocator<u8>>,
        buf1: *const u8,
        buf2: *const u8,
        buf_size: usize,
    ) {
        let val_size = vector::<u8, allocator<u8>>::size(val) * size_of::<u8>();
        // Filter out some impossible to match cases.
        if (buf_size & BUF_SIZE_VALUE_MASK_U8) != 0 || val_size < buf_size || buf_size == 0 {
            *ret = VectorU8DictionaryEntry::new();
            return;
        }
        let get_offsets = move |ret: *mut vector<usize, allocator<usize>>, s: *const u8, size: usize| {
            *ret = vector::<usize, allocator<usize>>::new();
            let _offsets = rt::guard(ret);
            let mut it = vector::<u8, allocator<u8>>::begin(val);
            while !{
                it = search::<__wrap_iter<*const u8>, *const u8>(
                    it,
                    vector::<u8, allocator<u8>>::end(val),
                    s,
                    s.add(size),
                );
                let p = &raw mut it as *const __wrap_iter<*const u8>;
                let a = vector::<u8, allocator<u8>>::end(val);
                eq_wrap_iter_wrap_iter::<u8>(*p, a)
            } {
                vector::<usize, allocator<usize>>::push_back_usize(
                    ret,
                    sub_wrap_iter::<u8>(it, vector::<u8, allocator<u8>>::begin(val)) as usize,
                );
                __wrap_iter::<*const u8>::inc(&raw mut it);
            }
            core::mem::forget(_offsets);
        };
        *ret = VectorU8DictionaryEntry::new();
        let _entries = rt::guard(ret);
        {
            let mut range = rt::room!(vector<usize, allocator<usize>>);
            get_offsets(&raw mut range, buf1, buf_size);
            let _range = rt::guard(&raw mut range);
            for offset in rt::values(
                vector::<usize, allocator<usize>>::begin_mut(&raw mut range).__i,
                vector::<usize, allocator<usize>>::end_mut(&raw mut range).__i,
            ) {
                {
                    rt::temp!(t, DictionaryEntry<vector<u8, allocator<u8>>>);
                    let v = t.p();
                    (*v).position_hint = optional::<usize>::from_v_2(offset);
                    Self::make_container_u8(&raw mut (*v).value, buf2, buf_size);
                    VectorU8DictionaryEntry::push_back_move_6(ret, t.live());
                }
            }
        }
        {
            let mut range = rt::room!(vector<usize, allocator<usize>>);
            get_offsets(&raw mut range, buf2, buf_size);
            let _range = rt::guard(&raw mut range);
            for offset in rt::values(
                vector::<usize, allocator<usize>>::begin_mut(&raw mut range).__i,
                vector::<usize, allocator<usize>>::end_mut(&raw mut range).__i,
            ) {
                {
                    rt::temp!(t, DictionaryEntry<vector<u8, allocator<u8>>>);
                    let v = t.p();
                    (*v).position_hint = optional::<usize>::from_v_2(offset);
                    Self::make_container_u8(&raw mut (*v).value, buf1, buf_size);
                    VectorU8DictionaryEntry::push_back_move_6(ret, t.live());
                }
            }
        }
        core::mem::forget(_entries);
    }
}

pub const BUF_SIZE_VALUE_MASK_I32: usize = size_of::<i32>() - 1;

pub const BUF_SIZE_VALUE_MASK_STRING: usize = size_of::<i8>() - 1;

pub const BUF_SIZE_VALUE_MASK_U16: usize = size_of::<u16>() - 1;

pub const BUF_SIZE_VALUE_MASK_U8: usize = size_of::<u8>() - 1;

pub const BUF_SIZE_VALUE_MASK_I32_2: usize = size_of::<i32>() - 1;

pub const BUF_SIZE_VALUE_MASK_STRING_2: usize = size_of::<i8>() - 1;

pub const BUF_SIZE_VALUE_MASK_U16_2: usize = size_of::<u16>() - 1;

pub const BUF_SIZE_VALUE_MASK_U8_2: usize = size_of::<u8>() - 1;

impl TableOfRecentlyComparedBuffers {
    #[inline]
    pub unsafe fn make_container_u8(ret: *mut vector<u8, allocator<u8>>, buf: *const u8, buf_size: usize) {
        *ret = vector::<u8, allocator<u8>>::new();
        let _result = rt::guard(ret);
        copy_u8_vector(buf, buf.add(buf_size), back_inserter::<vector<u8, allocator<u8>>>(ret));
        core::mem::forget(_result);
    }
}

impl TablesOfRecentCompares {
    #[inline]
    pub unsafe fn get_0(this: *const Self) -> *const TableOfRecentlyComparedBuffers { &raw const (*this).mem_cmp_table }

    #[inline]
    pub unsafe fn get_1(this: *const Self) -> *const TableOfRecentCompares<u8, 4096> { &raw const (*this).i8_cmp_table }

    #[inline]
    pub unsafe fn get_2(this: *const Self) -> *const TableOfRecentCompares<u16, 2048> {
        &raw const (*this).i16_cmp_table
    }

    #[inline]
    pub unsafe fn get_4(this: *const Self) -> *const TableOfRecentCompares<u32, 1024> {
        &raw const (*this).i32_cmp_table
    }

    #[inline]
    pub unsafe fn get_8(this: *const Self) -> *const TableOfRecentCompares<usize, 512> {
        &raw const (*this).i64_cmp_table
    }
}

impl ContainerDictionary<vector<u8, allocator<u8>>> {
    #[inline]
    pub unsafe fn new_copy_u8(other: *const Self) -> Self {
        Self { dictionary: VectorU8DictionaryEntry::new_copy_u8_dictionary_entry(&raw const (*other).dictionary) }
    }
}
