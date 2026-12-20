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

use crate::experimental::fuzztests::modules_fuzztest::{AssignMove, Destroy, New};
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::include::v8_local_handle::Size;
use crate::lib::string;
use crate::lib::absl::functional::function_ref;
use crate::lib::absl::functional::function_ref::FunctionRef_4;
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::absl::random::distributions::{bernoulli, uniform_bit_gen_ref};
use crate::lib::absl::random::uniform_int_distribution::uniform_int_distribution;
use crate::lib::algorithm::{__equal_to, copy, search};
use crate::lib::array::{ArrayCompareEntry1024, ArrayCompareEntry2048, ArrayCompareEntry4096, ArrayCompareEntry512, array};
use crate::lib::functional::equal_to;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{
    Assign, __wrap_iter, back_insert_iterator, back_inserter, eq_wrap_iter_wrap_iter, sub_wrap_iter,
};
use crate::lib::memory::allocator;
use crate::lib::optional::{
    AssignFrom, NULLOPT, OptionalMoveAssignBaseFalse, OptionalStringDictionaryEntry, __optional_destruct_base,
    __optional_move_base, __optional_storage_base, optional, optional_2,
};
use crate::lib::split_buffer::__split_buffer;
use crate::lib::string::basic_string;
use crate::lib::type_traits::Invoke;
use crate::lib::vector::{
    Insert_2, VectorConstructTransaction, VectorElementOfImplCorpusTypeAllocator, VectorI32Allocator,
    VectorI32VectorDictionaryEntryAllocator, VectorI8Allocator, VectorStringDictionaryEntryAllocator,
    VectorU16Allocator, VectorU16VectorDictionaryEntryAllocator, VectorU32Allocator,
    VectorU8VectorDictionaryEntryAllocator, VectorWasmType, vector,
};
use crate::src::base::small_vector::{Begin, End};
use crate::src::zone::zone_compact_set::Eq;
use crate::test_::unittests::copies::lib::optional::eq_usize;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{
    FlatHashSetPolicy, FlatHashSetU16Allocator, FlatHashSetU32Allocator, FlatHashSetU8Allocator, flat_hash_set,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{Call, HashElement, HashKey};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    EqualTo, FindOrPrepareInsertSmall_2, Value, raw_hash_set,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{Combine, Hash, HashStateBase, MixingHashState};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryEntry<ContainerT> {
    /// Index to insert this entry.
    pub position_hint: optional<usize>,
    /// Entry content.
    pub value: ContainerT,
}

impl<ContainerT: Copy> DictionaryEntry<ContainerT> {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self)
    where
        ContainerT: ConstructCopy<*const ContainerT, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        (*this).position_hint = (*p1).position_hint;
        <ContainerT as ConstructCopy<*const ContainerT, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(
            &raw mut (*this).value,
            &raw const (*p1).value,
        );
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *const Self) -> *mut Self
    where
        ContainerT: AssignMove<*const ContainerT, (), ()>,
    {
        (*this).position_hint = (*p1).position_hint;
        <ContainerT as AssignMove<*const ContainerT, (), ()>>::assign_move(
            &raw mut (*this).value,
            &raw const (*p1).value,
        );
        this
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self
    where
        ContainerT: AssignMove<*mut ContainerT, (), ()>,
    {
        (*this).position_hint = (*p1).position_hint;
        <ContainerT as AssignMove<*mut ContainerT, (), ()>>::assign_move(&raw mut (*this).value, &raw mut (*p1).value);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        ContainerT: Destroy<(), (), (), 0, 0, 0>,
    {
        <ContainerT as Destroy<(), (), (), 0, 0, 0>>::destroy(&raw mut (*this).value);
    }
}

impl DictionaryEntry<basic_string<i8>> {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        (*this).position_hint = (*p1).position_hint;
        <basic_string<i8>>::construct_move(&raw mut (*this).value, &raw mut (*p1).value);
    }
}

impl<T: Copy> DictionaryEntry<vector<T, allocator<T>>> {
    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self { position_hint: (*p1).position_hint, value: vector::<T, allocator<T>>::new_move(&raw mut (*p1).value) }
    }
}

impl DictionaryEntry<VectorWasmType> {
    #[inline]
    pub unsafe fn assign_u8(this: *mut Self, p1: *const Self) -> *mut Self {
        (*this).position_hint = (*p1).position_hint;
        VectorWasmType::assign_x_vector_3(&raw mut (*this).value, &raw const (*p1).value);
        this
    }
}

impl<ContainerT: Copy> ConstructCopy<*const DictionaryEntry<ContainerT>, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for DictionaryEntry<ContainerT>
where
    ContainerT: ConstructCopy<*const ContainerT, 0, (), (), (), (), (), (), (), (), (), (), 0>,
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        DictionaryEntry::<ContainerT>::construct_copy(this, p1)
    }
}

impl ConstructCopy<*mut DictionaryEntry<basic_string<i8>>, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for DictionaryEntry<basic_string<i8>>
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) {
        DictionaryEntry::<basic_string<i8>>::construct_move(this, p1)
    }
}

impl AssignMove<*const DictionaryEntry<basic_string<i8>>, (), ()> for DictionaryEntry<basic_string<i8>> {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, p1: *const Self) -> *mut Self {
        DictionaryEntry::<basic_string<i8>>::assign(this, p1)
    }
}

impl AssignMove<*const DictionaryEntry<VectorI32Allocator>, (), ()> for DictionaryEntry<VectorI32Allocator> {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, p1: *const Self) -> *mut Self {
        DictionaryEntry::<VectorI32Allocator>::assign(this, p1)
    }
}

impl AssignMove<*const DictionaryEntry<VectorU16Allocator>, (), ()> for DictionaryEntry<VectorU16Allocator> {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, p1: *const Self) -> *mut Self {
        DictionaryEntry::<VectorU16Allocator>::assign(this, p1)
    }
}

impl<ContainerT: Copy> AssignMove<*mut DictionaryEntry<ContainerT>, (), ()> for DictionaryEntry<ContainerT>
where
    ContainerT: AssignMove<*mut ContainerT, (), ()>,
{
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        DictionaryEntry::<ContainerT>::assign_move(this, p1)
    }
}

impl<ContainerT: Copy> Destroy<(), (), (), 0, 0, 0> for DictionaryEntry<ContainerT>
where
    ContainerT: Destroy<(), (), (), 0, 0, 0>,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { DictionaryEntry::<ContainerT>::destroy(this) }
}

impl<T: Copy> New<*mut DictionaryEntry<vector<T, allocator<T>>>, false, (), (), (), false>
    for DictionaryEntry<vector<T, allocator<T>>>
{
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { DictionaryEntry::<vector<T, allocator<T>>>::new_move(p1) }
}

impl AssignMove<*const DictionaryEntry<VectorWasmType>, (), ()> for DictionaryEntry<VectorWasmType> {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, p1: *const Self) -> *mut Self {
        DictionaryEntry::<VectorWasmType>::assign_u8(this, p1)
    }
}

impl<ContainerT: Copy> rt::Destroy for DictionaryEntry<ContainerT>
where
    ContainerT: Destroy<(), (), (), 0, 0, 0>,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut DictionaryEntry<ContainerT>) { DictionaryEntry::<ContainerT>::destroy(this) }
}

pub trait SwapByteOrder: Sized {
    unsafe fn swap_byte_order(x: Self) -> Self;
}

pub unsafe fn swap_byte_order_u32(x: u32) -> u32 { x.swap_bytes() }

pub unsafe fn swap_byte_order_usize(x: usize) -> usize { x.swap_bytes() }

impl SwapByteOrder for u32 {
    #[inline(always)]
    unsafe fn swap_byte_order(x: Self) -> Self { swap_byte_order_u32(x) }
}

impl SwapByteOrder for usize {
    #[inline(always)]
    unsafe fn swap_byte_order(x: Self) -> Self { swap_byte_order_usize(x) }
}

pub unsafe fn eq_string(
    lhs: *const DictionaryEntry<basic_string<i8>>,
    rhs: *const DictionaryEntry<basic_string<i8>>,
) -> bool {
    eq_usize(&raw const (*lhs).position_hint, &raw const (*rhs).position_hint)
        && string::eq(&raw const (*lhs).value, &raw const (*rhs).value)
}

pub unsafe fn eq<T: Copy>(
    lhs: *const DictionaryEntry<vector<T, allocator<T>>>,
    rhs: *const DictionaryEntry<vector<T, allocator<T>>>,
) -> bool {
    eq_usize(&raw const (*lhs).position_hint, &raw const (*rhs).position_hint)
        && crate::lib::vector::eq::<T>(&raw const (*lhs).value, &raw const (*rhs).value)
}

