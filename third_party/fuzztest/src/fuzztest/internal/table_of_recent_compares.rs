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
use crate::include::v8_maybe::NewWithZone;
use crate::lib::absl::functional::function_ref::{FunctionRef, New};
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::absl::random::distributions::{bernoulli, uniform_bit_gen_ref};
use crate::lib::absl::random::uniform_int_distribution::uniform_int_distribution;
use crate::lib::algorithm::{
    AssignMove, AssignWithValue, CallWithFirst, CallWithValue, CopyN, __copy_impl, __equal_to, copy_2, search,
};
use crate::lib::array::array;
use crate::lib::functional::{Eq, equal_to};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, back_insert_iterator, back_inserter, eq_wrap_iter, sub_wrap_iter};
use crate::lib::memory::{ConstructAtChunkSourceChunk, Destroy_2, allocator};
use crate::lib::optional::{NULLOPT, __optional_destruct_base, __optional_move_base, optional, optional_2};
use crate::lib::split_buffer::{SplitBufferConstructTransaction, __split_buffer};
use crate::lib::string::string;
use crate::lib::vector::{
    VectorConstructTransaction, VectorI32DictionaryEntry, VectorStringDictionaryEntry, VectorU16DictionaryEntry,
    VectorU8DictionaryEntry, vector,
};
use crate::test_::unittests::copies::lib::optional::eq_usize;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{
    FlatHashSetPolicy, FlatHashSetU16Allocator, FlatHashSetU32Allocator, FlatHashSetU8Allocator, flat_hash_set,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::HashKey;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    FindOrPrepareInsertSmallString, Value, raw_hash_set_2,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{
    Hash, HashStateBase, HashWithSeedWithValue, MixingHashState,
};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryEntry<ContainerT> {
    /// Index to insert this entry.
    pub position_hint: optional_2<usize>,
    /// Entry content.
    pub value: ContainerT,
}

impl DictionaryEntry<string> {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { position_hint: other.position_hint, value: string::new_copy(other.value.p()) }
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().position_hint = other.position_hint;
        self.value.assign_move(other.value.p());
        self.p()
    }

    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().position_hint = other.position_hint;
        self.value.assign_str_str_2(other.value.p());
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.value.destroy(); }
}

impl<ContainerT: Copy> DictionaryEntry<ContainerT> {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self
    where
        ContainerT: NewWithZone<Ptr<ContainerT>, false, (), (), (), false>,
    {
        Self {
            position_hint: other.position_hint,
            value: <ContainerT as NewWithZone<Ptr<ContainerT>, false, (), (), (), false>>::new(other.value.p()),
        }
    }
}

impl<T: Copy> DictionaryEntry<vector<T, allocator<T>>> {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    {
        Self { position_hint: other.position_hint, value: vector::new_copy(other.value.p()) }
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().position_hint = other.position_hint;
        self.value.assign_move(other.value.p());
        self.p()
    }

    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self>
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
        Ptr<T>: CopyN<Ptr<T>, ()>,
    {
        self.m().position_hint = other.position_hint;
        self.value.assign_value(other.value.p());
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.value.destroy(); }
}

impl DictionaryEntry<vector<u8, allocator<u8>>> {
    #[inline]
    pub unsafe fn assign_u8(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().position_hint = other.position_hint;
        self.value.assign_value_vector_2(other.value.p());
        self.p()
    }
}

rt::forward!(DictionaryEntry<string> as NewWithZone<Ptr<DictionaryEntry<string>>, false, (), (), (), false>: new(other: Ptr<DictionaryEntry<string>>) -> Self = Self::new_copy);
rt::forward!(DictionaryEntry<string> as AssignMove: assign_move(&self, other: Ptr<DictionaryEntry<string>>) -> Ptr<DictionaryEntry<string>> = Self::assign_move);
rt::forward!(DictionaryEntry<string> as Destroy_2: destroy(&self) = Self::destroy);

impl<T: Copy> NewWithZone<Ptr<DictionaryEntry<vector<T, allocator<T>>>>, false, (), (), (), false>
    for DictionaryEntry<vector<T, allocator<T>>>
where
    VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
{
    #[inline(always)]
    unsafe fn new(other: Ptr<DictionaryEntry<vector<T, allocator<T>>>>) -> Self {
        DictionaryEntry::<vector<T, allocator<T>>>::new_copy(other)
    }
}

impl<T: Copy> AssignMove for DictionaryEntry<vector<T, allocator<T>>> {
    #[inline(always)]
    unsafe fn assign_move(
        &self,
        other: Ptr<DictionaryEntry<vector<T, allocator<T>>>>,
    ) -> Ptr<DictionaryEntry<vector<T, allocator<T>>>> {
        DictionaryEntry::<vector<T, allocator<T>>>::assign_move(self, other)
    }
}

impl<T: Copy> Destroy_2 for DictionaryEntry<vector<T, allocator<T>>> {
    #[inline(always)]
    unsafe fn destroy(&self) { DictionaryEntry::<vector<T, allocator<T>>>::destroy(self) }
}

impl rt::Destroy for DictionaryEntry<string> {
    #[inline(always)]
    unsafe fn destroy(this: *mut DictionaryEntry<string>) { DictionaryEntry::<string>::destroy(&*this) }
}

impl rt::Destroy for DictionaryEntry<vector<i32, allocator<i32>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut DictionaryEntry<vector<i32, allocator<i32>>>) {
        DictionaryEntry::<vector<i32, allocator<i32>>>::destroy(&*this)
    }
}

impl rt::Destroy for DictionaryEntry<vector<u8, allocator<u8>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut DictionaryEntry<vector<u8, allocator<u8>>>) {
        DictionaryEntry::<vector<u8, allocator<u8>>>::destroy(&*this)
    }
}

impl rt::Destroy for DictionaryEntry<vector<u16, allocator<u16>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut DictionaryEntry<vector<u16, allocator<u16>>>) {
        DictionaryEntry::<vector<u16, allocator<u16>>>::destroy(&*this)
    }
}

pub unsafe fn swap_byte_order_u32(x: u32) -> u32 { x.swap_bytes() }

pub unsafe fn swap_byte_order_usize(x: usize) -> usize { x.swap_bytes() }

rt::forward!(u32 as SwapByteOrder: swap_byte_order(x: Self) -> Self = swap_byte_order_u32);
rt::forward!(usize as SwapByteOrder: swap_byte_order(x: Self) -> Self = swap_byte_order_usize);

pub unsafe fn eq_string(lhs: Ptr<DictionaryEntry<string>>, rhs: Ptr<DictionaryEntry<string>>) -> bool {
    eq_usize(lhs.position_hint.p(), rhs.position_hint.p()) && crate::lib::string::eq(lhs.value.p(), rhs.value.p())
}

pub unsafe fn eq<T: Copy>(
    lhs: Ptr<DictionaryEntry<vector<T, allocator<T>>>>,
    rhs: Ptr<DictionaryEntry<vector<T, allocator<T>>>>,
) -> bool {
    eq_usize(lhs.position_hint.p(), rhs.position_hint.p()) && crate::lib::vector::eq(lhs.value.p(), rhs.value.p())
}

rt::forward!(Ptr<DictionaryEntry<string>> as Eq<string>: eq(lhs: Self, rhs: Self) -> bool = eq_string);

impl<T: Copy> Eq<vector<T, allocator<T>>> for Ptr<DictionaryEntry<vector<T, allocator<T>>>> {
    #[inline(always)]
    unsafe fn eq(lhs: Self, rhs: Self) -> bool { eq::<T>(lhs, rhs) }
}

pub trait Combine<Ts0>: Sized {
    unsafe fn combine(state: MixingHashState, value: optional_2<usize>, values: Ptr<Ts0>) -> MixingHashState;
}

pub unsafe fn absl_hash_value<ContainerT: Copy>(
    h: MixingHashState,
    m: Ptr<DictionaryEntry<ContainerT>>,
) -> MixingHashState
where
    HashStateBase: Combine<ContainerT>,
{
    <HashStateBase as Combine<ContainerT>>::combine(h, m.position_hint, m.value.p())
}

pub unsafe fn absl_hash_value_u8(
    h: MixingHashState,
    m: Ptr<DictionaryEntry<vector<u8, allocator<u8>>>>,
) -> MixingHashState {
    HashStateBase::combine_with_value_usize_optional_u8(h, m.position_hint, m.value.p())
}

#[inline]
pub unsafe fn choose_offset(size: usize, mut prng: BitGenRef) -> usize {
    uniform_bit_gen_ref::<_, uniform_int_distribution<usize>>(prng.p(), 0, size)
}

