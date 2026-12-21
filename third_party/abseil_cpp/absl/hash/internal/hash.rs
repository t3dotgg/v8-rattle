// Copyright 2018 The Abseil Authors.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// Copyright 2018 The Abseil Authors.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// -----------------------------------------------------------------------------
// File: hash.h
// -----------------------------------------------------------------------------
//
// From third_party/abseil-cpp/absl/hash/internal/hash.cc, third_party/abseil-cpp/absl/hash/internal/hash.h

use crate::lib::absl::base::internal::unaligned_access::{unaligned_load32, unaligned_load64};
use crate::lib::absl::base::prefetch::prefetch_to_local_cache;
use crate::lib::absl::numeric::int128::{Uint128, uint128_high64, uint128_low64};
use crate::lib::memory::allocator;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{get_copy_tuple_2, tuple_1};
use crate::lib::type_traits::integral_constant;
use crate::lib::utility::{integer_sequence_1, pair};
use crate::lib::vector::vector;
use crate::src::common::globals::WasmCodePointer;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory;
use crate::third_party::abseil_cpp::absl::hash::internal::city::city_hash32;
use rt::{Place as _, Ptr, Text as _};
use std::marker::PhantomData;
#[cfg(feature = "unittests")]
use crate::lib::absl::base::fast_type_id::FastTypeIdType;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::hash::internal::hash;
#[cfg(feature = "unittests")]
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::SnapshotScopeId;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{Combine, DictionaryEntry};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::{BlockIndex, OpIndex, V};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::late_load_elimination_reducer::MemoryAddress;
#[cfg(feature = "v8")]
use crate::src::copies::third_party::abseil_cpp::absl::hash::internal::hash::absl_hash_value_string_view;
#[cfg(feature = "v8")]
use crate::src::maglev::turbolev_escape_analysis::ObjectField;
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::HashStringHash;
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{HashEqHash, StringHash};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::optional::optional_2;

/// Internal detail: Large buffers are hashed in smaller chunks.  This function
/// returns the size of these chunks.
#[inline]
pub unsafe fn piecewise_chunk_size() -> usize { 1024 }

/// HashStateBase is an internal implementation detail that contains common
/// implementation details for all of the "hash state objects" objects generated
/// by Abseil.  This is not a public API; users should not create classes that
/// inherit from this.
///
/// A hash state object is the template argument `H` passed to `AbslHashValue`.
/// It represents an intermediate state in the computation of an unspecified hash
/// algorithm. `HashStateBase` provides a CRTP style base class for hash state
/// implementations. Developers adding type support for `absl::Hash` should not
/// rely on any parts of the state object other than the following member
/// functions:
///
///   * HashStateBase::combine()
///   * HashStateBase::combine_contiguous()
///   * HashStateBase::combine_unordered()
///
/// A derived hash state class of type `H` must provide a public member function
/// with a signature similar to the following:
///
///    `static H combine_contiguous(H state, const unsigned char*, size_t)`.
///
/// It must also provide a private template method named RunCombineUnordered.
///
/// A "consumer" is a 1-arg functor returning void.  Its argument is a reference
/// to an inner hash state object, and it may be called multiple times.  When
/// called, the functor consumes the entropy from the provided state object,
/// and resets that object to its empty state.
///
/// A "combiner" is a stateless 2-arg functor returning void.  Its arguments are
/// an inner hash state object and an ElementStateConsumer functor.  A combiner
/// uses the provided inner hash state object to hash each element of the
/// container, passing the inner hash state object to the consumer after hashing
/// each element.
///
/// Given these definitions, a derived hash state class of type H
/// must provide a private template method with a signature similar to the
/// following:
///
///    `template <typename CombinerT>`
///    `static H RunCombineUnordered(H outer_state, CombinerT combiner)`
///
/// This function is responsible for constructing the inner state object and
/// providing a consumer to the combiner.  It uses side effects of the consumer
/// and combiner to mix the state of each element in an order-independent manner,
/// and uses this to return an updated value of `outer_state`.
///
/// This inside-out approach generates efficient object code in the normal case,
/// but allows us to use stack storage to implement the absl::HashState type
/// erasure mechanism (avoiding heap allocations while hashing).
///
/// `HashStateBase` will provide a complete implementation for a hash state
/// object in terms of these two methods.
///
/// Example:
///
///   // Use CRTP to define your derived class.
///   struct MyHashState : HashStateBase<MyHashState> {
///       static H combine_contiguous(H state, const unsigned char*, size_t);
///       using MyHashState::HashStateBase::combine;
///       using MyHashState::HashStateBase::combine_contiguous;
///       using MyHashState::HashStateBase::combine_unordered;
///     private:
///       template <typename CombinerT>
///       static H RunCombineUnordered(H state, CombinerT combiner);
///   };
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashStateBase {
    pub _empty: u8,
}

impl HashStateBase {
    #[inline]
    pub unsafe fn combine(state: MixingHashState) -> MixingHashState { state }

    /// Combines an arbitrary number of values into a hash state, returning the
    /// updated state.
    ///
    /// Each of the value types `T` must be separately hashable by the Abseil
    /// hashing framework.
    ///
    /// NOTE:
    ///
    ///   state = H::combine(std::move(state), value1, value2, value3);
    ///
    /// is guaranteed to produce the same hash expansion as:
    ///
    ///   state = H::combine(std::move(state), value1);
    ///   state = H::combine(std::move(state), value2);
    ///   state = H::combine(std::move(state), value3);
    pub unsafe fn combine_with_value_4<T_2: Copy, T: Copy>(state: MixingHashState, value: T) -> MixingHashState
    where
        MixingHashState: AbslHashValue<T>,
    {
        Self::combine(HashSelectHashValueProbe::<T_2>::invoke_4(state, value))
    }

    pub unsafe fn combine_with_value_2<T: Copy, U: Copy, V: Copy>(state: MixingHashState, value: T) -> MixingHashState
    where
        MixingHashState: AbslHashValueWithHashState<T, U, V>,
    {
        Self::combine(HashSelectHashValueProbe::<T>::invoke_3::<U, V>(state, value))
    }

    #[cfg(feature = "unittests")]
    pub unsafe fn combine_with_value_dictionary_entry<T: Copy>(
        state: MixingHashState,
        value: Ptr<DictionaryEntry<T>>,
    ) -> MixingHashState
    where
        Self: Combine<T>,
    {
        Self::combine(HashSelectHashValueProbe::<DictionaryEntry<T>>::invoke_dictionary_entry(state, value))
    }

    pub unsafe fn combine_with_value<T: Copy>(state: MixingHashState, value: Ptr<T>) -> MixingHashState {
        Self::combine(UniquelyRepresentedProbe::invoke(state, value))
    }

