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
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::absl::random::random::BitGen;
use crate::lib::random::Mt19937;
use crate::third_party::fuzztest::src::fuzztest::internal::fuzzing_mock_stream::FuzzingMockStream;
use rt::{Place as _, Ptr, Text as _};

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

pub const GENERATE_ITERS: usize = 1;

pub const GENERATE_SHIFT: usize = 0;

pub const GENERATE_SHIFT_MT19937: usize = 32;

pub const GENERATE_MIN_MT19937: usize = 0;

pub const GENERATE_MIN: usize = usize::MIN;

impl<UIntType: Copy> FastUniformBits<UIntType> {
    /// NOLINT(runtime/references)
    pub unsafe fn call<URBG: Copy>(&self, g: Ptr<URBG>) -> UIntType
    where
        Self: Generate<URBG, UIntType>,
    {
        // NOLINT(runtime/references)
        // kRangeMask is the mask used when sampling variates from the URBG when the
        // width of the URBG range is not a power of 2.
        // Y = (2 ^ Range) - 1
        <Self as Generate<URBG, UIntType>>::generate(self, g, SimplifiedLoopTag { _empty: 0 })
    }
}

pub trait Generate<URBG, UIntType>: Sized {
    unsafe fn generate(&self, g: Ptr<URBG>, p2: SimplifiedLoopTag) -> UIntType;
}

impl FastUniformBits<u8> {
    /// Generate() generates a random value, dispatched on whether
    /// the underlying URBG must use rejection sampling to generate a value,
    /// or whether a simplified loop will suffice.
    pub unsafe fn generate_bit_gen_ref(&self, g: Ptr<BitGenRef>, p2: SimplifiedLoopTag) -> u8 {
        // The simplified version of FastUniformBits works only on URBGs that have
        // a range that is a power of 2. In this case we simply loop and shift without
        // attempting to balance the bits across calls.
        let mut r = g.call().wrapping_sub(GENERATE_MIN) as u8;
        for _ in 1..GENERATE_ITERS {
            r = ((r as i32).wrapping_shl(GENERATE_SHIFT as u32) as u8)
                .wrapping_add(g.call().wrapping_sub(GENERATE_MIN) as u8);
        }
        r
    }

    pub unsafe fn generate_fuzzing_mock_stream(&self, g: Ptr<FuzzingMockStream>, p2: SimplifiedLoopTag) -> u8 {
        // The simplified version of FastUniformBits works only on URBGs that have
        // a range that is a power of 2. In this case we simply loop and shift without
        // attempting to balance the bits across calls.
        let mut r = g.call().wrapping_sub(GENERATE_MIN) as u8;
        for _ in 1..GENERATE_ITERS {
            r = ((r as i32).wrapping_shl(GENERATE_SHIFT as u32) as u8)
                .wrapping_add(g.call().wrapping_sub(GENERATE_MIN) as u8);
        }
        r
    }
}

impl FastUniformBits<u32> {
    pub unsafe fn generate_bit_gen(&self, g: Ptr<BitGen>, p2: SimplifiedLoopTag) -> u32 {
        // The simplified version of FastUniformBits works only on URBGs that have
        // a range that is a power of 2. In this case we simply loop and shift without
        // attempting to balance the bits across calls.
        let mut r = g.call().wrapping_sub(GENERATE_MIN) as u32;
        for _ in 1..GENERATE_ITERS {
            r = r.wrapping_shl(GENERATE_SHIFT as u32).wrapping_add(g.call().wrapping_sub(GENERATE_MIN) as u32);
        }
        r
    }

    pub unsafe fn generate_bit_gen_ref(&self, g: Ptr<BitGenRef>, p2: SimplifiedLoopTag) -> u32 {
        // The simplified version of FastUniformBits works only on URBGs that have
        // a range that is a power of 2. In this case we simply loop and shift without
        // attempting to balance the bits across calls.
        let mut r = g.call().wrapping_sub(GENERATE_MIN) as u32;
        for _ in 1..GENERATE_ITERS {
            r = r.wrapping_shl(GENERATE_SHIFT as u32).wrapping_add(g.call().wrapping_sub(GENERATE_MIN) as u32);
        }
        r
    }

    pub unsafe fn generate_fuzzing_mock_stream(&self, g: Ptr<FuzzingMockStream>, p2: SimplifiedLoopTag) -> u32 {
        // The simplified version of FastUniformBits works only on URBGs that have
        // a range that is a power of 2. In this case we simply loop and shift without
        // attempting to balance the bits across calls.
        let mut r = g.call().wrapping_sub(GENERATE_MIN) as u32;
        for _ in 1..GENERATE_ITERS {
            r = r.wrapping_shl(GENERATE_SHIFT as u32).wrapping_add(g.call().wrapping_sub(GENERATE_MIN) as u32);
        }
        r
    }

    pub unsafe fn generate_mt19937(&self, g: Ptr<Mt19937>, p2: SimplifiedLoopTag) -> u32 {
        // The simplified version of FastUniformBits works only on URBGs that have
        // a range that is a power of 2. In this case we simply loop and shift without
        // attempting to balance the bits across calls.
        let mut r = g.call().wrapping_sub(GENERATE_MIN_MT19937) as u32;
        for _ in 1..GENERATE_ITERS {
            r = r.wrapping_shl(GENERATE_SHIFT as u32).wrapping_add(g.call().wrapping_sub(GENERATE_MIN_MT19937) as u32);
        }
        r
    }
}

