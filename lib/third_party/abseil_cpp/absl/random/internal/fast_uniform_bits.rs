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

use crate::lib::__random::mersenne_twister_engine::mt19937;
use crate::lib::third_party::abseil_cpp::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::third_party::abseil_cpp::absl::random::internal::nonsecure_base::NonsecureURBGBase_randen_engine_usize;
use crate::lib::third_party::abseil_cpp::absl::random::random::BitGen;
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

impl FastUniformBits<u8> {
    /// NOLINT(runtime/references)
    pub unsafe fn random_internal_call_BitGenRef_BitGenRef_ref_122_06f12(this: *mut Self, g: *mut BitGenRef) -> u8 {
        // NOLINT(runtime/references)
        // kRangeMask is the mask used when sampling variates from the URBG when the
        // width of the URBG range is not a power of 2.
        // Y = (2 ^ kRange) - 1
        Self::random_internal_Generate_BitGenRef_BitGenRef_ref_SimplifiedLoopTag_137_83f27(
            this,
            g,
            SimplifiedLoopTag { _empty: 0 },
        )
    }

    pub unsafe fn random_internal_call_FuzzingMockStream_FuzzingMockStream_ref_122_3ed35(
        this: *mut Self,
        g: *mut FuzzingMockStream,
    ) -> u8 {
        // NOLINT(runtime/references)
        // kRangeMask is the mask used when sampling variates from the URBG when the
        // width of the URBG range is not a power of 2.
        // Y = (2 ^ kRange) - 1
        Self::random_internal_Generate_FuzzingMockStream_FuzzingMockStream_ref_SimplifiedLoopTag_137_51700(
            this,
            g,
            SimplifiedLoopTag { _empty: 0 },
        )
    }

    /// Generate() generates a random value, dispatched on whether
    /// the underlying URBG must use rejection sampling to generate a value,
    /// or whether a simplified loop will suffice.
    pub unsafe fn random_internal_Generate_BitGenRef_BitGenRef_ref_SimplifiedLoopTag_137_83f27(
        this: *mut Self,
        g: *mut BitGenRef,
        p2: SimplifiedLoopTag,
    ) -> u8 {
        // The simplified version of FastUniformBits works only on URBGs that have
        // a range that is a power of 2. In this case we simply loop and shift without
        // attempting to balance the bits across calls.
        let mut r = BitGenRef::call(g).wrapping_sub(FastUniformBits_Generate_kMin) as u8;
        for _ in 1..FastUniformBits_Generate_kIters {
            r = ((r as i32).wrapping_shl(FastUniformBits_Generate_kShift as u32) as u8)
                .wrapping_add(BitGenRef::call(g).wrapping_sub(FastUniformBits_Generate_kMin) as u8);
        }
        r
    }

    pub unsafe fn random_internal_Generate_FuzzingMockStream_FuzzingMockStream_ref_SimplifiedLoopTag_137_51700(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p2: SimplifiedLoopTag,
    ) -> u8 {
        // The simplified version of FastUniformBits works only on URBGs that have
        // a range that is a power of 2. In this case we simply loop and shift without
        // attempting to balance the bits across calls.
        let mut r = FuzzingMockStream::call(g).wrapping_sub(FastUniformBits_Generate_kMin) as u8;
        for _ in 1..FastUniformBits_Generate_kIters {
            r = ((r as i32).wrapping_shl(FastUniformBits_Generate_kShift as u32) as u8)
                .wrapping_add(FuzzingMockStream::call(g).wrapping_sub(FastUniformBits_Generate_kMin) as u8);
        }
        r
    }
}

impl FastUniformBits<u32> {
    pub unsafe fn call_BitGen(this: *mut Self, g: *mut BitGen) -> u32 {
        // NOLINT(runtime/references)
        // kRangeMask is the mask used when sampling variates from the URBG when the
        // width of the URBG range is not a power of 2.
        // Y = (2 ^ kRange) - 1
        Self::Generate_BitGen(this, g, SimplifiedLoopTag { _empty: 0 })
    }

