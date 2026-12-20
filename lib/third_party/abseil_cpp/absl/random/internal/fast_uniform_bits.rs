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

use crate::lib::third_party::abseil_cpp::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::third_party::abseil_cpp::absl::random::internal::nonsecure_base::NonsecureURBGBase_randen_engine_usize;
use crate::lib::third_party::abseil_cpp::absl::random::random::BitGen;
use crate::test_::common::copies::lib::__random::mersenne_twister_engine::mt19937;
use crate::third_party::fuzztest::src::fuzztest::internal::fuzzing_mock_stream::FuzzingMockStream;

// Tags used to dispatch FastUniformBits::generate to the simple or more complex
// entropy extraction algorithm.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedLoopTag {
    pub _empty: u8,
}

// FastUniformBits implements a fast path to acquire uniform independent bits
// from a type which conforms to the [rand.req.urbg] concept.
// Parameterized by:
//  `UIntType`: the result (output) type
//
// The std::independent_bits_engine [rand.adapt.ibits] adaptor can be
// instantiated from an existing generator through a copy or a move. It does
// not, however, facilitate the production of pseudorandom bits from an un-owned
// generator that will outlive the std::independent_bits_engine instance.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastUniformBits_u8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastUniformBits_u32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastUniformBits {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastUniformBits_u16 {
    pub _empty: u8,
}

impl FastUniformBits_u8 {
    pub unsafe fn call_BitGenRef(this: *mut Self, g: *mut BitGenRef) -> u8 {
        // kRangeMask is the mask used when sampling variates from the URBG when the
        // width of the URBG range is not a power of 2.
        // Y = (2 ^ kRange) - 1
        Self::Generate_BitGenRef(this, g, SimplifiedLoopTag { _empty: 0 })
    }

    pub unsafe fn call_FuzzingMockStream(this: *mut Self, g: *mut FuzzingMockStream) -> u8 {
        // kRangeMask is the mask used when sampling variates from the URBG when the
        // width of the URBG range is not a power of 2.
        // Y = (2 ^ kRange) - 1
        Self::Generate_FuzzingMockStream(this, g, SimplifiedLoopTag { _empty: 0 })
    }
}

impl FastUniformBits_u32 {
    pub unsafe fn call_BitGen(this: *mut Self, g: *mut BitGen) -> u32 {
        // kRangeMask is the mask used when sampling variates from the URBG when the
        // width of the URBG range is not a power of 2.
        // Y = (2 ^ kRange) - 1
        Self::Generate_BitGen(this, g, SimplifiedLoopTag { _empty: 0 })
    }

    pub unsafe fn call_BitGenRef(this: *mut Self, g: *mut BitGenRef) -> u32 {
        // kRangeMask is the mask used when sampling variates from the URBG when the
        // width of the URBG range is not a power of 2.
        // Y = (2 ^ kRange) - 1
        Self::Generate_BitGenRef(this, g, SimplifiedLoopTag { _empty: 0 })
    }

    pub unsafe fn call_FuzzingMockStream(this: *mut Self, g: *mut FuzzingMockStream) -> u32 {
        // kRangeMask is the mask used when sampling variates from the URBG when the
        // width of the URBG range is not a power of 2.
        // Y = (2 ^ kRange) - 1
        Self::Generate_FuzzingMockStream(this, g, SimplifiedLoopTag { _empty: 0 })
    }

    pub unsafe fn call_mt19937(this: *mut Self, g: *mut mt19937) -> u32 {
        // kRangeMask is the mask used when sampling variates from the URBG when the
        // width of the URBG range is not a power of 2.
        // Y = (2 ^ kRange) - 1
        Self::Generate_mt19937(this, g, SimplifiedLoopTag { _empty: 0 })
    }
}

impl FastUniformBits {
    pub unsafe fn call_BitGenRef(this: *mut Self, g: *mut BitGenRef) -> usize {
        // kRangeMask is the mask used when sampling variates from the URBG when the
        // width of the URBG range is not a power of 2.
        // Y = (2 ^ kRange) - 1
        Self::Generate_BitGenRef(this, g, SimplifiedLoopTag { _empty: 0 })
    }

