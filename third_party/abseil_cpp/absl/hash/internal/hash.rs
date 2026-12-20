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

use crate::lib::__memory::allocator::allocator;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::lib::__utility::integer_sequence::integer_sequence_usize_0;
use crate::lib::__utility::pair::pair;
use crate::lib::__vector::vector::__Cr_vector_a38e9;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::base::internal::unaligned_access::{UnalignedLoad32, UnalignedLoad64};
use crate::lib::third_party::abseil_cpp::absl::base::prefetch::PrefetchToLocalCache;
use crate::lib::third_party::abseil_cpp::absl::numeric::int128::{Uint128High64, Uint128Low64, uint128};
use crate::lib::tuple::{__Cr_get_T_1094_d3529, __Cr_tuple_39ed7};
use crate::third_party::abseil_cpp::absl::hash::internal::city::CityHash32;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::DictionaryEntry;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::{AbslHashValue_MixingHashState, OpIndex, V};
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::HashEq_Hash;

pub unsafe fn PrefetchFutureDataToLocalCache(ptr: *const u8) {
    PrefetchToLocalCache(ptr.offset((5i32 * 64) as isize) as *const rt::c_void);
}

pub unsafe fn Mix32Bytes(ptr: *const u8, current_state: usize) -> usize {
    let a = UnalignedLoad64(ptr as *const rt::c_void);
    let b = UnalignedLoad64(ptr.add(8) as *const rt::c_void);
    let c = UnalignedLoad64(ptr.add(16) as *const rt::c_void);
    let d = UnalignedLoad64(ptr.add(24) as *const rt::c_void);
    let cs0 = Mix(a ^ (*kStaticRandomData.p())[1], b ^ current_state);
    let cs1 = Mix(c ^ (*kStaticRandomData.p())[2], d ^ current_state);
    cs0 ^ cs1
}

pub unsafe fn LowLevelHash33To64(seed: usize, ptr: *const u8, len: usize) -> usize {
    let current_state = seed ^ (*kStaticRandomData.p())[0] ^ len;
    let last_32_ptr = ptr.add(len).sub(32);
    Mix32Bytes(last_32_ptr, Mix32Bytes(ptr, current_state))
}

#[inline(never)]
pub unsafe fn LowLevelHashLenGt64(seed: usize, data: *const rt::c_void, mut len: usize) -> usize {
    let mut ptr = data as *const u8;
    let mut current_state = seed ^ (*kStaticRandomData.p())[0] ^ len;
    let last_32_ptr = ptr.add(len).sub(32);
    // If we have more than 64 bytes, we're going to handle chunks of 64
    // bytes at a time. We're going to build up four separate hash states
    // which we will then hash together. This avoids short dependency chains.
    let mut duplicated_state0 = current_state;
    let mut duplicated_state1 = current_state;
    let mut duplicated_state2 = current_state;
    loop {
        PrefetchFutureDataToLocalCache(ptr);
        let a = UnalignedLoad64(ptr as *const rt::c_void);
        let b = UnalignedLoad64(ptr.add(8) as *const rt::c_void);
        let c = UnalignedLoad64(ptr.add(16) as *const rt::c_void);
        let d = UnalignedLoad64(ptr.add(24) as *const rt::c_void);
        let e = UnalignedLoad64(ptr.add(32) as *const rt::c_void);
        let f = UnalignedLoad64(ptr.add(40) as *const rt::c_void);
        let g = UnalignedLoad64(ptr.add(48) as *const rt::c_void);
        let h = UnalignedLoad64(ptr.add(56) as *const rt::c_void);
        current_state = Mix(a ^ (*kStaticRandomData.p())[1], b ^ current_state);
        duplicated_state0 = Mix(c ^ (*kStaticRandomData.p())[2], d ^ duplicated_state0);
        duplicated_state1 = Mix(e ^ (*kStaticRandomData.p())[3], f ^ duplicated_state1);
        duplicated_state2 = Mix(g ^ (*kStaticRandomData.p())[4], h ^ duplicated_state2);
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
        current_state = Mix32Bytes(ptr, current_state);
    }
    // We now have a data `ptr` with at most 32 bytes and the current state
    // of the hashing state machine stored in current_state. But we can
    // safely read from `ptr + len - 32`.
    Mix32Bytes(last_32_ptr, current_state)
}

