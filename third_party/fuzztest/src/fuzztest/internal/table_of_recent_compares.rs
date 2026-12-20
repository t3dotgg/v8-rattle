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

use crate::include::v8_maybe;
use crate::include::v8_maybe::{Dtor, NewWithZone, OpAssign};
use crate::lib::absl::functional::function_ref::{FunctionRef, New};
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::absl::random::distributions::{bernoulli, uniform_bit_gen_ref};
use crate::lib::absl::random::uniform_int_distribution::uniform_int_distribution;
use crate::lib::algorithm::{Assign, CallWithLhs, __equal_to, copy_2, search};
use crate::lib::array::array;
use crate::lib::functional::{Eq, equal_to};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, back_insert_iterator, back_inserter, eq_wrap_iter_wrap_iter, sub_wrap_iter};
use crate::lib::memory::allocator;
use crate::lib::optional::{NULLOPT, __optional_destruct_base, __optional_move_base, optional, optional_2};
use crate::lib::split_buffer::{SplitBufferConstructTransaction, __split_buffer};
use crate::lib::string::string;
use crate::lib::vector::{
    VectorConstructTransaction, VectorI32DictionaryEntry, VectorStringDictionaryEntry, VectorU16DictionaryEntry,
    VectorU8DictionaryEntry, vector,
};
use crate::src::maglev::maglev_known_node_aspects::{Begin, End};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{
    FlatHashSetPolicy, FlatHashSetU16Allocator, FlatHashSetU32Allocator, FlatHashSetU8Allocator, flat_hash_set,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::HashKey;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    FindOrPrepareInsertSmallString, Value, raw_hash_set_2,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{
    Combine, Hash, HashStateBase, HashWithSeed, MixingHashState,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_mutation_helpers::Size;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::value_mutation_helpers::GetRandomSavedEntry;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryEntry<ContainerT> {
    /// Index to insert this entry.
    pub position_hint: optional<usize>,
    /// Entry content.
    pub value: ContainerT,
}

impl DictionaryEntry<string> {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self { position_hint: (*other).position_hint, value: string::new_copy(&raw const (*other).value) }
    }
}

impl<ContainerT: Copy> DictionaryEntry<ContainerT> {
    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self
    where
        ContainerT: NewWithZone<*mut ContainerT, (), false, (), (), false>,
    {
        Self {
            position_hint: (*other).position_hint,
            value: <ContainerT as NewWithZone<*mut ContainerT, (), false, (), (), false>>::new(&raw mut (*other).value),
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self
    where
        ContainerT: OpAssign<*const ContainerT, (), (), ()>,
    {
        (*this).position_hint = (*other).position_hint;
        <ContainerT as OpAssign<*const ContainerT, (), (), ()>>::op_assign(
            &raw mut (*this).value,
            &raw const (*other).value,
        );
        this
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self
    where
        ContainerT: OpAssign<*mut ContainerT, (), (), ()>,
    {
        (*this).position_hint = (*other).position_hint;
        <ContainerT as OpAssign<*mut ContainerT, (), (), ()>>::op_assign(
            &raw mut (*this).value,
            &raw mut (*other).value,
        );
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        ContainerT: Dtor<(), (), (), 0, 0, 0>,
    {
        <ContainerT as Dtor<(), (), (), 0, 0, 0>>::dtor(&raw mut (*this).value);
    }
}

impl<T: Copy> DictionaryEntry<vector<T, allocator<T>>> {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    {
        Self { position_hint: (*other).position_hint, value: vector::new_copy(&raw const (*other).value) }
    }
}

rt::forward!(DictionaryEntry<string> as NewWithZone<*const DictionaryEntry<string>, (), false, (), (), false>: new(other: *const Self) -> Self = Self::new_copy);

impl<ContainerT: Copy> NewWithZone<*mut DictionaryEntry<ContainerT>, (), false, (), (), false>
    for DictionaryEntry<ContainerT>
where
    ContainerT: NewWithZone<*mut ContainerT, (), false, (), (), false>,
{
    #[inline(always)]
    unsafe fn new(other: *mut Self) -> Self { DictionaryEntry::<ContainerT>::new_move(other) }
}

impl<ContainerT: Copy> OpAssign<*const DictionaryEntry<ContainerT>, (), (), ()> for DictionaryEntry<ContainerT>
where
    ContainerT: OpAssign<*const ContainerT, (), (), ()>,
{
    #[inline(always)]
    unsafe fn op_assign(this: *mut Self, other: *const Self) -> *mut Self {
        DictionaryEntry::<ContainerT>::assign(this, other)
    }
}

impl<ContainerT: Copy> OpAssign<*mut DictionaryEntry<ContainerT>, (), (), ()> for DictionaryEntry<ContainerT>
where
    ContainerT: OpAssign<*mut ContainerT, (), (), ()>,
{
    #[inline(always)]
    unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        DictionaryEntry::<ContainerT>::assign_move(this, other)
    }
}

impl<ContainerT: Copy> Dtor<(), (), (), 0, 0, 0> for DictionaryEntry<ContainerT>
where
    ContainerT: Dtor<(), (), (), 0, 0, 0>,
{
    #[inline(always)]
    unsafe fn dtor(this: *mut Self) { DictionaryEntry::<ContainerT>::destroy(this) }
}

impl<T: Copy> NewWithZone<*const DictionaryEntry<vector<T, allocator<T>>>, (), false, (), (), false>
    for DictionaryEntry<vector<T, allocator<T>>>
where
    VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
{
    #[inline(always)]
    unsafe fn new(other: *const Self) -> Self { DictionaryEntry::<vector<T, allocator<T>>>::new_copy(other) }
}

impl<ContainerT: Copy> rt::Destroy for DictionaryEntry<ContainerT>
where
    ContainerT: Dtor<(), (), (), 0, 0, 0>,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut DictionaryEntry<ContainerT>) { DictionaryEntry::<ContainerT>::destroy(this) }
}

pub unsafe fn swap_byte_order_u32(x: u32) -> u32 { x.swap_bytes() }

pub unsafe fn swap_byte_order_usize(x: usize) -> usize { x.swap_bytes() }

rt::forward!(u32 as SwapByteOrder: swap_byte_order(x: Self) -> Self = swap_byte_order_u32);
rt::forward!(usize as SwapByteOrder: swap_byte_order(x: Self) -> Self = swap_byte_order_usize);

pub unsafe fn eq_string(lhs: *const DictionaryEntry<string>, rhs: *const DictionaryEntry<string>) -> bool {
    crate::test_::unittests::copies::lib::optional::eq(&raw const (*lhs).position_hint, &raw const (*rhs).position_hint)
        && crate::lib::string::eq(&raw const (*lhs).value, &raw const (*rhs).value)
}

pub unsafe fn eq<T: Copy>(
    lhs: *const DictionaryEntry<vector<T, allocator<T>>>,
    rhs: *const DictionaryEntry<vector<T, allocator<T>>>,
) -> bool {
    crate::test_::unittests::copies::lib::optional::eq(&raw const (*lhs).position_hint, &raw const (*rhs).position_hint)
        && crate::lib::vector::eq(&raw const (*lhs).value, &raw const (*rhs).value)
}

rt::forward!(*const DictionaryEntry<string> as Eq<string>: eq(lhs: Self, rhs: Self) -> bool = eq_string);

impl<T: Copy> Eq<vector<T, allocator<T>>> for *const DictionaryEntry<vector<T, allocator<T>>> {
    #[inline(always)]
    unsafe fn eq(lhs: Self, rhs: Self) -> bool { eq::<T>(lhs, rhs) }
}

pub unsafe fn absl_hash_value<ContainerT: Copy>(
    h: MixingHashState,
    m: *const DictionaryEntry<ContainerT>,
) -> MixingHashState
where
    HashStateBase: Combine<ContainerT>,
{
    HashStateBase::combine_with_value_usize_optional::<ContainerT>(h, (*m).position_hint, &raw const (*m).value)
}

pub unsafe fn absl_hash_value_u8(
    h: MixingHashState,
    m: *const DictionaryEntry<vector<u8, allocator<u8>>>,
) -> MixingHashState {
    HashStateBase::combine_with_value_usize_optional_u8(h, (*m).position_hint, &raw const (*m).value)
}

#[inline]
pub unsafe fn choose_offset(size: usize, mut prng: BitGenRef) -> usize {
    uniform_bit_gen_ref::<_, uniform_int_distribution<usize>>(&raw mut prng, 0, size)
}

#[inline]
pub unsafe fn random_bool(mut prng: BitGenRef) -> bool { bernoulli(&raw mut prng, 0.5) }

/// A fixed-sized table to store integer comparison arguments.
/// Note that this is lossy as we randomly hash elements into a fixed
/// table, without handling collisions.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TableOfRecentCompares<T, const N: usize> {
    /// We compute the next index based on the previous one, so
    /// we need to store it here.
    pub insert_index: usize,
    pub compact: bool,
    pub table: array<CompareEntry<T>, N>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompareEntry<T> {
    pub lhs: T,
    pub rhs: T,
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
                    raw_hash_set_2::insert_0::<_, (), ()>(
                        &raw mut dictionary_set.base,
                        optional::deref_mut(&raw mut dict_entry),
                    );
                }
                i += 1;
            }
        } else {
            let mut i: usize = 0;
            while i < Self::get_size::<{ Self::TABLE_SIZE }>(this) {
                let mut dict_entry = Self::get_matching_integer_dictionary_entry_with_min_i8(this, val, i, min, max);
                if dict_entry.base.base.base.base.base.has_value() {
                    raw_hash_set_2::insert_0::<_, (), ()>(
                        &raw mut dictionary_set.base,
                        optional::deref_mut(&raw mut dict_entry),
                    );
                }
                i += 1;
            }
        }
        *ret = vector::<i8, allocator<i8>>::with_first_first_raw_hash_set_iterator_i8(
            raw_hash_set_2::begin_mut(&raw mut dictionary_set.base),
            raw_hash_set_2::end_mut(&raw mut dictionary_set.base),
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
                        *optional::deref_mut(&raw mut dict_entry),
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
                        *optional::deref_mut(&raw mut dict_entry),
                    );
                }
                i += 1;
            }
        }
        *ret = vector::with_first_first_2_raw_hash_set_iterators(
            raw_hash_set_2::begin_mut::<u8>(&raw mut dictionary_set.base),
            raw_hash_set_2::end_mut::<u8>(&raw mut dictionary_set.base),
        );
    }

    /// Returns the matched other-side of a comparison pair:
    ///    val = 5, for comparison pair [5, 10], returns 10.
    ///    if no match, returns std::nullopt.
    #[inline]
    pub unsafe fn get_matching_integer_dictionary_entry_i8(this: *const Self, val: i8, idx: usize) -> optional<i8> {
        let mut result = optional::<i8>::from_nullopt_t_nullopt_t(NULLOPT);
        if (*array::index(&raw const (*this).table, idx)).lhs as i8 == val {
            result = optional::from_value((*array::index(&raw const (*this).table, idx)).rhs as i8);
        } else if (*array::index(&raw const (*this).table, idx)).rhs as i8 == val {
            result = optional::from_value((*array::index(&raw const (*this).table, idx)).lhs as i8);
        }
        result
    }

    #[inline]
    pub unsafe fn get_matching_integer_dictionary_entry_u8(this: *const Self, val: u8, idx: usize) -> optional<u8> {
        let mut result = optional::<u8>::from_nullopt_t_nullopt_t(NULLOPT);
        if (*array::index(&raw const (*this).table, idx)).lhs == val {
            result = optional::from_value((*array::index(&raw const (*this).table, idx)).rhs);
        } else if (*array::index(&raw const (*this).table, idx)).rhs == val {
            result = optional::from_value((*array::index(&raw const (*this).table, idx)).lhs);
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
            if *optional::deref_mut(&raw mut result) < min || *optional::deref_mut(&raw mut result) > max {
                optional::assign(&raw mut result, NULLOPT);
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
            if *optional::deref_mut(&raw mut result) < min || *optional::deref_mut(&raw mut result) > max {
                optional::assign(&raw mut result, NULLOPT);
            }
        }
        result
    }

    #[inline]
    pub unsafe fn get_random_side_i8(this: *const Self, prng: BitGenRef, idx: usize, min: i8, max: i8) -> optional<i8> {
        let mut result = optional::<i8>::from_nullopt_t_nullopt_t(NULLOPT);
        let entry = array::index(&raw const (*this).table, idx);
        if random_bool(prng) {
            let val = (*entry).lhs as i8;
            if min <= val && val <= max {
                result = optional::from_value_ref(val);
            }
        } else {
            let val = (*entry).rhs as i8;
            if min <= val && val <= max {
                result = optional::from_value_ref(val);
            }
        }
        result
    }

    #[inline]
    pub unsafe fn get_random_side_u8(this: *const Self, prng: BitGenRef, idx: usize, min: u8, max: u8) -> optional<u8> {
        let mut result = optional::<u8>::from_nullopt_t_nullopt_t(NULLOPT);
        let entry = array::index(&raw const (*this).table, idx);
        if random_bool(prng) {
            let val = (*entry).lhs;
            if min <= val && val <= max {
                result = optional::from_value_ref(val);
            }
        } else {
            let val = (*entry).rhs;
            if min <= val && val <= max {
                result = optional::from_value_ref(val);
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
                    raw_hash_set_2::insert_0::<_, (), ()>(
                        &raw mut dictionary_set.base,
                        optional::deref_mut(&raw mut dict_entry),
                    );
                }
                i += 1;
            }
        } else {
            let mut i: usize = 0;
            while i < Self::get_size::<{ Self::TABLE_SIZE }>(this) {
                let mut dict_entry = Self::get_matching_integer_dictionary_entry_with_min_i32(this, val, i, min, max);
                if dict_entry.base.base.base.base.base.has_value() {
                    raw_hash_set_2::insert_0::<_, (), ()>(
                        &raw mut dictionary_set.base,
                        optional::deref_mut(&raw mut dict_entry),
                    );
                }
                i += 1;
            }
        }
        *ret = vector::<i32, allocator<i32>>::with_first_first_raw_hash_set_iterator_i32(
            raw_hash_set_2::begin_mut(&raw mut dictionary_set.base),
            raw_hash_set_2::end_mut(&raw mut dictionary_set.base),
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
                        *optional::deref_mut(&raw mut dict_entry),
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
                        *optional::deref_mut(&raw mut dict_entry),
                    );
                }
                i += 1;
            }
        }
        *ret = vector::with_first_first_2_raw_hash_set_iterators(
            raw_hash_set_2::begin_mut::<u32>(&raw mut dictionary_set.base),
            raw_hash_set_2::end_mut::<u32>(&raw mut dictionary_set.base),
        );
    }

    #[inline]
    pub unsafe fn get_matching_integer_dictionary_entry_i32(this: *const Self, val: i32, idx: usize) -> optional<i32> {
        let mut result = optional::<i32>::from_nullopt_t_nullopt_t(NULLOPT);
        if (*array::index(&raw const (*this).table, idx)).lhs as i32 == val {
            result = optional::from_value((*array::index(&raw const (*this).table, idx)).rhs as i32);
        } else if (*array::index(&raw const (*this).table, idx)).rhs as i32 == val {
            result = optional::from_value((*array::index(&raw const (*this).table, idx)).lhs as i32);
        }
        result
    }

    #[inline]
    pub unsafe fn get_matching_integer_dictionary_entry_u32(this: *const Self, val: u32, idx: usize) -> optional<u32> {
        let mut result = optional::<u32>::from_nullopt_t_u32(NULLOPT);
        if (*array::index(&raw const (*this).table, idx)).lhs == val {
            result = optional::from_value((*array::index(&raw const (*this).table, idx)).rhs);
        } else if (*array::index(&raw const (*this).table, idx)).rhs == val {
            result = optional::from_value((*array::index(&raw const (*this).table, idx)).lhs);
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
            if *optional::deref_mut(&raw mut result) < min || *optional::deref_mut(&raw mut result) > max {
                optional::assign(&raw mut result, NULLOPT);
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
            if *optional::deref_mut(&raw mut result) < min || *optional::deref_mut(&raw mut result) > max {
                optional::assign(&raw mut result, NULLOPT);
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
        let entry = array::index(&raw const (*this).table, idx);
        if random_bool(prng) {
            let val = (*entry).lhs as i32;
            if min <= val && val <= max {
                result = optional::from_value_ref(val);
            }
        } else {
            let val = (*entry).rhs as i32;
            if min <= val && val <= max {
                result = optional::from_value_ref(val);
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
        let entry = array::index(&raw const (*this).table, idx);
        if random_bool(prng) {
            let val = (*entry).lhs;
            if min <= val && val <= max {
                result = optional::from_value_ref(val);
            }
        } else {
            let val = (*entry).rhs;
            if min <= val && val <= max {
                result = optional::from_value_ref(val);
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
                        *optional::deref_mut(&raw mut dict_entry),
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
                        *optional::deref_mut(&raw mut dict_entry),
                    );
                }
                i += 1;
            }
        }
        *ret = vector::with_first_first_2_raw_hash_set_iterators(
            raw_hash_set_2::begin_mut::<u16>(&raw mut dictionary_set.base),
            raw_hash_set_2::end_mut::<u16>(&raw mut dictionary_set.base),
        );
    }

    #[inline]
    pub unsafe fn get_matching_integer_dictionary_entry_u16(this: *const Self, val: u16, idx: usize) -> optional<u16> {
        let mut result = optional::<u16>::from_nullopt_t_u16(NULLOPT);
        if (*array::index(&raw const (*this).table, idx)).lhs == val {
            result = optional::from_value((*array::index(&raw const (*this).table, idx)).rhs);
        } else if (*array::index(&raw const (*this).table, idx)).rhs == val {
            result = optional::from_value((*array::index(&raw const (*this).table, idx)).lhs);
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
            if *optional::deref_mut(&raw mut result) < min || *optional::deref_mut(&raw mut result) > max {
                optional::assign(&raw mut result, NULLOPT);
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
        let entry = array::index(&raw const (*this).table, idx);
        if random_bool(prng) {
            let val = (*entry).lhs;
            if min <= val && val <= max {
                result = optional::from_value_ref(val);
            }
        } else {
            let val = (*entry).rhs;
            if min <= val && val <= max {
                result = optional::from_value_ref(val);
            }
        }
        result
    }
}

impl<T: Copy, const N: usize> TableOfRecentCompares<T, N> {
    #[inline]
    pub unsafe fn get_table(this: *const Self) -> *const array<CompareEntry<T>, N> { &raw const (*this).table }

    #[inline]
    pub unsafe fn get_size<const M: usize>(this: *const Self) -> usize {
        if (*this).compact { (*this).insert_index } else { M }
    }

    #[inline]
    pub unsafe fn get_random_offset<const M: usize>(this: *const Self, prng: BitGenRef) -> usize {
        let size = Self::get_size::<M>(this);
        if size == 0 { 0 } else { choose_offset(size, prng) }
    }

    #[inline]
    pub unsafe fn get_random_entry<const M: usize>(this: *const Self, prng: BitGenRef) -> CompareEntry<T> {
        *array::index(&raw const (*this).table, Self::get_random_offset::<M>(this, prng))
    }
}

rt::forward!(TableOfRecentCompares<u8, 4096> as GetMatchingIntegerDictionaryEntries<i8>: get_matching_integer_dictionary_entries(ret: *mut vector<i8, allocator<i8>>, this: *const Self, val: i8, min: i8, max: i8) = Self::get_matching_integer_dictionary_entries_i8);
rt::forward!(TableOfRecentCompares<u8, 4096> as GetMatchingIntegerDictionaryEntries<u8>: get_matching_integer_dictionary_entries(ret: *mut vector<u8, allocator<u8>>, this: *const Self, val: u8, min: u8, max: u8) = Self::get_matching_integer_dictionary_entries_u8);
rt::forward!(TableOfRecentCompares<u32, 1024> as GetMatchingIntegerDictionaryEntries<i32>: get_matching_integer_dictionary_entries(ret: *mut vector<i32, allocator<i32>>, this: *const Self, val: i32, min: i32, max: i32) = Self::get_matching_integer_dictionary_entries_i32);
rt::forward!(TableOfRecentCompares<u32, 1024> as GetMatchingIntegerDictionaryEntries<u32>: get_matching_integer_dictionary_entries(ret: *mut vector<u32, allocator<u32>>, this: *const Self, val: u32, min: u32, max: u32) = Self::get_matching_integer_dictionary_entries_u32);
rt::forward!(TableOfRecentCompares<u16, 2048> as GetMatchingIntegerDictionaryEntries<u16>: get_matching_integer_dictionary_entries(ret: *mut vector<u16, allocator<u16>>, this: *const Self, val: u16, min: u16, max: u16) = Self::get_matching_integer_dictionary_entries_u16);
rt::forward!(TableOfRecentCompares<u8, 4096> as GetMatchingIntegerDictionaryEntry<i8>: get_matching_integer_dictionary_entry(this: *const Self, val: i8, idx: usize, min: i8, max: i8) -> optional<i8> = Self::get_matching_integer_dictionary_entry_with_min_i8);
rt::forward!(TableOfRecentCompares<u8, 4096> as GetMatchingIntegerDictionaryEntry<u8>: get_matching_integer_dictionary_entry(this: *const Self, val: u8, idx: usize, min: u8, max: u8) -> optional<u8> = Self::get_matching_integer_dictionary_entry_with_min_u8);
rt::forward!(TableOfRecentCompares<u32, 1024> as GetMatchingIntegerDictionaryEntry<i32>: get_matching_integer_dictionary_entry(this: *const Self, val: i32, idx: usize, min: i32, max: i32) -> optional<i32> = Self::get_matching_integer_dictionary_entry_with_min_i32);
rt::forward!(TableOfRecentCompares<u32, 1024> as GetMatchingIntegerDictionaryEntry<u32>: get_matching_integer_dictionary_entry(this: *const Self, val: u32, idx: usize, min: u32, max: u32) -> optional<u32> = Self::get_matching_integer_dictionary_entry_with_min_u32);
rt::forward!(TableOfRecentCompares<u16, 2048> as GetMatchingIntegerDictionaryEntry<u16>: get_matching_integer_dictionary_entry(this: *const Self, val: u16, idx: usize, min: u16, max: u16) -> optional<u16> = Self::get_matching_integer_dictionary_entry_with_min_u16);
rt::forward!(TableOfRecentCompares<u8, 4096> as GetRandomSide<i8>: get_random_side(this: *const Self, prng: BitGenRef, idx: usize, min: i8, max: i8) -> optional<i8> = Self::get_random_side_i8);
rt::forward!(TableOfRecentCompares<u8, 4096> as GetRandomSide<u8>: get_random_side(this: *const Self, prng: BitGenRef, idx: usize, min: u8, max: u8) -> optional<u8> = Self::get_random_side_u8);
rt::forward!(TableOfRecentCompares<u32, 1024> as GetRandomSide<i32>: get_random_side(this: *const Self, prng: BitGenRef, idx: usize, min: i32, max: i32) -> optional<i32> = Self::get_random_side_i32);
rt::forward!(TableOfRecentCompares<u32, 1024> as GetRandomSide<u32>: get_random_side(this: *const Self, prng: BitGenRef, idx: usize, min: u32, max: u32) -> optional<u32> = Self::get_random_side_u32);
rt::forward!(TableOfRecentCompares<u16, 2048> as GetRandomSide<u16>: get_random_side(this: *const Self, prng: BitGenRef, idx: usize, min: u16, max: u16) -> optional<u16> = Self::get_random_side_u16);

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
    pub insert_index: usize,
    pub compact: bool,
    pub table: array<ComparedBufferEntry, 128>,
}

/// Align the buffer to make sure deferencing reinterpret_cast buf1/buf2
/// can read the expected value.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ComparedBufferEntry {
    pub buf_size: usize,
    pub buf1: array<u8, 128>,
    pub buf2: array<u8, 128>,
}

impl TableOfRecentlyComparedBuffers {
    // Use mask to calculate modulo, avoid % overflow.

    pub const TABLE_SIZE: usize = 128;

    /// Returns entries from the table that were compared to `val`.
    #[inline]
    pub unsafe fn get_matching_container_dictionary_entries<ContainerT: Copy>(
        ret: *mut vector<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>,
        this: *const Self,
        val: *const ContainerT,
    ) where
        VectorConstructTransaction<
            DictionaryEntry<ContainerT>,
            allocator<DictionaryEntry<ContainerT>>,
            vector<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>,
        >: rt::Destroy,
        flat_hash_set<
            DictionaryEntry<ContainerT>,
            Hash<DictionaryEntry<ContainerT>>,
            equal_to<DictionaryEntry<ContainerT>>,
            allocator<DictionaryEntry<ContainerT>>,
            raw_hash_set_2<FlatHashSetPolicy<DictionaryEntry<ContainerT>>>,
        >: rt::Destroy,
        vector<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>: rt::Destroy,
        Self: GetMatchingContainerDictionaryEntries<ContainerT>,
        raw_hash_set_2<FlatHashSetPolicy<DictionaryEntry<ContainerT>>>: FindOrPrepareInsertSmallString<ContainerT>,
        HashWithSeed: container_memory::Hash<
                DictionaryEntry<ContainerT>,
                *const DictionaryEntry<ContainerT>,
                Hash<DictionaryEntry<ContainerT>>,
            >,
        *const DictionaryEntry<ContainerT>: Eq<ContainerT>,
        FlatHashSetPolicy<DictionaryEntry<ContainerT>>: Value,
        FunctionRef<unsafe fn(usize, usize) -> usize>: New<
                *mut HashKey<
                    Hash<DictionaryEntry<ContainerT>>,
                    DictionaryEntry<ContainerT>,
                    true,
                    0,
                    *const DictionaryEntry<ContainerT>,
                >,
                HashKey<
                    Hash<DictionaryEntry<ContainerT>>,
                    DictionaryEntry<ContainerT>,
                    true,
                    0,
                    *const DictionaryEntry<ContainerT>,
                >,
            >,
        DictionaryEntry<ContainerT>: NewWithZone<*const DictionaryEntry<ContainerT>, (), false, (), (), false>,
    {
        rt::scoped!(
            flat_hash_set<
                DictionaryEntry<ContainerT>,
                Hash<DictionaryEntry<ContainerT>>,
                equal_to<DictionaryEntry<ContainerT>>,
                allocator<DictionaryEntry<ContainerT>>,
                raw_hash_set_2<FlatHashSetPolicy<DictionaryEntry<ContainerT>>>,
            >,
            dictionary = flat_hash_set::<
                DictionaryEntry<ContainerT>,
                Hash<DictionaryEntry<ContainerT>>,
                equal_to<DictionaryEntry<ContainerT>>,
                allocator<DictionaryEntry<ContainerT>>,
                raw_hash_set_2<FlatHashSetPolicy<DictionaryEntry<ContainerT>>>,
            >::new_2()
        );
        let mut i: usize = 0;
        while i < Self::get_size(this) {
            {
                let table_entry = array::index(&raw const (*this).table, i);
                let mut dict_entries =
                    rt::room::<vector<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>>();
                <Self as GetMatchingContainerDictionaryEntries<ContainerT>>::get_matching_container_dictionary_entries(
                    &raw mut dict_entries,
                    val,
                    array::data(&raw const (*table_entry).buf1),
                    array::data(&raw const (*table_entry).buf2),
                    (*table_entry).buf_size,
                );
                let _dict_entries = rt::guard(&raw mut dict_entries);
                raw_hash_set_2::insert_with_last(
                    &raw mut dictionary.base,
                    vector::begin(&raw const dict_entries),
                    vector::end(&raw const dict_entries),
                );
            }
            i += 1;
        }
        *ret = vector::<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>::with_first_first_2_raw_hash_set_iterators_2(raw_hash_set_2::begin_mut::<DictionaryEntry<ContainerT>>(&raw mut dictionary.base), raw_hash_set_2::end_mut::<DictionaryEntry<ContainerT>>(&raw mut dictionary.base));
    }

    #[inline]
    pub unsafe fn get_matching_container_dictionary_entries_with_buf1<ContainerT: Copy, T: Copy, const N: usize>(
        ret: *mut vector<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>,
        val: *const ContainerT,
        buf1: *const u8,
        buf2: *const u8,
        buf_size: usize,
    ) where
        ContainerT: rt::Destroy
            + Size
            + Begin<*const ContainerT, __wrap_iter<*const T>>
            + End<*const ContainerT, __wrap_iter<*const T>>
            + v8_maybe::New
            + Dtor<(), (), (), 0, 0, 0>
            + NewWithZone<*mut ContainerT, (), false, (), (), false>,
        __split_buffer<DictionaryEntry<ContainerT>>: rt::Destroy,
        vector<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>: rt::Destroy,
        DictionaryEntry<ContainerT>: rt::Destroy,
        __equal_to: CallWithLhs<T, T, bool, T, T>,
        back_insert_iterator<ContainerT>: Assign<T>,
    {
        let val_size = <ContainerT as Size>::size(val).wrapping_mul(size_of::<T>());
        // Filter out some impossible to match cases.
        if (buf_size & N) != 0 || val_size < buf_size || buf_size == 0 {
            *ret = vector::new();
            return;
        }
        let get_offsets = move |ret: *mut vector<usize, allocator<usize>>, s: *const u8, size: usize| {
            *ret = vector::new();
            let _offsets = rt::guard(ret);
            let mut it = <ContainerT as Begin<*const ContainerT, __wrap_iter<*const T>>>::begin(val);
            while !{
                it = search(
                    it,
                    <ContainerT as End<*const ContainerT, __wrap_iter<*const T>>>::end(val),
                    s as *const T,
                    s.add(size) as *const T,
                );
                let p = &raw mut it as *const __wrap_iter<*const T>;
                let a = <ContainerT as End<*const ContainerT, __wrap_iter<*const T>>>::end(val);
                eq_wrap_iter_wrap_iter(*p, a)
            } {
                vector::<usize, allocator<usize>>::push_back_usize(
                    ret,
                    sub_wrap_iter(it, <ContainerT as Begin<*const ContainerT, __wrap_iter<*const T>>>::begin(val))
                        as usize,
                );
                __wrap_iter::<*const T>::inc(&raw mut it);
            }
            core::mem::forget(_offsets);
        };
        *ret = vector::new();
        let _entries = rt::guard(ret);
        {
            let mut range = rt::room!(vector<usize, allocator<usize>>);
            get_offsets(&raw mut range, buf1, buf_size);
            let _range = rt::guard(&raw mut range);
            for offset in rt::values(vector::begin_mut(&raw mut range).__i, vector::end_mut(&raw mut range).__i) {
                {
                    rt::temp!(t, DictionaryEntry<ContainerT>);
                    let v = t.p();
                    (*v).position_hint = optional::from_value_2(offset);
                    Self::make_container::<_, T>(&raw mut (*v).value, buf2, buf_size);
                    vector::<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>::push_back_move_5(
                        ret,
                        t.live(),
                    );
                }
            }
        }
        {
            let mut range = rt::room!(vector<usize, allocator<usize>>);
            get_offsets(&raw mut range, buf2, buf_size);
            let _range = rt::guard(&raw mut range);
            for offset in rt::values(vector::begin_mut(&raw mut range).__i, vector::end_mut(&raw mut range).__i) {
                {
                    rt::temp!(t, DictionaryEntry<ContainerT>);
                    let v = t.p();
                    (*v).position_hint = optional::from_value_2(offset);
                    Self::make_container::<_, T>(&raw mut (*v).value, buf1, buf_size);
                    vector::<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>::push_back_move_5(
                        ret,
                        t.live(),
                    );
                }
            }
        }
        core::mem::forget(_entries);
    }

    #[inline]
    pub unsafe fn get_random_side<ContainerT: Copy, const N: usize, T: Copy>(
        ret: *mut optional_2<
            DictionaryEntry<ContainerT>,
            __optional_move_base<DictionaryEntry<ContainerT>, __optional_destruct_base<DictionaryEntry<ContainerT>>>,
        >,
        prng: BitGenRef,
        buf1: *const u8,
        buf2: *const u8,
        buf_size: usize,
    ) where
        DictionaryEntry<ContainerT>: rt::Destroy,
        Self: MakeContainer<ContainerT, T>,
        ContainerT: NewWithZone<*mut ContainerT, (), false, (), (), false>,
    {
        if (buf_size & N) != 0 || buf_size == 0 {
            *ret = optional_2::from_nullopt_t(NULLOPT);
            return;
        }
        if random_bool(prng) {
            *ret = {
                rt::temp!(t, DictionaryEntry<ContainerT>);
                let v = t.p();
                (*v).position_hint = optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT);
                <Self as MakeContainer<ContainerT, T>>::make_container(&raw mut (*v).value, buf1, buf_size);
                optional_2::<
                    DictionaryEntry<ContainerT>,
                    __optional_move_base<
                        DictionaryEntry<ContainerT>,
                        __optional_destruct_base<DictionaryEntry<ContainerT>>,
                    >,
                >::from_value(t.live())
            };
        } else {
            *ret = {
                rt::temp!(t, DictionaryEntry<ContainerT>);
                let v = t.p();
                (*v).position_hint = optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT);
                <Self as MakeContainer<ContainerT, T>>::make_container(&raw mut (*v).value, buf2, buf_size);
                optional_2::<
                    DictionaryEntry<ContainerT>,
                    __optional_move_base<
                        DictionaryEntry<ContainerT>,
                        __optional_destruct_base<DictionaryEntry<ContainerT>>,
                    >,
                >::from_value(t.live())
            };
        }
    }

    #[inline]
    pub unsafe fn make_container<ContainerT: Copy, T: Copy>(ret: *mut ContainerT, buf: *const u8, buf_size: usize)
    where
        ContainerT: rt::Destroy + v8_maybe::New,
        back_insert_iterator<ContainerT>: Assign<T>,
    {
        *ret = <ContainerT as v8_maybe::New>::new();
        let _result = rt::guard(ret);
        copy_2(buf as *const T, buf.add(buf_size) as *const T, back_inserter(ret));
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn get_matching_container_dictionary_entries_with_buf1_u8(
        ret: *mut VectorU8DictionaryEntry,
        val: *const vector<u8, allocator<u8>>,
        buf1: *const u8,
        buf2: *const u8,
        buf_size: usize,
    ) {
        let val_size = vector::size(val).wrapping_mul(size_of::<u8>());
        // Filter out some impossible to match cases.
        if (buf_size & BUF_SIZE_VALUE_MASK_U8) != 0 || val_size < buf_size || buf_size == 0 {
            *ret = VectorU8DictionaryEntry::new();
            return;
        }
        let get_offsets = move |ret: *mut vector<usize, allocator<usize>>, s: *const u8, size: usize| {
            *ret = vector::new();
            let _offsets = rt::guard(ret);
            let mut it = vector::begin(val);
            while !{
                it = search(it, vector::end(val), s, s.add(size));
                let p = &raw mut it as *const __wrap_iter<*const u8>;
                let a = vector::end(val);
                eq_wrap_iter_wrap_iter(*p, a)
            } {
                vector::<usize, allocator<usize>>::push_back_usize(ret, sub_wrap_iter(it, vector::begin(val)) as usize);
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
            for offset in rt::values(vector::begin_mut(&raw mut range).__i, vector::end_mut(&raw mut range).__i) {
                {
                    rt::temp!(t, DictionaryEntry<vector<u8, allocator<u8>>>);
                    let v = t.p();
                    (*v).position_hint = optional::from_value_2(offset);
                    Self::make_container_u8(&raw mut (*v).value, buf2, buf_size);
                    VectorU8DictionaryEntry::push_back_move_5(ret, t.live());
                }
            }
        }
        {
            let mut range = rt::room!(vector<usize, allocator<usize>>);
            get_offsets(&raw mut range, buf2, buf_size);
            let _range = rt::guard(&raw mut range);
            for offset in rt::values(vector::begin_mut(&raw mut range).__i, vector::end_mut(&raw mut range).__i) {
                {
                    rt::temp!(t, DictionaryEntry<vector<u8, allocator<u8>>>);
                    let v = t.p();
                    (*v).position_hint = optional::from_value_2(offset);
                    Self::make_container_u8(&raw mut (*v).value, buf1, buf_size);
                    VectorU8DictionaryEntry::push_back_move_5(ret, t.live());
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

impl TableOfRecentlyComparedBuffers {
    #[inline]
    pub unsafe fn get_size(this: *const Self) -> usize {
        if (*this).compact { (*this).insert_index } else { Self::TABLE_SIZE }
    }

    #[inline]
    pub unsafe fn get_random_offset(this: *const Self, prng: BitGenRef) -> usize {
        let size = Self::get_size(this);
        if size == 0 { 0 } else { choose_offset(size, prng) }
    }

    #[inline]
    pub unsafe fn get_random_entry(this: *const Self, prng: BitGenRef) -> *const ComparedBufferEntry {
        array::index(&raw const (*this).table, Self::get_random_offset(this, prng))
    }
}

pub const BUF_SIZE_VALUE_MASK_I32_2: usize = size_of::<i32>() - 1;

pub const BUF_SIZE_VALUE_MASK_STRING_2: usize = size_of::<i8>() - 1;

pub const BUF_SIZE_VALUE_MASK_U16_2: usize = size_of::<u16>() - 1;

pub const BUF_SIZE_VALUE_MASK_U8_2: usize = size_of::<u8>() - 1;

impl TableOfRecentlyComparedBuffers {
    #[inline]
    pub unsafe fn make_container_u8(ret: *mut vector<u8, allocator<u8>>, buf: *const u8, buf_size: usize) {
        *ret = vector::new();
        let _result = rt::guard(ret);
        copy_2(buf, buf.add(buf_size), back_inserter(ret));
        core::mem::forget(_result);
    }
}

pub trait GetMatchingContainerDictionaryEntries<ContainerT>: Sized {
    unsafe fn get_matching_container_dictionary_entries(
        ret: *mut vector<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>,
        val: *const ContainerT,
        buf1: *const u8,
        buf2: *const u8,
        buf_size: usize,
    );
}

rt::forward!(TableOfRecentlyComparedBuffers as GetMatchingContainerDictionaryEntries<string>: get_matching_container_dictionary_entries(ret: *mut VectorStringDictionaryEntry, val: *const string, buf1: *const u8, buf2: *const u8, buf_size: usize) = Self::get_matching_container_dictionary_entries_with_buf1::<string, i8, { BUF_SIZE_VALUE_MASK_STRING }>);
rt::forward!(TableOfRecentlyComparedBuffers as GetMatchingContainerDictionaryEntries<vector<i32, allocator<i32>>>: get_matching_container_dictionary_entries(ret: *mut VectorI32DictionaryEntry, val: *const vector<i32, allocator<i32>>, buf1: *const u8, buf2: *const u8, buf_size: usize) = Self::get_matching_container_dictionary_entries_with_buf1::<vector<i32, allocator<i32>>, i32, { BUF_SIZE_VALUE_MASK_I32 }>);
rt::forward!(TableOfRecentlyComparedBuffers as GetMatchingContainerDictionaryEntries<vector<u16, allocator<u16>>>: get_matching_container_dictionary_entries(ret: *mut VectorU16DictionaryEntry, val: *const vector<u16, allocator<u16>>, buf1: *const u8, buf2: *const u8, buf_size: usize) = Self::get_matching_container_dictionary_entries_with_buf1::<vector<u16, allocator<u16>>, u16, { BUF_SIZE_VALUE_MASK_U16 }>);
rt::forward!(TableOfRecentlyComparedBuffers as GetMatchingContainerDictionaryEntries<vector<u8, allocator<u8>>>: get_matching_container_dictionary_entries(ret: *mut VectorU8DictionaryEntry, val: *const vector<u8, allocator<u8>>, buf1: *const u8, buf2: *const u8, buf_size: usize) = Self::get_matching_container_dictionary_entries_with_buf1_u8);

pub trait MakeContainer<ContainerT, T>: Sized {
    unsafe fn make_container(ret: *mut ContainerT, buf: *const u8, buf_size: usize);
}

rt::forward!(TableOfRecentlyComparedBuffers as MakeContainer<string, i8>: make_container(ret: *mut string, buf: *const u8, buf_size: usize) = Self::make_container::<string, i8>);
rt::forward!(TableOfRecentlyComparedBuffers as MakeContainer<vector<i32, allocator<i32>>, i32>: make_container(ret: *mut vector<i32, allocator<i32>>, buf: *const u8, buf_size: usize) = Self::make_container::<vector<i32, allocator<i32>>, i32>);
rt::forward!(TableOfRecentlyComparedBuffers as MakeContainer<vector<u16, allocator<u16>>, u16>: make_container(ret: *mut vector<u16, allocator<u16>>, buf: *const u8, buf_size: usize) = Self::make_container::<vector<u16, allocator<u16>>, u16>);
rt::forward!(TableOfRecentlyComparedBuffers as MakeContainer<vector<u8, allocator<u8>>, u8>: make_container(ret: *mut vector<u8, allocator<u8>>, buf: *const u8, buf_size: usize) = Self::make_container_u8);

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

rt::forward!(TablesOfRecentCompares as Get<u8, 4096, 1>: get(this: *const Self) -> *const TableOfRecentCompares<u8, 4096> = Self::get_1);
rt::forward!(TablesOfRecentCompares as Get<u16, 2048, 2>: get(this: *const Self) -> *const TableOfRecentCompares<u16, 2048> = Self::get_2);
rt::forward!(TablesOfRecentCompares as Get<u32, 1024, 4>: get(this: *const Self) -> *const TableOfRecentCompares<u32, 1024> = Self::get_4);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntegerDictionary<T> {
    pub dictionary: vector<T, allocator<T>>,
}

impl<T: Copy> IntegerDictionary<T> {
    #[inline]
    pub unsafe fn new() -> Self { Self { dictionary: vector::new() } }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    {
        Self { dictionary: vector::new_copy(&raw const (*other).dictionary) }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self { dictionary: vector::new_move(&raw mut (*other).dictionary) }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { vector::destroy(&raw mut (*this).dictionary); }

    #[inline]
    pub unsafe fn match_entries_from_table_of_recent_compares<U: Copy, const N: usize, const M: i32>(
        this: *mut Self,
        val: T,
        torc: *const TablesOfRecentCompares,
        min: T,
        max: T,
    ) where
        vector<T, allocator<T>>: rt::Destroy,
        TableOfRecentCompares<U, N>: GetMatchingIntegerDictionaryEntries<T>,
        TablesOfRecentCompares: Get<U, N, M>,
    {
        {
            rt::temp!(t, vector<T, allocator<T>>);
            <TableOfRecentCompares<U, N> as GetMatchingIntegerDictionaryEntries<T>>::get_matching_integer_dictionary_entries(t.p(), <TablesOfRecentCompares as Get<U, N, M>>::get(torc), val, min, max);
            vector::assign_move(&raw mut (*this).dictionary, t.live());
        }
    }

    #[inline]
    pub unsafe fn add_entry(this: *mut Self, val: T)
    where
        __split_buffer<T>: rt::Destroy,
    {
        vector::push_back_copy(&raw mut (*this).dictionary, val);
    }

    #[inline]
    pub unsafe fn is_empty(this: *const Self) -> bool { vector::empty(&raw const (*this).dictionary) }

    #[inline]
    pub unsafe fn get_random_saved_entry(this: *const Self, prng: BitGenRef) -> T {
        *vector::index(&raw const (*this).dictionary, choose_offset(vector::size(&raw const (*this).dictionary), prng))
    }

    #[inline]
    pub unsafe fn get_random_torc_entry<U: Copy, const N: usize, const M: i32, const K: usize>(
        val: T,
        prng: BitGenRef,
        torc: *const TablesOfRecentCompares,
        min: T,
        max: T,
    ) -> optional<T>
    where
        TablesOfRecentCompares: Get<U, N, M>,
        TableOfRecentCompares<U, N>: GetMatchingIntegerDictionaryEntry<T> + GetRandomSide<T>,
    {
        let table = <TablesOfRecentCompares as Get<U, N, M>>::get(torc);
        let random_offset = TableOfRecentCompares::get_random_offset::<K>(table, prng);
        let mut result = <TableOfRecentCompares<U, N> as GetMatchingIntegerDictionaryEntry<T>>::get_matching_integer_dictionary_entry(table, val, random_offset, min, max);
        if !result.base.base.base.base.base.has_value() {
            result = <TableOfRecentCompares<U, N> as GetRandomSide<T>>::get_random_side(
                table,
                prng,
                random_offset,
                min,
                max,
            );
        }
        result
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { vector::size(&raw const (*this).dictionary) }
}

impl IntegerDictionary<u32> {
    #[inline]
    pub unsafe fn new_copy_u32(other: *const Self) -> Self {
        Self { dictionary: vector::<u32, allocator<u32>>::new_copy_u32(&raw const (*other).dictionary) }
    }

    #[inline]
    pub unsafe fn add_entry_u32(this: *mut Self, val: u32) {
        vector::<u32, allocator<u32>>::push_back_copy_u32(&raw mut (*this).dictionary, val);
    }

    #[inline]
    pub unsafe fn get_random_saved_entry_u32(this: *const Self, prng: BitGenRef) -> u32 {
        *vector::<u32, allocator<u32>>::index_u32(
            &raw const (*this).dictionary,
            choose_offset(vector::<u32, allocator<u32>>::size_u32(&raw const (*this).dictionary), prng),
        )
    }

    #[inline]
    pub unsafe fn size_u32(this: *const Self) -> usize {
        vector::<u32, allocator<u32>>::size_u32(&raw const (*this).dictionary)
    }
}

pub trait GetMatchingIntegerDictionaryEntries<ValueType>: Sized {
    unsafe fn get_matching_integer_dictionary_entries(
        ret: *mut vector<ValueType, allocator<ValueType>>,
        this: *const Self,
        val: ValueType,
        min: ValueType,
        max: ValueType,
    );
}

pub trait Get<T, const N: usize, const I: i32>: Sized {
    unsafe fn get(this: *const TablesOfRecentCompares) -> *const TableOfRecentCompares<T, N>;
}

rt::forward!(IntegerDictionary<i8> as GetRandomSavedEntry<i8>: get_random_saved_entry(this: *const Self, prng: BitGenRef) -> i8 = Self::get_random_saved_entry);
rt::forward!(IntegerDictionary<i32> as GetRandomSavedEntry<i32>: get_random_saved_entry(this: *const Self, prng: BitGenRef) -> i32 = Self::get_random_saved_entry);
rt::forward!(IntegerDictionary<u8> as GetRandomSavedEntry<u8>: get_random_saved_entry(this: *const Self, prng: BitGenRef) -> u8 = Self::get_random_saved_entry);
rt::forward!(IntegerDictionary<u16> as GetRandomSavedEntry<u16>: get_random_saved_entry(this: *const Self, prng: BitGenRef) -> u16 = Self::get_random_saved_entry);
rt::forward!(IntegerDictionary<u32> as GetRandomSavedEntry<u32>: get_random_saved_entry(this: *const Self, prng: BitGenRef) -> u32 = Self::get_random_saved_entry_u32);

pub trait GetMatchingIntegerDictionaryEntry<ValueType>: Sized {
    unsafe fn get_matching_integer_dictionary_entry(
        this: *const Self,
        val: ValueType,
        idx: usize,
        min: ValueType,
        max: ValueType,
    ) -> optional<ValueType>;
}

pub trait GetRandomSide<ValueType>: Sized {
    unsafe fn get_random_side(
        this: *const Self,
        prng: BitGenRef,
        idx: usize,
        min: ValueType,
        max: ValueType,
    ) -> optional<ValueType>;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainerDictionary<ContainerT> {
    pub dictionary: vector<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>,
}

impl<ContainerT: Copy> ContainerDictionary<ContainerT> {
    #[inline]
    pub unsafe fn new() -> Self { Self { dictionary: vector::new() } }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self
    where
        VectorConstructTransaction<
            DictionaryEntry<ContainerT>,
            allocator<DictionaryEntry<ContainerT>>,
            vector<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>,
        >: rt::Destroy,
        DictionaryEntry<ContainerT>: NewWithZone<*const DictionaryEntry<ContainerT>, (), false, (), (), false>,
    {
        Self {
            dictionary: vector::<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>::new_copy_vector(
                &raw const (*other).dictionary,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self { dictionary: vector::new_move(&raw mut (*other).dictionary) }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        ContainerT: Dtor<(), (), (), 0, 0, 0>,
    {
        vector::<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>::destroy_2(
            &raw mut (*this).dictionary,
        );
    }

    #[inline]
    pub unsafe fn match_entries_from_table_of_recent_compares(
        this: *mut Self,
        val: *const ContainerT,
        torc: *const TablesOfRecentCompares,
    ) where
        VectorConstructTransaction<
            DictionaryEntry<ContainerT>,
            allocator<DictionaryEntry<ContainerT>>,
            vector<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>,
        >: rt::Destroy,
        flat_hash_set<
            DictionaryEntry<ContainerT>,
            Hash<DictionaryEntry<ContainerT>>,
            equal_to<DictionaryEntry<ContainerT>>,
            allocator<DictionaryEntry<ContainerT>>,
            raw_hash_set_2<FlatHashSetPolicy<DictionaryEntry<ContainerT>>>,
        >: rt::Destroy,
        vector<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>: rt::Destroy,
        SplitBufferConstructTransaction<
            DictionaryEntry<ContainerT>,
            allocator<DictionaryEntry<ContainerT>>,
            __split_buffer<DictionaryEntry<ContainerT>>,
        >: rt::Destroy,
        __split_buffer<DictionaryEntry<ContainerT>>: rt::Destroy,
        TableOfRecentlyComparedBuffers: GetMatchingContainerDictionaryEntries<ContainerT>,
        raw_hash_set_2<FlatHashSetPolicy<DictionaryEntry<ContainerT>>>: FindOrPrepareInsertSmallString<ContainerT>,
        HashWithSeed: container_memory::Hash<
                DictionaryEntry<ContainerT>,
                *const DictionaryEntry<ContainerT>,
                Hash<DictionaryEntry<ContainerT>>,
            >,
        *const DictionaryEntry<ContainerT>: Eq<ContainerT>,
        FlatHashSetPolicy<DictionaryEntry<ContainerT>>: Value,
        FunctionRef<unsafe fn(usize, usize) -> usize>: New<
                *mut HashKey<
                    Hash<DictionaryEntry<ContainerT>>,
                    DictionaryEntry<ContainerT>,
                    true,
                    0,
                    *const DictionaryEntry<ContainerT>,
                >,
                HashKey<
                    Hash<DictionaryEntry<ContainerT>>,
                    DictionaryEntry<ContainerT>,
                    true,
                    0,
                    *const DictionaryEntry<ContainerT>,
                >,
            >,
        ContainerT: Size
            + OpAssign<*mut ContainerT, (), (), ()>
            + OpAssign<*const ContainerT, (), (), ()>
            + Dtor<(), (), (), 0, 0, 0>
            + NewWithZone<*mut ContainerT, (), false, (), (), false>,
        DictionaryEntry<ContainerT>: NewWithZone<*const DictionaryEntry<ContainerT>, (), false, (), (), false>,
    {
        {
            rt::temp!(t, vector<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>);
            TableOfRecentlyComparedBuffers::get_matching_container_dictionary_entries::<ContainerT>(
                t.p(),
                TablesOfRecentCompares::get_0(torc),
                val,
            );
            vector::<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>::assign_move_move(
                &raw mut (*this).dictionary,
                t.live(),
            );
        }
        // we also try to find entries from TableOfRecentCompares.i32/i64.
        Self::add_matching_integer_dictionary_entries_from_torc(this, val, torc);
    }

    #[inline]
    pub unsafe fn is_empty(this: *const Self) -> bool { vector::empty(&raw const (*this).dictionary) }

    #[inline]
    pub unsafe fn add_entry(this: *mut Self, val: *mut DictionaryEntry<ContainerT>)
    where
        __split_buffer<DictionaryEntry<ContainerT>>: rt::Destroy,
        ContainerT: Dtor<(), (), (), 0, 0, 0> + NewWithZone<*mut ContainerT, (), false, (), (), false>,
    {
        vector::<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>::push_back_move_5(
            &raw mut (*this).dictionary,
            val,
        );
    }

    #[inline]
    pub unsafe fn get_random_saved_entry(this: *const Self, prng: BitGenRef) -> *const DictionaryEntry<ContainerT> {
        vector::index(&raw const (*this).dictionary, choose_offset(vector::size(&raw const (*this).dictionary), prng))
    }

    #[inline]
    pub unsafe fn get_random_torc_entry<const N: usize, T: Copy>(
        ret: *mut optional_2<
            DictionaryEntry<ContainerT>,
            __optional_move_base<DictionaryEntry<ContainerT>, __optional_destruct_base<DictionaryEntry<ContainerT>>>,
        >,
        val: *const ContainerT,
        mut prng: BitGenRef,
        torc: *const TablesOfRecentCompares,
    ) where
        DictionaryEntry<ContainerT>:
            rt::Destroy + NewWithZone<*const DictionaryEntry<ContainerT>, (), false, (), (), false>,
        optional_2<
            DictionaryEntry<ContainerT>,
            __optional_move_base<DictionaryEntry<ContainerT>, __optional_destruct_base<DictionaryEntry<ContainerT>>>,
        >: rt::Destroy,
        vector<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>: rt::Destroy,
        TableOfRecentlyComparedBuffers:
            GetMatchingContainerDictionaryEntries<ContainerT> + MakeContainer<ContainerT, T>,
        ContainerT: OpAssign<*mut ContainerT, (), (), ()>
            + OpAssign<*const ContainerT, (), (), ()>
            + Dtor<(), (), (), 0, 0, 0>
            + NewWithZone<*mut ContainerT, (), false, (), (), false>,
    {
        *ret = optional_2::from_nullopt_t(NULLOPT);
        let _result = rt::guard(ret);
        // Get from mem_cmp_table or i*_cmp_table with 50/50 probability.
        if random_bool(prng) {
            let memcmp_entry =
                TableOfRecentlyComparedBuffers::get_random_entry(TablesOfRecentCompares::get_0(torc), prng);
            let mut matches = rt::room::<vector<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>>();
            <TableOfRecentlyComparedBuffers as GetMatchingContainerDictionaryEntries<ContainerT>>::get_matching_container_dictionary_entries(&raw mut matches, val, array::data(&raw const (*memcmp_entry).buf1), array::data(&raw const (*memcmp_entry).buf2), (*memcmp_entry).buf_size);
            let _matches = rt::guard(&raw mut matches);
            if !vector::empty(&raw const matches) {
                optional_2::<
                    DictionaryEntry<ContainerT>,
                    __optional_move_base<
                        DictionaryEntry<ContainerT>,
                        __optional_destruct_base<DictionaryEntry<ContainerT>>,
                    >,
                >::assign_value::<*const DictionaryEntry<ContainerT>>(
                    ret,
                    vector::index(&raw const matches, choose_offset(vector::size(&raw const matches), prng)),
                );
            } else {
                {
                    rt::temp!(
                        t,
                        optional_2<
                            DictionaryEntry<ContainerT>,
                            __optional_move_base<
                                DictionaryEntry<ContainerT>,
                                __optional_destruct_base<DictionaryEntry<ContainerT>>,
                            >,
                        >
                    );
                    TableOfRecentlyComparedBuffers::get_random_side::<ContainerT, N, T>(
                        t.p(),
                        prng,
                        array::data(&raw const (*memcmp_entry).buf1),
                        array::data(&raw const (*memcmp_entry).buf2),
                        (*memcmp_entry).buf_size,
                    );
                    optional_2::assign_move(ret, t.live());
                }
            }
        } else {
            let swap_byte_order = random_bool(prng);
            match uniform_bit_gen_ref::<i32, _>(&raw mut prng, 0, 3) {
                0 => {
                    let i32_entry = TableOfRecentCompares::get_random_entry::<
                        { TableOfRecentCompares::<u32, 1024>::TABLE_SIZE },
                    >(TablesOfRecentCompares::get_4(torc), prng);
                    let mut matches =
                        rt::room::<vector<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>>();
                    Self::get_matching_container_dictionary_entries_from_integer::<u32>(
                        &raw mut matches,
                        val,
                        i32_entry.lhs,
                        i32_entry.rhs,
                        swap_byte_order,
                    );
                    let _matches = rt::guard(&raw mut matches);
                    if !vector::empty(&raw const matches) {
                        optional_2::<
                            DictionaryEntry<ContainerT>,
                            __optional_move_base<
                                DictionaryEntry<ContainerT>,
                                __optional_destruct_base<DictionaryEntry<ContainerT>>,
                            >,
                        >::assign_value::<*const DictionaryEntry<ContainerT>>(
                            ret,
                            vector::index(&raw const matches, choose_offset(vector::size(&raw const matches), prng)),
                        );
                    }
                }
                1 => {
                    // Somewhere in the past we observe that some implicit type
                    // promotion will lead to no match found. So we try to cast 64bit
                    // types to 32bit types and find matches. Demotion is explicit so we
                    // do not consider that here.
                    let i64_entry = TableOfRecentCompares::get_random_entry::<
                        { TableOfRecentCompares::<usize, 512>::TABLE_SIZE },
                    >(TablesOfRecentCompares::get_8(torc), prng);
                    let mut matches =
                        rt::room::<vector<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>>();
                    Self::get_matching_container_dictionary_entries_from_integer_with_cast_to(
                        &raw mut matches,
                        val,
                        i64_entry.lhs,
                        i64_entry.rhs,
                        swap_byte_order,
                    );
                    let _matches = rt::guard(&raw mut matches);
                    if !vector::empty(&raw const matches) {
                        optional_2::<
                            DictionaryEntry<ContainerT>,
                            __optional_move_base<
                                DictionaryEntry<ContainerT>,
                                __optional_destruct_base<DictionaryEntry<ContainerT>>,
                            >,
                        >::assign_value::<*const DictionaryEntry<ContainerT>>(
                            ret,
                            vector::index(&raw const matches, choose_offset(vector::size(&raw const matches), prng)),
                        );
                    }
                }
                2 => {
                    let i64_entry = TableOfRecentCompares::get_random_entry::<
                        { TableOfRecentCompares::<usize, 512>::TABLE_SIZE },
                    >(TablesOfRecentCompares::get_8(torc), prng);
                    let mut matches =
                        rt::room::<vector<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>>();
                    Self::get_matching_container_dictionary_entries_from_integer::<usize>(
                        &raw mut matches,
                        val,
                        i64_entry.lhs,
                        i64_entry.rhs,
                        swap_byte_order,
                    );
                    let _matches = rt::guard(&raw mut matches);
                    if !vector::empty(&raw const matches) {
                        optional_2::<
                            DictionaryEntry<ContainerT>,
                            __optional_move_base<
                                DictionaryEntry<ContainerT>,
                                __optional_destruct_base<DictionaryEntry<ContainerT>>,
                            >,
                        >::assign_value::<*const DictionaryEntry<ContainerT>>(
                            ret,
                            vector::index(&raw const matches, choose_offset(vector::size(&raw const matches), prng)),
                        );
                    }
                }
                _ => {}
            }
        }
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { vector::size(&raw const (*this).dictionary) }

    /// Assuming the format and the system running this fuzzer has the
    /// same endian.
    #[inline]
    pub unsafe fn get_matching_container_dictionary_entries_from_integer<T: Copy>(
        ret: *mut vector<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>,
        val: *const ContainerT,
        mut lhs: T,
        mut rhs: T,
        swap_byte_order: bool,
    ) where
        T: SwapByteOrder,
        TableOfRecentlyComparedBuffers: GetMatchingContainerDictionaryEntries<ContainerT>,
    {
        if swap_byte_order {
            lhs = <T as SwapByteOrder>::swap_byte_order(lhs);
            rhs = <T as SwapByteOrder>::swap_byte_order(rhs);
        }
        <TableOfRecentlyComparedBuffers as GetMatchingContainerDictionaryEntries<ContainerT>>::get_matching_container_dictionary_entries(ret, val, &raw mut lhs as *const u8, &raw mut rhs as *const u8, size_of::<T>());
    }

    #[inline]
    pub unsafe fn get_matching_container_dictionary_entries_from_integer_with_cast_to(
        ret: *mut vector<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>,
        val: *const ContainerT,
        lhs: usize,
        rhs: usize,
        swap_byte_order: bool,
    ) where
        TableOfRecentlyComparedBuffers: GetMatchingContainerDictionaryEntries<ContainerT>,
    {
        // Ignore overflows.
        let mut lhs_cast_to = lhs as u32;
        let mut rhs_cast_to = rhs as u32;
        if swap_byte_order {
            lhs_cast_to = swap_byte_order_u32(lhs_cast_to);
            rhs_cast_to = swap_byte_order_u32(rhs_cast_to);
        }
        <TableOfRecentlyComparedBuffers as GetMatchingContainerDictionaryEntries<ContainerT>>::get_matching_container_dictionary_entries(ret, val, &raw mut lhs_cast_to as *const u8, &raw mut rhs_cast_to as *const u8, size_of::<u32>());
    }

    /// Cast integer types into byte arrays and use
    /// `GetMatchingContainerDictionaryEntry` to find matches in `val`.
    #[inline]
    pub unsafe fn add_matching_integer_dictionary_entries_from_torc(
        this: *mut Self,
        val: *const ContainerT,
        torc: *const TablesOfRecentCompares,
    ) where
        VectorConstructTransaction<
            DictionaryEntry<ContainerT>,
            allocator<DictionaryEntry<ContainerT>>,
            vector<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>,
        >: rt::Destroy,
        SplitBufferConstructTransaction<
            DictionaryEntry<ContainerT>,
            allocator<DictionaryEntry<ContainerT>>,
            __split_buffer<DictionaryEntry<ContainerT>>,
        >: rt::Destroy,
        __split_buffer<DictionaryEntry<ContainerT>>: rt::Destroy,
        vector<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>: rt::Destroy,
        ContainerT: Size
            + OpAssign<*mut ContainerT, (), (), ()>
            + OpAssign<*const ContainerT, (), (), ()>
            + Dtor<(), (), (), 0, 0, 0>
            + NewWithZone<*mut ContainerT, (), false, (), (), false>,
        TableOfRecentlyComparedBuffers: GetMatchingContainerDictionaryEntries<ContainerT>,
        DictionaryEntry<ContainerT>: NewWithZone<*const DictionaryEntry<ContainerT>, (), false, (), (), false>,
    {
        {
            let mut t = rt::room!([bool; 2]);
            *(&raw mut t as *mut bool) = false;
            *(&raw mut t as *mut bool).add(1) = true;
            let range = initializer_list::<bool>::of(&raw mut t);
            for swap_byte_order in rt::values(range.begin(), range.end()) {
                if <ContainerT as Size>::size(val) >= 4 {
                    let range_2 = TableOfRecentCompares::get_table(TablesOfRecentCompares::get_4(torc));
                    for i in rt::each(array::begin(range_2).__i, array::end(range_2).__i) {
                        let mut dict_entries_32 =
                            rt::room::<vector<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>>();
                        Self::get_matching_container_dictionary_entries_from_integer::<u32>(
                            &raw mut dict_entries_32,
                            val,
                            (*i).lhs,
                            (*i).rhs,
                            swap_byte_order,
                        );
                        let _dict_entries_32 = rt::guard(&raw mut dict_entries_32);
                        vector::<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>::insert_copy_with_last_ptr_2(&raw mut (*this).dictionary, __wrap_iter::from_ptr(vector::end_mut(&raw mut (*this).dictionary)), vector::begin(&raw const dict_entries_32), vector::end(&raw const dict_entries_32));
                    }
                    let range_3 = TableOfRecentCompares::get_table(TablesOfRecentCompares::get_8(torc));
                    for i in rt::each(array::begin(range_3).__i, array::end(range_3).__i) {
                        let mut dict_entries_32 =
                            rt::room::<vector<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>>();
                        Self::get_matching_container_dictionary_entries_from_integer_with_cast_to(
                            &raw mut dict_entries_32,
                            val,
                            (*i).lhs,
                            (*i).rhs,
                            swap_byte_order,
                        );
                        let _dict_entries_32 = rt::guard(&raw mut dict_entries_32);
                        vector::<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>::insert_copy_with_last_ptr_2(&raw mut (*this).dictionary, __wrap_iter::from_ptr(vector::end_mut(&raw mut (*this).dictionary)), vector::begin(&raw const dict_entries_32), vector::end(&raw const dict_entries_32));
                    }
                }
                if <ContainerT as Size>::size(val) >= 8 {
                    let range_2 = TableOfRecentCompares::get_table(TablesOfRecentCompares::get_8(torc));
                    for i in rt::each(array::begin(range_2).__i, array::end(range_2).__i) {
                        let mut dict_entries_64 =
                            rt::room::<vector<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>>();
                        Self::get_matching_container_dictionary_entries_from_integer::<usize>(
                            &raw mut dict_entries_64,
                            val,
                            (*i).lhs,
                            (*i).rhs,
                            swap_byte_order,
                        );
                        let _dict_entries_64 = rt::guard(&raw mut dict_entries_64);
                        vector::<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>::insert_copy_with_last_ptr_2(&raw mut (*this).dictionary, __wrap_iter::from_ptr(vector::end_mut(&raw mut (*this).dictionary)), vector::begin(&raw const dict_entries_64), vector::end(&raw const dict_entries_64));
                    }
                }
            }
        }
    }
}

pub trait SwapByteOrder: Sized {
    unsafe fn swap_byte_order(x: Self) -> Self;
}