    pub unsafe fn call_FuzzingMockStream(this: *mut Self, g: *mut FuzzingMockStream) -> usize {
        // kRangeMask is the mask used when sampling variates from the URBG when the
        // width of the URBG range is not a power of 2.
        // Y = (2 ^ kRange) - 1
        Self::Generate_FuzzingMockStream(this, g, SimplifiedLoopTag { _empty: 0 })
    }

    pub unsafe fn call_mt19937(this: *mut Self, g: *mut mt19937) -> usize {
        // kRangeMask is the mask used when sampling variates from the URBG when the
        // width of the URBG range is not a power of 2.
        // Y = (2 ^ kRange) - 1
        Self::Generate_mt19937(this, g, SimplifiedLoopTag { _empty: 0 })
    }
}

impl FastUniformBits_u16 {
    pub unsafe fn call_BitGenRef(this: *mut Self, g: *mut BitGenRef) -> u16 {
        // kRangeMask is the mask used when sampling variates from the URBG when the
        // width of the URBG range is not a power of 2.
        // Y = (2 ^ kRange) - 1
        Self::Generate_BitGenRef(this, g, SimplifiedLoopTag { _empty: 0 })
    }

    pub unsafe fn call_FuzzingMockStream(this: *mut Self, g: *mut FuzzingMockStream) -> u16 {
        // kRangeMask is the mask used when sampling variates from the URBG when the
        // width of the URBG range is not a power of 2.
        // Y = (2 ^ kRange) - 1
        Self::Generate_FuzzingMockStream(this, g, SimplifiedLoopTag { _empty: 0 })
    }
}

impl FastUniformBits_u8 {
    pub unsafe fn Generate_BitGenRef(this: *mut Self, g: *mut BitGenRef, p2: SimplifiedLoopTag) -> u8 {
        // The simplified version of FastUniformBits works only on URBGs that have
        // a range that is a power of 2. In this case we simply loop and shift without
        // attempting to balance the bits across calls.
        let mut r = BitGenRef::call(g).wrapping_sub(FastUniformBits_u8_Generate_BitGenRef_kMin) as u8;
        for _ in 1..FastUniformBits_u8_Generate_BitGenRef_kIters {
            r = ((r as i32).wrapping_shl(FastUniformBits_u8_Generate_BitGenRef_kShift as u32) as u8)
                .wrapping_add(BitGenRef::call(g).wrapping_sub(FastUniformBits_u8_Generate_BitGenRef_kMin) as u8);
        }
        r
    }

    pub unsafe fn Generate_FuzzingMockStream(this: *mut Self, g: *mut FuzzingMockStream, p2: SimplifiedLoopTag) -> u8 {
        // The simplified version of FastUniformBits works only on URBGs that have
        // a range that is a power of 2. In this case we simply loop and shift without
        // attempting to balance the bits across calls.
        let mut r = FuzzingMockStream::call(g).wrapping_sub(FastUniformBits_u8_Generate_FuzzingMockStream_kMin) as u8;
        for _ in 1..FastUniformBits_u8_Generate_FuzzingMockStream_kIters {
            r = ((r as i32).wrapping_shl(FastUniformBits_u8_Generate_FuzzingMockStream_kShift as u32) as u8)
                .wrapping_add(
                    FuzzingMockStream::call(g).wrapping_sub(FastUniformBits_u8_Generate_FuzzingMockStream_kMin) as u8,
                );
        }
        r
    }
}

impl FastUniformBits_u32 {
    pub unsafe fn Generate_BitGen(this: *mut Self, g: *mut BitGen, p2: SimplifiedLoopTag) -> u32 {
        // The simplified version of FastUniformBits works only on URBGs that have
        // a range that is a power of 2. In this case we simply loop and shift without
        // attempting to balance the bits across calls.
        let mut r = NonsecureURBGBase_randen_engine_usize::call(g as *mut NonsecureURBGBase_randen_engine_usize)
            .wrapping_sub(FastUniformBits_u32_Generate_BitGen_kMin) as u32;
        for _ in 1..FastUniformBits_u32_Generate_BitGen_kIters {
            r = r.wrapping_shl(FastUniformBits_u32_Generate_BitGen_kShift as u32).wrapping_add(
                NonsecureURBGBase_randen_engine_usize::call(g as *mut NonsecureURBGBase_randen_engine_usize)
                    .wrapping_sub(FastUniformBits_u32_Generate_BitGen_kMin) as u32,
            );
        }
        r
    }