pub unsafe fn LowLevelHashLenGt32(seed: usize, data: *const rt::c_void, len: usize) -> usize {
    if len > 64 {
        return LowLevelHashLenGt64(seed, data, len);
    }
    LowLevelHash33To64(seed, data as *const u8, len)
}

#[inline(always)]
pub unsafe fn HashBlockOn32Bit(state: usize, data: *const u8, len: usize) -> usize {
    // TODO(b/417141985): expose and use CityHash32WithSeed.
    // Note: we can't use PrecombineLengthMix here because len can be up to 1024.
    CombineRawImpl(state.wrapping_add(len), CityHash32(data as *const i8, len) as usize)
}

#[inline(never)]
pub unsafe fn SplitAndCombineOn32Bit(mut state: usize, mut first: *const u8, mut len: usize) -> usize {
    while len >= PiecewiseChunkSize() {
        state = HashBlockOn32Bit(state, first, PiecewiseChunkSize());
        len = len.wrapping_sub(PiecewiseChunkSize());
        first = first.add(PiecewiseChunkSize());
    }
    // Do not call CombineContiguousImpl for empty range since it is modifying
    // state.
    if len == 0 {
        return state;
    }
    // Handle the remainder.
    CombineContiguousImpl(state, first, len, integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData })
}

#[inline(always)]
pub unsafe fn HashBlockOn64Bit(state: usize, data: *const u8, len: usize) -> usize {
    LowLevelHashLenGt32(state, data as *const rt::c_void, len)
}

#[inline(never)]
pub unsafe fn SplitAndCombineOn64Bit(mut state: usize, mut first: *const u8, mut len: usize) -> usize {
    while len >= PiecewiseChunkSize() {
        state = HashBlockOn64Bit(state, first, PiecewiseChunkSize());
        len = len.wrapping_sub(PiecewiseChunkSize());
        first = first.add(PiecewiseChunkSize());
    }
    // Do not call CombineContiguousImpl for empty range since it is modifying
    // state.
    if len == 0 {
        return state;
    }
    // Handle the remainder.
    CombineContiguousImpl_integral_constant_i32_8(
        state,
        first,
        len,
        integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData },
    )
}

pub unsafe fn CombineLargeContiguousImplOn32BitLengthGt8(state: usize, first: *const u8, len: usize) -> usize {
    if len <= PiecewiseChunkSize() {
        return HashBlockOn32Bit(state, first, len);
    }
    SplitAndCombineOn32Bit(state, first, len)
}

pub unsafe fn CombineLargeContiguousImplOn64BitLengthGt32(state: usize, first: *const u8, len: usize) -> usize {
    if len <= PiecewiseChunkSize() {
        return HashBlockOn64Bit(state, first, len);
    }
    SplitAndCombineOn64Bit(state, first, len)
}

pub static MixingHashState_kSeed: rt::Const<*const rt::c_void> =
    rt::Const::new(MixingHashState_kSeed.p() as *const rt::c_void);

/// Internal detail: Large buffers are hashed in smaller chunks.  This function
/// returns the size of these chunks.
#[inline]
pub unsafe fn PiecewiseChunkSize() -> usize { 1024 }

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
pub struct HashStateBase_MixingHashState {
    pub _empty: u8,
}

impl HashStateBase_MixingHashState {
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
    pub unsafe fn hash_internal_combine_MixingHashState_T_1676_ac939<T: Copy>(
        state: MixingHashState,
        value: *const T,
    ) -> MixingHashState {
        Self::combine(HashSelect_HashValueProbe::<*const T>::hash_internal_Invoke_MixingHashState_T_1400_20eaf(
            state, value,
        ))
    }

    #[cfg(feature = "unittests")]
    pub unsafe fn hash_internal_combine_MixingHashState_T_1676_fa00d<T: Copy>(
        state: MixingHashState,
        value: *const DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    ) -> MixingHashState {
        Self::combine(HashSelect_HashValueProbe::<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>::hash_internal_Invoke_MixingHashState_T_1400_ea0e3(state, value))
    }

    pub unsafe fn hash_internal_combine_MixingHashState_T_1676_a7deb<T: Copy>(
        state: MixingHashState,
        value: *const T,
    ) -> MixingHashState {
        Self::combine(HashSelect_UniquelyRepresentedProbe::Invoke::<T>(state, value))
    }