#[inline]
pub unsafe fn random_bool(mut prng: BitGenRef) -> bool { bernoulli(prng.p(), 0.5) }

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
        &self,
        ret: Ptr<vector<i8, allocator<i8>>>,
        val: i8,
        min: i8,
        max: i8,
    ) {
        rt::scoped!(FlatHashSetU8Allocator, dictionary_set = FlatHashSetU8Allocator::new());
        // Some simple optimization.
        if min == i8::MIN && max == i8::MAX {
            let mut i: usize = 0;
            while i < self.get_size::<{ Self::TABLE_SIZE }>() {
                let dict_entry = self.get_matching_integer_dictionary_entry_i8(val, i);
                if dict_entry.has_value() {
                    raw_hash_set_2::<FlatHashSetPolicy<u8>>::insert_0::<i8, ()>(
                        &dictionary_set,
                        dict_entry.deref_mut(),
                    );
                }
                i += 1;
            }
        } else {
            let mut i: usize = 0;
            while i < self.get_size::<{ Self::TABLE_SIZE }>() {
                let dict_entry = self.get_matching_integer_dictionary_entry_with_min_i8(val, i, min, max);
                if dict_entry.has_value() {
                    raw_hash_set_2::<FlatHashSetPolicy<u8>>::insert_0::<i8, ()>(
                        &dictionary_set,
                        dict_entry.deref_mut(),
                    );
                }
                i += 1;
            }
        }
        *ret.m() = vector::with_first_first_2(
            raw_hash_set_2::<FlatHashSetPolicy<u8>>::begin_mut::<u8>(&dictionary_set),
            raw_hash_set_2::<FlatHashSetPolicy<u8>>::end_mut::<u8>(&dictionary_set),
        );
    }

    #[inline]
    pub unsafe fn get_matching_integer_dictionary_entries_u8(
        &self,
        ret: Ptr<vector<u8, allocator<u8>>>,
        val: u8,
        min: u8,
        max: u8,
    ) {
        rt::scoped!(FlatHashSetU8Allocator, dictionary_set = FlatHashSetU8Allocator::new());
        // Some simple optimization.
        if min == u8::MIN && max == u8::MAX {
            let mut i: usize = 0;
            while i < self.get_size::<{ Self::TABLE_SIZE }>() {
                let dict_entry = self.get_matching_integer_dictionary_entry_u8(val, i);
                if dict_entry.has_value() {
                    raw_hash_set_2::<FlatHashSetPolicy<u8>>::insert::<u8, u8, Hash<u8>>(
                        &dictionary_set,
                        *dict_entry.deref_mut(),
                    );
                }
                i += 1;
            }
        } else {
            let mut i: usize = 0;
            while i < self.get_size::<{ Self::TABLE_SIZE }>() {
                let dict_entry = self.get_matching_integer_dictionary_entry_with_min_u8(val, i, min, max);
                if dict_entry.has_value() {
                    raw_hash_set_2::<FlatHashSetPolicy<u8>>::insert::<u8, u8, Hash<u8>>(
                        &dictionary_set,
                        *dict_entry.deref_mut(),
                    );
                }
                i += 1;
            }
        }
        *ret.m() = vector::with_first_first_2(
            raw_hash_set_2::<FlatHashSetPolicy<u8>>::begin_mut::<u8>(&dictionary_set),
            raw_hash_set_2::<FlatHashSetPolicy<u8>>::end_mut::<u8>(&dictionary_set),
        );
    }

    /// Returns the matched other-side of a comparison pair:
    ///    val = 5, for comparison pair [5, 10], returns 10.
    ///    if no match, returns std::nullopt.
    #[inline]
    pub unsafe fn get_matching_integer_dictionary_entry_i8(&self, val: i8, idx: usize) -> optional_2<i8> {
        let mut result = optional_2::<i8>::from_nullopt_t(NULLOPT);
        if self.table.index(idx).lhs as i8 == val {
            result = optional_2::from_value(self.table.index(idx).rhs as i8);
        } else if self.table.index(idx).rhs as i8 == val {
            result = optional_2::from_value(self.table.index(idx).lhs as i8);
        }
        result
    }

    #[inline]
    pub unsafe fn get_matching_integer_dictionary_entry_u8(&self, val: u8, idx: usize) -> optional_2<u8> {
        let mut result = optional_2::<u8>::from_nullopt_t(NULLOPT);
        if self.table.index(idx).lhs == val {
            result = optional_2::from_value(self.table.index(idx).rhs);
        } else if self.table.index(idx).rhs == val {
            result = optional_2::from_value(self.table.index(idx).lhs);
        }
        result
    }

    /// Returns the matched other-side in [min, max] or std::nullopt.
    #[inline]
    pub unsafe fn get_matching_integer_dictionary_entry_with_min_i8(
        &self,
        val: i8,
        idx: usize,
        min: i8,
        max: i8,
    ) -> optional_2<i8> {
        let result = self.get_matching_integer_dictionary_entry_i8(val, idx);
        if result.has_value() {
            if *result.deref_mut() < min || *result.deref_mut() > max {
                result.assign(NULLOPT);
            }
        }
        result
    }

    #[inline]
    pub unsafe fn get_matching_integer_dictionary_entry_with_min_u8(
        &self,
        val: u8,
        idx: usize,
        min: u8,
        max: u8,
    ) -> optional_2<u8> {
        let result = self.get_matching_integer_dictionary_entry_u8(val, idx);
        if result.has_value() {
            if *result.deref_mut() < min || *result.deref_mut() > max {
                result.assign(NULLOPT);
            }
        }
        result
    }

    #[inline]
    pub unsafe fn get_random_side_i8(&self, prng: BitGenRef, idx: usize, min: i8, max: i8) -> optional_2<i8> {
        let mut result = optional_2::<i8>::from_nullopt_t(NULLOPT);
        let entry = self.table.index(idx);
        if random_bool(prng) {
            let val = entry.lhs as i8;
            if min <= val && val <= max {
                result = optional_2::from_value_2(val);
            }
        } else {
            let val = entry.rhs as i8;
            if min <= val && val <= max {
                result = optional_2::from_value_2(val);
            }
        }
        result
    }

    #[inline]
    pub unsafe fn get_random_side_u8(&self, prng: BitGenRef, idx: usize, min: u8, max: u8) -> optional_2<u8> {
        let mut result = optional_2::<u8>::from_nullopt_t(NULLOPT);
        let entry = self.table.index(idx);
        if random_bool(prng) {
            let val = entry.lhs;
            if min <= val && val <= max {
                result = optional_2::from_value_2(val);
            }
        } else {
            let val = entry.rhs;
            if min <= val && val <= max {
                result = optional_2::from_value_2(val);
            }
        }
        result
    }
}

impl TableOfRecentCompares<u32, 1024> {
    pub const TABLE_SIZE: usize = 4096 / size_of::<u32>();

    #[inline]
    pub unsafe fn get_matching_integer_dictionary_entries_i32(
        &self,
        ret: Ptr<vector<i32, allocator<i32>>>,
        val: i32,
        min: i32,
        max: i32,
    ) {
        rt::scoped!(FlatHashSetU32Allocator, dictionary_set = FlatHashSetU32Allocator::new());
        // Some simple optimization.
        if min == i32::MIN && max == i32::MAX {
            let mut i: usize = 0;
            while i < self.get_size::<{ Self::TABLE_SIZE }>() {
                let dict_entry = self.get_matching_integer_dictionary_entry_i32(val, i);
                if dict_entry.has_value() {
                    raw_hash_set_2::<FlatHashSetPolicy<u32>>::insert_0::<i32, Hash<u32>>(
                        &dictionary_set,
                        dict_entry.deref_mut(),
                    );
                }
                i += 1;
            }
        } else {
            let mut i: usize = 0;
            while i < self.get_size::<{ Self::TABLE_SIZE }>() {
                let dict_entry = self.get_matching_integer_dictionary_entry_with_min_i32(val, i, min, max);
                if dict_entry.has_value() {
                    raw_hash_set_2::<FlatHashSetPolicy<u32>>::insert_0::<i32, Hash<u32>>(
                        &dictionary_set,
                        dict_entry.deref_mut(),
                    );
                }
                i += 1;
            }
        }
        *ret.m() = vector::with_first_first_2(
            raw_hash_set_2::<FlatHashSetPolicy<u32>>::begin_mut::<u32>(&dictionary_set),
            raw_hash_set_2::<FlatHashSetPolicy<u32>>::end_mut::<u32>(&dictionary_set),
        );
    }

    #[inline]
    pub unsafe fn get_matching_integer_dictionary_entries_u32(
        &self,
        ret: Ptr<vector<u32, allocator<u32>>>,
        val: u32,
        min: u32,
        max: u32,
    ) {
        rt::scoped!(FlatHashSetU32Allocator, dictionary_set = FlatHashSetU32Allocator::new());
        // Some simple optimization.
        if min == u32::MIN && max == u32::MAX {
            let mut i: usize = 0;
            while i < self.get_size::<{ Self::TABLE_SIZE }>() {
                let dict_entry = self.get_matching_integer_dictionary_entry_u32(val, i);
                if dict_entry.has_value() {
                    raw_hash_set_2::<FlatHashSetPolicy<u32>>::insert::<u32, u32, Hash<u32>>(
                        &dictionary_set,
                        *dict_entry.deref_mut(),
                    );
                }
                i += 1;
            }
        } else {
            let mut i: usize = 0;
            while i < self.get_size::<{ Self::TABLE_SIZE }>() {
                let dict_entry = self.get_matching_integer_dictionary_entry_with_min_u32(val, i, min, max);
                if dict_entry.has_value() {
                    raw_hash_set_2::<FlatHashSetPolicy<u32>>::insert::<u32, u32, Hash<u32>>(
                        &dictionary_set,
                        *dict_entry.deref_mut(),
                    );
                }
                i += 1;
            }
        }
        *ret.m() = vector::with_first_first_2(
            raw_hash_set_2::<FlatHashSetPolicy<u32>>::begin_mut::<u32>(&dictionary_set),
            raw_hash_set_2::<FlatHashSetPolicy<u32>>::end_mut::<u32>(&dictionary_set),
        );
    }