    pub unsafe fn Generate_BitGenRef(this: *mut Self, g: *mut BitGenRef, p2: SimplifiedLoopTag) -> u32 {
        // The simplified version of FastUniformBits works only on URBGs that have
        // a range that is a power of 2. In this case we simply loop and shift without
        // attempting to balance the bits across calls.
        let mut r = BitGenRef::call(g).wrapping_sub(FastUniformBits_u32_Generate_BitGenRef_kMin) as u32;
        for _ in 1..FastUniformBits_u32_Generate_BitGenRef_kIters {
            r = r
                .wrapping_shl(FastUniformBits_u32_Generate_BitGenRef_kShift as u32)
                .wrapping_add(BitGenRef::call(g).wrapping_sub(FastUniformBits_u32_Generate_BitGenRef_kMin) as u32);
        }
        r
    }

    pub unsafe fn Generate_FuzzingMockStream(this: *mut Self, g: *mut FuzzingMockStream, p2: SimplifiedLoopTag) -> u32 {
        // The simplified version of FastUniformBits works only on URBGs that have
        // a range that is a power of 2. In this case we simply loop and shift without
        // attempting to balance the bits across calls.
        let mut r = FuzzingMockStream::call(g).wrapping_sub(FastUniformBits_u32_Generate_FuzzingMockStream_kMin) as u32;
        for _ in 1..FastUniformBits_u32_Generate_FuzzingMockStream_kIters {
            r = r.wrapping_shl(FastUniformBits_u32_Generate_FuzzingMockStream_kShift as u32).wrapping_add(
                FuzzingMockStream::call(g).wrapping_sub(FastUniformBits_u32_Generate_FuzzingMockStream_kMin) as u32,
            );
        }
        r
    }

    pub unsafe fn Generate_mt19937(this: *mut Self, g: *mut mt19937, p2: SimplifiedLoopTag) -> u32 {
        // The simplified version of FastUniformBits works only on URBGs that have
        // a range that is a power of 2. In this case we simply loop and shift without
        // attempting to balance the bits across calls.
        let mut r = mt19937::call(g).wrapping_sub(FastUniformBits_u32_Generate_mt19937_kMin) as u32;
        for _ in 1..FastUniformBits_u32_Generate_mt19937_kIters {
            r = r
                .wrapping_shl(FastUniformBits_u32_Generate_mt19937_kShift as u32)
                .wrapping_add(mt19937::call(g).wrapping_sub(FastUniformBits_u32_Generate_mt19937_kMin) as u32);
        }
        r
    }
}

impl FastUniformBits {
    pub unsafe fn Generate_BitGenRef(this: *mut Self, g: *mut BitGenRef, p2: SimplifiedLoopTag) -> usize {
        // The simplified version of FastUniformBits works only on URBGs that have
        // a range that is a power of 2. In this case we simply loop and shift without
        // attempting to balance the bits across calls.
        let mut r: usize = BitGenRef::call(g).wrapping_sub(FastUniformBits_Generate_BitGenRef_kMin);
        for _ in 1..FastUniformBits_Generate_BitGenRef_kIters {
            r = r
                .wrapping_shl(FastUniformBits_Generate_BitGenRef_kShift as u32)
                .wrapping_add(BitGenRef::call(g).wrapping_sub(FastUniformBits_Generate_BitGenRef_kMin));
        }
        r
    }

    pub unsafe fn Generate_FuzzingMockStream(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p2: SimplifiedLoopTag,
    ) -> usize {
        // The simplified version of FastUniformBits works only on URBGs that have
        // a range that is a power of 2. In this case we simply loop and shift without
        // attempting to balance the bits across calls.
        let mut r: usize = FuzzingMockStream::call(g).wrapping_sub(FastUniformBits_Generate_FuzzingMockStream_kMin);
        for _ in 1..FastUniformBits_Generate_FuzzingMockStream_kIters {
            r = r
                .wrapping_shl(FastUniformBits_Generate_FuzzingMockStream_kShift as u32)
                .wrapping_add(FuzzingMockStream::call(g).wrapping_sub(FastUniformBits_Generate_FuzzingMockStream_kMin));
        }
        r
    }