    pub unsafe fn random_internal_call_BitGenRef_BitGenRef_ref_122_5752d(this: *mut Self, g: *mut BitGenRef) -> u32 {
        // NOLINT(runtime/references)
        // kRangeMask is the mask used when sampling variates from the URBG when the
        // width of the URBG range is not a power of 2.
        // Y = (2 ^ kRange) - 1
        Self::random_internal_Generate_BitGenRef_BitGenRef_ref_SimplifiedLoopTag_137_a9c81(
            this,
            g,
            SimplifiedLoopTag { _empty: 0 },
        )
    }

    pub unsafe fn random_internal_call_FuzzingMockStream_FuzzingMockStream_ref_122_570b2(
        this: *mut Self,
        g: *mut FuzzingMockStream,
    ) -> u32 {
        // NOLINT(runtime/references)
        // kRangeMask is the mask used when sampling variates from the URBG when the
        // width of the URBG range is not a power of 2.
        // Y = (2 ^ kRange) - 1
        Self::random_internal_Generate_FuzzingMockStream_FuzzingMockStream_ref_SimplifiedLoopTag_137_0ba23(
            this,
            g,
            SimplifiedLoopTag { _empty: 0 },
        )
    }

    pub unsafe fn random_internal_call_mt19937_mt19937_ref_122_75360(this: *mut Self, g: *mut mt19937) -> u32 {
        // NOLINT(runtime/references)
        // kRangeMask is the mask used when sampling variates from the URBG when the
        // width of the URBG range is not a power of 2.
        // Y = (2 ^ kRange) - 1
        Self::random_internal_Generate_mt19937_mt19937_ref_SimplifiedLoopTag_137_e37c3(
            this,
            g,
            SimplifiedLoopTag { _empty: 0 },
        )
    }

    pub unsafe fn Generate_BitGen(this: *mut Self, g: *mut BitGen, p2: SimplifiedLoopTag) -> u32 {
        // The simplified version of FastUniformBits works only on URBGs that have
        // a range that is a power of 2. In this case we simply loop and shift without
        // attempting to balance the bits across calls.
        let mut r = NonsecureURBGBase_randen_engine_usize::call(g as *mut NonsecureURBGBase_randen_engine_usize)
            .wrapping_sub(FastUniformBits_Generate_kMin) as u32;
        for _ in 1..FastUniformBits_Generate_kIters {
            r = r.wrapping_shl(FastUniformBits_Generate_kShift as u32).wrapping_add(
                NonsecureURBGBase_randen_engine_usize::call(g as *mut NonsecureURBGBase_randen_engine_usize)
                    .wrapping_sub(FastUniformBits_Generate_kMin) as u32,
            );
        }
        r
    }

    pub unsafe fn random_internal_Generate_BitGenRef_BitGenRef_ref_SimplifiedLoopTag_137_a9c81(
        this: *mut Self,
        g: *mut BitGenRef,
        p2: SimplifiedLoopTag,
    ) -> u32 {
        // The simplified version of FastUniformBits works only on URBGs that have
        // a range that is a power of 2. In this case we simply loop and shift without
        // attempting to balance the bits across calls.
        let mut r = BitGenRef::call(g).wrapping_sub(FastUniformBits_Generate_kMin) as u32;
        for _ in 1..FastUniformBits_Generate_kIters {
            r = r
                .wrapping_shl(FastUniformBits_Generate_kShift as u32)
                .wrapping_add(BitGenRef::call(g).wrapping_sub(FastUniformBits_Generate_kMin) as u32);
        }
        r
    }

    pub unsafe fn random_internal_Generate_FuzzingMockStream_FuzzingMockStream_ref_SimplifiedLoopTag_137_0ba23(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p2: SimplifiedLoopTag,
    ) -> u32 {
        // The simplified version of FastUniformBits works only on URBGs that have
        // a range that is a power of 2. In this case we simply loop and shift without
        // attempting to balance the bits across calls.
        let mut r = FuzzingMockStream::call(g).wrapping_sub(FastUniformBits_Generate_kMin) as u32;
        for _ in 1..FastUniformBits_Generate_kIters {
            r = r
                .wrapping_shl(FastUniformBits_Generate_kShift as u32)
                .wrapping_add(FuzzingMockStream::call(g).wrapping_sub(FastUniformBits_Generate_kMin) as u32);
        }
        r
    }