    #[cfg(feature = "unittests")]
    pub unsafe fn combine_optional_usize_ref<T: Copy>(
        state: MixingHashState,
        value: __Cr_optional_15d95<usize>,
        values: *const __Cr_vector_a38e9<T, allocator<T>>,
    ) -> MixingHashState {
        Self::hash_internal_combine_MixingHashState_T_1676_fbb6f::<T>(
            HashSelect_HashValueProbe::<__Cr_optional_15d95<usize>>::Invoke_MixingHashState_optional_usize(
                state, value,
            ),
            values,
        )
    }

    pub unsafe fn combine_tuple_usize_ref(
        state: MixingHashState,
        value: __Cr_tuple_39ed7<*const usize>,
    ) -> MixingHashState {
        Self::combine(
            HashSelect_HashValueProbe::<__Cr_tuple_39ed7<*const usize>>::Invoke_MixingHashState_tuple_usize_ref(
                state, value,
            ),
        )
    }

    pub unsafe fn hash_internal_combine_MixingHashState_T_1676_fbb6f<T: Copy>(
        state: MixingHashState,
        value: *const __Cr_vector_a38e9<T, allocator<T>>,
    ) -> MixingHashState {
        Self::combine(HashSelect_HashValueProbe::<__Cr_vector_a38e9<T, allocator<T>>>::hash_internal_Invoke_MixingHashState_T_1400_66b1f(state, value))
    }

    pub unsafe fn combine_usize(state: MixingHashState, value: *const usize) -> MixingHashState {
        Self::combine(HashSelect_UniquelyRepresentedProbe::Invoke_MixingHashState_usize(state, value))
    }

