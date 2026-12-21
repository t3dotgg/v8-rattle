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
// From third_party/abseil-cpp/absl/random/internal/randen.h

use crate::imports::{absorb, absorb_2, generate, generate_2};
use crate::lib::absl::random::internal::randen_traits::RandenTraits;
use rt::{Place as _, Ptr, Text as _};

/// RANDen = RANDom generator or beetroots in Swiss High German.
/// 'Strong' (well-distributed, unpredictable, backtracking-resistant) random
/// generator, faster in some benchmarks than std::mt19937_64 and pcg64_c32.
///
/// Randen implements the basic state manipulation methods.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Randen {
    pub keys: Ptr<rt::c_void>,
    pub has_crypto: bool,
}

impl Randen {
    pub const STATE_BYTES: usize = RandenTraits::STATE_BYTES;

    pub const SEED_BYTES: usize = RandenTraits::SEED_BYTES;

    /// Generate updates the randen sponge. The outer portion of the sponge
    /// (CAPACITY_BYTES .. STATE_BYTES) may be consumed as PRNG state.
    /// REQUIRES: state points to STATE_BYTES of state.
    #[inline]
    pub unsafe fn generate(self, state: Ptr<rt::c_void>) {
        // HW AES Dispatch.
        if self.has_crypto {
            generate(self.keys.raw(), state.raw());
        } else {
            generate_2(self.keys.raw(), state.raw());
        }
    }

    /// Absorb incorporates additional seed material into the randen sponge.  After
    /// absorb returns, Generate must be called before the state may be consumed.
    /// REQUIRES: seed points to SEED_BYTES of seed.
    /// REQUIRES: state points to STATE_BYTES of state.
    #[inline]
    pub unsafe fn absorb(self, seed: Ptr<rt::c_void>, state: Ptr<rt::c_void>) {
        // HW AES Dispatch.
        if self.has_crypto {
            absorb(seed.raw(), state.raw());
        } else {
            absorb_2(seed.raw(), state.raw());
        }
    }
}
