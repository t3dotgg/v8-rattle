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

use crate::lib::__type_traits::integral_constant::{integral_constant_i32_4, integral_constant_i32_8};
use crate::lib::__utility::integer_sequence::integer_sequence_usize_0;
use crate::lib::__utility::pair::pair_usize_usize;
use crate::lib::third_party::abseil_cpp::absl::base::internal::unaligned_access::{UnalignedLoad32, UnalignedLoad64};
use crate::lib::third_party::abseil_cpp::absl::base::prefetch::PrefetchToLocalCache;
use crate::lib::third_party::abseil_cpp::absl::numeric::int128::{Uint128High64, Uint128Low64, uint128};
use crate::lib::tuple::{get_0_usize_ref, tuple_usize_ref};
use crate::third_party::abseil_cpp::absl::hash::internal::city::CityHash32;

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
    let current_state: usize = seed ^ (*kStaticRandomData.p())[0] ^ len;
    let last_32_ptr: *const u8 = ptr.add(len).sub(32);
    Mix32Bytes(last_32_ptr, Mix32Bytes(ptr, current_state))
}

#[inline(never)]
pub unsafe fn LowLevelHashLenGt64(seed: usize, data: *const rt::c_void, mut len: usize) -> usize {
    let mut ptr = data as *const u8;
    let mut current_state: usize = seed ^ (*kStaticRandomData.p())[0] ^ len;
    let last_32_ptr: *const u8 = ptr.add(len).sub(32);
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
    CombineContiguousImpl(state, first, len, integral_constant_i32_4 { _empty: 0 })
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
    CombineContiguousImpl_integral_constant_i32_8(state, first, len, integral_constant_i32_8 { _empty: 0 })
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

// Internal detail: Large buffers are hashed in smaller chunks.  This function
// returns the size of these chunks.
#[inline]
pub unsafe fn PiecewiseChunkSize() -> usize { 1024 }

// HashStateBase is an internal implementation detail that contains common
// implementation details for all of the "hash state objects" objects generated
// by Abseil.  This is not a public API; users should not create classes that
// inherit from this.
//
// A hash state object is the template argument `H` passed to `AbslHashValue`.
// It represents an intermediate state in the computation of an unspecified hash
// algorithm. `HashStateBase` provides a CRTP style base class for hash state
// implementations. Developers adding type support for `absl::Hash` should not
// rely on any parts of the state object other than the following member
// functions:
//
//   * HashStateBase::combine()
//   * HashStateBase::combine_contiguous()
//   * HashStateBase::combine_unordered()
//
// A derived hash state class of type `H` must provide a public member function
// with a signature similar to the following:
//
//    `static H combine_contiguous(H state, const unsigned char*, size_t)`.
//
// It must also provide a private template method named RunCombineUnordered.
//
// A "consumer" is a 1-arg functor returning void.  Its argument is a reference
// to an inner hash state object, and it may be called multiple times.  When
// called, the functor consumes the entropy from the provided state object,
// and resets that object to its empty state.
//
// A "combiner" is a stateless 2-arg functor returning void.  Its arguments are
// an inner hash state object and an ElementStateConsumer functor.  A combiner
// uses the provided inner hash state object to hash each element of the
// container, passing the inner hash state object to the consumer after hashing
// each element.
//
// Given these definitions, a derived hash state class of type H
// must provide a private template method with a signature similar to the
// following:
//
//    `template <typename CombinerT>`
//    `static H RunCombineUnordered(H outer_state, CombinerT combiner)`
//
// This function is responsible for constructing the inner state object and
// providing a consumer to the combiner.  It uses side effects of the consumer
// and combiner to mix the state of each element in an order-independent manner,
// and uses this to return an updated value of `outer_state`.
//
// This inside-out approach generates efficient object code in the normal case,
// but allows us to use stack storage to implement the absl::HashState type
// erasure mechanism (avoiding heap allocations while hashing).
//
// `HashStateBase` will provide a complete implementation for a hash state
// object in terms of these two methods.
//
// Example:
//
//   // Use CRTP to define your derived class.
//   struct MyHashState : HashStateBase<MyHashState> {
//       static H combine_contiguous(H state, const unsigned char*, size_t);
//       using MyHashState::HashStateBase::combine;
//       using MyHashState::HashStateBase::combine_contiguous;
//       using MyHashState::HashStateBase::combine_unordered;
//     private:
//       template <typename CombinerT>
//       static H RunCombineUnordered(H state, CombinerT combiner);
//   };
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashStateBase_MixingHashState {
    pub _empty: u8,
}

impl HashStateBase_MixingHashState {
    #[inline]
    pub unsafe fn combine(state: MixingHashState) -> MixingHashState { state }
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

// For use in `raw_hash_set` to pass a seed to the hash function.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashWithSeed {
    pub _empty: u8,
}

// Convenience function that combines `hash_state` with the byte representation
// of `value`.
pub unsafe fn hash_bytes_MixingHashState_usize_0(hash_state: MixingHashState, value: *const usize) -> MixingHashState {
    let start = value as *const u8;
    let v: usize = UnalignedLoad64(start as *const rt::c_void);
    rt::zeroed!(CombineRaw).call_MixingHashState(hash_state, v)
}

// Helper function for hashing a tuple. The third argument should
// be an index_sequence running from 0 to tuple_size<Tuple> - 1.
pub unsafe fn hash_tuple_MixingHashState_fa2c(
    hash_state: MixingHashState,
    t: *const tuple_usize_ref,
    p3: integer_sequence_usize_0,
) -> MixingHashState {
    HashStateBase_MixingHashState::combine_usize(hash_state, get_0_usize_ref(t))
}

// AbslHashValue for hashing tuples
pub unsafe fn AbslHashValue_MixingHashState_usize_ref(
    hash_state: MixingHashState,
    t: *const tuple_usize_ref,
) -> MixingHashState {
    hash_tuple_MixingHashState_fa2c(hash_state, t, rt::zeroed!(integer_sequence_usize_0))
}

pub const kMul: usize = 0x79d5f9e0de1e8cf5;

pub static kStaticRandomData: rt::Aligned<rt::Align64<()>, rt::Const<[usize; 5]>> = rt::Aligned::new(rt::Const::new([
    0x243f_6a88_85a3_08d3,
    0x1319_8a2e_0370_7344,
    0xa409_3822_299f_31d0,
    0x082e_fa98_ec4e_6c89,
    0x4528_21e6_38d0_1377,
]));

// Extremely weak mixture of length that is mixed into the state before
// combining the data. It is used only for small strings. This also ensures that
// we have high entropy in all bits of the state.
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

// Reads 9 to 16 bytes from p.
// The first 8 bytes are in .first, and the rest of the bytes are in .second
// along with duplicated bytes from .first if len<16.
#[inline]
pub unsafe fn Read9To16(p: *const u8, len: usize) -> pair_usize_usize {
    pair_usize_usize::__Cr_new_usize_usize_0_usize_ref_usize_ref_155_3a6e2(Read8(p), Read8(p.add(len).sub(8)))
}

// Reads 4 to 8 bytes from p.
// Bytes are permuted and some input bytes may be duplicated in output.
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
    let most_significant: usize = (UnalignedLoad32(p as *const rt::c_void) as usize) << 32;
    let least_significant = UnalignedLoad32(p.add(len).sub(4) as *const rt::c_void) as usize;
    most_significant | least_significant
}