    pub unsafe fn Generate_mt19937(this: *mut Self, g: *mut mt19937, p2: SimplifiedLoopTag) -> usize {
        // The simplified version of FastUniformBits works only on URBGs that have
        // a range that is a power of 2. In this case we simply loop and shift without
        // attempting to balance the bits across calls.
        let mut r: usize = mt19937::call(g).wrapping_sub(FastUniformBits_Generate_mt19937_kMin);
        for _ in 1..FastUniformBits_Generate_mt19937_kIters {
            r = r
                .wrapping_shl(FastUniformBits_Generate_mt19937_kShift as u32)
                .wrapping_add(mt19937::call(g).wrapping_sub(FastUniformBits_Generate_mt19937_kMin));
        }
        r
    }
}

impl FastUniformBits_u16 {
    pub unsafe fn Generate_BitGenRef(this: *mut Self, g: *mut BitGenRef, p2: SimplifiedLoopTag) -> u16 {
        // The simplified version of FastUniformBits works only on URBGs that have
        // a range that is a power of 2. In this case we simply loop and shift without
        // attempting to balance the bits across calls.
        let mut r = BitGenRef::call(g).wrapping_sub(FastUniformBits_u16_Generate_BitGenRef_kMin) as u16;
        for _ in 1..FastUniformBits_u16_Generate_BitGenRef_kIters {
            r = ((r as i32).wrapping_shl(FastUniformBits_u16_Generate_BitGenRef_kShift as u32) as u16)
                .wrapping_add(BitGenRef::call(g).wrapping_sub(FastUniformBits_u16_Generate_BitGenRef_kMin) as u16);
        }
        r
    }

    pub unsafe fn Generate_FuzzingMockStream(this: *mut Self, g: *mut FuzzingMockStream, p2: SimplifiedLoopTag) -> u16 {
        // The simplified version of FastUniformBits works only on URBGs that have
        // a range that is a power of 2. In this case we simply loop and shift without
        // attempting to balance the bits across calls.
        let mut r = FuzzingMockStream::call(g).wrapping_sub(FastUniformBits_u16_Generate_FuzzingMockStream_kMin) as u16;
        for _ in 1..FastUniformBits_u16_Generate_FuzzingMockStream_kIters {
            r = ((r as i32).wrapping_shl(FastUniformBits_u16_Generate_FuzzingMockStream_kShift as u32) as u16)
                .wrapping_add(
                    FuzzingMockStream::call(g).wrapping_sub(FastUniformBits_u16_Generate_FuzzingMockStream_kMin) as u16,
                );
        }
        r
    }
}

pub const FastUniformBits_u16_Generate_FuzzingMockStream_kResultBits: usize = 16;

pub const FastUniformBits_u16_Generate_BitGenRef_kResultBits: usize = 16;

pub const FastUniformBits_u32_Generate_FuzzingMockStream_kResultBits: usize = 32;

pub const FastUniformBits_u32_Generate_BitGen_kResultBits: usize = 32;

pub const FastUniformBits_u32_Generate_BitGenRef_kResultBits: usize = 32;

pub const FastUniformBits_u32_Generate_mt19937_kResultBits: usize = 32;

pub const FastUniformBits_Generate_FuzzingMockStream_kResultBits: usize = 64;

pub const FastUniformBits_Generate_BitGenRef_kResultBits: usize = 64;

pub const FastUniformBits_Generate_mt19937_kResultBits: usize = 64;

pub const FastUniformBits_u8_Generate_FuzzingMockStream_kResultBits: usize = 8;

pub const FastUniformBits_u8_Generate_BitGenRef_kResultBits: usize = 8;

pub const FastUniformBits_Generate_mt19937_kUrbgBits: usize = 32;

pub const FastUniformBits_u32_Generate_mt19937_kUrbgBits: usize = 32;

pub const FastUniformBits_u16_Generate_FuzzingMockStream_kUrbgBits: usize = 64;

pub const FastUniformBits_Generate_FuzzingMockStream_kUrbgBits: usize = 64;

pub const FastUniformBits_u32_Generate_BitGen_kUrbgBits: usize = 64;

pub const FastUniformBits_u16_Generate_BitGenRef_kUrbgBits: usize = 64;

pub const FastUniformBits_u8_Generate_BitGenRef_kUrbgBits: usize = 64;

pub const FastUniformBits_Generate_BitGenRef_kUrbgBits: usize = 64;

