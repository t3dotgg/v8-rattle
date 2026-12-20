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

use crate::lib::absl::random::internal::fast_uniform_bits::{FastUniformBits, SimplifiedLoopTag};
use crate::lib::absl::random::internal::nonsecure_base::NonsecureURBGBase;
use crate::lib::absl::random::random::BitGen;
use crate::lib::random::Mt19937;

pub const GENERATE_ITERS: usize = 1;

pub const GENERATE_SHIFT: usize = 0;

pub const GENERATE_SHIFT_MT19937: usize = 32;

pub const GENERATE_MIN_MT19937: usize = 0;

pub const GENERATE_MIN: usize = usize::MIN;

impl FastUniformBits<u32> {
    /// Generate() generates a random value, dispatched on whether
    /// the underlying URBG must use rejection sampling to generate a value,
    /// or whether a simplified loop will suffice.
    pub unsafe fn generate_bit_gen(this: *mut Self, g: *mut BitGen, p2: SimplifiedLoopTag) -> u32 {
        // The simplified version of FastUniformBits works only on URBGs that have
        // a range that is a power of 2. In this case we simply loop and shift without
        // attempting to balance the bits across calls.
        let mut r = NonsecureURBGBase::call(g as *mut NonsecureURBGBase).wrapping_sub(GENERATE_MIN) as u32;
        for _ in 1..GENERATE_ITERS {
            r = r
                .wrapping_shl(GENERATE_SHIFT as u32)
                .wrapping_add(NonsecureURBGBase::call(g as *mut NonsecureURBGBase).wrapping_sub(GENERATE_MIN) as u32);
        }
        r
    }
}

impl FastUniformBits<usize> {
    pub unsafe fn generate_mt19937(this: *mut Self, g: *mut Mt19937, p2: SimplifiedLoopTag) -> usize {
        // The simplified version of FastUniformBits works only on URBGs that have
        // a range that is a power of 2. In this case we simply loop and shift without
        // attempting to balance the bits across calls.
        let mut r = Mt19937::call(g).wrapping_sub(GENERATE_MIN_MT19937);
        r = r
            .wrapping_shl(GENERATE_SHIFT_MT19937 as u32)
            .wrapping_add(Mt19937::call(g).wrapping_sub(GENERATE_MIN_MT19937));
        r
    }
}