impl FastUniformBits<usize> {
    pub unsafe fn generate_bit_gen_ref(&self, g: Ptr<BitGenRef>, p2: SimplifiedLoopTag) -> usize {
        // The simplified version of FastUniformBits works only on URBGs that have
        // a range that is a power of 2. In this case we simply loop and shift without
        // attempting to balance the bits across calls.
        let mut r = g.call().wrapping_sub(GENERATE_MIN);
        for _ in 1..GENERATE_ITERS {
            r = r.wrapping_shl(GENERATE_SHIFT as u32).wrapping_add(g.call().wrapping_sub(GENERATE_MIN));
        }
        r
    }

    pub unsafe fn generate_fuzzing_mock_stream(&self, g: Ptr<FuzzingMockStream>, p2: SimplifiedLoopTag) -> usize {
        // The simplified version of FastUniformBits works only on URBGs that have
        // a range that is a power of 2. In this case we simply loop and shift without
        // attempting to balance the bits across calls.
        let mut r = g.call().wrapping_sub(GENERATE_MIN);
        for _ in 1..GENERATE_ITERS {
            r = r.wrapping_shl(GENERATE_SHIFT as u32).wrapping_add(g.call().wrapping_sub(GENERATE_MIN));
        }
        r
    }

    pub unsafe fn generate_mt19937(&self, g: Ptr<Mt19937>, p2: SimplifiedLoopTag) -> usize {
        // The simplified version of FastUniformBits works only on URBGs that have
        // a range that is a power of 2. In this case we simply loop and shift without
        // attempting to balance the bits across calls.
        let mut r = g.call().wrapping_sub(GENERATE_MIN_MT19937);
        r = r.wrapping_shl(GENERATE_SHIFT_MT19937 as u32).wrapping_add(g.call().wrapping_sub(GENERATE_MIN_MT19937));
        r
    }
}

impl FastUniformBits<u16> {
    pub unsafe fn generate_bit_gen_ref(&self, g: Ptr<BitGenRef>, p2: SimplifiedLoopTag) -> u16 {
        // The simplified version of FastUniformBits works only on URBGs that have
        // a range that is a power of 2. In this case we simply loop and shift without
        // attempting to balance the bits across calls.
        let mut r = g.call().wrapping_sub(GENERATE_MIN) as u16;
        for _ in 1..GENERATE_ITERS {
            r = ((r as i32).wrapping_shl(GENERATE_SHIFT as u32) as u16)
                .wrapping_add(g.call().wrapping_sub(GENERATE_MIN) as u16);
        }
        r
    }

    pub unsafe fn generate_fuzzing_mock_stream(&self, g: Ptr<FuzzingMockStream>, p2: SimplifiedLoopTag) -> u16 {
        // The simplified version of FastUniformBits works only on URBGs that have
        // a range that is a power of 2. In this case we simply loop and shift without
        // attempting to balance the bits across calls.
        let mut r = g.call().wrapping_sub(GENERATE_MIN) as u16;
        for _ in 1..GENERATE_ITERS {
            r = ((r as i32).wrapping_shl(GENERATE_SHIFT as u32) as u16)
                .wrapping_add(g.call().wrapping_sub(GENERATE_MIN) as u16);
        }
        r
    }
}

rt::forward!(FastUniformBits<u8> as Generate<BitGenRef, u8>: generate(&self, g: Ptr<BitGenRef>, p2: SimplifiedLoopTag) -> u8 = Self::generate_bit_gen_ref);
rt::forward!(FastUniformBits<u8> as Generate<FuzzingMockStream, u8>: generate(&self, g: Ptr<FuzzingMockStream>, p2: SimplifiedLoopTag) -> u8 = Self::generate_fuzzing_mock_stream);
rt::forward!(FastUniformBits<u32> as Generate<BitGen, u32>: generate(&self, g: Ptr<BitGen>, p2: SimplifiedLoopTag) -> u32 = Self::generate_bit_gen);
rt::forward!(FastUniformBits<u32> as Generate<BitGenRef, u32>: generate(&self, g: Ptr<BitGenRef>, p2: SimplifiedLoopTag) -> u32 = Self::generate_bit_gen_ref);
rt::forward!(FastUniformBits<u32> as Generate<FuzzingMockStream, u32>: generate(&self, g: Ptr<FuzzingMockStream>, p2: SimplifiedLoopTag) -> u32 = Self::generate_fuzzing_mock_stream);
rt::forward!(FastUniformBits<u32> as Generate<Mt19937, u32>: generate(&self, g: Ptr<Mt19937>, p2: SimplifiedLoopTag) -> u32 = Self::generate_mt19937);
rt::forward!(FastUniformBits<usize> as Generate<BitGenRef, usize>: generate(&self, g: Ptr<BitGenRef>, p2: SimplifiedLoopTag) -> usize = Self::generate_bit_gen_ref);
rt::forward!(FastUniformBits<usize> as Generate<FuzzingMockStream, usize>: generate(&self, g: Ptr<FuzzingMockStream>, p2: SimplifiedLoopTag) -> usize = Self::generate_fuzzing_mock_stream);
rt::forward!(FastUniformBits<usize> as Generate<Mt19937, usize>: generate(&self, g: Ptr<Mt19937>, p2: SimplifiedLoopTag) -> usize = Self::generate_mt19937);
rt::forward!(FastUniformBits<u16> as Generate<BitGenRef, u16>: generate(&self, g: Ptr<BitGenRef>, p2: SimplifiedLoopTag) -> u16 = Self::generate_bit_gen_ref);
rt::forward!(FastUniformBits<u16> as Generate<FuzzingMockStream, u16>: generate(&self, g: Ptr<FuzzingMockStream>, p2: SimplifiedLoopTag) -> u16 = Self::generate_fuzzing_mock_stream);