// Reads 1 to 3 bytes from p. Some input bytes may be duplicated in output.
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
    let mem0: u32 = ((*p.add(0) as u32) << 16) | *p.add(len.wrapping_sub(1)) as u32;
    let mem1: u32 = (*p.add(len / 2) as u32) << 8;
    mem0 | mem1
}

#[inline(always)]
pub unsafe fn CombineRawImpl(state: usize, value: usize) -> usize { Mix(state ^ value, kMul) }

#[inline(always)]
pub unsafe fn CombineSmallContiguousImpl(state: usize, first: *const u8, len: usize) -> usize {
    let mut v: usize = 0;
    if len >= 4 {
        v = Read4To8(first, len);
    } else if len > 0 {
        v = Read1To3(first, len) as usize;
    } else {
        // Empty string must modify the state.
        v = 0x57;
    }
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
    let tail_16b_ptr: *const u8 = first.add(len.wrapping_sub(16));
    let m1 = Mix(Read8(tail_16b_ptr) ^ (*kStaticRandomData.p())[3], Read8(tail_16b_ptr.add(8)) ^ state);
    m0 ^ m1
}

// Implementation of the base case for combine_contiguous where we actually
// mix the bytes into the state.
// Dispatch to different implementations of combine_contiguous depending
// on the value of `sizeof(size_t)`.
#[inline]
pub unsafe fn CombineContiguousImpl(state: usize, first: *const u8, len: usize, p4: integral_constant_i32_4) -> usize {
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
    p4: integral_constant_i32_8,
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
    pub unsafe fn Invoke_MixingHashState_usize(state: MixingHashState, value: *const usize) -> MixingHashState {
        hash_bytes_MixingHashState_usize_0(state, value)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashSelect_HashValueProbe_tuple_usize_ref {
    pub _empty: u8,
}

impl HashSelect_HashValueProbe_tuple_usize_ref {
    // The std::conditional_t<false, H, T> test is to enable SFINAE by making T
    // be a dependent type.
    #[inline]
    pub unsafe fn Invoke_MixingHashState(state: MixingHashState, value: tuple_usize_ref) -> MixingHashState {
        AbslHashValue_MixingHashState_usize_ref(state, &raw const value)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MixingHashState {
    pub state_: usize,
}

impl MixingHashState {
    // Fundamental base case for hash recursion: mixes the given range of bytes
    // into the hash state.
    #[inline]
    pub unsafe fn combine_contiguous(hash_state: Self, first: *const u8, size: usize) -> Self {
        Self::new(CombineContiguousImpl_integral_constant_i32_8(
            hash_state.state_,
            first,
            size,
            integral_constant_i32_8 { _empty: 0 },
        ))
    }

    #[inline]
    pub unsafe fn hash_i32(value: i32) -> usize { Self::hash_with_seed_i32_0(value, Self::Seed()) }

    #[inline]
    pub unsafe fn hash_tuple_usize_ref(value: tuple_usize_ref) -> usize {
        Self::hash_with_seed_tuple_usize_ref_0(value, Self::Seed())
    }

    // For performance reasons in non-opt mode, we specialize this for
    // integral types.
    // Otherwise we would be instantiating and calling dozens of functions for
    // something that is just one multiplication and a couple xor's.
    // The result should be the same as running the whole algorithm, but faster.
    #[inline]
    pub unsafe fn hash_with_seed_i32_0(value: i32, seed: usize) -> usize { CombineRawImpl(seed, value as u32 as usize) }

    #[inline]
    pub unsafe fn hash_with_seed_tuple_usize_ref_0(value: tuple_usize_ref, seed: usize) -> usize {
        HashStateBase_MixingHashState::combine_tuple_usize_ref(Self::new(seed), value).state_
    }

    #[inline]
    pub unsafe fn new(state: usize) -> Self { Self { state_: state } }

    // Combines a raw value from e.g. integrals/floats/pointers/etc. This allows
    // us to be consistent with IntegralFastPath when combining raw types, but
    // optimize Read1To3 and Read4To8 differently for the string case.
    #[inline]
    pub unsafe fn combine_raw(hash_state: Self, value: usize) -> Self {
        Self::new(CombineRawImpl(hash_state.state_, value))
    }

    #[inline(always)]
    pub unsafe fn Seed() -> usize { MixingHashState_kSeed.p() as usize }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashImpl_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashImpl_tuple_usize_ref {
    pub _empty: u8,
}

impl HashImpl_i32 {
    #[inline]
    pub unsafe fn call(self, value: i32) -> usize { MixingHashState::hash_i32(value) }
}

impl HashImpl_tuple_usize_ref {
    #[inline]
    pub unsafe fn call(self, value: tuple_usize_ref) -> usize { MixingHashState::hash_tuple_usize_ref(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Hash_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Hash_tuple_usize_ref {
    pub _empty: u8,
}

impl HashStateBase_MixingHashState {
    pub unsafe fn combine_tuple_usize_ref(state: MixingHashState, value: tuple_usize_ref) -> MixingHashState {
        Self::combine(HashSelect_HashValueProbe_tuple_usize_ref::Invoke_MixingHashState(state, value))
    }

    pub unsafe fn combine_usize(state: MixingHashState, value: *const usize) -> MixingHashState {
        Self::combine(HashSelect_UniquelyRepresentedProbe::Invoke_MixingHashState_usize(state, value))
    }
}
