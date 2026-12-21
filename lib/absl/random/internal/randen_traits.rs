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
// From third_party/abseil-cpp/absl/random/internal/randen_traits.h

use rt::{Place as _, Ptr, Text as _};

// RANDen = RANDom generator or beetroots in Swiss High German.
// 'Strong' (well-distributed, unpredictable, backtracking-resistant) random
// generator, faster in some benchmarks than std::mt19937_64 and pcg64_c32.
//
// High-level summary:
// 1) Reverie (see "A Robust and Sponge-Like PRNG with Improved Efficiency") is
//    a sponge-like random generator that requires a cryptographic permutation.
//    It improves upon "Provably Robust Sponge-Based PRNGs and KDFs" by
//    achieving backtracking resistance with only one Permute() per buffer.
//
// 2) "Simpira v2: A Family of Efficient Permutations Using the AES Round
//    Function" constructs up to 1024-bit permutations using an improved
//    Generalized Feistel network with 2-round AES-128 functions. This Feistel
//    block shuffle achieves diffusion faster and is less vulnerable to
//    sliced-biclique attacks than the Type-2 cyclic shuffle.
//
// 3) "Improving the Generalized Feistel" and "New criterion for diffusion
//    property" extends the same kind of improved Feistel block shuffle to 16
//    branches, which enables a 2048-bit permutation.
//
// Combine these three ideas and also change Simpira's subround keys from
// structured/low-entropy counters to digits of Pi (or other random source).

/// RandenTraits contains the basic algorithm traits, such as the size of the
/// state, seed, sponge, etc.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandenTraits {
    pub _empty: u8,
}

impl RandenTraits {
    /// Size of the entire sponge / state for the randen PRNG.
    /// 2048-bit
    pub const STATE_BYTES: usize = 256;

    /// Size of the 'inner' (inaccessible) part of the sponge. Larger values would
    /// require more frequent calls to RandenGenerate.
    /// 128-bit
    pub const CAPACITY_BYTES: usize = 16;

    /// Size of the default seed consumed by the sponge.
    pub const SEED_BYTES: usize = Self::STATE_BYTES - Self::CAPACITY_BYTES;
}
