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

use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::absl::random::internal::nonsecure_base::NonsecureURBGBase;
use crate::lib::absl::random::random::BitGen;
use crate::lib::random::MersenneTwisterEngine32;
use crate::third_party::fuzztest::src::fuzztest::internal::fuzzing_mock_stream;
use crate::third_party::fuzztest::src::fuzztest::internal::fuzzing_mock_stream::FuzzingMockStream;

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
    pub _of: std::marker::PhantomData<UIntType>,
}

pub const GENERATE_ITERS: usize = 1;

pub const GENERATE_ITERS_MT19937: usize = 2;

pub const GENERATE_SHIFT: usize = 0;

pub const GENERATE_SHIFT_MT19937: usize = 32;

pub const GENERATE_MIN: usize = 0;

impl<UIntType: Copy> FastUniformBits<UIntType> {
    /// NOLINT(runtime/references)
    pub unsafe fn call<URBG: Copy, const N: usize, const M: usize>(this: *mut Self, g: *mut URBG) -> UIntType
    where
        Self: Generate<URBG, UIntType, N, M>,
    {
        // NOLINT(runtime/references)
        // kRangeMask is the mask used when sampling variates from the URBG when the
        // width of the URBG range is not a power of 2.
        // Y = (2 ^ Range) - 1
        <Self as Generate<URBG, UIntType, N, M>>::generate(this, g, SimplifiedLoopTag { _empty: 0 })
    }
}

pub trait Call<URBG, UIntType, const N: usize, const M: usize>: Sized {
    unsafe fn call(this: *mut Self, g: *mut URBG) -> UIntType;
}

impl FastUniformBits<u32> {
    pub unsafe fn call_bit_gen(this: *mut Self, g: *mut BitGen) -> u32 {
        // NOLINT(runtime/references)
        // kRangeMask is the mask used when sampling variates from the URBG when the
        // width of the URBG range is not a power of 2.
        // Y = (2 ^ Range) - 1
        Self::generate_bit_gen(this, g, SimplifiedLoopTag { _empty: 0 })
    }

    /// Generate() generates a random value, dispatched on whether
    /// the underlying URBG must use rejection sampling to generate a value,
    /// or whether a simplified loop will suffice.
    pub unsafe fn generate_bit_gen(this: *mut Self, g: *mut BitGen, p2: SimplifiedLoopTag) -> u32 {
        // The simplified version of FastUniformBits works only on URBGs that have
        // a range that is a power of 2. In this case we simply loop and shift without
        // attempting to balance the bits across calls.
        let mut r = (NonsecureURBGBase::call(g as *mut NonsecureURBGBase) - GENERATE_MIN) as u32;
        for _ in 1..GENERATE_ITERS {
            r = (r << GENERATE_SHIFT)
                .wrapping_add((NonsecureURBGBase::call(g as *mut NonsecureURBGBase) - GENERATE_MIN) as u32);
        }
        r
    }
}

impl<T: Copy, const N: usize, const M: usize> Call<BitGenRef, T, N, M> for FastUniformBits<T>
where
    Self: Generate<BitGenRef, T, N, M>,
{
    #[inline(always)]
    unsafe fn call(this: *mut Self, g: *mut BitGenRef) -> T { FastUniformBits::<T>::call::<BitGenRef, N, M>(this, g) }
}

impl<T: Copy, const N: usize, const M: usize> Call<FuzzingMockStream, T, N, M> for FastUniformBits<T>
where
    Self: Generate<FuzzingMockStream, T, N, M>,
{
    #[inline(always)]
    unsafe fn call(this: *mut Self, g: *mut FuzzingMockStream) -> T {
        FastUniformBits::<T>::call::<FuzzingMockStream, N, M>(this, g)
    }
}

impl<T: Copy, const N: usize, const M: usize> Call<MersenneTwisterEngine32, T, N, M> for FastUniformBits<T>
where
    Self: Generate<MersenneTwisterEngine32, T, N, M>,
{
    #[inline(always)]
    unsafe fn call(this: *mut Self, g: *mut MersenneTwisterEngine32) -> T {
        FastUniformBits::<T>::call::<MersenneTwisterEngine32, N, M>(this, g)
    }
}

impl Call<BitGen, u32, 0, 0> for FastUniformBits<u32> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, g: *mut BitGen) -> u32 { FastUniformBits::<u32>::call_bit_gen(this, g) }
}