    pub unsafe fn random_internal_Generate_mt19937_mt19937_ref_SimplifiedLoopTag_137_e37c3(
        this: *mut Self,
        g: *mut mt19937,
        p2: SimplifiedLoopTag,
    ) -> u32 {
        // The simplified version of FastUniformBits works only on URBGs that have
        // a range that is a power of 2. In this case we simply loop and shift without
        // attempting to balance the bits across calls.
        let mut r = mt19937::__Cr_call_9d43b(g).wrapping_sub(FastUniformBits_Generate_kMin) as u32;
        for _ in 1..FastUniformBits_Generate_kIters {
            r = r
                .wrapping_shl(FastUniformBits_Generate_kShift as u32)
                .wrapping_add(mt19937::__Cr_call_9d43b(g).wrapping_sub(FastUniformBits_Generate_kMin) as u32);
        }
        r
    }
}

impl FastUniformBits<usize> {
    pub unsafe fn random_internal_call_BitGenRef_BitGenRef_ref_122_a8f79(this: *mut Self, g: *mut BitGenRef) -> usize {
        // NOLINT(runtime/references)
        // kRangeMask is the mask used when sampling variates from the URBG when the
        // width of the URBG range is not a power of 2.
        // Y = (2 ^ kRange) - 1
        Self::random_internal_Generate_BitGenRef_BitGenRef_ref_SimplifiedLoopTag_137_53ed6(
            this,
            g,
            SimplifiedLoopTag { _empty: 0 },
        )
    }

    pub unsafe fn random_internal_call_FuzzingMockStream_FuzzingMockStream_ref_122_bae48(
        this: *mut Self,
        g: *mut FuzzingMockStream,
    ) -> usize {
        // NOLINT(runtime/references)
        // kRangeMask is the mask used when sampling variates from the URBG when the
        // width of the URBG range is not a power of 2.
        // Y = (2 ^ kRange) - 1
        Self::random_internal_Generate_FuzzingMockStream_FuzzingMockStream_ref_SimplifiedLoopTag_137_d46a7(
            this,
            g,
            SimplifiedLoopTag { _empty: 0 },
        )
    }

    pub unsafe fn random_internal_call_mt19937_mt19937_ref_122_98bcc(this: *mut Self, g: *mut mt19937) -> usize {
        // NOLINT(runtime/references)
        // kRangeMask is the mask used when sampling variates from the URBG when the
        // width of the URBG range is not a power of 2.
        // Y = (2 ^ kRange) - 1
        Self::random_internal_Generate_mt19937_mt19937_ref_SimplifiedLoopTag_137_16e19(
            this,
            g,
            SimplifiedLoopTag { _empty: 0 },
        )
    }

    pub unsafe fn random_internal_Generate_BitGenRef_BitGenRef_ref_SimplifiedLoopTag_137_53ed6(
        this: *mut Self,
        g: *mut BitGenRef,
        p2: SimplifiedLoopTag,
    ) -> usize {
        // The simplified version of FastUniformBits works only on URBGs that have
        // a range that is a power of 2. In this case we simply loop and shift without
        // attempting to balance the bits across calls.
        let mut r = BitGenRef::call(g).wrapping_sub(FastUniformBits_Generate_kMin);
        for _ in 1..FastUniformBits_Generate_kIters {
            r = r
                .wrapping_shl(FastUniformBits_Generate_kShift as u32)
                .wrapping_add(BitGenRef::call(g).wrapping_sub(FastUniformBits_Generate_kMin));
        }
        r
    }

    pub unsafe fn random_internal_Generate_FuzzingMockStream_FuzzingMockStream_ref_SimplifiedLoopTag_137_d46a7(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p2: SimplifiedLoopTag,
    ) -> usize {
        // The simplified version of FastUniformBits works only on URBGs that have
        // a range that is a power of 2. In this case we simply loop and shift without
        // attempting to balance the bits across calls.
        let mut r = FuzzingMockStream::call(g).wrapping_sub(FastUniformBits_Generate_kMin);
        for _ in 1..FastUniformBits_Generate_kIters {
            r = r
                .wrapping_shl(FastUniformBits_Generate_kShift as u32)
                .wrapping_add(FuzzingMockStream::call(g).wrapping_sub(FastUniformBits_Generate_kMin));
        }
        r
    }