    #[inline]
    pub unsafe fn get_matching_integer_dictionary_entry_i32(&self, val: i32, idx: usize) -> optional_2<i32> {
        let mut result = optional_2::<i32>::from_nullopt_t(NULLOPT);
        if self.table.index(idx).lhs as i32 == val {
            result = optional_2::from_value(self.table.index(idx).rhs as i32);
        } else if self.table.index(idx).rhs as i32 == val {
            result = optional_2::from_value(self.table.index(idx).lhs as i32);
        }
        result
    }

    #[inline]
    pub unsafe fn get_matching_integer_dictionary_entry_u32(&self, val: u32, idx: usize) -> optional_2<u32> {
        let mut result = optional_2::<u32>::from_nullopt_t(NULLOPT);
        if self.table.index(idx).lhs == val {
            result = optional_2::from_value(self.table.index(idx).rhs);
        } else if self.table.index(idx).rhs == val {
            result = optional_2::from_value(self.table.index(idx).lhs);
        }
        result
    }

    #[inline]
    pub unsafe fn get_matching_integer_dictionary_entry_with_min_i32(
        &self,
        val: i32,
        idx: usize,
        min: i32,
        max: i32,
    ) -> optional_2<i32> {
        let result = self.get_matching_integer_dictionary_entry_i32(val, idx);
        if result.has_value() {
            if *result.deref_mut() < min || *result.deref_mut() > max {
                result.assign(NULLOPT);
            }
        }
        result
    }

    #[inline]
    pub unsafe fn get_matching_integer_dictionary_entry_with_min_u32(
        &self,
        val: u32,
        idx: usize,
        min: u32,
        max: u32,
    ) -> optional_2<u32> {
        let result = self.get_matching_integer_dictionary_entry_u32(val, idx);
        if result.has_value() {
            if *result.deref_mut() < min || *result.deref_mut() > max {
                result.assign(NULLOPT);
            }
        }
        result
    }

    #[inline]
    pub unsafe fn get_random_side_i32(&self, prng: BitGenRef, idx: usize, min: i32, max: i32) -> optional_2<i32> {
        let mut result = optional_2::<i32>::from_nullopt_t(NULLOPT);
        let entry = self.table.index(idx);
        if random_bool(prng) {
            let val = entry.lhs as i32;
            if min <= val && val <= max {
                result = optional_2::from_value_2(val);
            }
        } else {
            let val = entry.rhs as i32;
            if min <= val && val <= max {
                result = optional_2::from_value_2(val);
            }
        }
        result
    }

    #[inline]
    pub unsafe fn get_random_side_u32(&self, prng: BitGenRef, idx: usize, min: u32, max: u32) -> optional_2<u32> {
        let mut result = optional_2::<u32>::from_nullopt_t(NULLOPT);
        let entry = self.table.index(idx);
        if random_bool(prng) {
            let val = entry.lhs;
            if min <= val && val <= max {
                result = optional_2::from_value_2(val);
            }
        } else {
            let val = entry.rhs;
            if min <= val && val <= max {
                result = optional_2::from_value_2(val);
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
        &self,
        ret: Ptr<vector<u16, allocator<u16>>>,
        val: u16,
        min: u16,
        max: u16,
    ) {
        rt::scoped!(FlatHashSetU16Allocator, dictionary_set = FlatHashSetU16Allocator::new());
        // Some simple optimization.
        if min == u16::MIN && max == u16::MAX {
            let mut i: usize = 0;
            while i < self.get_size::<{ Self::TABLE_SIZE }>() {
                let dict_entry = self.get_matching_integer_dictionary_entry_u16(val, i);
                if dict_entry.has_value() {
                    raw_hash_set_2::<FlatHashSetPolicy<u16>>::insert::<u16, u16, Hash<u16>>(
                        &dictionary_set,
                        *dict_entry.deref_mut(),
                    );
                }
                i += 1;
            }
        } else {
            let mut i: usize = 0;
            while i < self.get_size::<{ Self::TABLE_SIZE }>() {
                let dict_entry = self.get_matching_integer_dictionary_entry_with_min_u16(val, i, min, max);
                if dict_entry.has_value() {
                    raw_hash_set_2::<FlatHashSetPolicy<u16>>::insert::<u16, u16, Hash<u16>>(
                        &dictionary_set,
                        *dict_entry.deref_mut(),
                    );
                }
                i += 1;
            }
        }
        *ret.m() = vector::with_first_first_2(
            raw_hash_set_2::<FlatHashSetPolicy<u16>>::begin_mut::<u16>(&dictionary_set),
            raw_hash_set_2::<FlatHashSetPolicy<u16>>::end_mut::<u16>(&dictionary_set),
        );
    }

    #[inline]
    pub unsafe fn get_matching_integer_dictionary_entry_u16(&self, val: u16, idx: usize) -> optional_2<u16> {
        let mut result = optional_2::<u16>::from_nullopt_t(NULLOPT);
        if self.table.index(idx).lhs == val {
            result = optional_2::from_value(self.table.index(idx).rhs);
        } else if self.table.index(idx).rhs == val {
            result = optional_2::from_value(self.table.index(idx).lhs);
        }
        result
    }

    #[inline]
    pub unsafe fn get_matching_integer_dictionary_entry_with_min_u16(
        &self,
        val: u16,
        idx: usize,
        min: u16,
        max: u16,
    ) -> optional_2<u16> {
        let result = self.get_matching_integer_dictionary_entry_u16(val, idx);
        if result.has_value() {
            if *result.deref_mut() < min || *result.deref_mut() > max {
                result.assign(NULLOPT);
            }
        }
        result
    }

    #[inline]
    pub unsafe fn get_random_side_u16(&self, prng: BitGenRef, idx: usize, min: u16, max: u16) -> optional_2<u16> {
        let mut result = optional_2::<u16>::from_nullopt_t(NULLOPT);
        let entry = self.table.index(idx);
        if random_bool(prng) {
            let val = entry.lhs;
            if min <= val && val <= max {
                result = optional_2::from_value_2(val);
            }
        } else {
            let val = entry.rhs;
            if min <= val && val <= max {
                result = optional_2::from_value_2(val);
            }
        }
        result
    }
}

impl<T: Copy, const N: usize> TableOfRecentCompares<T, N> {
    #[inline]
    pub unsafe fn get_table(&self) -> Ptr<array<CompareEntry<T>, N>> { self.table.p() }

    #[inline]
    pub unsafe fn get_size<const M: usize>(&self) -> usize { if self.compact { self.insert_index } else { M } }

    #[inline]
    pub unsafe fn get_random_offset<const M: usize>(&self, prng: BitGenRef) -> usize {
        let size = self.get_size::<M>();
        if size == 0 { 0 } else { choose_offset(size, prng) }
    }

    #[inline]
    pub unsafe fn get_random_entry<const M: usize>(&self, prng: BitGenRef) -> CompareEntry<T> {
        *self.table.index(self.get_random_offset::<M>(prng))
    }
}

rt::forward!(TableOfRecentCompares<u8, 4096> as GetMatchingIntegerDictionaryEntries<i8>: get_matching_integer_dictionary_entries(&self, ret: Ptr<vector<i8, allocator<i8>>>, val: i8, min: i8, max: i8) = Self::get_matching_integer_dictionary_entries_i8);
rt::forward!(TableOfRecentCompares<u8, 4096> as GetMatchingIntegerDictionaryEntries<u8>: get_matching_integer_dictionary_entries(&self, ret: Ptr<vector<u8, allocator<u8>>>, val: u8, min: u8, max: u8) = Self::get_matching_integer_dictionary_entries_u8);
rt::forward!(TableOfRecentCompares<u32, 1024> as GetMatchingIntegerDictionaryEntries<i32>: get_matching_integer_dictionary_entries(&self, ret: Ptr<vector<i32, allocator<i32>>>, val: i32, min: i32, max: i32) = Self::get_matching_integer_dictionary_entries_i32);
rt::forward!(TableOfRecentCompares<u32, 1024> as GetMatchingIntegerDictionaryEntries<u32>: get_matching_integer_dictionary_entries(&self, ret: Ptr<vector<u32, allocator<u32>>>, val: u32, min: u32, max: u32) = Self::get_matching_integer_dictionary_entries_u32);
rt::forward!(TableOfRecentCompares<u16, 2048> as GetMatchingIntegerDictionaryEntries<u16>: get_matching_integer_dictionary_entries(&self, ret: Ptr<vector<u16, allocator<u16>>>, val: u16, min: u16, max: u16) = Self::get_matching_integer_dictionary_entries_u16);
rt::forward!(TableOfRecentCompares<u8, 4096> as GetMatchingIntegerDictionaryEntry<i8>: get_matching_integer_dictionary_entry(&self, val: i8, idx: usize, min: i8, max: i8) -> optional_2<i8> = Self::get_matching_integer_dictionary_entry_with_min_i8);
rt::forward!(TableOfRecentCompares<u8, 4096> as GetMatchingIntegerDictionaryEntry<u8>: get_matching_integer_dictionary_entry(&self, val: u8, idx: usize, min: u8, max: u8) -> optional_2<u8> = Self::get_matching_integer_dictionary_entry_with_min_u8);
rt::forward!(TableOfRecentCompares<u32, 1024> as GetMatchingIntegerDictionaryEntry<i32>: get_matching_integer_dictionary_entry(&self, val: i32, idx: usize, min: i32, max: i32) -> optional_2<i32> = Self::get_matching_integer_dictionary_entry_with_min_i32);
rt::forward!(TableOfRecentCompares<u32, 1024> as GetMatchingIntegerDictionaryEntry<u32>: get_matching_integer_dictionary_entry(&self, val: u32, idx: usize, min: u32, max: u32) -> optional_2<u32> = Self::get_matching_integer_dictionary_entry_with_min_u32);
rt::forward!(TableOfRecentCompares<u16, 2048> as GetMatchingIntegerDictionaryEntry<u16>: get_matching_integer_dictionary_entry(&self, val: u16, idx: usize, min: u16, max: u16) -> optional_2<u16> = Self::get_matching_integer_dictionary_entry_with_min_u16);
rt::forward!(TableOfRecentCompares<u8, 4096> as GetRandomSide<i8>: get_random_side(&self, prng: BitGenRef, idx: usize, min: i8, max: i8) -> optional_2<i8> = Self::get_random_side_i8);
rt::forward!(TableOfRecentCompares<u8, 4096> as GetRandomSide<u8>: get_random_side(&self, prng: BitGenRef, idx: usize, min: u8, max: u8) -> optional_2<u8> = Self::get_random_side_u8);
rt::forward!(TableOfRecentCompares<u32, 1024> as GetRandomSide<i32>: get_random_side(&self, prng: BitGenRef, idx: usize, min: i32, max: i32) -> optional_2<i32> = Self::get_random_side_i32);
rt::forward!(TableOfRecentCompares<u32, 1024> as GetRandomSide<u32>: get_random_side(&self, prng: BitGenRef, idx: usize, min: u32, max: u32) -> optional_2<u32> = Self::get_random_side_u32);
rt::forward!(TableOfRecentCompares<u16, 2048> as GetRandomSide<u16>: get_random_side(&self, prng: BitGenRef, idx: usize, min: u16, max: u16) -> optional_2<u16> = Self::get_random_side_u16);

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
        &self,
        ret: Ptr<vector<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>>,
        val: Ptr<ContainerT>,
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
        MixingHashState: HashWithSeedWithValue<Ptr<DictionaryEntry<ContainerT>>, DictionaryEntry<ContainerT>>,
        FlatHashSetPolicy<DictionaryEntry<ContainerT>>: Value,
        Ptr<DictionaryEntry<ContainerT>>: Eq<ContainerT>,
        DictionaryEntry<ContainerT>: NewWithZone<Ptr<DictionaryEntry<ContainerT>>, false, (), (), (), false>,
        FunctionRef<unsafe fn(usize, usize) -> usize>: New<
                HashKey<
                    Hash<DictionaryEntry<ContainerT>>,
                    DictionaryEntry<ContainerT>,
                    true,
                    0,
                    Ptr<DictionaryEntry<ContainerT>>,
                >,
                HashKey<
                    Hash<DictionaryEntry<ContainerT>>,
                    DictionaryEntry<ContainerT>,
                    true,
                    0,
                    Ptr<DictionaryEntry<ContainerT>>,
                >,
            >,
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
        while i < self.get_size() {
            {
                let table_entry = self.table.index(i);
                rt::object!(vector<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>, mut dict_entries = <Self as GetMatchingContainerDictionaryEntries<ContainerT>>::get_matching_container_dictionary_entries(val, table_entry.buf1.data(), table_entry.buf2.data(), table_entry.buf_size));
                dictionary.insert_with_last::<__wrap_iter<Ptr<DictionaryEntry<ContainerT>>>>(
                    dict_entries.begin(),
                    dict_entries.end(),
                );
            }
            i += 1;
        }
        *ret.m() = vector::<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>::with_first_first_raw_hash_set_iterator(dictionary.begin_mut::<DictionaryEntry<ContainerT>>(), dictionary.end_mut::<DictionaryEntry<ContainerT>>());
    }