pub unsafe fn eq_u8(lhs: *const DictionaryEntry<VectorWasmType>, rhs: *const DictionaryEntry<VectorWasmType>) -> bool {
    eq_usize(&raw const (*lhs).position_hint, &raw const (*rhs).position_hint)
        && crate::test_::unittests::copies::lib::vector::eq(&raw const (*lhs).value, &raw const (*rhs).value)
}

impl Eq<basic_string<i8>> for *const DictionaryEntry<basic_string<i8>> {
    #[inline(always)]
    unsafe fn eq(lhs: Self, rhs: Self) -> bool { eq_string(lhs, rhs) }
}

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

pub unsafe fn absl_hash_value_u8(h: MixingHashState, m: *const DictionaryEntry<VectorWasmType>) -> MixingHashState {
    HashStateBase::combine_with_value_usize_optional_u8(h, (*m).position_hint, &raw const (*m).value)
}

#[inline]
pub unsafe fn choose_offset(size: usize, mut prng: BitGenRef) -> usize {
    uniform_bit_gen_ref::<usize, uniform_int_distribution<usize>>(&raw mut prng, 0, size)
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
        ret: *mut VectorI8Allocator,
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
                    raw_hash_set::<FlatHashSetPolicy<u8>>::insert::<i8>(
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
                    raw_hash_set::<FlatHashSetPolicy<u8>>::insert::<i8>(
                        &raw mut dictionary_set.base,
                        optional::<i8>::deref_mut(&raw mut dict_entry),
                    );
                }
                i += 1;
            }
        }
        VectorI8Allocator::construct_with_first_first_raw_hash_set_iterator_i8(
            ret,
            raw_hash_set::<FlatHashSetPolicy<u8>>::begin::<u8>(&raw mut dictionary_set.base),
            raw_hash_set::<FlatHashSetPolicy<u8>>::end::<u8>(&raw mut dictionary_set.base),
        );
    }

    #[inline]
    pub unsafe fn get_matching_integer_dictionary_entries_u8(
        ret: *mut VectorWasmType,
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
                    raw_hash_set::<FlatHashSetPolicy<u8>>::insert_2(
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
                    raw_hash_set::<FlatHashSetPolicy<u8>>::insert_2(
                        &raw mut dictionary_set.base,
                        *optional::<u8>::deref_mut(&raw mut dict_entry),
                    );
                }
                i += 1;
            }
        }
        VectorWasmType::construct_with_first_first_raw_hash_set_iterator_u8(
            ret,
            raw_hash_set::<FlatHashSetPolicy<u8>>::begin::<u8>(&raw mut dictionary_set.base),
            raw_hash_set::<FlatHashSetPolicy<u8>>::end::<u8>(&raw mut dictionary_set.base),
        );
    }

    /// Returns the matched other-side of a comparison pair:
    ///    val = 5, for comparison pair [5, 10], returns 10.
    ///    if no match, returns std::nullopt.
    #[inline]
    pub unsafe fn get_matching_integer_dictionary_entry_i8(this: *const Self, val: i8, idx: usize) -> optional<i8> {
        let mut result = optional::<i8>::from_nullopt_t_nullopt_t(NULLOPT);
        if (*ArrayCompareEntry4096::index_const(&raw const (*this).table, idx)).lhs as i8 == val {
            result =
                optional::<i8>::from_v((*ArrayCompareEntry4096::index_const(&raw const (*this).table, idx)).rhs as i8);
        } else if (*ArrayCompareEntry4096::index_const(&raw const (*this).table, idx)).rhs as i8 == val {
            result =
                optional::<i8>::from_v((*ArrayCompareEntry4096::index_const(&raw const (*this).table, idx)).lhs as i8);
        }
        result
    }

    #[inline]
    pub unsafe fn get_matching_integer_dictionary_entry_u8(this: *const Self, val: u8, idx: usize) -> optional<u8> {
        let mut result = optional::<u8>::from_nullopt_t_nullopt_t(NULLOPT);
        if (*ArrayCompareEntry4096::index_const(&raw const (*this).table, idx)).lhs == val {
            result = optional::<u8>::from_v((*ArrayCompareEntry4096::index_const(&raw const (*this).table, idx)).rhs);
        } else if (*ArrayCompareEntry4096::index_const(&raw const (*this).table, idx)).rhs == val {
            result = optional::<u8>::from_v((*ArrayCompareEntry4096::index_const(&raw const (*this).table, idx)).lhs);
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
        let entry = ArrayCompareEntry4096::index_const(&raw const (*this).table, idx);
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
        let entry = ArrayCompareEntry4096::index_const(&raw const (*this).table, idx);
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
        ret: *mut VectorI32Allocator,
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
                    raw_hash_set::<FlatHashSetPolicy<u32>>::insert::<i32>(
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
                    raw_hash_set::<FlatHashSetPolicy<u32>>::insert::<i32>(
                        &raw mut dictionary_set.base,
                        optional::<i32>::deref_mut(&raw mut dict_entry),
                    );
                }
                i += 1;
            }
        }
        VectorI32Allocator::construct_with_first_first_raw_hash_set_iterator_i32(
            ret,
            raw_hash_set::<FlatHashSetPolicy<u32>>::begin::<u32>(&raw mut dictionary_set.base),
            raw_hash_set::<FlatHashSetPolicy<u32>>::end::<u32>(&raw mut dictionary_set.base),
        );
    }

    #[inline]
    pub unsafe fn get_matching_integer_dictionary_entries_u32(
        ret: *mut VectorU32Allocator,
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
                    raw_hash_set::<FlatHashSetPolicy<u32>>::insert_2(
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
                    raw_hash_set::<FlatHashSetPolicy<u32>>::insert_2(
                        &raw mut dictionary_set.base,
                        *optional::<u32>::deref_mut(&raw mut dict_entry),
                    );
                }
                i += 1;
            }
        }
        VectorU32Allocator::construct_with_first_first_raw_hash_set_iterator_raw_hash_set_iterator_2(
            ret,
            raw_hash_set::<FlatHashSetPolicy<u32>>::begin::<u32>(&raw mut dictionary_set.base),
            raw_hash_set::<FlatHashSetPolicy<u32>>::end::<u32>(&raw mut dictionary_set.base),
        );
    }

    #[inline]
    pub unsafe fn get_matching_integer_dictionary_entry_i32(this: *const Self, val: i32, idx: usize) -> optional<i32> {
        let mut result = optional::<i32>::from_nullopt_t_nullopt_t(NULLOPT);
        if (*ArrayCompareEntry1024::index_const(&raw const (*this).table, idx)).lhs as i32 == val {
            result = optional::<i32>::from_v(
                (*ArrayCompareEntry1024::index_const(&raw const (*this).table, idx)).rhs as i32,
            );
        } else if (*ArrayCompareEntry1024::index_const(&raw const (*this).table, idx)).rhs as i32 == val {
            result = optional::<i32>::from_v(
                (*ArrayCompareEntry1024::index_const(&raw const (*this).table, idx)).lhs as i32,
            );
        }
        result
    }

    #[inline]
    pub unsafe fn get_matching_integer_dictionary_entry_u32(this: *const Self, val: u32, idx: usize) -> optional<u32> {
        let mut result = optional::<u32>::from_nullopt_t_u32(NULLOPT);
        if (*ArrayCompareEntry1024::index_const(&raw const (*this).table, idx)).lhs == val {
            result = optional::<u32>::from_v((*ArrayCompareEntry1024::index_const(&raw const (*this).table, idx)).rhs);
        } else if (*ArrayCompareEntry1024::index_const(&raw const (*this).table, idx)).rhs == val {
            result = optional::<u32>::from_v((*ArrayCompareEntry1024::index_const(&raw const (*this).table, idx)).lhs);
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
        let entry = ArrayCompareEntry1024::index_const(&raw const (*this).table, idx);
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
        let entry = ArrayCompareEntry1024::index_const(&raw const (*this).table, idx);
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
        ret: *mut VectorU16Allocator,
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
                    raw_hash_set::<FlatHashSetPolicy<u16>>::insert_2(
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
                    raw_hash_set::<FlatHashSetPolicy<u16>>::insert_2(
                        &raw mut dictionary_set.base,
                        *optional::<u16>::deref_mut(&raw mut dict_entry),
                    );
                }
                i += 1;
            }
        }
        VectorU16Allocator::construct_with_first_first_raw_hash_set_iterator_raw_hash_set_iterator_2(
            ret,
            raw_hash_set::<FlatHashSetPolicy<u16>>::begin::<u16>(&raw mut dictionary_set.base),
            raw_hash_set::<FlatHashSetPolicy<u16>>::end::<u16>(&raw mut dictionary_set.base),
        );
    }

    #[inline]
    pub unsafe fn get_matching_integer_dictionary_entry_u16(this: *const Self, val: u16, idx: usize) -> optional<u16> {
        let mut result = optional::<u16>::from_nullopt_t_u16(NULLOPT);
        if (*ArrayCompareEntry2048::index_const(&raw const (*this).table, idx)).lhs == val {
            result = optional::<u16>::from_v((*ArrayCompareEntry2048::index_const(&raw const (*this).table, idx)).rhs);
        } else if (*ArrayCompareEntry2048::index_const(&raw const (*this).table, idx)).rhs == val {
            result = optional::<u16>::from_v((*ArrayCompareEntry2048::index_const(&raw const (*this).table, idx)).lhs);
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
        let entry = ArrayCompareEntry2048::index_const(&raw const (*this).table, idx);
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
        *array::<CompareEntry<T>, N>::index_const(&raw const (*this).table, Self::get_random_offset::<M>(this, prng))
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

impl GetMatchingIntegerDictionaryEntries<i8> for TableOfRecentCompares<u8, 4096> {
    #[inline(always)]
    unsafe fn get_matching_integer_dictionary_entries(
        ret: *mut VectorI8Allocator,
        this: *const Self,
        val: i8,
        min: i8,
        max: i8,
    ) {
        TableOfRecentCompares::<u8, 4096>::get_matching_integer_dictionary_entries_i8(ret, this, val, min, max)
    }
}

impl GetMatchingIntegerDictionaryEntries<u8> for TableOfRecentCompares<u8, 4096> {
    #[inline(always)]
    unsafe fn get_matching_integer_dictionary_entries(
        ret: *mut VectorWasmType,
        this: *const Self,
        val: u8,
        min: u8,
        max: u8,
    ) {
        TableOfRecentCompares::<u8, 4096>::get_matching_integer_dictionary_entries_u8(ret, this, val, min, max)
    }
}

impl GetMatchingIntegerDictionaryEntries<i32> for TableOfRecentCompares<u32, 1024> {
    #[inline(always)]
    unsafe fn get_matching_integer_dictionary_entries(
        ret: *mut VectorI32Allocator,
        this: *const Self,
        val: i32,
        min: i32,
        max: i32,
    ) {
        TableOfRecentCompares::<u32, 1024>::get_matching_integer_dictionary_entries_i32(ret, this, val, min, max)
    }
}

impl GetMatchingIntegerDictionaryEntries<u32> for TableOfRecentCompares<u32, 1024> {
    #[inline(always)]
    unsafe fn get_matching_integer_dictionary_entries(
        ret: *mut VectorU32Allocator,
        this: *const Self,
        val: u32,
        min: u32,
        max: u32,
    ) {
        TableOfRecentCompares::<u32, 1024>::get_matching_integer_dictionary_entries_u32(ret, this, val, min, max)
    }
}

impl GetMatchingIntegerDictionaryEntries<u16> for TableOfRecentCompares<u16, 2048> {
    #[inline(always)]
    unsafe fn get_matching_integer_dictionary_entries(
        ret: *mut VectorU16Allocator,
        this: *const Self,
        val: u16,
        min: u16,
        max: u16,
    ) {
        TableOfRecentCompares::<u16, 2048>::get_matching_integer_dictionary_entries_u16(ret, this, val, min, max)
    }
}

pub trait GetMatchingIntegerDictionaryEntry<ValueType>: Sized {
    unsafe fn get_matching_integer_dictionary_entry(
        this: *const Self,
        val: ValueType,
        idx: usize,
        min: ValueType,
        max: ValueType,
    ) -> optional<ValueType>;
}

impl GetMatchingIntegerDictionaryEntry<i8> for TableOfRecentCompares<u8, 4096> {
    #[inline(always)]
    unsafe fn get_matching_integer_dictionary_entry(
        this: *const Self,
        val: i8,
        idx: usize,
        min: i8,
        max: i8,
    ) -> optional<i8> {
        TableOfRecentCompares::<u8, 4096>::get_matching_integer_dictionary_entry_with_min_i8(this, val, idx, min, max)
    }
}

impl GetMatchingIntegerDictionaryEntry<u8> for TableOfRecentCompares<u8, 4096> {
    #[inline(always)]
    unsafe fn get_matching_integer_dictionary_entry(
        this: *const Self,
        val: u8,
        idx: usize,
        min: u8,
        max: u8,
    ) -> optional<u8> {
        TableOfRecentCompares::<u8, 4096>::get_matching_integer_dictionary_entry_with_min_u8(this, val, idx, min, max)
    }
}

impl GetMatchingIntegerDictionaryEntry<i32> for TableOfRecentCompares<u32, 1024> {
    #[inline(always)]
    unsafe fn get_matching_integer_dictionary_entry(
        this: *const Self,
        val: i32,
        idx: usize,
        min: i32,
        max: i32,
    ) -> optional<i32> {
        TableOfRecentCompares::<u32, 1024>::get_matching_integer_dictionary_entry_with_min_i32(this, val, idx, min, max)
    }
}

impl GetMatchingIntegerDictionaryEntry<u32> for TableOfRecentCompares<u32, 1024> {
    #[inline(always)]
    unsafe fn get_matching_integer_dictionary_entry(
        this: *const Self,
        val: u32,
        idx: usize,
        min: u32,
        max: u32,
    ) -> optional<u32> {
        TableOfRecentCompares::<u32, 1024>::get_matching_integer_dictionary_entry_with_min_u32(this, val, idx, min, max)
    }
}

impl GetMatchingIntegerDictionaryEntry<u16> for TableOfRecentCompares<u16, 2048> {
    #[inline(always)]
    unsafe fn get_matching_integer_dictionary_entry(
        this: *const Self,
        val: u16,
        idx: usize,
        min: u16,
        max: u16,
    ) -> optional<u16> {
        TableOfRecentCompares::<u16, 2048>::get_matching_integer_dictionary_entry_with_min_u16(this, val, idx, min, max)
    }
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

impl GetRandomSide<i8> for TableOfRecentCompares<u8, 4096> {
    #[inline(always)]
    unsafe fn get_random_side(this: *const Self, prng: BitGenRef, idx: usize, min: i8, max: i8) -> optional<i8> {
        TableOfRecentCompares::<u8, 4096>::get_random_side_i8(this, prng, idx, min, max)
    }
}

impl GetRandomSide<u8> for TableOfRecentCompares<u8, 4096> {
    #[inline(always)]
    unsafe fn get_random_side(this: *const Self, prng: BitGenRef, idx: usize, min: u8, max: u8) -> optional<u8> {
        TableOfRecentCompares::<u8, 4096>::get_random_side_u8(this, prng, idx, min, max)
    }
}

impl GetRandomSide<i32> for TableOfRecentCompares<u32, 1024> {
    #[inline(always)]
    unsafe fn get_random_side(this: *const Self, prng: BitGenRef, idx: usize, min: i32, max: i32) -> optional<i32> {
        TableOfRecentCompares::<u32, 1024>::get_random_side_i32(this, prng, idx, min, max)
    }
}

impl GetRandomSide<u32> for TableOfRecentCompares<u32, 1024> {
    #[inline(always)]
    unsafe fn get_random_side(this: *const Self, prng: BitGenRef, idx: usize, min: u32, max: u32) -> optional<u32> {
        TableOfRecentCompares::<u32, 1024>::get_random_side_u32(this, prng, idx, min, max)
    }
}

impl GetRandomSide<u16> for TableOfRecentCompares<u16, 2048> {
    #[inline(always)]
    unsafe fn get_random_side(this: *const Self, prng: BitGenRef, idx: usize, min: u16, max: u16) -> optional<u16> {
        TableOfRecentCompares::<u16, 2048>::get_random_side_u16(this, prng, idx, min, max)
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
            raw_hash_set<FlatHashSetPolicy<DictionaryEntry<ContainerT>>>,
        >: rt::Destroy,
        vector<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>: rt::Destroy,
        Self: GetMatchingContainerDictionaryEntries<ContainerT>,
        raw_hash_set<FlatHashSetPolicy<DictionaryEntry<ContainerT>>>: FindOrPrepareInsertSmall_2<ContainerT>
            + EqualTo<
                *const DictionaryEntry<ContainerT>,
                DictionaryEntry<ContainerT>,
                DictionaryEntry<ContainerT>,
                (),
                (),
            >,
        HashElement<Hash<DictionaryEntry<ContainerT>>, true, 0>:
            Call<*const DictionaryEntry<ContainerT>, DictionaryEntry<ContainerT>>,
        FlatHashSetPolicy<DictionaryEntry<ContainerT>>: Value,
        FunctionRef_4: function_ref::New<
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
        ContainerT: ConstructCopy<*const ContainerT, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        rt::scoped!(
            flat_hash_set<
                DictionaryEntry<ContainerT>,
                Hash<DictionaryEntry<ContainerT>>,
                equal_to<DictionaryEntry<ContainerT>>,
                allocator<DictionaryEntry<ContainerT>>,
                raw_hash_set<FlatHashSetPolicy<DictionaryEntry<ContainerT>>>,
            >,
            dictionary = flat_hash_set::<
                DictionaryEntry<ContainerT>,
                Hash<DictionaryEntry<ContainerT>>,
                equal_to<DictionaryEntry<ContainerT>>,
                allocator<DictionaryEntry<ContainerT>>,
                raw_hash_set<FlatHashSetPolicy<DictionaryEntry<ContainerT>>>,
            >::new_2()
        );
        let mut i: usize = 0;
        while i < Self::get_size(this) {
            {
                let table_entry = array::<ComparedBufferEntry, 128>::index_const(&raw const (*this).table, i);
                let mut dict_entries =
                    rt::room::<vector<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>>();
                <Self as GetMatchingContainerDictionaryEntries<ContainerT>>::get_matching_container_dictionary_entries(
                    &raw mut dict_entries,
                    val,
                    array::<u8, 128>::data_const(&raw const (*table_entry).buf1),
                    array::<u8, 128>::data_const(&raw const (*table_entry).buf2),
                    (*table_entry).buf_size,
                );
                let _dict_entries = rt::guard(&raw mut dict_entries);
                raw_hash_set::<FlatHashSetPolicy<DictionaryEntry<ContainerT>>>::insert_with_last::<
                    __wrap_iter<*const DictionaryEntry<ContainerT>>,
                >(
                    &raw mut dictionary.base,
                    vector::<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>::begin_const(
                        &raw const dict_entries,
                    ),
                    vector::<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>::end_const(
                        &raw const dict_entries,
                    ),
                );
            }
            i += 1;
        }
        vector::<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>::construct_with_first_first_raw_hash_set_iterator_raw_hash_set_iterator(ret, raw_hash_set::<FlatHashSetPolicy<DictionaryEntry<ContainerT>>>::begin::<DictionaryEntry<ContainerT>>(&raw mut dictionary.base), raw_hash_set::<FlatHashSetPolicy<DictionaryEntry<ContainerT>>>::end::<DictionaryEntry<ContainerT>>(&raw mut dictionary.base));
    }

    #[inline]
    pub unsafe fn get_matching_container_dictionary_entries_with_buf1<T: Copy, const N: usize>(
        ret: *mut vector<DictionaryEntry<vector<T, allocator<T>>>, allocator<DictionaryEntry<vector<T, allocator<T>>>>>,
        val: *const vector<T, allocator<T>>,
        buf1: *const u8,
        buf2: *const u8,
        buf_size: usize,
    ) where
        vector<T, allocator<T>>: rt::Destroy,
        __split_buffer<DictionaryEntry<vector<T, allocator<T>>>>: rt::Destroy,
        vector<DictionaryEntry<vector<T, allocator<T>>>, allocator<DictionaryEntry<vector<T, allocator<T>>>>>:
            rt::Destroy,
        DictionaryEntry<vector<T, allocator<T>>>: rt::Destroy,
        __equal_to: Invoke<T, T, bool, *mut __equal_to, *const T, *const T, 0, 0, 0, 0, 0, 0>,
        back_insert_iterator<vector<T, allocator<T>>>: Assign<T>,
    {
        let val_size = vector::<T, allocator<T>>::size(val).wrapping_mul(size_of::<T>());
        // Filter out some impossible to match cases.
        if (buf_size & N) != 0 || val_size < buf_size || buf_size == 0 {
            *ret = vector::<
                DictionaryEntry<vector<T, allocator<T>>>,
                allocator<DictionaryEntry<vector<T, allocator<T>>>>,
            >::new();
            return;
        }
        let get_offsets = GetMatchingContainerDictionaryEntriesClosure::<vector<T, allocator<T>>> { val };
        *ret = vector::<DictionaryEntry<vector<T, allocator<T>>>, allocator<DictionaryEntry<vector<T, allocator<T>>>>>::new();
        let _entries = rt::guard(ret);
        {
            let mut range = rt::room!(VectorElementOfImplCorpusTypeAllocator);
            GetMatchingContainerDictionaryEntriesClosure::<vector<T, allocator<T>>>::call::<T>(
                &raw mut range,
                &raw const get_offsets,
                buf1,
                buf_size,
            );
            let _range = rt::guard(&raw mut range);
            for offset in rt::values(
                VectorElementOfImplCorpusTypeAllocator::begin(&raw mut range).__i,
                VectorElementOfImplCorpusTypeAllocator::end(&raw mut range).__i,
            ) {
                {
                    rt::temp!(t, DictionaryEntry<vector<T, allocator<T>>>);
                    let v = t.p();
                    (*v).position_hint = optional::<usize>::from_v_2(offset);
                    Self::make_container::<T>(&raw mut (*v).value, buf2, buf_size);
                    vector::<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        allocator<DictionaryEntry<vector<T, allocator<T>>>>,
                    >::push_back_move_move_6(ret, t.live());
                }
            }
        }
        {
            let mut range = rt::room!(VectorElementOfImplCorpusTypeAllocator);
            GetMatchingContainerDictionaryEntriesClosure::<vector<T, allocator<T>>>::call::<T>(
                &raw mut range,
                &raw const get_offsets,
                buf2,
                buf_size,
            );
            let _range = rt::guard(&raw mut range);
            for offset in rt::values(
                VectorElementOfImplCorpusTypeAllocator::begin(&raw mut range).__i,
                VectorElementOfImplCorpusTypeAllocator::end(&raw mut range).__i,
            ) {
                {
                    rt::temp!(t, DictionaryEntry<vector<T, allocator<T>>>);
                    let v = t.p();
                    (*v).position_hint = optional::<usize>::from_v_2(offset);
                    Self::make_container::<T>(&raw mut (*v).value, buf1, buf_size);
                    vector::<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        allocator<DictionaryEntry<vector<T, allocator<T>>>>,
                    >::push_back_move_move_6(ret, t.live());
                }
            }
        }
        core::mem::forget(_entries);
    }

    #[inline]
    pub unsafe fn get_random_side<T: Copy, const N: usize>(
        ret: *mut optional_2<
            DictionaryEntry<vector<T, allocator<T>>>,
            __optional_move_base<
                DictionaryEntry<vector<T, allocator<T>>>,
                __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
            >,
        >,
        prng: BitGenRef,
        buf1: *const u8,
        buf2: *const u8,
        buf_size: usize,
    ) where
        DictionaryEntry<vector<T, allocator<T>>>: rt::Destroy,
        Self: MakeContainer<T, vector<T, allocator<T>>>,
    {
        if (buf_size & N) != 0 || buf_size == 0 {
            *ret = optional_2::<
                DictionaryEntry<vector<T, allocator<T>>>,
                __optional_move_base<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                >,
            >::from_nullopt_t(NULLOPT);
            return;
        }
        if random_bool(prng) {
            *ret = {
                rt::temp!(t, DictionaryEntry<vector<T, allocator<T>>>);
                let v = t.p();
                (*v).position_hint = optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT);
                <Self as MakeContainer<T, vector<T, allocator<T>>>>::make_container(
                    &raw mut (*v).value,
                    buf1,
                    buf_size,
                );
                optional_2::<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_move_base<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                    >,
                >::from_v(t.live())
            };
        } else {
            *ret = {
                rt::temp!(t, DictionaryEntry<vector<T, allocator<T>>>);
                let v = t.p();
                (*v).position_hint = optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT);
                <Self as MakeContainer<T, vector<T, allocator<T>>>>::make_container(
                    &raw mut (*v).value,
                    buf2,
                    buf_size,
                );
                optional_2::<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_move_base<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                    >,
                >::from_v(t.live())
            };
        }
    }

    #[inline]
    pub unsafe fn make_container<T: Copy>(ret: *mut vector<T, allocator<T>>, buf: *const u8, buf_size: usize)
    where
        vector<T, allocator<T>>: rt::Destroy,
        back_insert_iterator<vector<T, allocator<T>>>: Assign<T>,
    {
        *ret = vector::<T, allocator<T>>::new();
        let _result = rt::guard(ret);
        copy::<*const T, back_insert_iterator<vector<T, allocator<T>>>, T>(
            buf as *const T,
            buf.add(buf_size) as *const T,
            back_inserter::<vector<T, allocator<T>>>(ret),
        );
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn get_matching_container_dictionary_entries_with_buf1_string(
        ret: *mut VectorStringDictionaryEntryAllocator,
        val: *const basic_string<i8>,
        buf1: *const u8,
        buf2: *const u8,
        buf_size: usize,
    ) {
        let val_size = <basic_string<i8>>::size(val) * size_of::<i8>();
        // Filter out some impossible to match cases.
        if (buf_size & BUF_SIZE_VALUE_MASK_STRING) != 0 || val_size < buf_size || buf_size == 0 {
            *ret = VectorStringDictionaryEntryAllocator::new();
            return;
        }
        let get_offsets = GetMatchingContainerDictionaryEntriesClosure::<basic_string<i8>> { val };
        *ret = VectorStringDictionaryEntryAllocator::new();
        let _entries = rt::guard(ret);
        {
            let mut range = rt::room!(VectorElementOfImplCorpusTypeAllocator);
            GetMatchingContainerDictionaryEntriesClosure::<basic_string<i8>>::call::<i8>(
                &raw mut range,
                &raw const get_offsets,
                buf1,
                buf_size,
            );
            let _range = rt::guard(&raw mut range);
            for offset in rt::values(
                VectorElementOfImplCorpusTypeAllocator::begin(&raw mut range).__i,
                VectorElementOfImplCorpusTypeAllocator::end(&raw mut range).__i,
            ) {
                {
                    rt::temp!(t, DictionaryEntry<basic_string<i8>>);
                    let v = t.p();
                    (*v).position_hint = optional::<usize>::from_v_2(offset);
                    Self::make_container_string(&raw mut (*v).value, buf2, buf_size);
                    VectorStringDictionaryEntryAllocator::push_back_move_move_3(ret, t.live());
                }
            }
        }
        {
            let mut range = rt::room!(VectorElementOfImplCorpusTypeAllocator);
            GetMatchingContainerDictionaryEntriesClosure::<basic_string<i8>>::call::<i8>(
                &raw mut range,
                &raw const get_offsets,
                buf2,
                buf_size,
            );
            let _range = rt::guard(&raw mut range);
            for offset in rt::values(
                VectorElementOfImplCorpusTypeAllocator::begin(&raw mut range).__i,
                VectorElementOfImplCorpusTypeAllocator::end(&raw mut range).__i,
            ) {
                {
                    rt::temp!(t, DictionaryEntry<basic_string<i8>>);
                    let v = t.p();
                    (*v).position_hint = optional::<usize>::from_v_2(offset);
                    Self::make_container_string(&raw mut (*v).value, buf1, buf_size);
                    VectorStringDictionaryEntryAllocator::push_back_move_move_3(ret, t.live());
                }
            }
        }
        core::mem::forget(_entries);
    }

    #[inline]
    pub unsafe fn get_matching_container_dictionary_entries_with_buf1_u8(
        ret: *mut VectorU8VectorDictionaryEntryAllocator,
        val: *const VectorWasmType,
        buf1: *const u8,
        buf2: *const u8,
        buf_size: usize,
    ) {
        let val_size = VectorWasmType::size(val) * size_of::<u8>();
        // Filter out some impossible to match cases.
        if (buf_size & BUF_SIZE_VALUE_MASK_U8) != 0 || val_size < buf_size || buf_size == 0 {
            *ret = VectorU8VectorDictionaryEntryAllocator::new();
            return;
        }
        let get_offsets = GetMatchingContainerDictionaryEntriesClosure::<VectorWasmType> { val };
        *ret = VectorU8VectorDictionaryEntryAllocator::new();
        let _entries = rt::guard(ret);
        {
            let mut range = rt::room!(VectorElementOfImplCorpusTypeAllocator);
            GetMatchingContainerDictionaryEntriesClosure::<VectorWasmType>::call_u8(
                &raw mut range,
                &raw const get_offsets,
                buf1,
                buf_size,
            );
            let _range = rt::guard(&raw mut range);
            for offset in rt::values(
                VectorElementOfImplCorpusTypeAllocator::begin(&raw mut range).__i,
                VectorElementOfImplCorpusTypeAllocator::end(&raw mut range).__i,
            ) {
                {
                    rt::temp!(t, DictionaryEntry<VectorWasmType>);
                    let v = t.p();
                    (*v).position_hint = optional::<usize>::from_v_2(offset);
                    Self::make_container_u8(&raw mut (*v).value, buf2, buf_size);
                    VectorU8VectorDictionaryEntryAllocator::push_back_move_move_6(ret, t.live());
                }
            }
        }
        {
            let mut range = rt::room!(VectorElementOfImplCorpusTypeAllocator);
            GetMatchingContainerDictionaryEntriesClosure::<VectorWasmType>::call_u8(
                &raw mut range,
                &raw const get_offsets,
                buf2,
                buf_size,
            );
            let _range = rt::guard(&raw mut range);
            for offset in rt::values(
                VectorElementOfImplCorpusTypeAllocator::begin(&raw mut range).__i,
                VectorElementOfImplCorpusTypeAllocator::end(&raw mut range).__i,
            ) {
                {
                    rt::temp!(t, DictionaryEntry<VectorWasmType>);
                    let v = t.p();
                    (*v).position_hint = optional::<usize>::from_v_2(offset);
                    Self::make_container_u8(&raw mut (*v).value, buf1, buf_size);
                    VectorU8VectorDictionaryEntryAllocator::push_back_move_move_6(ret, t.live());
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetMatchingContainerDictionaryEntriesClosure<ContainerT> {
    pub val: *const ContainerT,
}

impl<ContainerT: Copy> GetMatchingContainerDictionaryEntriesClosure<ContainerT> {
    #[inline]
    pub unsafe fn call<T: Copy>(
        ret: *mut VectorElementOfImplCorpusTypeAllocator,
        this: *const Self,
        s: *const u8,
        size: usize,
    ) where
        ContainerT: Begin<*const ContainerT, __wrap_iter<*const T>> + End<*const ContainerT, __wrap_iter<*const T>>,
        __equal_to: Invoke<T, T, bool, *mut __equal_to, *const T, *const T, 0, 0, 0, 0, 0, 0>,
    {
        *ret = VectorElementOfImplCorpusTypeAllocator::new();
        let _offsets = rt::guard(ret);
        let mut it = <ContainerT as Begin<*const ContainerT, __wrap_iter<*const T>>>::begin((*this).val);
        while !{
            it = search::<__wrap_iter<*const T>, *const T>(
                it,
                <ContainerT as End<*const ContainerT, __wrap_iter<*const T>>>::end((*this).val),
                s as *const T,
                s.add(size) as *const T,
            );
            let p = &raw mut it as *const __wrap_iter<*const T>;
            let a = <ContainerT as End<*const ContainerT, __wrap_iter<*const T>>>::end((*this).val);
            eq_wrap_iter_wrap_iter::<T>(*p, a)
        } {
            VectorElementOfImplCorpusTypeAllocator::push_back_move_usize(
                ret,
                sub_wrap_iter::<T>(
                    it,
                    <ContainerT as Begin<*const ContainerT, __wrap_iter<*const T>>>::begin((*this).val),
                ) as usize,
            );
            __wrap_iter::<*const T>::inc(&raw mut it);
        }
        core::mem::forget(_offsets);
    }
}

impl GetMatchingContainerDictionaryEntriesClosure<VectorWasmType> {
    #[inline]
    pub unsafe fn call_u8(
        ret: *mut VectorElementOfImplCorpusTypeAllocator,
        this: *const Self,
        s: *const u8,
        size: usize,
    ) {
        *ret = VectorElementOfImplCorpusTypeAllocator::new();
        let _offsets = rt::guard(ret);
        let mut it = VectorWasmType::begin_const((*this).val);
        while !{
            it =
                search::<__wrap_iter<*const u8>, *const u8>(it, VectorWasmType::end_const((*this).val), s, s.add(size));
            let p = &raw mut it as *const __wrap_iter<*const u8>;
            let a = VectorWasmType::end_const((*this).val);
            eq_wrap_iter_wrap_iter::<u8>(*p, a)
        } {
            VectorElementOfImplCorpusTypeAllocator::push_back_move_usize(
                ret,
                sub_wrap_iter::<u8>(it, VectorWasmType::begin_const((*this).val)) as usize,
            );
            __wrap_iter::<*const u8>::inc(&raw mut it);
        }
        core::mem::forget(_offsets);
    }
}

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
        array::<ComparedBufferEntry, 128>::index_const(&raw const (*this).table, Self::get_random_offset(this, prng))
    }

    #[inline]
    pub unsafe fn get_random_side_string(
        ret: *mut OptionalStringDictionaryEntry,
        prng: BitGenRef,
        buf1: *const u8,
        buf2: *const u8,
        buf_size: usize,
    ) {
        if (buf_size & BUF_SIZE_VALUE_MASK_STRING_2) != 0 || buf_size == 0 {
            *ret = OptionalStringDictionaryEntry::from_nullopt_t(NULLOPT);
            return;
        }
        if random_bool(prng) {
            {
                rt::temp!(t, DictionaryEntry<basic_string<i8>>);
                let v = t.p();
                (*v).position_hint = optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT);
                Self::make_container_string(&raw mut (*v).value, buf1, buf_size);
                OptionalStringDictionaryEntry::construct_from_v(ret, t.live());
            }
        } else {
            {
                rt::temp!(t, DictionaryEntry<basic_string<i8>>);
                let v = t.p();
                (*v).position_hint = optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT);
                Self::make_container_string(&raw mut (*v).value, buf2, buf_size);
                OptionalStringDictionaryEntry::construct_from_v(ret, t.live());
            }
        }
    }
}

pub const BUF_SIZE_VALUE_MASK_I32_2: usize = size_of::<i32>() - 1;

pub const BUF_SIZE_VALUE_MASK_STRING_2: usize = size_of::<i8>() - 1;

pub const BUF_SIZE_VALUE_MASK_U16_2: usize = size_of::<u16>() - 1;

pub const BUF_SIZE_VALUE_MASK_U8_2: usize = size_of::<u8>() - 1;

impl TableOfRecentlyComparedBuffers {
    #[inline]
    pub unsafe fn make_container_string(ret: *mut basic_string<i8>, buf: *const u8, buf_size: usize) {
        <basic_string<i8>>::construct(ret);
        let _result = rt::guard(ret);
        copy::<*const i8, back_insert_iterator<basic_string<i8>>, i8>(
            buf as *const i8,
            buf.add(buf_size) as *const i8,
            back_inserter::<basic_string<i8>>(ret),
        );
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn make_container_u8(ret: *mut VectorWasmType, buf: *const u8, buf_size: usize) {
        *ret = VectorWasmType::new();
        let _result = rt::guard(ret);
        copy::<*const u8, back_insert_iterator<VectorWasmType>, u8>(
            buf,
            buf.add(buf_size),
            back_inserter::<VectorWasmType>(ret),
        );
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

impl GetMatchingContainerDictionaryEntries<basic_string<i8>> for TableOfRecentlyComparedBuffers {
    #[inline(always)]
    unsafe fn get_matching_container_dictionary_entries(
        ret: *mut VectorStringDictionaryEntryAllocator,
        val: *const basic_string<i8>,
        buf1: *const u8,
        buf2: *const u8,
        buf_size: usize,
    ) {
        TableOfRecentlyComparedBuffers::get_matching_container_dictionary_entries_with_buf1_string(
            ret, val, buf1, buf2, buf_size,
        )
    }
}

impl GetMatchingContainerDictionaryEntries<VectorI32Allocator> for TableOfRecentlyComparedBuffers {
    #[inline(always)]
    unsafe fn get_matching_container_dictionary_entries(
        ret: *mut VectorI32VectorDictionaryEntryAllocator,
        val: *const VectorI32Allocator,
        buf1: *const u8,
        buf2: *const u8,
        buf_size: usize,
    ) {
        TableOfRecentlyComparedBuffers::get_matching_container_dictionary_entries_with_buf1::<
            i32,
            { BUF_SIZE_VALUE_MASK_I32 },
        >(ret, val, buf1, buf2, buf_size)
    }
}

impl GetMatchingContainerDictionaryEntries<VectorU16Allocator> for TableOfRecentlyComparedBuffers {
    #[inline(always)]
    unsafe fn get_matching_container_dictionary_entries(
        ret: *mut VectorU16VectorDictionaryEntryAllocator,
        val: *const VectorU16Allocator,
        buf1: *const u8,
        buf2: *const u8,
        buf_size: usize,
    ) {
        TableOfRecentlyComparedBuffers::get_matching_container_dictionary_entries_with_buf1::<
            u16,
            { BUF_SIZE_VALUE_MASK_U16 },
        >(ret, val, buf1, buf2, buf_size)
    }
}

impl GetMatchingContainerDictionaryEntries<VectorWasmType> for TableOfRecentlyComparedBuffers {
    #[inline(always)]
    unsafe fn get_matching_container_dictionary_entries(
        ret: *mut VectorU8VectorDictionaryEntryAllocator,
        val: *const VectorWasmType,
        buf1: *const u8,
        buf2: *const u8,
        buf_size: usize,
    ) {
        TableOfRecentlyComparedBuffers::get_matching_container_dictionary_entries_with_buf1_u8(
            ret, val, buf1, buf2, buf_size,
        )
    }
}

pub trait GetRandomSide_2<ContainerT, const N: usize>: Sized {
    unsafe fn get_random_side(
        ret: *mut optional_2<
            DictionaryEntry<ContainerT>,
            __optional_move_base<DictionaryEntry<ContainerT>, __optional_destruct_base<DictionaryEntry<ContainerT>>>,
        >,
        prng: BitGenRef,
        buf1: *const u8,
        buf2: *const u8,
        buf_size: usize,
    );
}

impl GetRandomSide_2<basic_string<i8>, 0> for TableOfRecentlyComparedBuffers {
    #[inline(always)]
    unsafe fn get_random_side(
        ret: *mut OptionalStringDictionaryEntry,
        prng: BitGenRef,
        buf1: *const u8,
        buf2: *const u8,
        buf_size: usize,
    ) {
        TableOfRecentlyComparedBuffers::get_random_side_string(ret, prng, buf1, buf2, buf_size)
    }
}

impl<T: Copy, const N: usize> GetRandomSide_2<vector<T, allocator<T>>, N> for TableOfRecentlyComparedBuffers
where
    DictionaryEntry<vector<T, allocator<T>>>: rt::Destroy,
    Self: MakeContainer<T, vector<T, allocator<T>>>,
{
    #[inline(always)]
    unsafe fn get_random_side(
        ret: *mut optional_2<
            DictionaryEntry<vector<T, allocator<T>>>,
            __optional_move_base<
                DictionaryEntry<vector<T, allocator<T>>>,
                __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
            >,
        >,
        prng: BitGenRef,
        buf1: *const u8,
        buf2: *const u8,
        buf_size: usize,
    ) {
        TableOfRecentlyComparedBuffers::get_random_side::<T, N>(ret, prng, buf1, buf2, buf_size)
    }
}

pub trait MakeContainer<T, ContainerT>: Sized {
    unsafe fn make_container(ret: *mut ContainerT, buf: *const u8, buf_size: usize);
}

impl MakeContainer<i32, VectorI32Allocator> for TableOfRecentlyComparedBuffers {
    #[inline(always)]
    unsafe fn make_container(ret: *mut VectorI32Allocator, buf: *const u8, buf_size: usize) {
        TableOfRecentlyComparedBuffers::make_container::<i32>(ret, buf, buf_size)
    }
}

impl MakeContainer<u16, VectorU16Allocator> for TableOfRecentlyComparedBuffers {
    #[inline(always)]
    unsafe fn make_container(ret: *mut VectorU16Allocator, buf: *const u8, buf_size: usize) {
        TableOfRecentlyComparedBuffers::make_container::<u16>(ret, buf, buf_size)
    }
}

impl MakeContainer<u8, VectorWasmType> for TableOfRecentlyComparedBuffers {
    #[inline(always)]
    unsafe fn make_container(ret: *mut VectorWasmType, buf: *const u8, buf_size: usize) {
        TableOfRecentlyComparedBuffers::make_container_u8(ret, buf, buf_size)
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

pub trait Get<T, const N: usize, const I: i32>: Sized {
    unsafe fn get(this: *const TablesOfRecentCompares) -> *const TableOfRecentCompares<T, N>;
}

impl Get<u8, 4096, 1> for TablesOfRecentCompares {
    #[inline(always)]
    unsafe fn get(this: *const Self) -> *const TableOfRecentCompares<u8, 4096> { TablesOfRecentCompares::get_1(this) }
}

impl Get<u16, 2048, 2> for TablesOfRecentCompares {
    #[inline(always)]
    unsafe fn get(this: *const Self) -> *const TableOfRecentCompares<u16, 2048> { TablesOfRecentCompares::get_2(this) }
}

impl Get<u32, 1024, 4> for TablesOfRecentCompares {
    #[inline(always)]
    unsafe fn get(this: *const Self) -> *const TableOfRecentCompares<u32, 1024> { TablesOfRecentCompares::get_4(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntegerDictionary<T> {
    pub dictionary: vector<T, allocator<T>>,
}

impl<T: Copy> IntegerDictionary<T> {
    #[inline]
    pub unsafe fn new() -> Self { Self { dictionary: vector::<T, allocator<T>>::new() } }

    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self { dictionary: vector::<T, allocator<T>>::new_move(&raw mut (*p1).dictionary) }
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self)
    where
        vector<T, allocator<T>>:
            ConstructCopy<*const vector<T, allocator<T>>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        <vector<T, allocator<T>> as ConstructCopy<
            *const vector<T, allocator<T>>,
            0,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            0,
        >>::construct_copy(&raw mut (*this).dictionary, &raw const (*p1).dictionary);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { vector::<T, allocator<T>>::destroy(&raw mut (*this).dictionary); }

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
            vector::<T, allocator<T>>::assign_move(&raw mut (*this).dictionary, t.live());
        }
    }

    #[inline]
    pub unsafe fn add_entry_2(this: *mut Self, val: T)
    where
        __split_buffer<T>: rt::Destroy,
    {
        vector::<T, allocator<T>>::push_back_3(&raw mut (*this).dictionary, val);
    }

    #[inline]
    pub unsafe fn add_entry(this: *mut Self, val: T)
    where
        __split_buffer<T>: rt::Destroy,
    {
        vector::<T, allocator<T>>::push_back(&raw mut (*this).dictionary, val);
    }

    #[inline]
    pub unsafe fn is_empty(this: *const Self) -> bool {
        vector::<T, allocator<T>>::empty(&raw const (*this).dictionary)
    }

    #[inline]
    pub unsafe fn get_random_saved_entry(this: *const Self, prng: BitGenRef) -> T {
        *vector::<T, allocator<T>>::index_const(
            &raw const (*this).dictionary,
            choose_offset(vector::<T, allocator<T>>::size(&raw const (*this).dictionary), prng),
        )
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
        let random_offset = TableOfRecentCompares::<U, N>::get_random_offset::<K>(table, prng);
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
    pub unsafe fn size(this: *const Self) -> usize { vector::<T, allocator<T>>::size(&raw const (*this).dictionary) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainerDictionary<ContainerT> {
    pub dictionary: vector<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>,
}

impl<ContainerT: Copy> ContainerDictionary<ContainerT> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { dictionary: vector::<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>::new() }
    }

    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self {
            dictionary: vector::<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>::new_move(
                &raw mut (*p1).dictionary,
            ),
        }
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self)
    where
        VectorConstructTransaction<
            DictionaryEntry<ContainerT>,
            allocator<DictionaryEntry<ContainerT>>,
            vector<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>,
        >: rt::Destroy,
        ContainerT: ConstructCopy<*const ContainerT, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        vector::<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>::construct_copy_vector_3(
            &raw mut (*this).dictionary,
            &raw const (*p1).dictionary,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        ContainerT: Destroy<(), (), (), 0, 0, 0>,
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
            raw_hash_set<FlatHashSetPolicy<DictionaryEntry<ContainerT>>>,
        >: rt::Destroy,
        vector<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>:
            rt::Destroy + Insert_2<ContainerT, __wrap_iter<*const DictionaryEntry<ContainerT>>>,
        TableOfRecentlyComparedBuffers: GetMatchingContainerDictionaryEntries<ContainerT>,
        raw_hash_set<FlatHashSetPolicy<DictionaryEntry<ContainerT>>>: FindOrPrepareInsertSmall_2<ContainerT>
            + EqualTo<
                *const DictionaryEntry<ContainerT>,
                DictionaryEntry<ContainerT>,
                DictionaryEntry<ContainerT>,
                (),
                (),
            >,
        ContainerT: Size
            + ConstructCopy<*const ContainerT, 0, (), (), (), (), (), (), (), (), (), (), 0>
            + Destroy<(), (), (), 0, 0, 0>,
        HashElement<Hash<DictionaryEntry<ContainerT>>, true, 0>:
            Call<*const DictionaryEntry<ContainerT>, DictionaryEntry<ContainerT>>,
        FlatHashSetPolicy<DictionaryEntry<ContainerT>>: Value,
        FunctionRef_4: function_ref::New<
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
    pub unsafe fn is_empty(this: *const Self) -> bool {
        vector::<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>::empty(
            &raw const (*this).dictionary,
        )
    }

    #[inline]
    pub unsafe fn get_random_saved_entry(this: *const Self, prng: BitGenRef) -> *const DictionaryEntry<ContainerT> {
        vector::<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>::index_const(
            &raw const (*this).dictionary,
            choose_offset(
                vector::<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>::size(
                    &raw const (*this).dictionary,
                ),
                prng,
            ),
        )
    }

    #[inline]
    pub unsafe fn get_random_torc_entry<const N: usize>(
        ret: *mut optional_2<
            DictionaryEntry<ContainerT>,
            __optional_move_base<DictionaryEntry<ContainerT>, __optional_destruct_base<DictionaryEntry<ContainerT>>>,
        >,
        val: *const ContainerT,
        mut prng: BitGenRef,
        torc: *const TablesOfRecentCompares,
    ) where
        optional_2<
            DictionaryEntry<ContainerT>,
            __optional_move_base<DictionaryEntry<ContainerT>, __optional_destruct_base<DictionaryEntry<ContainerT>>>,
        >: rt::Destroy,
        vector<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>: rt::Destroy,
        TableOfRecentlyComparedBuffers:
            GetMatchingContainerDictionaryEntries<ContainerT> + GetRandomSide_2<ContainerT, N>,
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
        *ret = optional_2::<
            DictionaryEntry<ContainerT>,
            __optional_move_base<DictionaryEntry<ContainerT>, __optional_destruct_base<DictionaryEntry<ContainerT>>>,
        >::from_nullopt_t(NULLOPT);
        let _result = rt::guard(ret);
        // Get from mem_cmp_table or i*_cmp_table with 50/50 probability.
        if random_bool(prng) {
            let memcmp_entry =
                TableOfRecentlyComparedBuffers::get_random_entry(TablesOfRecentCompares::get_0(torc), prng);
            let mut matches = rt::room::<vector<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>>();
            <TableOfRecentlyComparedBuffers as GetMatchingContainerDictionaryEntries<ContainerT>>::get_matching_container_dictionary_entries(&raw mut matches, val, array::<u8, 128>::data_const(&raw const (*memcmp_entry).buf1), array::<u8, 128>::data_const(&raw const (*memcmp_entry).buf2), (*memcmp_entry).buf_size);
            let _matches = rt::guard(&raw mut matches);
            if !vector::<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>::empty(&raw const matches)
            {
                optional_2::<
                    DictionaryEntry<ContainerT>,
                    __optional_move_base<
                        DictionaryEntry<ContainerT>,
                        __optional_destruct_base<DictionaryEntry<ContainerT>>,
                    >,
                >::assign_v::<*const DictionaryEntry<ContainerT>>(
                    ret,
                    vector::<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>::index_const(
                        &raw const matches,
                        choose_offset(
                            vector::<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>::size(
                                &raw const matches,
                            ),
                            prng,
                        ),
                    ),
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
                    <TableOfRecentlyComparedBuffers as GetRandomSide_2<ContainerT, N>>::get_random_side(
                        t.p(),
                        prng,
                        array::<u8, 128>::data_const(&raw const (*memcmp_entry).buf1),
                        array::<u8, 128>::data_const(&raw const (*memcmp_entry).buf2),
                        (*memcmp_entry).buf_size,
                    );
                    optional_2::<
                        DictionaryEntry<ContainerT>,
                        __optional_move_base<
                            DictionaryEntry<ContainerT>,
                            __optional_destruct_base<DictionaryEntry<ContainerT>>,
                        >,
                    >::assign_move(ret, t.live());
                }
            }
        } else {
            let swap_byte_order = random_bool(prng);
            match uniform_bit_gen_ref::<i32, uniform_int_distribution<i32, u32>>(&raw mut prng, 0, 3) {
                0 => {
                    let i32_entry = TableOfRecentCompares::<u32, 1024>::get_random_entry::<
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
                    if !vector::<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>::empty(
                        &raw const matches,
                    ) {
                        optional_2::<
                            DictionaryEntry<ContainerT>,
                            __optional_move_base<
                                DictionaryEntry<ContainerT>,
                                __optional_destruct_base<DictionaryEntry<ContainerT>>,
                            >,
                        >::assign_v::<*const DictionaryEntry<ContainerT>>(
                            ret,
                            vector::<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>::index_const(
                                &raw const matches,
                                choose_offset(
                                    vector::<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>::size(
                                        &raw const matches,
                                    ),
                                    prng,
                                ),
                            ),
                        );
                    }
                }
                1 => {
                    // Somewhere in the past we observe that some implicit type
                    // promotion will lead to no match found. So we try to cast 64bit
                    // types to 32bit types and find matches. Demotion is explicit so we
                    // do not consider that here.
                    let i64_entry = TableOfRecentCompares::<usize, 512>::get_random_entry::<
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
                    if !vector::<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>::empty(
                        &raw const matches,
                    ) {
                        optional_2::<
                            DictionaryEntry<ContainerT>,
                            __optional_move_base<
                                DictionaryEntry<ContainerT>,
                                __optional_destruct_base<DictionaryEntry<ContainerT>>,
                            >,
                        >::assign_v::<*const DictionaryEntry<ContainerT>>(
                            ret,
                            vector::<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>::index_const(
                                &raw const matches,
                                choose_offset(
                                    vector::<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>::size(
                                        &raw const matches,
                                    ),
                                    prng,
                                ),
                            ),
                        );
                    }
                }
                2 => {
                    let i64_entry = TableOfRecentCompares::<usize, 512>::get_random_entry::<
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
                    if !vector::<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>::empty(
                        &raw const matches,
                    ) {
                        optional_2::<
                            DictionaryEntry<ContainerT>,
                            __optional_move_base<
                                DictionaryEntry<ContainerT>,
                                __optional_destruct_base<DictionaryEntry<ContainerT>>,
                            >,
                        >::assign_v::<*const DictionaryEntry<ContainerT>>(
                            ret,
                            vector::<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>::index_const(
                                &raw const matches,
                                choose_offset(
                                    vector::<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>::size(
                                        &raw const matches,
                                    ),
                                    prng,
                                ),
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
    pub unsafe fn size(this: *const Self) -> usize {
        vector::<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>::size(
            &raw const (*this).dictionary,
        )
    }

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
        vector<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>:
            rt::Destroy + Insert_2<ContainerT, __wrap_iter<*const DictionaryEntry<ContainerT>>>,
        ContainerT: Size,
        TableOfRecentlyComparedBuffers: GetMatchingContainerDictionaryEntries<ContainerT>,
    {
        {
            let mut t = rt::room!([bool; 2]);
            *(&raw mut t as *mut bool) = false;
            *(&raw mut t as *mut bool).add(1) = true;
            let range = initializer_list::<bool> { __begin: &raw mut t as *const bool, __size: 2 };
            for swap_byte_order in rt::values(range.begin(), range.end()) {
                if <ContainerT as Size>::size(val) >= 4 {
                    let range_2 = TableOfRecentCompares::<u32, 1024>::get_table(TablesOfRecentCompares::get_4(torc));
                    for i in rt::each(
                        ArrayCompareEntry1024::begin_const(range_2).__i,
                        ArrayCompareEntry1024::end_const(range_2).__i,
                    ) {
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
                        <vector<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>> as Insert_2<
                            ContainerT,
                            __wrap_iter<*const DictionaryEntry<ContainerT>>,
                        >>::insert(
                            &raw mut (*this).dictionary,
                            __wrap_iter::<*const DictionaryEntry<ContainerT>>::from_ptr(vector::<
                                DictionaryEntry<ContainerT>,
                                allocator<DictionaryEntry<ContainerT>>,
                            >::end(
                                &raw mut (*this).dictionary
                            )),
                            vector::<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>::begin_const(
                                &raw const dict_entries_32,
                            ),
                            vector::<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>::end_const(
                                &raw const dict_entries_32,
                            ),
                        );
                    }
                    let range_3 = TableOfRecentCompares::<usize, 512>::get_table(TablesOfRecentCompares::get_8(torc));
                    for i in rt::each(
                        ArrayCompareEntry512::begin_const(range_3).__i,
                        ArrayCompareEntry512::end_const(range_3).__i,
                    ) {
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
                        <vector<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>> as Insert_2<
                            ContainerT,
                            __wrap_iter<*const DictionaryEntry<ContainerT>>,
                        >>::insert(
                            &raw mut (*this).dictionary,
                            __wrap_iter::<*const DictionaryEntry<ContainerT>>::from_ptr(vector::<
                                DictionaryEntry<ContainerT>,
                                allocator<DictionaryEntry<ContainerT>>,
                            >::end(
                                &raw mut (*this).dictionary
                            )),
                            vector::<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>::begin_const(
                                &raw const dict_entries_32,
                            ),
                            vector::<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>::end_const(
                                &raw const dict_entries_32,
                            ),
                        );
                    }
                }
                if <ContainerT as Size>::size(val) >= 8 {
                    let range_2 = TableOfRecentCompares::<usize, 512>::get_table(TablesOfRecentCompares::get_8(torc));
                    for i in rt::each(
                        ArrayCompareEntry512::begin_const(range_2).__i,
                        ArrayCompareEntry512::end_const(range_2).__i,
                    ) {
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
                        <vector<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>> as Insert_2<
                            ContainerT,
                            __wrap_iter<*const DictionaryEntry<ContainerT>>,
                        >>::insert(
                            &raw mut (*this).dictionary,
                            __wrap_iter::<*const DictionaryEntry<ContainerT>>::from_ptr(vector::<
                                DictionaryEntry<ContainerT>,
                                allocator<DictionaryEntry<ContainerT>>,
                            >::end(
                                &raw mut (*this).dictionary
                            )),
                            vector::<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>::begin_const(
                                &raw const dict_entries_64,
                            ),
                            vector::<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>::end_const(
                                &raw const dict_entries_64,
                            ),
                        );
                    }
                }
            }
        }
    }
}

impl ContainerDictionary<basic_string<i8>> {
    #[inline]
    pub unsafe fn add_entry_string(this: *mut Self, val: *mut DictionaryEntry<basic_string<i8>>) {
        VectorStringDictionaryEntryAllocator::push_back_move_move_3(&raw mut (*this).dictionary, val);
    }
}

impl<T: Copy> ContainerDictionary<vector<T, allocator<T>>> {
    #[inline]
    pub unsafe fn add_entry(this: *mut Self, val: *mut DictionaryEntry<vector<T, allocator<T>>>)
    where
        __split_buffer<DictionaryEntry<vector<T, allocator<T>>>>: rt::Destroy,
    {
        vector::<DictionaryEntry<vector<T, allocator<T>>>, allocator<DictionaryEntry<vector<T, allocator<T>>>>>::push_back_move_move_6(&raw mut (*this).dictionary, val);
    }
}

pub trait AddEntry<ContainerT>: Sized {
    unsafe fn add_entry(this: *mut Self, val: *mut DictionaryEntry<ContainerT>);
}

impl AddEntry<basic_string<i8>> for ContainerDictionary<basic_string<i8>> {
    #[inline(always)]
    unsafe fn add_entry(this: *mut Self, val: *mut DictionaryEntry<basic_string<i8>>) {
        ContainerDictionary::<basic_string<i8>>::add_entry_string(this, val)
    }
}

impl<T: Copy> AddEntry<vector<T, allocator<T>>> for ContainerDictionary<vector<T, allocator<T>>>
where
    __split_buffer<DictionaryEntry<vector<T, allocator<T>>>>: rt::Destroy,
{
    #[inline(always)]
    unsafe fn add_entry(this: *mut Self, val: *mut DictionaryEntry<vector<T, allocator<T>>>) {
        ContainerDictionary::<vector<T, allocator<T>>>::add_entry(this, val)
    }
}