pub const FastUniformBits_u32_Generate_FuzzingMockStream_kUrbgBits: usize = 64;

pub const FastUniformBits_u8_Generate_FuzzingMockStream_kUrbgBits: usize = 64;

pub const FastUniformBits_u32_Generate_BitGenRef_kUrbgBits: usize = 64;

pub const FastUniformBits_u16_Generate_FuzzingMockStream_kIters: usize =
    FastUniformBits_u16_Generate_FuzzingMockStream_kResultBits
        / FastUniformBits_u16_Generate_FuzzingMockStream_kUrbgBits
        + (FastUniformBits_u16_Generate_FuzzingMockStream_kResultBits
            % FastUniformBits_u16_Generate_FuzzingMockStream_kUrbgBits
            != 0) as usize;

pub const FastUniformBits_u32_Generate_FuzzingMockStream_kIters: usize =
    FastUniformBits_u32_Generate_FuzzingMockStream_kResultBits
        / FastUniformBits_u32_Generate_FuzzingMockStream_kUrbgBits
        + (FastUniformBits_u32_Generate_FuzzingMockStream_kResultBits
            % FastUniformBits_u32_Generate_FuzzingMockStream_kUrbgBits
            != 0) as usize;

pub const FastUniformBits_u32_Generate_BitGen_kIters: usize = FastUniformBits_u32_Generate_BitGen_kResultBits
    / FastUniformBits_u32_Generate_BitGen_kUrbgBits
    + (FastUniformBits_u32_Generate_BitGen_kResultBits % FastUniformBits_u32_Generate_BitGen_kUrbgBits != 0) as usize;

pub const FastUniformBits_Generate_FuzzingMockStream_kIters: usize =
    FastUniformBits_Generate_FuzzingMockStream_kResultBits / FastUniformBits_Generate_FuzzingMockStream_kUrbgBits
        + (FastUniformBits_Generate_FuzzingMockStream_kResultBits
            % FastUniformBits_Generate_FuzzingMockStream_kUrbgBits
            != 0) as usize;

pub const FastUniformBits_u32_Generate_BitGenRef_kIters: usize = FastUniformBits_u32_Generate_BitGenRef_kResultBits
    / FastUniformBits_u32_Generate_BitGenRef_kUrbgBits
    + (FastUniformBits_u32_Generate_BitGenRef_kResultBits % FastUniformBits_u32_Generate_BitGenRef_kUrbgBits != 0)
        as usize;

pub const FastUniformBits_u32_Generate_mt19937_kIters: usize = FastUniformBits_u32_Generate_mt19937_kResultBits
    / FastUniformBits_u32_Generate_mt19937_kUrbgBits
    + (FastUniformBits_u32_Generate_mt19937_kResultBits % FastUniformBits_u32_Generate_mt19937_kUrbgBits != 0) as usize;

pub const FastUniformBits_Generate_BitGenRef_kIters: usize = FastUniformBits_Generate_BitGenRef_kResultBits
    / FastUniformBits_Generate_BitGenRef_kUrbgBits
    + (FastUniformBits_Generate_BitGenRef_kResultBits % FastUniformBits_Generate_BitGenRef_kUrbgBits != 0) as usize;

pub const FastUniformBits_Generate_mt19937_kIters: usize = FastUniformBits_Generate_mt19937_kResultBits
    / FastUniformBits_Generate_mt19937_kUrbgBits
    + (FastUniformBits_Generate_mt19937_kResultBits % FastUniformBits_Generate_mt19937_kUrbgBits != 0) as usize;

pub const FastUniformBits_u16_Generate_BitGenRef_kIters: usize = FastUniformBits_u16_Generate_BitGenRef_kResultBits
    / FastUniformBits_u16_Generate_BitGenRef_kUrbgBits
    + (FastUniformBits_u16_Generate_BitGenRef_kResultBits % FastUniformBits_u16_Generate_BitGenRef_kUrbgBits != 0)
        as usize;

pub const FastUniformBits_u8_Generate_FuzzingMockStream_kIters: usize =
    FastUniformBits_u8_Generate_FuzzingMockStream_kResultBits / FastUniformBits_u8_Generate_FuzzingMockStream_kUrbgBits
        + (FastUniformBits_u8_Generate_FuzzingMockStream_kResultBits
            % FastUniformBits_u8_Generate_FuzzingMockStream_kUrbgBits
            != 0) as usize;