    #[inline]
    pub unsafe fn get_matching_container_dictionary_entries_with_buf1<T: Copy, const N: usize>(
        ret: Ptr<vector<DictionaryEntry<vector<T, allocator<T>>>, allocator<DictionaryEntry<vector<T, allocator<T>>>>>>,
        val: Ptr<vector<T, allocator<T>>>,
        buf1: Ptr<u8>,
        buf2: Ptr<u8>,
        buf_size: usize,
    ) where
        __split_buffer<DictionaryEntry<vector<T, allocator<T>>>>: rt::Destroy,
        vector<T, allocator<T>>: rt::Destroy,
        __split_buffer<T>: rt::Destroy,
        vector<DictionaryEntry<vector<T, allocator<T>>>, allocator<DictionaryEntry<vector<T, allocator<T>>>>>:
            rt::Destroy,
        DictionaryEntry<vector<T, allocator<T>>>: rt::Destroy,
        __equal_to: CallWithValue<T, T, T, T>,
        Ptr<T>: ConstructAtChunkSourceChunk<T, Ptr<T>, 0, 0, false>,
    {
        let val_size = val.size().wrapping_mul(size_of::<T>());
        // Filter out some impossible to match cases.
        if (buf_size & N) != 0 || val_size < buf_size || buf_size == 0 {
            *ret.m() = vector::new();
            return;
        }
        let get_offsets = move |ret: Ptr<vector<usize, allocator<usize>>>, s: Ptr<u8>, size: usize| {
            *ret.m() = vector::new();
            let _offsets = rt::guard(ret);
            let mut it = val.begin();
            while !{
                it = search::<_, Ptr<T>>(it, val.end(), s.cast(), s.add(size).cast());
                let a = val.end();
                eq_wrap_iter(it, a)
            } {
                ret.push_back_usize(sub_wrap_iter(it, val.begin()) as usize);
                it.inc();
            }
            core::mem::forget(_offsets);
        };
        *ret.m() = vector::new();
        let _entries = rt::guard(ret);
        {
            let mut range = rt::room!(vector<usize, allocator<usize>>);
            get_offsets(range.p(), buf1, buf_size);
            let _range = rt::guard(range.p());
            for offset in rt::values(range.begin_mut().__i, range.end_mut().__i) {
                rt::temp!(t, DictionaryEntry<vector<T, allocator<T>>>);
                vector::<DictionaryEntry<vector<T, allocator<T>>>, allocator<DictionaryEntry<vector<T, allocator<T>>>>>::push_back_move_2(&ret, {
                    let v = t.p();
                    v.m().position_hint = optional_2::from_value_2(offset);
                    Self::make_container(v.value.p(), buf2, buf_size);
                    t.live()
                });
            }
        }
        {
            let mut range = rt::room!(vector<usize, allocator<usize>>);
            get_offsets(range.p(), buf2, buf_size);
            let _range = rt::guard(range.p());
            for offset in rt::values(range.begin_mut().__i, range.end_mut().__i) {
                rt::temp!(t, DictionaryEntry<vector<T, allocator<T>>>);
                vector::<DictionaryEntry<vector<T, allocator<T>>>, allocator<DictionaryEntry<vector<T, allocator<T>>>>>::push_back_move_2(&ret, {
                    let v = t.p();
                    v.m().position_hint = optional_2::from_value_2(offset);
                    Self::make_container(v.value.p(), buf1, buf_size);
                    t.live()
                });
            }
        }
        core::mem::forget(_entries);
    }