    #[cfg(feature = "unittests")]
    pub unsafe fn combine_with_value_usize_optional_vector<T: Copy>(
        state: MixingHashState,
        value: optional_2<usize>,
        values: Ptr<vector<T, allocator<T>>>,
    ) -> MixingHashState {
        Self::combine_with_value_3::<vector<T, allocator<T>>, _, _, _>(
            HashSelectHashValueProbe::invoke_2::<usize>(state, value),
            values,
        )
    }

    pub unsafe fn combine_with_value_3<T_2: Copy, T: Copy, U: Copy, V: Copy>(
        state: MixingHashState,
        value: T,
    ) -> MixingHashState
    where
        MixingHashState: AbslHashValueWithHashStateAndValue<T, U, V>,
    {
        Self::combine(HashSelectHashValueProbe::<T_2>::invoke_5::<_, U, V>(state, value))
    }

    pub unsafe fn combine_with_value_usize_tuple(
        state: MixingHashState,
        value: tuple_1<Ptr<usize>>,
    ) -> MixingHashState {
        Self::combine(HashSelectHashValueProbe::invoke_2::<Ptr<usize>>(state, value))
    }

    pub unsafe fn combine_with_value_usize(state: MixingHashState, value: Ptr<usize>) -> MixingHashState {
        Self::combine(UniquelyRepresentedProbe::invoke_usize(state, value))
    }

    pub unsafe fn combine_with_value_5<T: Copy>(state: MixingHashState, value: T) -> MixingHashState
    where
        MixingHashState: AbslHashValueWithIdx<T>,
    {
        Self::combine(HashSelectHashValueProbe::<T>::invoke(state, value))
    }

    #[cfg(feature = "v8")]
    pub unsafe fn combine_with_value_v<T: Copy>(state: MixingHashState, value: V<T>) -> MixingHashState {
        Self::combine(HashSelectHashValueProbe::invoke_v(state, value))
    }

    pub unsafe fn combine_with_value_ptr<T: Copy, U: Copy>(
        state: MixingHashState,
        value: Ptr<T>,
        values: Ptr<U>,
    ) -> MixingHashState {
        Self::combine_with_value_2(HashSelectHashValueProbe::invoke_3::<MixingHashState, Ptr<T>>(state, value), values)
    }

    /// Combines a contiguous array of `size` elements into a hash state, returning
    /// the updated state.
    ///
    /// NOTE:
    ///
    ///   state = H::combine_contiguous(std::move(state), data, size);
    ///
    /// is NOT guaranteed to produce the same hash expansion as a for-loop (it may
    /// perform internal optimizations).  If you need this guarantee, use the
    /// for-loop instead.
    pub unsafe fn combine_contiguous<T: Copy>(state: MixingHashState, data: Ptr<T>, size: usize) -> MixingHashState {
        hash_range_or_bytes(state, data, size)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineRaw {
    pub _empty: u8,
}

impl CombineRaw {
    #[inline]
    pub unsafe fn call(self, state: MixingHashState, value: usize) -> MixingHashState {
        MixingHashState::combine_raw(state, value)
    }
}

/// For use in `raw_hash_set` to pass a seed to the hash function.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashWithSeed {
    pub _empty: u8,
}

impl HashWithSeed {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn hash_hash_eq_hash<T: Copy, U: Copy, V: Copy>(
        self,
        hasher: HashEqHash<Ptr<T>>,
        value: Ptr<U>,
        seed: usize,
    ) -> usize
    where
        HashEqHash<Ptr<T>>: HashWithSeed_2<U, Ptr<V>>,
    {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        <HashEqHash<Ptr<T>> as HashWithSeed_2<U, Ptr<V>>>::hash_with_seed(&hasher, value, seed)
    }

    #[inline]
    pub unsafe fn hash_hash<T: Copy, U: Copy>(self, hasher: Hash<T>, value: U, seed: usize) -> usize
    where
        MixingHashState: AbslHashValue<U>,
    {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        HashImpl::<T> { _empty: 0, _of: PhantomData }.hash_with_seed_2(value, seed)
    }

    #[inline]
    pub unsafe fn hash<T: Copy, U: Copy>(self, hasher: Hash<T>, value: U, seed: usize) -> usize
    where
        MixingHashState: HashWithSeedWithValue<U, T>,
    {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        HashImpl::<T> { _empty: 0, _of: PhantomData }.hash_with_seed::<U>(value, seed)
    }