impl FastUniformBits<u8> {
    pub unsafe fn generate<URBG: Copy>(this: *mut Self, g: *mut URBG, p2: SimplifiedLoopTag) -> u8
    where
        URBG: fuzzing_mock_stream::Call,
    {
        // The simplified version of FastUniformBits works only on URBGs that have
        // a range that is a power of 2. In this case we simply loop and shift without
        // attempting to balance the bits across calls.
        let mut r = (<URBG as fuzzing_mock_stream::Call>::call(g) - GENERATE_MIN) as u8;
        for _ in 1..GENERATE_ITERS {
            r = (((r as i32) << GENERATE_SHIFT) as u8)
                .wrapping_add((<URBG as fuzzing_mock_stream::Call>::call(g) - GENERATE_MIN) as u8);
        }
        r
    }
}

pub trait Generate<URBG, UIntType, const N: usize, const M: usize>: Sized {
    unsafe fn generate(this: *mut Self, g: *mut URBG, p2: SimplifiedLoopTag) -> UIntType;
}

impl FastUniformBits<u32> {
    pub unsafe fn generate<URBG: Copy>(this: *mut Self, g: *mut URBG, p2: SimplifiedLoopTag) -> u32
    where
        URBG: fuzzing_mock_stream::Call,
    {
        // The simplified version of FastUniformBits works only on URBGs that have
        // a range that is a power of 2. In this case we simply loop and shift without
        // attempting to balance the bits across calls.
        let mut r = (<URBG as fuzzing_mock_stream::Call>::call(g) - GENERATE_MIN) as u32;
        for _ in 1..GENERATE_ITERS {
            r = (r << GENERATE_SHIFT)
                .wrapping_add((<URBG as fuzzing_mock_stream::Call>::call(g) - GENERATE_MIN) as u32);
        }
        r
    }
}

impl FastUniformBits<usize> {
    pub unsafe fn generate<URBG: Copy, const N: usize, const M: usize>(
        this: *mut Self,
        g: *mut URBG,
        p2: SimplifiedLoopTag,
    ) -> usize
    where
        URBG: fuzzing_mock_stream::Call,
    {
        // The simplified version of FastUniformBits works only on URBGs that have
        // a range that is a power of 2. In this case we simply loop and shift without
        // attempting to balance the bits across calls.
        let mut r = <URBG as fuzzing_mock_stream::Call>::call(g) - GENERATE_MIN;
        for _ in 1..N {
            r = (r << M).wrapping_add(<URBG as fuzzing_mock_stream::Call>::call(g) - GENERATE_MIN);
        }
        r
    }
}

impl FastUniformBits<u16> {
    pub unsafe fn generate<URBG: Copy>(this: *mut Self, g: *mut URBG, p2: SimplifiedLoopTag) -> u16
    where
        URBG: fuzzing_mock_stream::Call,
    {
        // The simplified version of FastUniformBits works only on URBGs that have
        // a range that is a power of 2. In this case we simply loop and shift without
        // attempting to balance the bits across calls.
        let mut r = (<URBG as fuzzing_mock_stream::Call>::call(g) - GENERATE_MIN) as u16;
        for _ in 1..GENERATE_ITERS {
            r = (((r as i32) << GENERATE_SHIFT) as u16)
                .wrapping_add((<URBG as fuzzing_mock_stream::Call>::call(g) - GENERATE_MIN) as u16);
        }
        r
    }
}

impl<URBG: Copy> Generate<URBG, u8, 0, 0> for FastUniformBits<u8>
where
    URBG: fuzzing_mock_stream::Call,
{
    #[inline(always)]
    unsafe fn generate(this: *mut Self, g: *mut URBG, p2: SimplifiedLoopTag) -> u8 {
        FastUniformBits::<u8>::generate::<URBG>(this, g, p2)
    }
}

impl<URBG: Copy> Generate<URBG, u32, 0, 0> for FastUniformBits<u32>
where
    URBG: fuzzing_mock_stream::Call,
{
    #[inline(always)]
    unsafe fn generate(this: *mut Self, g: *mut URBG, p2: SimplifiedLoopTag) -> u32 {
        FastUniformBits::<u32>::generate::<URBG>(this, g, p2)
    }
}

impl<URBG: Copy, const N: usize, const M: usize> Generate<URBG, usize, N, M> for FastUniformBits<usize>
where
    URBG: fuzzing_mock_stream::Call,
{
    #[inline(always)]
    unsafe fn generate(this: *mut Self, g: *mut URBG, p2: SimplifiedLoopTag) -> usize {
        FastUniformBits::<usize>::generate::<URBG, N, M>(this, g, p2)
    }
}

impl<URBG: Copy> Generate<URBG, u16, 0, 0> for FastUniformBits<u16>
where
    URBG: fuzzing_mock_stream::Call,
{
    #[inline(always)]
    unsafe fn generate(this: *mut Self, g: *mut URBG, p2: SimplifiedLoopTag) -> u16 {
        FastUniformBits::<u16>::generate::<URBG>(this, g, p2)
    }
}
