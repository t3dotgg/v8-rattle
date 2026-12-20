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

use crate::imports::{
    random_internal_Absorb_void_ptr_void_ptr_849bb, random_internal_Absorb_void_ptr_void_ptr_c0ca6,
    random_internal_Generate_void_ptr_void_ptr_2ac70, random_internal_Generate_void_ptr_void_ptr_a067a,
};
use crate::lib::third_party::abseil_cpp::absl::random::internal::randen_traits::RandenTraits;

/// RANDen = RANDom generator or beetroots in Swiss High German.
/// 'Strong' (well-distributed, unpredictable, backtracking-resistant) random
/// generator, faster in some benchmarks than std::mt19937_64 and pcg64_c32.
///
/// Randen implements the basic state manipulation methods.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Randen {
    pub keys_: *const rt::c_void,
    pub has_crypto_: bool,
}

impl Randen {
    pub const kStateBytes: usize = RandenTraits::kStateBytes;

    pub const kSeedBytes: usize = RandenTraits::kSeedBytes;

    /// Generate updates the randen sponge. The outer portion of the sponge
    /// (kCapacityBytes .. kStateBytes) may be consumed as PRNG state.
    /// REQUIRES: state points to kStateBytes of state.
    #[inline]
    pub unsafe fn Generate(self, state: *mut rt::c_void) {
        // HW AES Dispatch.
        if self.has_crypto_ {
            random_internal_Generate_void_ptr_void_ptr_2ac70(self.keys_, state);
        } else {
            random_internal_Generate_void_ptr_void_ptr_a067a(self.keys_, state);
        }
    }

    /// Absorb incorporates additional seed material into the randen sponge.  After
    /// absorb returns, Generate must be called before the state may be consumed.
    /// REQUIRES: seed points to kSeedBytes of seed.
    /// REQUIRES: state points to kStateBytes of state.
    #[inline]
    pub unsafe fn Absorb(self, seed: *const rt::c_void, state: *mut rt::c_void) {
        // HW AES Dispatch.
        if self.has_crypto_ {
            random_internal_Absorb_void_ptr_void_ptr_c0ca6(seed, state);
        } else {
            random_internal_Absorb_void_ptr_void_ptr_849bb(seed, state);
        }
    }
}