    #[inline]
    pub unsafe fn hash_hash_2<T: Copy>(self, hasher: Hash<T>, value: T, seed: usize) -> usize
    where
        MixingHashState: AbslHashValueWithIdx<T>,
    {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        HashImpl::<T> { _empty: 0, _of: PhantomData }.hash_with_seed_3(value, seed)
    }
}

pub trait HashWithSeed_2<T, U>: Sized {
    unsafe fn hash_with_seed(&self, ptr: Ptr<T>, seed: usize) -> usize;
}

#[cfg(feature = "v8")]
rt::forward!(HashWithSeed as HashStringHash<Ptr<i8>, Ptr<i8>>: hash(self, hasher: StringHash, value: Ptr<i8>, seed: usize) -> usize = Self::hash_str);
#[cfg(feature = "v8")]
rt::forward!(HashWithSeed as HashStringHash<Ptr<string>, string>: hash(self, hasher: StringHash, value: Ptr<string>, seed: usize) -> usize = Self::hash_string);
#[cfg(feature = "v8")]
rt::forward!(HashWithSeed as HashStringHash<string_view, string_view>: hash(self, hasher: StringHash, value: string_view, seed: usize) -> usize = Self::hash_string_view);
#[cfg(feature = "unittests")]
rt::forward!(HashWithSeed as container_memory::Hash<FastTypeIdType, FastTypeIdType, Hash<FastTypeIdType>>: hash(self, hasher: Hash<FastTypeIdType>, value: FastTypeIdType, seed: usize) -> usize = Self::hash_hash::<FastTypeIdType, FastTypeIdType>);
#[cfg(feature = "v8")]
rt::forward!(HashWithSeed as container_memory::Hash<string_view, string_view, Hash<string_view>>: hash(self, hasher: Hash<string_view>, value: string_view, seed: usize) -> usize = Self::hash_hash::<string_view, string_view>);
#[cfg(feature = "v8")]
rt::forward!(HashWithSeed as container_memory::Hash<WasmCodePointer, WasmCodePointer, Hash<WasmCodePointer>>: hash(self, hasher: Hash<WasmCodePointer>, value: WasmCodePointer, seed: usize) -> usize = Self::hash_hash::<WasmCodePointer, WasmCodePointer>);
#[cfg(feature = "v8")]
rt::forward!(HashWithSeed as container_memory::Hash<MemoryAddress, Ptr<MemoryAddress>, Hash<MemoryAddress>>: hash(self, hasher: Hash<MemoryAddress>, value: Ptr<MemoryAddress>, seed: usize) -> usize = Self::hash_hash::<MemoryAddress, Ptr<MemoryAddress>>);

impl<T: Copy> container_memory::Hash<Ptr<T>, Ptr<T>, Hash<Ptr<T>>> for HashWithSeed {
    #[inline(always)]
    unsafe fn hash(&self, hasher: Hash<Ptr<T>>, value: Ptr<T>, seed: usize) -> usize {
        HashWithSeed::hash::<Ptr<T>, Ptr<T>>(*self, hasher, value, seed)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> container_memory::Hash<DictionaryEntry<T>, Ptr<DictionaryEntry<T>>, Hash<DictionaryEntry<T>>>
    for HashWithSeed
where
    MixingHashState: HashWithSeedWithValue<Ptr<DictionaryEntry<T>>, DictionaryEntry<T>>,
{
    #[inline(always)]
    unsafe fn hash(&self, hasher: Hash<DictionaryEntry<T>>, value: Ptr<DictionaryEntry<T>>, seed: usize) -> usize {
        HashWithSeed::hash::<DictionaryEntry<T>, Ptr<DictionaryEntry<T>>>(*self, hasher, value, seed)
    }
}

rt::forward!(HashWithSeed as container_memory::Hash<i32, i32, Hash<i32>>: hash(self, hasher: Hash<i32>, value: i32, seed: usize) -> usize = Self::hash::<i32, i32>);

impl<T: Copy, U: Copy> container_memory::Hash<pair<T, U>, pair<T, U>, Hash<pair<T, U>>> for HashWithSeed
where
    MixingHashState: HashWithSeedWithValue<pair<T, U>, pair<T, U>>,
{
    #[inline(always)]
    unsafe fn hash(&self, hasher: Hash<pair<T, U>>, value: pair<T, U>, seed: usize) -> usize {
        HashWithSeed::hash::<pair<T, U>, pair<T, U>>(*self, hasher, value, seed)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(HashWithSeed as container_memory::Hash<u8, u8, Hash<u8>>: hash(self, hasher: Hash<u8>, value: u8, seed: usize) -> usize = Self::hash::<u8, u8>);
#[cfg(feature = "v8")]
rt::forward!(HashWithSeed as container_memory::Hash<u32, u32, Hash<u32>>: hash(self, hasher: Hash<u32>, value: u32, seed: usize) -> usize = Self::hash::<u32, u32>);
#[cfg(feature = "v8")]
rt::forward!(HashWithSeed as container_memory::Hash<usize, usize, Hash<usize>>: hash(self, hasher: Hash<usize>, value: usize, seed: usize) -> usize = Self::hash::<usize, usize>);
#[cfg(feature = "unittests")]
rt::forward!(HashWithSeed as container_memory::Hash<u16, u16, Hash<u16>>: hash(self, hasher: Hash<u16>, value: u16, seed: usize) -> usize = Self::hash::<u16, u16>);

#[cfg(feature = "v8")]
impl<T: Copy> container_memory::Hash<V<T>, V<T>, Hash<V<T>>> for HashWithSeed {
    #[inline(always)]
    unsafe fn hash(&self, hasher: Hash<V<T>>, value: V<T>, seed: usize) -> usize {
        HashWithSeed::hash::<V<T>, V<T>>(*self, hasher, value, seed)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(HashWithSeed as container_memory::Hash<SnapshotScopeId, SnapshotScopeId, Hash<SnapshotScopeId>>: hash(self, hasher: Hash<SnapshotScopeId>, value: SnapshotScopeId, seed: usize) -> usize = Self::hash_hash_2::<SnapshotScopeId>);
#[cfg(feature = "v8")]
rt::forward!(HashWithSeed as container_memory::Hash<BlockIndex, BlockIndex, Hash<BlockIndex>>: hash(self, hasher: Hash<BlockIndex>, value: BlockIndex, seed: usize) -> usize = Self::hash_hash_2::<BlockIndex>);
#[cfg(feature = "v8")]
rt::forward!(HashWithSeed as container_memory::Hash<OpIndex, OpIndex, Hash<OpIndex>>: hash(self, hasher: Hash<OpIndex>, value: OpIndex, seed: usize) -> usize = Self::hash_hash_2::<OpIndex>);
#[cfg(feature = "v8")]
rt::forward!(HashWithSeed as container_memory::Hash<ObjectField, ObjectField, Hash<ObjectField>>: hash(self, hasher: Hash<ObjectField>, value: ObjectField, seed: usize) -> usize = Self::hash_hash_2::<ObjectField>);

/// Convenience function that combines `hash_state` with the byte representation
/// of `value`.
pub unsafe fn hash_bytes<T: Copy>(hash_state: MixingHashState, value: Ptr<T>) -> MixingHashState {
    let start = value.cast::<u8>();
    let v = unaligned_load32(start.cast()) as usize;
    rt::zeroed!(CombineRaw).call(hash_state, v)
}

pub unsafe fn hash_bytes_usize(hash_state: MixingHashState, value: Ptr<usize>) -> MixingHashState {
    let start = value.cast::<u8>();
    let v = unaligned_load64(start.cast());
    rt::zeroed!(CombineRaw).call(hash_state, v)
}

#[cfg(feature = "unittests")]
rt::forward!(MixingHashState as AbslHashValueWithHashState<bool, MixingHashState, bool>: absl_hash_value(hash_state: Self, value: bool) -> Self = hash::absl_hash_value);

/// AbslHashValue() for hashing pointers
pub unsafe fn absl_hash_value<T: Copy>(hash_state: MixingHashState, ptr: Ptr<T>) -> MixingHashState {
    let v = ptr.raw() as usize;
    // Due to alignment, pointers tend to have low bits as zero, and the next few
    // bits follow a pattern since they are also multiples of some base value.
    // The PointerAlignment test verifies that our mixing is good enough to handle
    // these cases.
    HashStateBase::combine_with_value_usize(hash_state, v.p())
}

impl<T: Copy> AbslHashValueWithHashState<Ptr<T>, MixingHashState, Ptr<T>> for MixingHashState {
    #[inline(always)]
    unsafe fn absl_hash_value(hash_state: Self, ptr: Ptr<T>) -> Self { absl_hash_value::<T>(hash_state, ptr) }
}

// -----------------------------------------------------------------------------
// AbslHashValue for Composite Types
// -----------------------------------------------------------------------------

/// AbslHashValue() for hashing pairs
pub unsafe fn absl_hash_value_pair<T: Copy, U: Copy>(
    hash_state: MixingHashState,
    p: pair<Ptr<T>, Ptr<U>>,
) -> MixingHashState {
    HashStateBase::combine_with_value_ptr(hash_state, p.first, p.second)
}

impl<T: Copy, U: Copy> AbslHashValueWithHashStateAndValue<pair<Ptr<T>, Ptr<U>>, Ptr<T>, Ptr<U>> for MixingHashState {
    #[inline(always)]
    unsafe fn absl_hash_value(hash_state: Self, p: pair<Ptr<T>, Ptr<U>>) -> Self {
        absl_hash_value_pair::<T, U>(hash_state, p)
    }
}

/// Helper function for hashing a tuple. The third argument should
/// be an index_sequence running from 0 to tuple_size<Tuple> - 1.
pub unsafe fn hash_tuple(
    hash_state: MixingHashState,
    t: Ptr<tuple_1<Ptr<usize>>>,
    p3: integer_sequence_1,
) -> MixingHashState {
    HashStateBase::combine_with_value_usize(hash_state, get_copy_tuple_2(t))
}

/// AbslHashValue for hashing tuples
pub unsafe fn absl_hash_value_usize(hash_state: MixingHashState, t: Ptr<tuple_1<Ptr<usize>>>) -> MixingHashState {
    hash_tuple(hash_state, t, rt::zeroed!(integer_sequence_1))
}

rt::forward!(MixingHashState as AbslHashValueWithHashStateAndValueAndValue<tuple_1<Ptr<usize>>, Ptr<usize>>: absl_hash_value(hash_state: Self, t: Ptr<tuple_1<Ptr<usize>>>) -> Self = absl_hash_value_usize);
#[cfg(feature = "v8")]
rt::forward!(MixingHashState as AbslHashValue<string_view>: absl_hash_value(hash_state: Self, str_: string_view) -> Self = absl_hash_value_string_view);

/// AbslHashValue for hashing std::vector
///
/// Do not use this for vector<bool> on platforms that have a working
/// implementation of std::hash. It does not have a .data(), and a fallback for
/// std::hash<> is most likely faster.
pub unsafe fn absl_hash_value_vector<T: Copy>(
    hash_state: MixingHashState,
    vector: Ptr<vector<T, allocator<T>>>,
) -> MixingHashState {
    HashStateBase::combine_contiguous(hash_state, vector.data(), vector.size())
}

impl<T: Copy> AbslHashValueWithHashStateAndValue<Ptr<vector<T, allocator<T>>>, T, allocator<T>> for MixingHashState {
    #[inline(always)]
    unsafe fn absl_hash_value(hash_state: Self, vector: Ptr<vector<T, allocator<T>>>) -> Self {
        absl_hash_value_vector::<T>(hash_state, vector)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(MixingHashState as AbslHashValueWithHashStateAndValueAndValue<optional_2<usize>, usize>: absl_hash_value(hash_state: Self, opt: Ptr<optional_2<usize>>) -> Self = hash::absl_hash_value_usize);

// -----------------------------------------------------------------------------

/// Mixes all values in the range [data, data+size) into the hash state.
/// This overload accepts only uniquely-represented types, and hashes them by
/// hashing the entire range of bytes.
pub unsafe fn hash_range_or_bytes<T: Copy>(hash_state: MixingHashState, data: Ptr<T>, size: usize) -> MixingHashState {
    let bytes = data.cast::<u8>();
    MixingHashState::combine_contiguous(hash_state, bytes, size_of::<T>().wrapping_mul(size))
}

pub const MUL: usize = 0x79d5f9e0de1e8cf5;

/// Random data taken from the hexadecimal digits of Pi's fractional component.
/// https://en.wikipedia.org/wiki/Nothing-up-my-sleeve_number
pub static STATIC_RANDOM_DATA: rt::Aligned<rt::Align64<()>, rt::Const<[usize; 5]>> =
    rt::Aligned::new(rt::Const::new([
        0x243f_6a88_85a3_08d3,
        0x1319_8a2e_0370_7344,
        0xa409_3822_299f_31d0,
        0x082e_fa98_ec4e_6c89,
        0x4528_21e6_38d0_1377,
    ]));

/// Extremely weak mixture of length that is mixed into the state before
/// combining the data. It is used only for small strings. This also ensures that
/// we have high entropy in all bits of the state.
#[inline]
pub unsafe fn precombine_length_mix(state: usize, len: usize) -> usize {
    let data = unaligned_load64(STATIC_RANDOM_DATA.p()[0].p().cast::<u8>().add(len).cast());
    state ^ data
}

#[inline(always)]
pub unsafe fn mix(lhs: usize, rhs: usize) -> usize {
    // Though the 128-bit product needs multiple instructions on non-x86-64
    // platforms, it is still a good balance between speed and hash quality.
    let m = Uint128::from_usize(lhs);
    m.mul_assign(Uint128::from_usize(rhs));
    uint128_high64(m) ^ uint128_low64(m)
}

#[inline]
pub unsafe fn read8(p: Ptr<u8>) -> usize { unaligned_load64(p.cast()) }

/// Reads 9 to 16 bytes from p.
/// The first 8 bytes are in .first, and the rest of the bytes are in .second
/// along with duplicated bytes from .first if len<16.
#[inline]
pub unsafe fn read9_to16(p: Ptr<u8>, len: usize) -> pair<usize, usize> {
    pair::with_u1(read8(p), read8(p.add(len).sub(8)))
}

/// Reads 4 to 8 bytes from p.
/// Bytes are permuted and some input bytes may be duplicated in output.
#[inline]
pub unsafe fn read4_to8(p: Ptr<u8>, len: usize) -> usize {
    // If `len < 8`, we duplicate bytes. We always put low memory at the end.
    // E.g., on little endian platforms:
    // `ABCD` will be read as `ABCDABCD`.
    // `ABCDE` will be read as `BCDEABCD`.
    // `ABCDEF` will be read as `CDEFABCD`.
    // `ABCDEFG` will be read as `DEFGABCD`.
    // `ABCDEFGH` will be read as `EFGHABCD`.
    // We also do not care about endianness. On big-endian platforms, bytes will
    // be permuted differently. We always shift low memory by 32, because that
    // can be pipelined earlier. Reading high memory requires computing
    // `p + len - 4`.
    let most_significant = (unaligned_load32(p.cast()) as usize) << 32;
    let least_significant = unaligned_load32(p.add(len).sub(4).cast()) as usize;
    most_significant | least_significant
}

/// Reads 1 to 3 bytes from p. Some input bytes may be duplicated in output.
#[inline]
pub unsafe fn read1_to3(p: Ptr<u8>, len: usize) -> u32 {
    // The trick used by this implementation is to avoid branches.
    // We always read three bytes by duplicating.
    // E.g.,
    // `A` is read as `AAA`.
    // `AB` is read as `ABB`.
    // `ABC` is read as `ABC`.
    // We always shift `p[0]` so that it can be pipelined better.
    // Other bytes require extra computation to find indices.
    let mem0 = ((*p.add(0) as u32) << 16) | *p.add(len.wrapping_sub(1)) as u32;
    let mem1 = (*p.add(len / 2) as u32) << 8;
    mem0 | mem1
}

#[inline(always)]
pub unsafe fn combine_raw_impl(state: usize, value: usize) -> usize { mix(state ^ value, MUL) }

#[inline(always)]
pub unsafe fn combine_small_contiguous_impl(state: usize, first: Ptr<u8>, len: usize) -> usize {
    let v: usize = if len >= 4 {
        read4_to8(first, len)
    } else if len > 0 {
        read1_to3(first, len) as usize
    } else {
        // Empty string must modify the state.
        0x57
    };
    combine_raw_impl(state, v)
}

#[inline(always)]
pub unsafe fn combine_contiguous_impl9to16(state: usize, first: Ptr<u8>, len: usize) -> usize {
    // Note: any time one half of the mix function becomes zero it will fail to
    // incorporate any bits from the other half. However, there is exactly 1 in
    // 2^64 values for each side that achieve this, and only when the size is
    // exactly 16 -- for smaller sizes there is an overlapping byte that makes
    // this impossible unless the seed is *also* incredibly unlucky.
    let p = read9_to16(first, len);
    mix(state ^ p.first, MUL ^ p.second)
}

#[inline(always)]
pub unsafe fn combine_contiguous_impl17to32(state: usize, first: Ptr<u8>, len: usize) -> usize {
    // Do two mixes of overlapping 16-byte ranges in parallel to minimize
    // latency.
    let m0 = mix(read8(first) ^ STATIC_RANDOM_DATA.p()[1], read8(first.add(8)) ^ state);
    let tail_16b_ptr = first.add(len.wrapping_sub(16));
    let m1 = mix(read8(tail_16b_ptr) ^ STATIC_RANDOM_DATA.p()[3], read8(tail_16b_ptr.add(8)) ^ state);
    m0 ^ m1
}

/// Implementation of the base case for combine_contiguous where we actually
/// mix the bytes into the state.
/// Dispatch to different implementations of combine_contiguous depending
/// on the value of `sizeof(size_t)`.
#[inline]
pub unsafe fn combine_contiguous_impl(state: usize, first: Ptr<u8>, len: usize, p4: integral_constant<i32>) -> usize {
    // For large values we use CityHash, for small ones we use custom low latency
    // hash.
    if len <= 8 {
        return combine_small_contiguous_impl(precombine_length_mix(state, len), first, len);
    }
    combine_large_contiguous_impl_on32_bit_length_gt8(state, first, len)
}

#[inline]
pub unsafe fn combine_contiguous_impl_2(state: usize, first: Ptr<u8>, len: usize, p4: integral_constant<i32>) -> usize {
    // For large values we use LowLevelHash or CityHash depending on the platform,
    // for small ones we use custom low latency hash.
    if len <= 8 {
        return combine_small_contiguous_impl(precombine_length_mix(state, len), first, len);
    }
    if len <= 16 {
        return combine_contiguous_impl9to16(precombine_length_mix(state, len), first, len);
    }
    if len <= 32 {
        return combine_contiguous_impl17to32(precombine_length_mix(state, len), first, len);
    }
    // We must not mix length into the state here because calling
    // combine_contiguous_impl twice with piecewise_chunk_size() must be equivalent
    // to calling CombineLargeContiguousImpl once with 2 * piecewise_chunk_size().
    combine_large_contiguous_impl_on64_bit_length_gt32(state, first, len)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniquelyRepresentedProbe {
    pub _empty: u8,
}

impl UniquelyRepresentedProbe {
    #[inline]
    pub unsafe fn invoke<T: Copy>(state: MixingHashState, value: Ptr<T>) -> MixingHashState { hash_bytes(state, value) }

    #[inline]
    pub unsafe fn invoke_usize(state: MixingHashState, value: Ptr<usize>) -> MixingHashState {
        hash_bytes_usize(state, value)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashSelectHashValueProbe<T> {
    pub _empty: u8,
    pub _of: PhantomData<T>,
}

impl<T: Copy> HashSelectHashValueProbe<T> {
    /// The std::conditional_t<false, H, T> test is to enable SFINAE by making T
    /// be a dependent type.
    #[inline]
    pub unsafe fn invoke_4<U: Copy>(state: MixingHashState, value: U) -> MixingHashState
    where
        MixingHashState: AbslHashValue<U>,
    {
        <MixingHashState as AbslHashValue<U>>::absl_hash_value(state, value)
    }

    #[inline]
    pub unsafe fn invoke_3<U: Copy, V: Copy>(state: MixingHashState, value: T) -> MixingHashState
    where
        MixingHashState: AbslHashValueWithHashState<T, U, V>,
    {
        <MixingHashState as AbslHashValueWithHashState<T, U, V>>::absl_hash_value(state, value)
    }

    #[inline]
    pub unsafe fn invoke_2<U: Copy>(state: MixingHashState, value: T) -> MixingHashState
    where
        MixingHashState: AbslHashValueWithHashStateAndValueAndValue<T, U>,
    {
        <MixingHashState as AbslHashValueWithHashStateAndValueAndValue<T, U>>::absl_hash_value(state, value.p())
    }

    #[inline]
    pub unsafe fn invoke_5<U: Copy, V: Copy, W: Copy>(state: MixingHashState, value: U) -> MixingHashState
    where
        MixingHashState: AbslHashValueWithHashStateAndValue<U, V, W>,
    {
        <MixingHashState as AbslHashValueWithHashStateAndValue<U, V, W>>::absl_hash_value(state, value)
    }

    #[inline]
    pub unsafe fn invoke(state: MixingHashState, value: T) -> MixingHashState
    where
        MixingHashState: AbslHashValueWithIdx<T>,
    {
        <MixingHashState as AbslHashValueWithIdx<T>>::absl_hash_value(state, value.p())
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> HashSelectHashValueProbe<DictionaryEntry<T>> {
    #[inline]
    pub unsafe fn invoke_dictionary_entry(state: MixingHashState, value: Ptr<DictionaryEntry<T>>) -> MixingHashState
    where
        HashStateBase: Combine<T>,
    {
        table_of_recent_compares::absl_hash_value(state, value)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> HashSelectHashValueProbe<V<T>> {
    #[inline]
    pub unsafe fn invoke_v(state: MixingHashState, value: V<T>) -> MixingHashState {
        index::absl_hash_value(state, value.base.p())
    }
}

#[cfg(feature = "unittests")]
pub type HashSelectHashValueProbeI32 = HashSelectHashValueProbe<DictionaryEntry<vector<i32, allocator<i32>>>>;

#[cfg(feature = "unittests")]
pub type HashSelectHashValueProbeU8 = HashSelectHashValueProbe<DictionaryEntry<vector<u8, allocator<u8>>>>;

#[cfg(feature = "unittests")]
pub type HashSelectHashValueProbeU16 = HashSelectHashValueProbe<DictionaryEntry<vector<u16, allocator<u16>>>>;

pub trait AbslHashValue<T>: Sized {
    unsafe fn absl_hash_value(h: MixingHashState, code_pointer: T) -> MixingHashState;
}

pub trait AbslHashValueWithIdx<T>: Sized {
    unsafe fn absl_hash_value(h: MixingHashState, idx: Ptr<T>) -> MixingHashState;
}

pub trait AbslHashValueWithHashState<T, H, T_2>: Sized {
    unsafe fn absl_hash_value(hash_state: MixingHashState, ptr: T) -> MixingHashState;
}

pub trait AbslHashValueWithHashStateAndValue<T, T1, T2>: Sized {
    unsafe fn absl_hash_value(hash_state: MixingHashState, p: T) -> MixingHashState;
}

pub trait AbslHashValueWithHashStateAndValueAndValue<T, Ts0>: Sized {
    unsafe fn absl_hash_value(hash_state: MixingHashState, t: Ptr<T>) -> MixingHashState;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MixingHashState {
    pub state: usize,
}

impl MixingHashState {
    /// Fundamental base case for hash recursion: mixes the given range of bytes
    /// into the hash state.
    #[inline]
    pub unsafe fn combine_contiguous(hash_state: Self, first: Ptr<u8>, size: usize) -> Self {
        Self::new(combine_contiguous_impl_2(
            hash_state.state,
            first,
            size,
            integral_constant::<i32> { _empty: 0, _of: PhantomData },
        ))
    }

    #[inline]
    pub unsafe fn hash_2<T: Copy>(value: T) -> usize
    where
        Self: HashWithSeedWithValue<T, T>,
    {
        <Self as HashWithSeedWithValue<T, T>>::hash_with_seed(value, Self::seed())
    }

    #[inline]
    pub unsafe fn hash<T_2: Copy, T: Copy>(value: T) -> usize
    where
        Self: AbslHashValue<T>,
    {
        Self::hash_with_seed_2::<T_2, _>(value, Self::seed())
    }

    #[inline]
    pub unsafe fn hash_with_seed_2<T_2: Copy, T: Copy>(value: T, seed: usize) -> usize
    where
        Self: AbslHashValue<T>,
    {
        HashStateBase::combine_with_value_4::<T_2, T>(Self::new(seed), value).state
    }

    #[inline]
    pub unsafe fn hash_with_seed_ptr<T: Copy>(value: Ptr<T>, seed: usize) -> usize {
        HashStateBase::combine_with_value_2(Self::new(seed), value).state
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn hash_with_seed<T: Copy>(value: Ptr<DictionaryEntry<T>>, seed: usize) -> usize
    where
        HashStateBase: Combine<T>,
    {
        HashStateBase::combine_with_value_dictionary_entry::<T>(Self::new(seed), value).state
    }

    #[inline]
    pub unsafe fn hash_with_seed_pair<T: Copy, U: Copy>(value: pair<Ptr<T>, Ptr<U>>, seed: usize) -> usize {
        HashStateBase::combine_with_value_3::<pair<Ptr<T>, Ptr<U>>, _, _, _>(Self::new(seed), value).state
    }

    #[inline]
    pub unsafe fn hash_with_seed_3<T: Copy>(value: T, seed: usize) -> usize
    where
        Self: AbslHashValueWithIdx<T>,
    {
        HashStateBase::combine_with_value_5::<T>(Self::new(seed), value).state
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn hash_with_seed_v<T: Copy>(value: V<T>, seed: usize) -> usize {
        HashStateBase::combine_with_value_v(Self::new(seed), value).state
    }

    /// For performance reasons in non-opt mode, we specialize this for
    /// integral types.
    /// Otherwise we would be instantiating and calling dozens of functions for
    /// something that is just one multiplication and a couple xor's.
    /// The result should be the same as running the whole algorithm, but faster.
    #[inline]
    pub unsafe fn hash_with_seed_i32(value: i32, seed: usize) -> usize {
        // Special case for `bool`, which `make_unsigned` does not support.
        combine_raw_impl(seed, value as u32 as usize)
    }

    #[inline]
    pub unsafe fn hash_with_seed_usize_2(value: tuple_1<Ptr<usize>>, seed: usize) -> usize {
        HashStateBase::combine_with_value_usize_tuple(Self::new(seed), value).state
    }

    #[inline]
    pub unsafe fn new(state: usize) -> Self { Self { state } }

    /// Combines a raw value from e.g. integrals/floats/pointers/etc. This allows
    /// us to be consistent with IntegralFastPath when combining raw types, but
    /// optimize read1_to3 and read4_to8 differently for the string case.
    #[inline]
    pub unsafe fn combine_raw(hash_state: Self, value: usize) -> Self {
        Self::new(combine_raw_impl(hash_state.state, value))
    }

    /// A non-deterministic seed.
    ///
    /// The current purpose of this seed is to generate non-deterministic results
    /// and prevent having users depend on the particular hash values.
    /// It is not meant as a security feature right now, but it leaves the door
    /// open to upgrade it to a true per-process random seed. A true random seed
    /// costs more and we don't need to pay for that right now.
    ///
    /// On platforms with ASLR, we take advantage of it to make a per-process
    /// random value.
    /// See https://en.wikipedia.org/wiki/Address_space_layout_randomization
    ///
    /// On other platforms this is still going to be non-deterministic but most
    /// probably per-build and not per-process.
    #[inline(always)]
    pub unsafe fn seed() -> usize { MIXING_HASH_STATE_SEED.p().raw() as usize }
}

pub trait HashWithSeedWithValue<T, T_2>: Sized {
    unsafe fn hash_with_seed(value: T, seed: usize) -> usize;
}

rt::forward!(MixingHashState as HashWithSeedWithValue<i32, i32>: hash_with_seed(value: i32, seed: usize) -> usize = Self::hash_with_seed_i32);
#[cfg(feature = "unittests")]
rt::forward!(MixingHashState as HashWithSeedWithValue<u8, u8>: hash_with_seed(value: u8, seed: usize) -> usize = Self::hash_with_seed_u8);
#[cfg(feature = "v8")]
rt::forward!(MixingHashState as HashWithSeedWithValue<u32, u32>: hash_with_seed(value: u32, seed: usize) -> usize = Self::hash_with_seed_u32);
#[cfg(feature = "v8")]
rt::forward!(MixingHashState as HashWithSeedWithValue<usize, usize>: hash_with_seed(value: usize, seed: usize) -> usize = Self::hash_with_seed_usize);
#[cfg(feature = "unittests")]
rt::forward!(MixingHashState as HashWithSeedWithValue<u16, u16>: hash_with_seed(value: u16, seed: usize) -> usize = Self::hash_with_seed_u16);

impl<T: Copy> HashWithSeedWithValue<Ptr<T>, Ptr<T>> for MixingHashState {
    #[inline(always)]
    unsafe fn hash_with_seed(value: Ptr<T>, seed: usize) -> usize {
        MixingHashState::hash_with_seed_ptr::<T>(value, seed)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(MixingHashState as HashWithSeedWithValue<Ptr<DictionaryEntry<string>>, DictionaryEntry<string>>: hash_with_seed(value: Ptr<DictionaryEntry<string>>, seed: usize) -> usize = Self::hash_with_seed::<string>);
#[cfg(feature = "unittests")]
rt::forward!(MixingHashState as HashWithSeedWithValue<Ptr<DictionaryEntry<vector<i32, allocator<i32>>>>, DictionaryEntry<vector<i32, allocator<i32>>>>: hash_with_seed(value: Ptr<DictionaryEntry<vector<i32, allocator<i32>>>>, seed: usize) -> usize = Self::hash_with_seed::<vector<i32, allocator<i32>>>);
#[cfg(feature = "unittests")]
rt::forward!(MixingHashState as HashWithSeedWithValue<Ptr<DictionaryEntry<vector<u16, allocator<u16>>>>, DictionaryEntry<vector<u16, allocator<u16>>>>: hash_with_seed(value: Ptr<DictionaryEntry<vector<u16, allocator<u16>>>>, seed: usize) -> usize = Self::hash_with_seed::<vector<u16, allocator<u16>>>);
#[cfg(feature = "unittests")]
rt::forward!(MixingHashState as HashWithSeedWithValue<Ptr<DictionaryEntry<vector<u8, allocator<u8>>>>, DictionaryEntry<vector<u8, allocator<u8>>>>: hash_with_seed(value: Ptr<DictionaryEntry<vector<u8, allocator<u8>>>>, seed: usize) -> usize = Self::hash_with_seed_u8_2);
#[cfg(feature = "v8")]
rt::forward!(MixingHashState as HashWithSeedWithValue<pair<OpIndex, i32>, pair<OpIndex, i32>>: hash_with_seed(value: pair<OpIndex, i32>, seed: usize) -> usize = Self::hash_with_seed_op_index);

impl<T: Copy, U: Copy> HashWithSeedWithValue<pair<Ptr<T>, Ptr<U>>, pair<Ptr<T>, Ptr<U>>> for MixingHashState {
    #[inline(always)]
    unsafe fn hash_with_seed(value: pair<Ptr<T>, Ptr<U>>, seed: usize) -> usize {
        MixingHashState::hash_with_seed_pair::<T, U>(value, seed)
    }
}

rt::forward!(MixingHashState as HashWithSeedWithValue<tuple_1<Ptr<usize>>, tuple_1<Ptr<usize>>>: hash_with_seed(value: tuple_1<Ptr<usize>>, seed: usize) -> usize = Self::hash_with_seed_usize_2);

#[cfg(feature = "v8")]
impl<T: Copy> HashWithSeedWithValue<V<T>, V<T>> for MixingHashState {
    #[inline(always)]
    unsafe fn hash_with_seed(value: V<T>, seed: usize) -> usize { MixingHashState::hash_with_seed_v::<T>(value, seed) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashImpl<T> {
    pub _empty: u8,
    pub _of: PhantomData<T>,
}

#[cfg(feature = "unittests")]
pub type HashImplI32 = HashImpl<DictionaryEntry<vector<i32, allocator<i32>>>>;

#[cfg(feature = "unittests")]
pub type HashImplU8 = HashImpl<DictionaryEntry<vector<u8, allocator<u8>>>>;

#[cfg(feature = "unittests")]
pub type HashImplU16 = HashImpl<DictionaryEntry<vector<u16, allocator<u16>>>>;

impl<T: Copy> HashImpl<T> {
    #[inline]
    pub unsafe fn call_2(self, value: T) -> usize
    where
        MixingHashState: HashWithSeedWithValue<T, T>,
    {
        MixingHashState::hash_2::<T>(value)
    }

    #[inline]
    pub unsafe fn call<U: Copy>(self, value: U) -> usize
    where
        MixingHashState: AbslHashValue<U>,
    {
        MixingHashState::hash::<T, U>(value)
    }

    #[inline]
    pub unsafe fn hash_with_seed_2<U: Copy>(self, value: U, seed: usize) -> usize
    where
        MixingHashState: AbslHashValue<U>,
    {
        MixingHashState::hash_with_seed_2::<T, U>(value, seed)
    }

    #[inline]
    pub unsafe fn hash_with_seed<U: Copy>(self, value: U, seed: usize) -> usize
    where
        MixingHashState: HashWithSeedWithValue<U, T>,
    {
        <MixingHashState as HashWithSeedWithValue<U, T>>::hash_with_seed(value, seed)
    }

    #[inline]
    pub unsafe fn hash_with_seed_3(self, value: T, seed: usize) -> usize
    where
        MixingHashState: AbslHashValueWithIdx<T>,
    {
        MixingHashState::hash_with_seed_3::<T>(value, seed)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Hash<T> {
    pub _empty: u8,
    pub _of: PhantomData<T>,
}

#[cfg(feature = "unittests")]
pub type HashI32 = Hash<DictionaryEntry<vector<i32, allocator<i32>>>>;

#[cfg(feature = "unittests")]
pub type HashU8 = Hash<DictionaryEntry<vector<u8, allocator<u8>>>>;

#[cfg(feature = "unittests")]
pub type HashU16 = Hash<DictionaryEntry<vector<u16, allocator<u16>>>>;

#[cfg(feature = "unittests")]
rt::forward!(HashStateBase as Combine<string>: combine(state: MixingHashState, value: optional_2<usize>, values: Ptr<string>) -> MixingHashState = Self::combine_with_value_usize_optional_string);

#[cfg(feature = "unittests")]
impl<T: Copy> Combine<vector<T, allocator<T>>> for HashStateBase {
    #[inline(always)]
    unsafe fn combine(
        state: MixingHashState,
        value: optional_2<usize>,
        values: Ptr<vector<T, allocator<T>>>,
    ) -> MixingHashState {
        HashStateBase::combine_with_value_usize_optional_vector::<T>(state, value, values)
    }
}

pub unsafe fn prefetch_future_data_to_local_cache(ptr: Ptr<u8>) {
    prefetch_to_local_cache(ptr.offset((5i32 * 64) as isize).cast());
}

pub unsafe fn mix32_bytes(ptr: Ptr<u8>, current_state: usize) -> usize {
    let a = unaligned_load64(ptr.cast());
    let b = unaligned_load64(ptr.add(8).cast());
    let c = unaligned_load64(ptr.add(16).cast());
    let d = unaligned_load64(ptr.add(24).cast());
    let cs0 = mix(a ^ STATIC_RANDOM_DATA.p()[1], b ^ current_state);
    let cs1 = mix(c ^ STATIC_RANDOM_DATA.p()[2], d ^ current_state);
    cs0 ^ cs1
}

pub unsafe fn low_level_hash33_to64(seed: usize, ptr: Ptr<u8>, len: usize) -> usize {
    let current_state = seed ^ STATIC_RANDOM_DATA.p()[0] ^ len;
    let last_32_ptr = ptr.add(len).sub(32);
    mix32_bytes(last_32_ptr, mix32_bytes(ptr, current_state))
}

#[inline(never)]
pub unsafe fn low_level_hash_len_gt64(seed: usize, data: Ptr<rt::c_void>, mut len: usize) -> usize {
    let mut ptr = data.cast::<u8>();
    let mut current_state = seed ^ STATIC_RANDOM_DATA.p()[0] ^ len;
    let last_32_ptr = ptr.add(len).sub(32);
    // If we have more than 64 bytes, we're going to handle chunks of 64
    // bytes at a time. We're going to build up four separate hash states
    // which we will then hash together. This avoids short dependency chains.
    let mut duplicated_state0 = current_state;
    let mut duplicated_state1 = current_state;
    let mut duplicated_state2 = current_state;
    loop {
        prefetch_future_data_to_local_cache(ptr);
        let a = unaligned_load64(ptr.cast());
        let b = unaligned_load64(ptr.add(8).cast());
        let c = unaligned_load64(ptr.add(16).cast());
        let d = unaligned_load64(ptr.add(24).cast());
        let e = unaligned_load64(ptr.add(32).cast());
        let f = unaligned_load64(ptr.add(40).cast());
        let g = unaligned_load64(ptr.add(48).cast());
        let h = unaligned_load64(ptr.add(56).cast());
        current_state = mix(a ^ STATIC_RANDOM_DATA.p()[1], b ^ current_state);
        duplicated_state0 = mix(c ^ STATIC_RANDOM_DATA.p()[2], d ^ duplicated_state0);
        duplicated_state1 = mix(e ^ STATIC_RANDOM_DATA.p()[3], f ^ duplicated_state1);
        duplicated_state2 = mix(g ^ STATIC_RANDOM_DATA.p()[4], h ^ duplicated_state2);
        ptr = ptr.add(64);
        len = len.wrapping_sub(64);
        if len <= 64 {
            break;
        }
    }
    current_state = current_state ^ duplicated_state0 ^ duplicated_state1.wrapping_add(duplicated_state2);
    // We now have a data `ptr` with at most 64 bytes and the current state
    // of the hashing state machine stored in current_state.
    if len > 32 {
        current_state = mix32_bytes(ptr, current_state);
    }
    // We now have a data `ptr` with at most 32 bytes and the current state
    // of the hashing state machine stored in current_state. But we can
    // safely read from `ptr + len - 32`.
    mix32_bytes(last_32_ptr, current_state)
}

pub unsafe fn low_level_hash_len_gt32(seed: usize, data: Ptr<rt::c_void>, len: usize) -> usize {
    if len > 64 {
        return low_level_hash_len_gt64(seed, data, len);
    }
    low_level_hash33_to64(seed, data.cast(), len)
}

#[inline(always)]
pub unsafe fn hash_block_on32_bit(state: usize, data: Ptr<u8>, len: usize) -> usize {
    // TODO(b/417141985): expose and use CityHash32WithSeed.
    // Note: we can't use precombine_length_mix here because len can be up to 1024.
    combine_raw_impl(state.wrapping_add(len), city_hash32(data.cast(), len) as usize)
}

#[inline(never)]
pub unsafe fn split_and_combine_on32_bit(mut state: usize, mut first: Ptr<u8>, mut len: usize) -> usize {
    while len >= piecewise_chunk_size() {
        state = hash_block_on32_bit(state, first, piecewise_chunk_size());
        len = len.wrapping_sub(piecewise_chunk_size());
        first = first.add(piecewise_chunk_size());
    }
    // Do not call combine_contiguous_impl for empty range since it is modifying
    // state.
    if len == 0 {
        return state;
    }
    // Handle the remainder.
    combine_contiguous_impl(state, first, len, integral_constant::<i32> { _empty: 0, _of: PhantomData })
}

#[inline(always)]
pub unsafe fn hash_block_on64_bit(state: usize, data: Ptr<u8>, len: usize) -> usize {
    low_level_hash_len_gt32(state, data.cast(), len)
}

#[inline(never)]
pub unsafe fn split_and_combine_on64_bit(mut state: usize, mut first: Ptr<u8>, mut len: usize) -> usize {
    while len >= piecewise_chunk_size() {
        state = hash_block_on64_bit(state, first, piecewise_chunk_size());
        len = len.wrapping_sub(piecewise_chunk_size());
        first = first.add(piecewise_chunk_size());
    }
    // Do not call combine_contiguous_impl for empty range since it is modifying
    // state.
    if len == 0 {
        return state;
    }
    // Handle the remainder.
    combine_contiguous_impl_2(state, first, len, integral_constant::<i32> { _empty: 0, _of: PhantomData })
}

pub unsafe fn combine_large_contiguous_impl_on32_bit_length_gt8(state: usize, first: Ptr<u8>, len: usize) -> usize {
    if len <= piecewise_chunk_size() {
        return hash_block_on32_bit(state, first, len);
    }
    split_and_combine_on32_bit(state, first, len)
}

pub unsafe fn combine_large_contiguous_impl_on64_bit_length_gt32(state: usize, first: Ptr<u8>, len: usize) -> usize {
    if len <= piecewise_chunk_size() {
        return hash_block_on64_bit(state, first, len);
    }
    split_and_combine_on64_bit(state, first, len)
}

pub static MIXING_HASH_STATE_SEED: rt::Const<Ptr<rt::c_void>> = rt::Const::new(MIXING_HASH_STATE_SEED.p().cast());
