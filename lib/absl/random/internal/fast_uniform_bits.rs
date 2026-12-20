// Copyright 2017 The Abseil Authors.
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
// From third_party/abseil-cpp/absl/random/internal/fast_uniform_bits.h

use std::marker::PhantomData;
#[cfg(feature = "unittests")]
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
#[cfg(feature = "unittests")]
use crate::lib::absl::random::random::BitGen;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::absl::random::internal::fast_uniform_bits::{
    GENERATE_ITERS, GENERATE_MIN, GENERATE_MIN_MT19937, GENERATE_SHIFT,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::fuzzing_mock_stream::FuzzingMockStream;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::random::Mt19937;

/// Tags used to dispatch FastUniformBits::generate to the simple or more complex
/// entropy extraction algorithm.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedLoopTag {
    pub _empty: u8,
}

/// FastUniformBits implements a fast path to acquire uniform independent bits
/// from a type which conforms to the [rand.req.urbg] concept.
/// Parameterized by:
///  `UIntType`: the result (output) type
///
/// The std::independent_bits_engine [rand.adapt.ibits] adaptor can be
/// instantiated from an existing generator through a copy or a move. It does
/// not, however, facilitate the production of pseudorandom bits from an un-owned
/// generator that will outlive the std::independent_bits_engine instance.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastUniformBits<UIntType> {
    pub _empty: u8,
    pub _of: PhantomData<UIntType>,
}

impl<UIntType: Copy> FastUniformBits<UIntType> {
    /// NOLINT(runtime/references)
    pub unsafe fn call<URBG: Copy>(this: *mut Self, g: *mut URBG) -> UIntType
    where
        Self: Generate<URBG, UIntType>,
    {
        // NOLINT(runtime/references)
        // kRangeMask is the mask used when sampling variates from the URBG when the
        // width of the URBG range is not a power of 2.
        // Y = (2 ^ Range) - 1
        <Self as Generate<URBG, UIntType>>::generate(this, g, SimplifiedLoopTag { _empty: 0 })
    }
}

pub trait Generate<URBG, UIntType>: Sized {
    unsafe fn generate(this: *mut Self, g: *mut URBG, p2: SimplifiedLoopTag) -> UIntType;
}

pub trait Call: Sized {
    unsafe fn call(this: *mut Self) -> usize;
}

#[cfg(not(feature = "libv8.so"))]
impl FastUniformBits<u8> {
    /// Generate() generates a random value, dispatched on whether
    /// the underlying URBG must use rejection sampling to generate a value,
    /// or whether a simplified loop will suffice.
    #[cfg(feature = "unittests")]
    pub unsafe fn generate<URBG: Copy>(this: *mut Self, g: *mut URBG, p2: SimplifiedLoopTag) -> u8
    where
        URBG: Call,
    {
        // The simplified version of FastUniformBits works only on URBGs that have
        // a range that is a power of 2. In this case we simply loop and shift without
        // attempting to balance the bits across calls.
        let mut r = <URBG as Call>::call(g).wrapping_sub(GENERATE_MIN) as u8;
        for _ in 1..GENERATE_ITERS {
            r = ((r as i32).wrapping_shl(GENERATE_SHIFT as u32) as u8)
                .wrapping_add(<URBG as Call>::call(g).wrapping_sub(GENERATE_MIN) as u8);
        }
        r
    }
}

#[cfg(not(feature = "libv8.so"))]
impl FastUniformBits<u32> {
    #[cfg(feature = "unittests")]
    pub unsafe fn generate<URBG: Copy, const N: usize>(this: *mut Self, g: *mut URBG, p2: SimplifiedLoopTag) -> u32
    where
        URBG: Call,
    {
        // The simplified version of FastUniformBits works only on URBGs that have
        // a range that is a power of 2. In this case we simply loop and shift without
        // attempting to balance the bits across calls.
        let mut r = <URBG as Call>::call(g).wrapping_sub(N) as u32;
        for _ in 1..GENERATE_ITERS {
            r = r.wrapping_shl(GENERATE_SHIFT as u32).wrapping_add(<URBG as Call>::call(g).wrapping_sub(N) as u32);
        }
        r
    }
}