    #[inline]
    pub unsafe fn get_random_side<ContainerT: Copy, const N: usize, T: Copy>(
        ret: Ptr<
            optional<
                DictionaryEntry<ContainerT>,
                __optional_move_base<
                    DictionaryEntry<ContainerT>,
                    __optional_destruct_base<DictionaryEntry<ContainerT>>,
                >,
            >,
        >,
        prng: BitGenRef,
        buf1: Ptr<u8>,
        buf2: Ptr<u8>,
        buf_size: usize,
    ) where
        DictionaryEntry<ContainerT>: rt::Destroy,
        Self: MakeContainer<ContainerT, T>,
        ContainerT: NewWithZone<Ptr<ContainerT>, false, (), (), (), false>,
    {
        if (buf_size & N) != 0 || buf_size == 0 {
            *ret.m() = optional::from_nullopt_t(NULLOPT);
            return;
        }
        if random_bool(prng) {
            *ret.m() = {
                rt::temp!(t, DictionaryEntry<ContainerT>);
                let v = t.p();
                v.m().position_hint = optional_2::<usize>::from_nullopt_t(NULLOPT);
                <Self as MakeContainer<ContainerT, T>>::make_container(v.value.p(), buf1, buf_size);
                optional::<
                    DictionaryEntry<ContainerT>,
                    __optional_move_base<
                        DictionaryEntry<ContainerT>,
                        __optional_destruct_base<DictionaryEntry<ContainerT>>,
                    >,
                >::from_value_dictionary_entry(t.live())
            };
        } else {
            *ret.m() = {
                rt::temp!(t, DictionaryEntry<ContainerT>);
                let v = t.p();
                v.m().position_hint = optional_2::<usize>::from_nullopt_t(NULLOPT);
                <Self as MakeContainer<ContainerT, T>>::make_container(v.value.p(), buf2, buf_size);
                optional::<
                    DictionaryEntry<ContainerT>,
                    __optional_move_base<
                        DictionaryEntry<ContainerT>,
                        __optional_destruct_base<DictionaryEntry<ContainerT>>,
                    >,
                >::from_value_dictionary_entry(t.live())
            };
        }
    }