pub const FastUniformBits_u8_Generate_BitGenRef_kIters: usize = FastUniformBits_u8_Generate_BitGenRef_kResultBits
    / FastUniformBits_u8_Generate_BitGenRef_kUrbgBits
    + (FastUniformBits_u8_Generate_BitGenRef_kResultBits % FastUniformBits_u8_Generate_BitGenRef_kUrbgBits != 0)
        as usize;

pub const FastUniformBits_Generate_mt19937_kShift: usize =
    if FastUniformBits_Generate_mt19937_kIters == 1 { 0 } else { FastUniformBits_Generate_mt19937_kUrbgBits };

pub const FastUniformBits_Generate_BitGenRef_kShift: usize =
    if FastUniformBits_Generate_BitGenRef_kIters == 1 { 0 } else { FastUniformBits_Generate_BitGenRef_kUrbgBits };

pub const FastUniformBits_u16_Generate_FuzzingMockStream_kShift: usize =
    if FastUniformBits_u16_Generate_FuzzingMockStream_kIters == 1 {
        0
    } else {
        FastUniformBits_u16_Generate_FuzzingMockStream_kUrbgBits
    };

pub const FastUniformBits_Generate_FuzzingMockStream_kShift: usize =
    if FastUniformBits_Generate_FuzzingMockStream_kIters == 1 {
        0
    } else {
        FastUniformBits_Generate_FuzzingMockStream_kUrbgBits
    };

pub const FastUniformBits_u32_Generate_mt19937_kShift: usize =
    if FastUniformBits_u32_Generate_mt19937_kIters == 1 { 0 } else { FastUniformBits_u32_Generate_mt19937_kUrbgBits };

pub const FastUniformBits_u32_Generate_FuzzingMockStream_kShift: usize =
    if FastUniformBits_u32_Generate_FuzzingMockStream_kIters == 1 {
        0
    } else {
        FastUniformBits_u32_Generate_FuzzingMockStream_kUrbgBits
    };

pub const FastUniformBits_u32_Generate_BitGen_kShift: usize =
    if FastUniformBits_u32_Generate_BitGen_kIters == 1 { 0 } else { FastUniformBits_u32_Generate_BitGen_kUrbgBits };

pub const FastUniformBits_u32_Generate_BitGenRef_kShift: usize = if FastUniformBits_u32_Generate_BitGenRef_kIters == 1 {
    0
} else {
    FastUniformBits_u32_Generate_BitGenRef_kUrbgBits
};

pub const FastUniformBits_u8_Generate_BitGenRef_kShift: usize =
    if FastUniformBits_u8_Generate_BitGenRef_kIters == 1 { 0 } else { FastUniformBits_u8_Generate_BitGenRef_kUrbgBits };

pub const FastUniformBits_u16_Generate_BitGenRef_kShift: usize = if FastUniformBits_u16_Generate_BitGenRef_kIters == 1 {
    0
} else {
    FastUniformBits_u16_Generate_BitGenRef_kUrbgBits
};

pub const FastUniformBits_u8_Generate_FuzzingMockStream_kShift: usize =
    if FastUniformBits_u8_Generate_FuzzingMockStream_kIters == 1 {
        0
    } else {
        FastUniformBits_u8_Generate_FuzzingMockStream_kUrbgBits
    };

pub const FastUniformBits_u32_Generate_BitGen_kMin: usize = 0;

pub const FastUniformBits_Generate_BitGenRef_kMin: usize = 0;

pub const FastUniformBits_u32_Generate_FuzzingMockStream_kMin: usize = 0;

pub const FastUniformBits_u16_Generate_FuzzingMockStream_kMin: usize = 0;

pub const FastUniformBits_u32_Generate_mt19937_kMin: usize = 0;

pub const FastUniformBits_u8_Generate_BitGenRef_kMin: usize = 0;

pub const FastUniformBits_Generate_mt19937_kMin: usize = 0;

pub const FastUniformBits_u16_Generate_BitGenRef_kMin: usize = 0;

pub const FastUniformBits_u8_Generate_FuzzingMockStream_kMin: usize = 0;

pub const FastUniformBits_u32_Generate_BitGenRef_kMin: usize = 0;

pub const FastUniformBits_Generate_FuzzingMockStream_kMin: usize = 0;