#[cfg(not(feature = "libv8.so"))]
impl FastUniformBits<usize> {
    #[cfg(feature = "unittests")]
    pub unsafe fn generate<URBG: Copy>(this: *mut Self, g: *mut URBG, p2: SimplifiedLoopTag) -> usize
    where
        URBG: Call,
    {
        // The simplified version of FastUniformBits works only on URBGs that have
        // a range that is a power of 2. In this case we simply loop and shift without
        // attempting to balance the bits across calls.
        let mut r = <URBG as Call>::call(g).wrapping_sub(GENERATE_MIN);
        for _ in 1..GENERATE_ITERS {
            r = r.wrapping_shl(GENERATE_SHIFT as u32).wrapping_add(<URBG as Call>::call(g).wrapping_sub(GENERATE_MIN));
        }
        r
    }
}

#[cfg(not(feature = "libv8.so"))]
impl FastUniformBits<u16> {
    #[cfg(feature = "unittests")]
    pub unsafe fn generate<URBG: Copy>(this: *mut Self, g: *mut URBG, p2: SimplifiedLoopTag) -> u16
    where
        URBG: Call,
    {
        // The simplified version of FastUniformBits works only on URBGs that have
        // a range that is a power of 2. In this case we simply loop and shift without
        // attempting to balance the bits across calls.
        let mut r = <URBG as Call>::call(g).wrapping_sub(GENERATE_MIN) as u16;
        for _ in 1..GENERATE_ITERS {
            r = ((r as i32).wrapping_shl(GENERATE_SHIFT as u32) as u16)
                .wrapping_add(<URBG as Call>::call(g).wrapping_sub(GENERATE_MIN) as u16);
        }
        r
    }
}

#[cfg(feature = "unittests")]
impl<URBG: Copy> Generate<URBG, u8> for FastUniformBits<u8>
where
    URBG: Call,
{
    #[inline(always)]
    unsafe fn generate(this: *mut Self, g: *mut URBG, p2: SimplifiedLoopTag) -> u8 {
        FastUniformBits::<u8>::generate::<URBG>(this, g, p2)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(FastUniformBits<u32> as Generate<BitGen, u32>: generate(this: *mut Self, g: *mut BitGen, p2: SimplifiedLoopTag) -> u32 = Self::generate_bit_gen);
#[cfg(feature = "unittests")]
rt::forward!(FastUniformBits<u32> as Generate<BitGenRef, u32>: generate(this: *mut Self, g: *mut BitGenRef, p2: SimplifiedLoopTag) -> u32 = Self::generate::<BitGenRef, { GENERATE_MIN }>);
#[cfg(feature = "unittests")]
rt::forward!(FastUniformBits<u32> as Generate<FuzzingMockStream, u32>: generate(this: *mut Self, g: *mut FuzzingMockStream, p2: SimplifiedLoopTag) -> u32 = Self::generate::<FuzzingMockStream, { GENERATE_MIN }>);
#[cfg(feature = "unittests")]
rt::forward!(FastUniformBits<u32> as Generate<Mt19937, u32>: generate(this: *mut Self, g: *mut Mt19937, p2: SimplifiedLoopTag) -> u32 = Self::generate::<Mt19937, { GENERATE_MIN_MT19937 }>);
#[cfg(feature = "unittests")]
rt::forward!(FastUniformBits<usize> as Generate<BitGenRef, usize>: generate(this: *mut Self, g: *mut BitGenRef, p2: SimplifiedLoopTag) -> usize = Self::generate::<BitGenRef>);
#[cfg(feature = "unittests")]
rt::forward!(FastUniformBits<usize> as Generate<FuzzingMockStream, usize>: generate(this: *mut Self, g: *mut FuzzingMockStream, p2: SimplifiedLoopTag) -> usize = Self::generate::<FuzzingMockStream>);
#[cfg(feature = "unittests")]
rt::forward!(FastUniformBits<usize> as Generate<Mt19937, usize>: generate(this: *mut Self, g: *mut Mt19937, p2: SimplifiedLoopTag) -> usize = Self::generate_mt19937);

#[cfg(feature = "unittests")]
impl<URBG: Copy> Generate<URBG, u16> for FastUniformBits<u16>
where
    URBG: Call,
{
    #[inline(always)]
    unsafe fn generate(this: *mut Self, g: *mut URBG, p2: SimplifiedLoopTag) -> u16 {
        FastUniformBits::<u16>::generate::<URBG>(this, g, p2)
    }
}