    pub unsafe fn random_internal_Generate_mt19937_mt19937_ref_SimplifiedLoopTag_137_16e19(
        this: *mut Self,
        g: *mut mt19937,
        p2: SimplifiedLoopTag,
    ) -> usize {
        // The simplified version of FastUniformBits works only on URBGs that have
        // a range that is a power of 2. In this case we simply loop and shift without
        // attempting to balance the bits across calls.
        let mut r = mt19937::__Cr_call_9d43b(g).wrapping_sub(FastUniformBits_Generate_kMin);
        for _ in 1..FastUniformBits_Generate_mt19937_kIters {
            r = r
                .wrapping_shl(FastUniformBits_Generate_mt19937_kShift as u32)
                .wrapping_add(mt19937::__Cr_call_9d43b(g).wrapping_sub(FastUniformBits_Generate_kMin));
        }
        r
    }
}

impl FastUniformBits<u16> {
    pub unsafe fn random_internal_call_BitGenRef_BitGenRef_ref_122_d41ad(this: *mut Self, g: *mut BitGenRef) -> u16 {
        // NOLINT(runtime/references)
        // kRangeMask is the mask used when sampling variates from the URBG when the
        // width of the URBG range is not a power of 2.
        // Y = (2 ^ kRange) - 1
        Self::random_internal_Generate_BitGenRef_BitGenRef_ref_SimplifiedLoopTag_137_2b00c(
            this,
            g,
            SimplifiedLoopTag { _empty: 0 },
        )
    }

    pub unsafe fn random_internal_call_FuzzingMockStream_FuzzingMockStream_ref_122_1192e(
        this: *mut Self,
        g: *mut FuzzingMockStream,
    ) -> u16 {
        // NOLINT(runtime/references)
        // kRangeMask is the mask used when sampling variates from the URBG when the
        // width of the URBG range is not a power of 2.
        // Y = (2 ^ kRange) - 1
        Self::random_internal_Generate_FuzzingMockStream_FuzzingMockStream_ref_SimplifiedLoopTag_137_89085(
            this,
            g,
            SimplifiedLoopTag { _empty: 0 },
        )
    }

    pub unsafe fn random_internal_Generate_BitGenRef_BitGenRef_ref_SimplifiedLoopTag_137_2b00c(
        this: *mut Self,
        g: *mut BitGenRef,
        p2: SimplifiedLoopTag,
    ) -> u16 {
        // The simplified version of FastUniformBits works only on URBGs that have
        // a range that is a power of 2. In this case we simply loop and shift without
        // attempting to balance the bits across calls.
        let mut r = BitGenRef::call(g).wrapping_sub(FastUniformBits_Generate_kMin) as u16;
        for _ in 1..FastUniformBits_Generate_kIters {
            r = ((r as i32).wrapping_shl(FastUniformBits_Generate_kShift as u32) as u16)
                .wrapping_add(BitGenRef::call(g).wrapping_sub(FastUniformBits_Generate_kMin) as u16);
        }
        r
    }

    pub unsafe fn random_internal_Generate_FuzzingMockStream_FuzzingMockStream_ref_SimplifiedLoopTag_137_89085(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p2: SimplifiedLoopTag,
    ) -> u16 {
        // The simplified version of FastUniformBits works only on URBGs that have
        // a range that is a power of 2. In this case we simply loop and shift without
        // attempting to balance the bits across calls.
        let mut r = FuzzingMockStream::call(g).wrapping_sub(FastUniformBits_Generate_kMin) as u16;
        for _ in 1..FastUniformBits_Generate_kIters {
            r = ((r as i32).wrapping_shl(FastUniformBits_Generate_kShift as u32) as u16)
                .wrapping_add(FuzzingMockStream::call(g).wrapping_sub(FastUniformBits_Generate_kMin) as u16);
        }
        r
    }
}

pub const FastUniformBits_Generate_kIters: usize = 1;

pub const FastUniformBits_Generate_mt19937_kIters: usize = 2;

pub const FastUniformBits_Generate_kShift: usize = 0;

pub const FastUniformBits_Generate_mt19937_kShift: usize = 32;

pub const FastUniformBits_Generate_kMin: usize = 0;