    #[cfg(feature = "v8")]
    pub unsafe fn hash_internal_combine_MixingHashState_T_1676_2e277<T: Copy>(
        state: MixingHashState,
        value: V<T>,
    ) -> MixingHashState {
        Self::combine(HashSelect_HashValueProbe::<V<T>>::hash_internal_Invoke_MixingHashState_T_1400_c0c77(
            state, value,
        ))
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
    pub unsafe fn combine_contiguous<T: Copy>(state: MixingHashState, data: *const T, size: usize) -> MixingHashState {
        hash_range_or_bytes::<T>(state, data, size)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineRaw {
    pub _empty: u8,
}

impl CombineRaw {
    #[inline]
    pub unsafe fn call_MixingHashState(self, state: MixingHashState, value: usize) -> MixingHashState {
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
    pub unsafe fn hash_internal_hash_Hash_ref_T_usize_const_402_15df9<T: Copy>(
        self,
        hasher: HashEq_Hash<*const T>,
        value: *const T,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.container_internal_hash_with_seed_T_usize_const_191_f0b89(value, seed)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn hash_internal_hash_Hash_ref_T_usize_const_402_1f54d<T: Copy, U: Copy>(
        self,
        hasher: HashEq_Hash<T>,
        value: *mut U,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.container_internal_hash_with_seed_T_usize_const_191_694b7::<U>(value, seed)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn hash_internal_hash_Hash_ref_T_usize_const_402_36d61<T: Copy, U: Copy>(
        self,
        hasher: HashEq_Hash<*mut T>,
        value: *mut U,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.container_internal_hash_with_seed_T_usize_const_191_efa89::<U>(value, seed)
    }

    #[inline]
    pub unsafe fn hash_internal_hash_T_T_usize_const_402_a2a17<T: Copy>(
        self,
        hasher: Hash<*const T>,
        value: *const T,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        HashImpl::<*const T> { _empty: 0, _of: std::marker::PhantomData }
            .hash_internal_hash_with_seed_T_usize_const_4c8e5(value, seed)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn hash_internal_hash_T_T_usize_const_402_78539<T: Copy>(
        self,
        hasher: Hash<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
        value: *const DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        HashImpl::<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>> { _empty: 0, _of: std::marker::PhantomData }
            .hash_internal_hash_with_seed_T_usize_const_f59d5(value, seed)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn hash_internal_hash_T_T_usize_const_402_9bf57<T: Copy>(
        self,
        hasher: Hash<V<T>>,
        value: V<T>,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        HashImpl::<V<T>> { _empty: 0, _of: std::marker::PhantomData }
            .hash_internal_hash_with_seed_T_usize_const_36c8f(value, seed)
    }
}

/// Convenience function that combines `hash_state` with the byte representation
/// of `value`.
pub unsafe fn hash_bytes<T: Copy>(hash_state: MixingHashState, value: *const T) -> MixingHashState {
    let start = value as *const u8;
    let v = UnalignedLoad32(start as *const rt::c_void) as usize;
    rt::zeroed!(CombineRaw).call_MixingHashState(hash_state, v)
}

pub unsafe fn hash_bytes_MixingHashState_usize_0(hash_state: MixingHashState, value: *const usize) -> MixingHashState {
    let start = value as *const u8;
    let v = UnalignedLoad64(start as *const rt::c_void);
    rt::zeroed!(CombineRaw).call_MixingHashState(hash_state, v)
}

/// AbslHashValue() for hashing pointers
pub unsafe fn AbslHashValue<T: Copy>(hash_state: MixingHashState, ptr: *const T) -> MixingHashState {
    let v = ptr as usize;
    // Due to alignment, pointers tend to have low bits as zero, and the next few
    // bits follow a pattern since they are also multiples of some base value.
    // The PointerAlignment test verifies that our mixing is good enough to handle
    // these cases.
    HashStateBase_MixingHashState::combine_usize(hash_state, &raw const v)
}

/// Helper function for hashing a tuple. The third argument should
/// be an index_sequence running from 0 to tuple_size<Tuple> - 1.
pub unsafe fn hash_tuple_MixingHashState_fa2c(
    hash_state: MixingHashState,
    t: *const __Cr_tuple_39ed7<*const usize>,
    p3: integer_sequence_usize_0,
) -> MixingHashState {
    HashStateBase_MixingHashState::combine_usize(hash_state, __Cr_get_T_1094_d3529::<*const usize>(t))
}

/// AbslHashValue for hashing tuples
pub unsafe fn AbslHashValue_MixingHashState_usize_ref(
    hash_state: MixingHashState,
    t: *const __Cr_tuple_39ed7<*const usize>,
) -> MixingHashState {
    hash_tuple_MixingHashState_fa2c(hash_state, t, rt::zeroed!(integer_sequence_usize_0))
}

/// AbslHashValue for hashing std::vector
///
/// Do not use this for vector<bool> on platforms that have a working
/// implementation of std::hash. It does not have a .data(), and a fallback for
/// std::hash<> is most likely faster.
pub unsafe fn AbslHashValue_772<T: Copy>(
    hash_state: MixingHashState,
    vector: *const __Cr_vector_a38e9<T, allocator<T>>,
) -> MixingHashState {
    HashStateBase_MixingHashState::combine_contiguous::<T>(
        hash_state,
        __Cr_vector_a38e9::<T, allocator<T>>::data_const(vector),
        __Cr_vector_a38e9::<T, allocator<T>>::size(vector),
    )
}

// -----------------------------------------------------------------------------

/// Mixes all values in the range [data, data+size) into the hash state.
/// This overload accepts only uniquely-represented types, and hashes them by
/// hashing the entire range of bytes.
pub unsafe fn hash_range_or_bytes<T: Copy>(
    hash_state: MixingHashState,
    data: *const T,
    size: usize,
) -> MixingHashState {
    let bytes = data as *const u8;
    MixingHashState::combine_contiguous(hash_state, bytes, size_of::<T>().wrapping_mul(size))
}

pub const kMul: usize = 0x79d5f9e0de1e8cf5;

/// Random data taken from the hexadecimal digits of Pi's fractional component.
/// https://en.wikipedia.org/wiki/Nothing-up-my-sleeve_number
pub static kStaticRandomData: rt::Aligned<rt::Align64<()>, rt::Const<[usize; 5]>> = rt::Aligned::new(rt::Const::new([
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
pub unsafe fn PrecombineLengthMix(state: usize, len: usize) -> usize {
    let data = UnalignedLoad64((&raw const (*kStaticRandomData.p())[0] as *const u8).add(len) as *const rt::c_void);
    state ^ data
}

#[inline(always)]
pub unsafe fn Mix(lhs: usize, rhs: usize) -> usize {
    // Though the 128-bit product needs multiple instructions on non-x86-64
    // platforms, it is still a good balance between speed and hash quality.
    let mut m = uint128::new_usize(lhs);
    uint128::op_mul_assign(&raw mut m, uint128::new_usize(rhs));
    Uint128High64(m) ^ Uint128Low64(m)
}

#[inline]
pub unsafe fn Read8(p: *const u8) -> usize { UnalignedLoad64(p as *const rt::c_void) }

/// Reads 9 to 16 bytes from p.
/// The first 8 bytes are in .first, and the rest of the bytes are in .second
/// along with duplicated bytes from .first if len<16.
#[inline]
pub unsafe fn Read9To16(p: *const u8, len: usize) -> pair<usize, usize> {
    pair::<usize, usize>::__Cr_new_T_T_155_a811d(Read8(p), Read8(p.add(len).sub(8)))
}

/// Reads 4 to 8 bytes from p.
/// Bytes are permuted and some input bytes may be duplicated in output.
#[inline]
pub unsafe fn Read4To8(p: *const u8, len: usize) -> usize {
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
    let most_significant = (UnalignedLoad32(p as *const rt::c_void) as usize) << 32;
    let least_significant = UnalignedLoad32(p.add(len).sub(4) as *const rt::c_void) as usize;
    most_significant | least_significant
}

/// Reads 1 to 3 bytes from p. Some input bytes may be duplicated in output.
#[inline]
pub unsafe fn Read1To3(p: *const u8, len: usize) -> u32 {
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
pub unsafe fn CombineRawImpl(state: usize, value: usize) -> usize { Mix(state ^ value, kMul) }

#[inline(always)]
pub unsafe fn CombineSmallContiguousImpl(state: usize, first: *const u8, len: usize) -> usize {
    let v: usize = if len >= 4 {
        Read4To8(first, len)
    } else if len > 0 {
        Read1To3(first, len) as usize
    } else {
        // Empty string must modify the state.
        0x57
    };
    CombineRawImpl(state, v)
}

#[inline(always)]
pub unsafe fn CombineContiguousImpl9to16(state: usize, first: *const u8, len: usize) -> usize {
    // Note: any time one half of the mix function becomes zero it will fail to
    // incorporate any bits from the other half. However, there is exactly 1 in
    // 2^64 values for each side that achieve this, and only when the size is
    // exactly 16 -- for smaller sizes there is an overlapping byte that makes
    // this impossible unless the seed is *also* incredibly unlucky.
    let p = Read9To16(first, len);
    Mix(state ^ p.first, kMul ^ p.second)
}

#[inline(always)]
pub unsafe fn CombineContiguousImpl17to32(state: usize, first: *const u8, len: usize) -> usize {
    // Do two mixes of overlapping 16-byte ranges in parallel to minimize
    // latency.
    let m0 = Mix(Read8(first) ^ (*kStaticRandomData.p())[1], Read8(first.add(8)) ^ state);
    let tail_16b_ptr = first.add(len.wrapping_sub(16));
    let m1 = Mix(Read8(tail_16b_ptr) ^ (*kStaticRandomData.p())[3], Read8(tail_16b_ptr.add(8)) ^ state);
    m0 ^ m1
}

/// Implementation of the base case for combine_contiguous where we actually
/// mix the bytes into the state.
/// Dispatch to different implementations of combine_contiguous depending
/// on the value of `sizeof(size_t)`.
#[inline]
pub unsafe fn CombineContiguousImpl(state: usize, first: *const u8, len: usize, p4: integral_constant<i32>) -> usize {
    // For large values we use CityHash, for small ones we use custom low latency
    // hash.
    if len <= 8 {
        return CombineSmallContiguousImpl(PrecombineLengthMix(state, len), first, len);
    }
    CombineLargeContiguousImplOn32BitLengthGt8(state, first, len)
}

#[inline]
pub unsafe fn CombineContiguousImpl_integral_constant_i32_8(
    state: usize,
    first: *const u8,
    len: usize,
    p4: integral_constant<i32>,
) -> usize {
    // For large values we use LowLevelHash or CityHash depending on the platform,
    // for small ones we use custom low latency hash.
    if len <= 8 {
        return CombineSmallContiguousImpl(PrecombineLengthMix(state, len), first, len);
    }
    if len <= 16 {
        return CombineContiguousImpl9to16(PrecombineLengthMix(state, len), first, len);
    }
    if len <= 32 {
        return CombineContiguousImpl17to32(PrecombineLengthMix(state, len), first, len);
    }
    // We must not mix length into the state here because calling
    // CombineContiguousImpl twice with PiecewiseChunkSize() must be equivalent
    // to calling CombineLargeContiguousImpl once with 2 * PiecewiseChunkSize().
    CombineLargeContiguousImplOn64BitLengthGt32(state, first, len)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashSelect_UniquelyRepresentedProbe {
    pub _empty: u8,
}

impl HashSelect_UniquelyRepresentedProbe {
    #[inline]
    pub unsafe fn Invoke<T: Copy>(state: MixingHashState, value: *const T) -> MixingHashState {
        hash_bytes::<T>(state, value)
    }

    #[inline]
    pub unsafe fn Invoke_MixingHashState_usize(state: MixingHashState, value: *const usize) -> MixingHashState {
        hash_bytes_MixingHashState_usize_0(state, value)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashSelect_HashValueProbe<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

#[cfg(feature = "unittests")]
pub type HashSelect_HashValueProbe_DictionaryEntry_string =
    HashSelect_HashValueProbe<DictionaryEntry<basic_string<i8>>>;

#[cfg(feature = "v8")]
pub type HashSelect_HashValueProbe_pair_OpIndex_i32 = HashSelect_HashValueProbe<pair<OpIndex, i32>>;

pub type HashSelect_HashValueProbe_string_view = HashSelect_HashValueProbe<basic_string_view<i8, char_traits_i8>>;

impl<T: Copy> HashSelect_HashValueProbe<*const T> {
    /// The std::conditional_t<false, H, T> test is to enable SFINAE by making T
    /// be a dependent type.
    #[inline]
    pub unsafe fn hash_internal_Invoke_MixingHashState_T_1400_20eaf(
        state: MixingHashState,
        value: *const T,
    ) -> MixingHashState {
        AbslHashValue::<T>(state, value)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> HashSelect_HashValueProbe<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>> {
    #[inline]
    pub unsafe fn hash_internal_Invoke_MixingHashState_T_1400_ea0e3(
        state: MixingHashState,
        value: *const DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    ) -> MixingHashState {
        crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::AbslHashValue::<T>(
            state, value,
        )
    }
}

impl HashSelect_HashValueProbe<__Cr_tuple_39ed7<*const usize>> {
    #[inline]
    pub unsafe fn Invoke_MixingHashState_tuple_usize_ref(
        state: MixingHashState,
        value: __Cr_tuple_39ed7<*const usize>,
    ) -> MixingHashState {
        AbslHashValue_MixingHashState_usize_ref(state, &raw const value)
    }
}

impl<T: Copy> HashSelect_HashValueProbe<__Cr_vector_a38e9<T, allocator<T>>> {
    #[inline]
    pub unsafe fn hash_internal_Invoke_MixingHashState_T_1400_66b1f(
        state: MixingHashState,
        value: *const __Cr_vector_a38e9<T, allocator<T>>,
    ) -> MixingHashState {
        AbslHashValue_772::<T>(state, value)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> HashSelect_HashValueProbe<V<T>> {
    #[inline]
    pub unsafe fn hash_internal_Invoke_MixingHashState_T_1400_c0c77(
        state: MixingHashState,
        value: V<T>,
    ) -> MixingHashState {
        AbslHashValue_MixingHashState(state, &raw const value.base)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MixingHashState {
    pub state_: usize,
}

impl MixingHashState {
    /// Fundamental base case for hash recursion: mixes the given range of bytes
    /// into the hash state.
    #[inline]
    pub unsafe fn combine_contiguous(hash_state: Self, first: *const u8, size: usize) -> Self {
        Self::new(CombineContiguousImpl_integral_constant_i32_8(
            hash_state.state_,
            first,
            size,
            integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData },
        ))
    }

    #[inline]
    pub unsafe fn hash_i32(value: i32) -> usize { Self::hash_with_seed_i32_0(value, Self::Seed()) }

    #[inline]
    pub unsafe fn hash_tuple_usize_ref(value: __Cr_tuple_39ed7<*const usize>) -> usize {
        Self::hash_with_seed_tuple_usize_ref_0(value, Self::Seed())
    }

    /// For performance reasons in non-opt mode, we specialize this for
    /// integral types.
    /// Otherwise we would be instantiating and calling dozens of functions for
    /// something that is just one multiplication and a couple xor's.
    /// The result should be the same as running the whole algorithm, but faster.
    #[inline]
    pub unsafe fn hash_with_seed_i32_0(value: i32, seed: usize) -> usize {
        // Special case for `bool`, which `make_unsigned` does not support.
        CombineRawImpl(seed, value as u32 as usize)
    }

    #[inline]
    pub unsafe fn hash_internal_hash_with_seed_T_usize_1497_5c31b<T: Copy>(value: *const T, seed: usize) -> usize {
        HashStateBase_MixingHashState::hash_internal_combine_MixingHashState_T_1676_ac939::<T>(Self::new(seed), value)
            .state_
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn hash_internal_hash_with_seed_T_usize_1497_62b35<T: Copy>(
        value: *const DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        seed: usize,
    ) -> usize {
        HashStateBase_MixingHashState::hash_internal_combine_MixingHashState_T_1676_fa00d::<T>(Self::new(seed), value)
            .state_
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn hash_internal_hash_with_seed_T_usize_1497_6a7b5<T: Copy>(value: V<T>, seed: usize) -> usize {
        HashStateBase_MixingHashState::hash_internal_combine_MixingHashState_T_1676_2e277::<T>(Self::new(seed), value)
            .state_
    }

    #[inline]
    pub unsafe fn hash_with_seed_tuple_usize_ref_0(value: __Cr_tuple_39ed7<*const usize>, seed: usize) -> usize {
        HashStateBase_MixingHashState::combine_tuple_usize_ref(Self::new(seed), value).state_
    }

    #[inline]
    pub unsafe fn new(state: usize) -> Self { Self { state_: state } }

    /// Combines a raw value from e.g. integrals/floats/pointers/etc. This allows
    /// us to be consistent with IntegralFastPath when combining raw types, but
    /// optimize Read1To3 and Read4To8 differently for the string case.
    #[inline]
    pub unsafe fn combine_raw(hash_state: Self, value: usize) -> Self {
        Self::new(CombineRawImpl(hash_state.state_, value))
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
    pub unsafe fn Seed() -> usize { MixingHashState_kSeed.p() as usize }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashImpl<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

#[cfg(feature = "unittests")]
pub type HashImpl_DictionaryEntry_string = HashImpl<DictionaryEntry<basic_string<i8>>>;

#[cfg(feature = "v8")]
pub type HashImpl_pair_OpIndex_i32 = HashImpl<pair<OpIndex, i32>>;

pub type HashImpl_string_view = HashImpl<basic_string_view<i8, char_traits_i8>>;

impl HashImpl<i32> {
    #[inline]
    pub unsafe fn call(self, value: i32) -> usize { MixingHashState::hash_i32(value) }
}

impl HashImpl<__Cr_tuple_39ed7<*const usize>> {
    #[inline]
    pub unsafe fn call_tuple_usize_ref_ref(self, value: __Cr_tuple_39ed7<*const usize>) -> usize {
        MixingHashState::hash_tuple_usize_ref(value)
    }
}

impl<T: Copy> HashImpl<*const T> {
    #[inline]
    pub unsafe fn hash_internal_hash_with_seed_T_usize_const_4c8e5(self, value: *const T, seed: usize) -> usize {
        MixingHashState::hash_internal_hash_with_seed_T_usize_1497_5c31b::<T>(value, seed)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> HashImpl<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>> {
    #[inline]
    pub unsafe fn hash_internal_hash_with_seed_T_usize_const_f59d5(
        self,
        value: *const DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        seed: usize,
    ) -> usize {
        MixingHashState::hash_internal_hash_with_seed_T_usize_1497_62b35::<T>(value, seed)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> HashImpl<V<T>> {
    #[inline]
    pub unsafe fn hash_internal_hash_with_seed_T_usize_const_36c8f(self, value: V<T>, seed: usize) -> usize {
        MixingHashState::hash_internal_hash_with_seed_T_usize_1497_6a7b5::<T>(value, seed)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Hash<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

#[cfg(feature = "unittests")]
pub type Hash_DictionaryEntry_string = Hash<DictionaryEntry<basic_string<i8>>>;

#[cfg(feature = "v8")]
pub type Hash_pair_OpIndex_i32 = Hash<pair<OpIndex, i32>>;

pub type Hash_string_view = Hash<basic_string_view<i8, char_traits_i8>>;