    #[inline]
    pub unsafe fn make_container<ContainerT: Copy, T: Copy>(ret: Ptr<ContainerT>, buf: Ptr<u8>, buf_size: usize)
    where
        ContainerT: rt::Destroy + v8_maybe::New,
        back_insert_iterator<ContainerT>: AssignWithValue<T>,
    {
        *ret.m() = <ContainerT as v8_maybe::New>::new();
        let _result = rt::guard(ret);
        copy_2::<Ptr<T>, _, _>(buf.cast(), buf.add(buf_size).cast(), back_inserter(ret));
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn get_matching_container_dictionary_entries_with_buf1_string(
        ret: Ptr<VectorStringDictionaryEntry>,
        val: Ptr<string>,
        buf1: Ptr<u8>,
        buf2: Ptr<u8>,
        buf_size: usize,
    ) {
        let val_size = val.size().wrapping_mul(size_of::<i8>());
        // Filter out some impossible to match cases.
        if (buf_size & BUF_SIZE_VALUE_MASK_STRING) != 0 || val_size < buf_size || buf_size == 0 {
            *ret.m() = VectorStringDictionaryEntry::new();
            return;
        }
        let get_offsets = move |ret: Ptr<vector<usize, allocator<usize>>>, s: Ptr<u8>, size: usize| {
            *ret.m() = vector::new();
            let _offsets = rt::guard(ret);
            let mut it = val.begin();
            while !{
                it = search::<_, Ptr<i8>>(it, val.end(), s.cast(), s.add(size).cast());
                let a = val.end();
                eq_wrap_iter(it, a)
            } {
                ret.push_back_usize(sub_wrap_iter(it, val.begin()) as usize);
                it.inc();
            }
            core::mem::forget(_offsets);
        };
        *ret.m() = VectorStringDictionaryEntry::new();
        let _entries = rt::guard(ret);
        {
            let mut range = rt::room!(vector<usize, allocator<usize>>);
            get_offsets(range.p(), buf1, buf_size);
            let _range = rt::guard(range.p());
            for offset in rt::values(range.begin_mut().__i, range.end_mut().__i) {
                rt::temp!(t, DictionaryEntry<string>);
                ret.push_back_move_2({
                    let v = t.p();
                    v.m().position_hint = optional_2::from_value_2(offset);
                    Self::make_container::<_, i8>(v.value.p(), buf2, buf_size);
                    t.live()
                });
            }
        }
        {
            let mut range = rt::room!(vector<usize, allocator<usize>>);
            get_offsets(range.p(), buf2, buf_size);
            let _range = rt::guard(range.p());
            for offset in rt::values(range.begin_mut().__i, range.end_mut().__i) {
                rt::temp!(t, DictionaryEntry<string>);
                ret.push_back_move_2({
                    let v = t.p();
                    v.m().position_hint = optional_2::from_value_2(offset);
                    Self::make_container::<_, i8>(v.value.p(), buf1, buf_size);
                    t.live()
                });
            }
        }
        core::mem::forget(_entries);
    }

    #[inline]
    pub unsafe fn get_matching_container_dictionary_entries_with_buf1_u8(
        ret: Ptr<VectorU8DictionaryEntry>,
        val: Ptr<vector<u8, allocator<u8>>>,
        buf1: Ptr<u8>,
        buf2: Ptr<u8>,
        buf_size: usize,
    ) {
        let val_size = val.size().wrapping_mul(size_of::<u8>());
        // Filter out some impossible to match cases.
        if (buf_size & BUF_SIZE_VALUE_MASK_U8) != 0 || val_size < buf_size || buf_size == 0 {
            *ret.m() = VectorU8DictionaryEntry::new();
            return;
        }
        let get_offsets = move |ret: Ptr<vector<usize, allocator<usize>>>, s: Ptr<u8>, size: usize| {
            *ret.m() = vector::new();
            let _offsets = rt::guard(ret);
            let mut it = val.begin();
            while !{
                it = search(it, val.end(), s, s.add(size));
                let a = val.end();
                eq_wrap_iter(it, a)
            } {
                ret.push_back_usize(sub_wrap_iter(it, val.begin()) as usize);
                it.inc();
            }
            core::mem::forget(_offsets);
        };
        *ret.m() = VectorU8DictionaryEntry::new();
        let _entries = rt::guard(ret);
        {
            let mut range = rt::room!(vector<usize, allocator<usize>>);
            get_offsets(range.p(), buf1, buf_size);
            let _range = rt::guard(range.p());
            for offset in rt::values(range.begin_mut().__i, range.end_mut().__i) {
                rt::temp!(t, DictionaryEntry<vector<u8, allocator<u8>>>);
                ret.push_back_move_2({
                    let v = t.p();
                    v.m().position_hint = optional_2::from_value_2(offset);
                    Self::make_container_u8(v.value.p(), buf2, buf_size);
                    t.live()
                });
            }
        }
        {
            let mut range = rt::room!(vector<usize, allocator<usize>>);
            get_offsets(range.p(), buf2, buf_size);
            let _range = rt::guard(range.p());
            for offset in rt::values(range.begin_mut().__i, range.end_mut().__i) {
                rt::temp!(t, DictionaryEntry<vector<u8, allocator<u8>>>);
                ret.push_back_move_2({
                    let v = t.p();
                    v.m().position_hint = optional_2::from_value_2(offset);
                    Self::make_container_u8(v.value.p(), buf1, buf_size);
                    t.live()
                });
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
    pub unsafe fn get_size(&self) -> usize { if self.compact { self.insert_index } else { Self::TABLE_SIZE } }

    #[inline]
    pub unsafe fn get_random_offset(&self, prng: BitGenRef) -> usize {
        let size = self.get_size();
        if size == 0 { 0 } else { choose_offset(size, prng) }
    }

    #[inline]
    pub unsafe fn get_random_entry(&self, prng: BitGenRef) -> Ptr<ComparedBufferEntry> {
        self.table.index(self.get_random_offset(prng))
    }
}

pub const BUF_SIZE_VALUE_MASK_I32_2: usize = size_of::<i32>() - 1;

pub const BUF_SIZE_VALUE_MASK_STRING_2: usize = size_of::<i8>() - 1;

pub const BUF_SIZE_VALUE_MASK_U16_2: usize = size_of::<u16>() - 1;

pub const BUF_SIZE_VALUE_MASK_U8_2: usize = size_of::<u8>() - 1;

impl TableOfRecentlyComparedBuffers {
    #[inline]
    pub unsafe fn make_container_u8(ret: Ptr<vector<u8, allocator<u8>>>, buf: Ptr<u8>, buf_size: usize) {
        *ret.m() = vector::new();
        let _result = rt::guard(ret);
        copy_2(buf, buf.add(buf_size), back_inserter(ret));
        core::mem::forget(_result);
    }
}

pub trait GetMatchingContainerDictionaryEntries<ContainerT>: Sized {
    unsafe fn get_matching_container_dictionary_entries(
        ret: Ptr<vector<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>>,
        val: Ptr<ContainerT>,
        buf1: Ptr<u8>,
        buf2: Ptr<u8>,
        buf_size: usize,
    );
}

rt::forward!(TableOfRecentlyComparedBuffers as GetMatchingContainerDictionaryEntries<string>: get_matching_container_dictionary_entries(ret: Ptr<VectorStringDictionaryEntry>, val: Ptr<string>, buf1: Ptr<u8>, buf2: Ptr<u8>, buf_size: usize) = Self::get_matching_container_dictionary_entries_with_buf1_string);
rt::forward!(TableOfRecentlyComparedBuffers as GetMatchingContainerDictionaryEntries<vector<i32, allocator<i32>>>: get_matching_container_dictionary_entries(ret: Ptr<VectorI32DictionaryEntry>, val: Ptr<vector<i32, allocator<i32>>>, buf1: Ptr<u8>, buf2: Ptr<u8>, buf_size: usize) = Self::get_matching_container_dictionary_entries_with_buf1::<i32, { BUF_SIZE_VALUE_MASK_I32 }>);
rt::forward!(TableOfRecentlyComparedBuffers as GetMatchingContainerDictionaryEntries<vector<u16, allocator<u16>>>: get_matching_container_dictionary_entries(ret: Ptr<VectorU16DictionaryEntry>, val: Ptr<vector<u16, allocator<u16>>>, buf1: Ptr<u8>, buf2: Ptr<u8>, buf_size: usize) = Self::get_matching_container_dictionary_entries_with_buf1::<u16, { BUF_SIZE_VALUE_MASK_U16 }>);
rt::forward!(TableOfRecentlyComparedBuffers as GetMatchingContainerDictionaryEntries<vector<u8, allocator<u8>>>: get_matching_container_dictionary_entries(ret: Ptr<VectorU8DictionaryEntry>, val: Ptr<vector<u8, allocator<u8>>>, buf1: Ptr<u8>, buf2: Ptr<u8>, buf_size: usize) = Self::get_matching_container_dictionary_entries_with_buf1_u8);

pub trait MakeContainer<ContainerT, T>: Sized {
    unsafe fn make_container(ret: Ptr<ContainerT>, buf: Ptr<u8>, buf_size: usize);
}

rt::forward!(TableOfRecentlyComparedBuffers as MakeContainer<string, i8>: make_container(ret: Ptr<string>, buf: Ptr<u8>, buf_size: usize) = Self::make_container::<string, i8>);
rt::forward!(TableOfRecentlyComparedBuffers as MakeContainer<vector<i32, allocator<i32>>, i32>: make_container(ret: Ptr<vector<i32, allocator<i32>>>, buf: Ptr<u8>, buf_size: usize) = Self::make_container::<vector<i32, allocator<i32>>, i32>);
rt::forward!(TableOfRecentlyComparedBuffers as MakeContainer<vector<u16, allocator<u16>>, u16>: make_container(ret: Ptr<vector<u16, allocator<u16>>>, buf: Ptr<u8>, buf_size: usize) = Self::make_container::<vector<u16, allocator<u16>>, u16>);
rt::forward!(TableOfRecentlyComparedBuffers as MakeContainer<vector<u8, allocator<u8>>, u8>: make_container(ret: Ptr<vector<u8, allocator<u8>>>, buf: Ptr<u8>, buf_size: usize) = Self::make_container_u8);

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
    pub unsafe fn get_0(&self) -> Ptr<TableOfRecentlyComparedBuffers> { self.mem_cmp_table.p() }

    #[inline]
    pub unsafe fn get_1(&self) -> Ptr<TableOfRecentCompares<u8, 4096>> { self.i8_cmp_table.p() }

    #[inline]
    pub unsafe fn get_2(&self) -> Ptr<TableOfRecentCompares<u16, 2048>> { self.i16_cmp_table.p() }

    #[inline]
    pub unsafe fn get_4(&self) -> Ptr<TableOfRecentCompares<u32, 1024>> { self.i32_cmp_table.p() }

    #[inline]
    pub unsafe fn get_8(&self) -> Ptr<TableOfRecentCompares<usize, 512>> { self.i64_cmp_table.p() }
}

rt::forward!(TablesOfRecentCompares as Get<u8, 4096, 1>: get(&self) -> Ptr<TableOfRecentCompares<u8, 4096>> = Self::get_1);
rt::forward!(TablesOfRecentCompares as Get<u16, 2048, 2>: get(&self) -> Ptr<TableOfRecentCompares<u16, 2048>> = Self::get_2);
rt::forward!(TablesOfRecentCompares as Get<u32, 1024, 4>: get(&self) -> Ptr<TableOfRecentCompares<u32, 1024>> = Self::get_4);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntegerDictionary<T> {
    pub dictionary: vector<T, allocator<T>>,
}

impl<T: Copy> IntegerDictionary<T> {
    #[inline]
    pub unsafe fn new() -> Self { Self { dictionary: vector::new() } }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    {
        Self { dictionary: vector::new_copy(other.dictionary.p()) }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self { Self { dictionary: vector::new_move(other.dictionary.p()) } }

    #[inline]
    pub unsafe fn destroy(&self) { self.dictionary.destroy(); }

    #[inline]
    pub unsafe fn match_entries_from_table_of_recent_compares<U: Copy, const N: usize, const M: i32>(
        &self,
        val: T,
        torc: Ptr<TablesOfRecentCompares>,
        min: T,
        max: T,
    ) where
        vector<T, allocator<T>>: rt::Destroy,
        TablesOfRecentCompares: Get<U, N, M>,
        TableOfRecentCompares<U, N>: GetMatchingIntegerDictionaryEntries<T>,
    {
        rt::object!(vector<T, allocator<T>>, t => <TableOfRecentCompares<U, N> as GetMatchingIntegerDictionaryEntries<T>>::get_matching_integer_dictionary_entries(&<TablesOfRecentCompares as Get<U, N, M>>::get(&torc), t, val, min, max));
        self.dictionary.assign_move(t);
    }

    #[inline]
    pub unsafe fn add_entry(&self, val: T)
    where
        __split_buffer<T>: rt::Destroy,
        Ptr<T>: ConstructAtChunkSourceChunk<T, Ptr<T>, 0, 0, false>,
    {
        self.dictionary.push_back_copy(val);
    }

    #[inline]
    pub unsafe fn is_empty(&self) -> bool { self.dictionary.empty() }

    #[inline]
    pub unsafe fn get_random_saved_entry(&self, prng: BitGenRef) -> T {
        *self.dictionary.index(choose_offset(self.dictionary.size(), prng))
    }

    #[inline]
    pub unsafe fn get_random_torc_entry<U: Copy, const N: usize, const M: i32, const K: usize>(
        val: T,
        prng: BitGenRef,
        torc: Ptr<TablesOfRecentCompares>,
        min: T,
        max: T,
    ) -> optional_2<T>
    where
        TablesOfRecentCompares: Get<U, N, M>,
        TableOfRecentCompares<U, N>: GetMatchingIntegerDictionaryEntry<T> + GetRandomSide<T>,
    {
        let table = <TablesOfRecentCompares as Get<U, N, M>>::get(&torc);
        let random_offset = table.get_random_offset::<K>(prng);
        let mut result = <TableOfRecentCompares<U, N> as GetMatchingIntegerDictionaryEntry<T>>::get_matching_integer_dictionary_entry(&table, val, random_offset, min, max);
        if !result.has_value() {
            result = <TableOfRecentCompares<U, N> as GetRandomSide<T>>::get_random_side(
                &table,
                prng,
                random_offset,
                min,
                max,
            );
        }
        result
    }

    #[inline]
    pub unsafe fn size(&self) -> usize { self.dictionary.size() }
}

pub trait GetMatchingIntegerDictionaryEntries<ValueType>: Sized {
    unsafe fn get_matching_integer_dictionary_entries(
        &self,
        ret: Ptr<vector<ValueType, allocator<ValueType>>>,
        val: ValueType,
        min: ValueType,
        max: ValueType,
    );
}

pub trait Get<T, const N: usize, const I: i32>: Sized {
    unsafe fn get(&self) -> Ptr<TableOfRecentCompares<T, N>>;
}

pub trait GetMatchingIntegerDictionaryEntry<ValueType>: Sized {
    unsafe fn get_matching_integer_dictionary_entry(
        &self,
        val: ValueType,
        idx: usize,
        min: ValueType,
        max: ValueType,
    ) -> optional_2<ValueType>;
}

pub trait GetRandomSide<ValueType>: Sized {
    unsafe fn get_random_side(
        &self,
        prng: BitGenRef,
        idx: usize,
        min: ValueType,
        max: ValueType,
    ) -> optional_2<ValueType>;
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
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self
    where
        VectorConstructTransaction<
            DictionaryEntry<ContainerT>,
            allocator<DictionaryEntry<ContainerT>>,
            vector<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>,
        >: rt::Destroy,
        DictionaryEntry<ContainerT>: NewWithZone<Ptr<DictionaryEntry<ContainerT>>, false, (), (), (), false>,
    {
        Self { dictionary: vector::new_copy_vector(other.dictionary.p()) }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self { Self { dictionary: vector::new_move(other.dictionary.p()) } }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        DictionaryEntry<ContainerT>: Destroy_2,
    {
        self.dictionary.destroy_2();
    }

    #[inline]
    pub unsafe fn match_entries_from_table_of_recent_compares(
        &self,
        val: Ptr<ContainerT>,
        torc: Ptr<TablesOfRecentCompares>,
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
        TableOfRecentlyComparedBuffers: GetMatchingContainerDictionaryEntries<ContainerT>,
        raw_hash_set_2<FlatHashSetPolicy<DictionaryEntry<ContainerT>>>: FindOrPrepareInsertSmallString<ContainerT>,
        MixingHashState: HashWithSeedWithValue<Ptr<DictionaryEntry<ContainerT>>, DictionaryEntry<ContainerT>>,
        FlatHashSetPolicy<DictionaryEntry<ContainerT>>: Value,
        Ptr<DictionaryEntry<ContainerT>>: Eq<ContainerT>,
        DictionaryEntry<ContainerT>:
            NewWithZone<Ptr<DictionaryEntry<ContainerT>>, false, (), (), (), false> + Destroy_2,
        Self: AddMatchingIntegerDictionaryEntriesFromTorc<ContainerT>,
        FunctionRef<unsafe fn(usize, usize) -> usize>: New<
                HashKey<
                    Hash<DictionaryEntry<ContainerT>>,
                    DictionaryEntry<ContainerT>,
                    true,
                    0,
                    Ptr<DictionaryEntry<ContainerT>>,
                >,
                HashKey<
                    Hash<DictionaryEntry<ContainerT>>,
                    DictionaryEntry<ContainerT>,
                    true,
                    0,
                    Ptr<DictionaryEntry<ContainerT>>,
                >,
            >,
    {
        {
            rt::object!(
                vector<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>,
                t = torc.get_0().get_matching_container_dictionary_entries::<ContainerT>(val)
            );
            self.dictionary.assign_move_move(t);
        }
        // we also try to find entries from TableOfRecentCompares.i32/i64.
        <Self as AddMatchingIntegerDictionaryEntriesFromTorc<ContainerT>>::add_matching_integer_dictionary_entries_from_torc(self, val, torc);
    }

    #[inline]
    pub unsafe fn is_empty(&self) -> bool { self.dictionary.empty() }

    #[inline]
    pub unsafe fn add_entry(&self, val: Ptr<DictionaryEntry<ContainerT>>)
    where
        __split_buffer<DictionaryEntry<ContainerT>>: rt::Destroy,
        DictionaryEntry<ContainerT>: Destroy_2,
        ContainerT: NewWithZone<Ptr<ContainerT>, false, (), (), (), false>,
    {
        self.dictionary.push_back_move_2(val);
    }

    #[inline]
    pub unsafe fn get_random_saved_entry(&self, prng: BitGenRef) -> Ptr<DictionaryEntry<ContainerT>> {
        self.dictionary.index(choose_offset(self.dictionary.size(), prng))
    }

    #[inline]
    pub unsafe fn get_random_torc_entry<const N: usize, T: Copy>(
        ret: Ptr<
            optional<
                DictionaryEntry<ContainerT>,
                __optional_move_base<
                    DictionaryEntry<ContainerT>,
                    __optional_destruct_base<DictionaryEntry<ContainerT>>,
                >,
            >,
        >,
        val: Ptr<ContainerT>,
        mut prng: BitGenRef,
        torc: Ptr<TablesOfRecentCompares>,
    ) where
        DictionaryEntry<ContainerT>: rt::Destroy + AssignMove + Destroy_2,
        optional<
            DictionaryEntry<ContainerT>,
            __optional_move_base<DictionaryEntry<ContainerT>, __optional_destruct_base<DictionaryEntry<ContainerT>>>,
        >: rt::Destroy + Assign<ContainerT, Ptr<DictionaryEntry<ContainerT>>>,
        vector<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>: rt::Destroy,
        TableOfRecentlyComparedBuffers:
            GetMatchingContainerDictionaryEntries<ContainerT> + MakeContainer<ContainerT, T>,
        ContainerT: NewWithZone<Ptr<ContainerT>, false, (), (), (), false>,
    {
        *ret.m() = optional::from_nullopt_t(NULLOPT);
        let _result = rt::guard(ret);
        // Get from mem_cmp_table or i*_cmp_table with 50/50 probability.
        if random_bool(prng) {
            let memcmp_entry = torc.get_0().get_random_entry(prng);
            rt::object!(vector<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>, mut matches = <TableOfRecentlyComparedBuffers as GetMatchingContainerDictionaryEntries<ContainerT>>::get_matching_container_dictionary_entries(val, memcmp_entry.buf1.data(), memcmp_entry.buf2.data(), memcmp_entry.buf_size));
            if !matches.empty() {
                <optional<
                    DictionaryEntry<ContainerT>,
                    __optional_move_base<
                        DictionaryEntry<ContainerT>,
                        __optional_destruct_base<DictionaryEntry<ContainerT>>,
                    >,
                > as Assign<ContainerT, Ptr<DictionaryEntry<ContainerT>>>>::assign(
                    &ret,
                    matches.index(choose_offset(matches.size(), prng)),
                );
            } else {
                rt::object!(
                    optional<
                        DictionaryEntry<ContainerT>,
                        __optional_move_base<
                            DictionaryEntry<ContainerT>,
                            __optional_destruct_base<DictionaryEntry<ContainerT>>,
                        >,
                    >,
                    t = TableOfRecentlyComparedBuffers::get_random_side::<ContainerT, N, T>(
                        prng,
                        memcmp_entry.buf1.data(),
                        memcmp_entry.buf2.data(),
                        memcmp_entry.buf_size
                    )
                );
                ret.assign_move(t);
            }
        } else {
            let swap_byte_order = random_bool(prng);
            match uniform_bit_gen_ref::<i32, _>(prng.p(), 0, 3) {
                0 => {
                    let i32_entry =
                        torc.get_4().get_random_entry::<{ TableOfRecentCompares::<u32, 1024>::TABLE_SIZE }>(prng);
                    rt::object!(vector<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>, mut matches = Self::get_matching_container_dictionary_entries_from_integer::<u32>(val, i32_entry.lhs, i32_entry.rhs, swap_byte_order));
                    if !matches.empty() {
                        <optional<
                            DictionaryEntry<ContainerT>,
                            __optional_move_base<
                                DictionaryEntry<ContainerT>,
                                __optional_destruct_base<DictionaryEntry<ContainerT>>,
                            >,
                        > as Assign<ContainerT, Ptr<DictionaryEntry<ContainerT>>>>::assign(
                            &ret,
                            matches.index(choose_offset(matches.size(), prng)),
                        );
                    }
                }
                1 => {
                    // Somewhere in the past we observe that some implicit type
                    // promotion will lead to no match found. So we try to cast 64bit
                    // types to 32bit types and find matches. Demotion is explicit so we
                    // do not consider that here.
                    let i64_entry =
                        torc.get_8().get_random_entry::<{ TableOfRecentCompares::<usize, 512>::TABLE_SIZE }>(prng);
                    rt::object!(vector<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>, mut matches = Self::get_matching_container_dictionary_entries_from_integer_with_cast_to(val, i64_entry.lhs, i64_entry.rhs, swap_byte_order));
                    if !matches.empty() {
                        <optional<
                            DictionaryEntry<ContainerT>,
                            __optional_move_base<
                                DictionaryEntry<ContainerT>,
                                __optional_destruct_base<DictionaryEntry<ContainerT>>,
                            >,
                        > as Assign<ContainerT, Ptr<DictionaryEntry<ContainerT>>>>::assign(
                            &ret,
                            matches.index(choose_offset(matches.size(), prng)),
                        );
                    }
                }
                2 => {
                    let i64_entry =
                        torc.get_8().get_random_entry::<{ TableOfRecentCompares::<usize, 512>::TABLE_SIZE }>(prng);
                    rt::object!(vector<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>, mut matches = Self::get_matching_container_dictionary_entries_from_integer::<usize>(val, i64_entry.lhs, i64_entry.rhs, swap_byte_order));
                    if !matches.empty() {
                        <optional<
                            DictionaryEntry<ContainerT>,
                            __optional_move_base<
                                DictionaryEntry<ContainerT>,
                                __optional_destruct_base<DictionaryEntry<ContainerT>>,
                            >,
                        > as Assign<ContainerT, Ptr<DictionaryEntry<ContainerT>>>>::assign(
                            &ret,
                            matches.index(choose_offset(matches.size(), prng)),
                        );
                    }
                }
                _ => {}
            }
        }
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn size(&self) -> usize { self.dictionary.size() }

    /// Assuming the format and the system running this fuzzer has the
    /// same endian.
    #[inline]
    pub unsafe fn get_matching_container_dictionary_entries_from_integer<T: Copy>(
        ret: Ptr<vector<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>>,
        val: Ptr<ContainerT>,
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
        <TableOfRecentlyComparedBuffers as GetMatchingContainerDictionaryEntries<ContainerT>>::get_matching_container_dictionary_entries(ret, val, lhs.p().cast(), rhs.p().cast(), size_of::<T>());
    }

    #[inline]
    pub unsafe fn get_matching_container_dictionary_entries_from_integer_with_cast_to(
        ret: Ptr<vector<DictionaryEntry<ContainerT>, allocator<DictionaryEntry<ContainerT>>>>,
        val: Ptr<ContainerT>,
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
        <TableOfRecentlyComparedBuffers as GetMatchingContainerDictionaryEntries<ContainerT>>::get_matching_container_dictionary_entries(ret, val, lhs_cast_to.p().cast(), rhs_cast_to.p().cast(), size_of::<u32>());
    }
}

impl ContainerDictionary<string> {
    /// Cast integer types into byte arrays and use
    /// `GetMatchingContainerDictionaryEntry` to find matches in `val`.
    #[inline]
    pub unsafe fn add_matching_integer_dictionary_entries_from_torc(
        &self,
        val: Ptr<string>,
        torc: Ptr<TablesOfRecentCompares>,
    ) {
        let mut t = rt::room!([bool; 2]);
        *t.p().cast::<bool>().m() = false;
        *t.p().cast::<bool>().add(1).m() = true;
        let range = initializer_list::<bool>::of(t.p().raw());
        for swap_byte_order in rt::values(range.begin(), range.end()) {
            if val.size() >= 4 {
                let range_2 = torc.get_4().get_table();
                for i in rt::each(range_2.begin().__i, range_2.end().__i) {
                    rt::object!(VectorStringDictionaryEntry, mut dict_entries_32 = Self::get_matching_container_dictionary_entries_from_integer::<u32>(val, i.lhs, i.rhs, swap_byte_order));
                    self.dictionary.insert_copy_with_last_wrap_iter_ptr(
                        __wrap_iter::from_ptr(self.dictionary.end_mut()),
                        dict_entries_32.begin(),
                        dict_entries_32.end(),
                    );
                }
                let range_3 = torc.get_8().get_table();
                for i in rt::each(range_3.begin().__i, range_3.end().__i) {
                    rt::object!(VectorStringDictionaryEntry, mut dict_entries_32 = Self::get_matching_container_dictionary_entries_from_integer_with_cast_to(val, i.lhs, i.rhs, swap_byte_order));
                    self.dictionary.insert_copy_with_last_wrap_iter_ptr(
                        __wrap_iter::from_ptr(self.dictionary.end_mut()),
                        dict_entries_32.begin(),
                        dict_entries_32.end(),
                    );
                }
            }
            if val.size() >= 8 {
                let range_2 = torc.get_8().get_table();
                for i in rt::each(range_2.begin().__i, range_2.end().__i) {
                    rt::object!(VectorStringDictionaryEntry, mut dict_entries_64 = Self::get_matching_container_dictionary_entries_from_integer::<usize>(val, i.lhs, i.rhs, swap_byte_order));
                    self.dictionary.insert_copy_with_last_wrap_iter_ptr(
                        __wrap_iter::from_ptr(self.dictionary.end_mut()),
                        dict_entries_64.begin(),
                        dict_entries_64.end(),
                    );
                }
            }
        }
    }
}

impl<T: Copy> ContainerDictionary<vector<T, allocator<T>>> {
    #[inline]
    pub unsafe fn add_matching_integer_dictionary_entries_from_torc(
        &self,
        val: Ptr<vector<T, allocator<T>>>,
        torc: Ptr<TablesOfRecentCompares>,
    ) where
        VectorConstructTransaction<
            DictionaryEntry<vector<T, allocator<T>>>,
            allocator<DictionaryEntry<vector<T, allocator<T>>>>,
            vector<DictionaryEntry<vector<T, allocator<T>>>, allocator<DictionaryEntry<vector<T, allocator<T>>>>>,
        >: rt::Destroy,
        SplitBufferConstructTransaction<
            DictionaryEntry<vector<T, allocator<T>>>,
            allocator<DictionaryEntry<vector<T, allocator<T>>>>,
            __split_buffer<DictionaryEntry<vector<T, allocator<T>>>>,
        >: rt::Destroy,
        __split_buffer<DictionaryEntry<vector<T, allocator<T>>>>: rt::Destroy,
        vector<DictionaryEntry<vector<T, allocator<T>>>, allocator<DictionaryEntry<vector<T, allocator<T>>>>>:
            rt::Destroy,
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
        TableOfRecentlyComparedBuffers: GetMatchingContainerDictionaryEntries<vector<T, allocator<T>>>,
        __copy_impl: CallWithFirst<
                Ptr<DictionaryEntry<vector<T, allocator<T>>>>,
                DictionaryEntry<vector<T, allocator<T>>>,
                Ptr<DictionaryEntry<vector<T, allocator<T>>>>,
            >,
    {
        let mut t = rt::room!([bool; 2]);
        *t.p().cast::<bool>().m() = false;
        *t.p().cast::<bool>().add(1).m() = true;
        let range = initializer_list::<bool>::of(t.p().raw());
        for swap_byte_order in rt::values(range.begin(), range.end()) {
            if val.size() >= 4 {
                let range_2 = torc.get_4().get_table();
                for i in rt::each(range_2.begin().__i, range_2.end().__i) {
                    rt::object!(vector<DictionaryEntry<vector<T, allocator<T>>>, allocator<DictionaryEntry<vector<T, allocator<T>>>>>, mut dict_entries_32 = Self::get_matching_container_dictionary_entries_from_integer::<u32>(val, i.lhs, i.rhs, swap_byte_order));
                    self.dictionary.insert_copy_with_last_wrap_iter_ptr(
                        __wrap_iter::from_ptr(self.dictionary.end_mut()),
                        dict_entries_32.begin(),
                        dict_entries_32.end(),
                    );
                }
                let range_3 = torc.get_8().get_table();
                for i in rt::each(range_3.begin().__i, range_3.end().__i) {
                    rt::object!(vector<DictionaryEntry<vector<T, allocator<T>>>, allocator<DictionaryEntry<vector<T, allocator<T>>>>>, mut dict_entries_32 = Self::get_matching_container_dictionary_entries_from_integer_with_cast_to(val, i.lhs, i.rhs, swap_byte_order));
                    self.dictionary.insert_copy_with_last_wrap_iter_ptr(
                        __wrap_iter::from_ptr(self.dictionary.end_mut()),
                        dict_entries_32.begin(),
                        dict_entries_32.end(),
                    );
                }
            }
            if val.size() >= 8 {
                let range_2 = torc.get_8().get_table();
                for i in rt::each(range_2.begin().__i, range_2.end().__i) {
                    rt::object!(vector<DictionaryEntry<vector<T, allocator<T>>>, allocator<DictionaryEntry<vector<T, allocator<T>>>>>, mut dict_entries_64 = Self::get_matching_container_dictionary_entries_from_integer::<usize>(val, i.lhs, i.rhs, swap_byte_order));
                    self.dictionary.insert_copy_with_last_wrap_iter_ptr(
                        __wrap_iter::from_ptr(self.dictionary.end_mut()),
                        dict_entries_64.begin(),
                        dict_entries_64.end(),
                    );
                }
            }
        }
    }
}

pub trait AddMatchingIntegerDictionaryEntriesFromTorc<ContainerT>: Sized {
    unsafe fn add_matching_integer_dictionary_entries_from_torc(
        &self,
        val: Ptr<ContainerT>,
        torc: Ptr<TablesOfRecentCompares>,
    );
}

pub trait Assign<T, _Up>: Sized {
    unsafe fn assign(&self, __v: _Up) -> Ptr<Self>;
}

pub trait SwapByteOrder: Sized {
    unsafe fn swap_byte_order(x: Self) -> Self;
}

rt::forward!(ContainerDictionary<string> as AddMatchingIntegerDictionaryEntriesFromTorc<string>: add_matching_integer_dictionary_entries_from_torc(&self, val: Ptr<string>, torc: Ptr<TablesOfRecentCompares>) = Self::add_matching_integer_dictionary_entries_from_torc);

impl<T: Copy> AddMatchingIntegerDictionaryEntriesFromTorc<vector<T, allocator<T>>>
    for ContainerDictionary<vector<T, allocator<T>>>
where
    VectorConstructTransaction<
        DictionaryEntry<vector<T, allocator<T>>>,
        allocator<DictionaryEntry<vector<T, allocator<T>>>>,
        vector<DictionaryEntry<vector<T, allocator<T>>>, allocator<DictionaryEntry<vector<T, allocator<T>>>>>,
    >: rt::Destroy,
    SplitBufferConstructTransaction<
        DictionaryEntry<vector<T, allocator<T>>>,
        allocator<DictionaryEntry<vector<T, allocator<T>>>>,
        __split_buffer<DictionaryEntry<vector<T, allocator<T>>>>,
    >: rt::Destroy,
    __split_buffer<DictionaryEntry<vector<T, allocator<T>>>>: rt::Destroy,
    vector<DictionaryEntry<vector<T, allocator<T>>>, allocator<DictionaryEntry<vector<T, allocator<T>>>>>: rt::Destroy,
    VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    TableOfRecentlyComparedBuffers: GetMatchingContainerDictionaryEntries<vector<T, allocator<T>>>,
    __copy_impl: CallWithFirst<
            Ptr<DictionaryEntry<vector<T, allocator<T>>>>,
            DictionaryEntry<vector<T, allocator<T>>>,
            Ptr<DictionaryEntry<vector<T, allocator<T>>>>,
        >,
{
    #[inline(always)]
    unsafe fn add_matching_integer_dictionary_entries_from_torc(
        &self,
        val: Ptr<vector<T, allocator<T>>>,
        torc: Ptr<TablesOfRecentCompares>,
    ) {
        ContainerDictionary::<vector<T, allocator<T>>>::add_matching_integer_dictionary_entries_from_torc(
            self, val, torc,
        )
    }
}
