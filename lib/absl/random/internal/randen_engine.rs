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
// From third_party/abseil-cpp/absl/random/internal/randen_engine.h

use crate::imports::construct;
use crate::lib::absl::random::internal::nonsecure_base::RandenPoolSeedSeq;
use crate::lib::absl::random::internal::randen::Randen;
use crate::lib::algorithm::fill;
use crate::lib::utility::swap_mut;
use crate::src::copies::lib::algorithm::fill_usize;
use crate::test_::unittests::copies::lib::algorithm;
use rt::{Place as _, Ptr, Text as _};

/// Deterministic pseudorandom byte generator with backtracking resistance
/// (leaking the state does not compromise prior outputs). Based on Reverie
/// (see "A Robust and Sponge-Like PRNG with Improved Efficiency") instantiated
/// with an improved Simpira-like permutation.
/// Returns values of type "T" (must be a built-in unsigned integer type).
///
/// RANDen = RANDom generator or beetroots in Swiss High German.
/// 'Strong' (well-distributed, unpredictable, backtracking-resistant) random
/// generator, faster in some benchmarks than std::mt19937_64 and pcg64_c32.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct randen_engine {
    /// raw state array, manually aligned in state(). This overallocates
    /// by 8 bytes since C++ does not guarantee extended heap alignment.
    pub raw_state: [i8; Randen::STATE_BYTES + 8],
    /// index within state()
    pub next: usize,
    pub impl_: Randen,
}

impl randen_engine {
    #[inline]
    pub unsafe fn construct(&self, seq: Ptr<RandenPoolSeedSeq>) {
        construct(self.impl_.p().raw());
        self.seed(seq);
    }

    /// Returns random bits from the buffer in units of result_type.
    #[inline]
    pub unsafe fn call(&self) -> usize {
        // Refill the buffer if needed (unlikely).
        let begin = self.state();
        if self.next >= 32 {
            self.m().next = 2;
            self.impl_.generate(begin.cast());
        }
        let v = self.next;
        self.m().next = v.wrapping_add(1);
        *begin.add(v)
    }

    #[inline]
    pub unsafe fn seed(&self, seq: Ptr<RandenPoolSeedSeq>) {
        // Zeroes the state.
        self.seed_usize(0);
        self.reseed(seq);
    }

    #[inline]
    pub unsafe fn seed_usize(&self, seed_value: usize) {
        self.m().next = 32;
        // Zeroes the inner state and fills the outer state with seed_value to
        // mimic the behaviour of reseed
        let begin = self.state();
        fill_usize(begin, begin.add(2), Ptr::to(&mut 0));
        fill(begin.add(2), begin.add(32), seed_value.p());
    }

    /// Inserts entropy into (part of) the state. Calling this periodically with
    /// sufficient entropy ensures prediction resistance (attackers cannot predict
    /// future outputs even if state is compromised).
    #[inline]
    pub unsafe fn reseed(&self, seq: Ptr<RandenPoolSeedSeq>) {
        let buffer_size = Randen::SEED_BYTES / size_of::<u32>();
        rt::local!(buffer, rt::Align16<[u32; 60]>);
        // Randen::absorb XORs the seed into state, which is then mixed by a call
        // to Randen::Generate. Seeding with only the provided entropy is preferred
        // to using an arbitrary generate() call, so use [rand.req.seed_seq]
        // size as a proxy for the number of entropy units that can be generated
        // without relying on seed sequence mixing...
        let entropy_size = seq.size();
        if entropy_size < buffer_size {
            // ... and only request that many values, or 256-bits, when unspecified.
            let requested_entropy: usize = if entropy_size == 0 { 8 } else { entropy_size };
            algorithm::fill(
                (*buffer).0.p().cast::<u32>().add(requested_entropy),
                (*buffer).0.p().cast::<u32>().add(buffer_size),
                Ptr::to(&mut 0),
            );
            seq.generate((*buffer).0.p().cast(), (*buffer).0.p().cast::<u32>().add(requested_entropy));
            // The Randen paper suggests preferentially initializing even-numbered
            // 128-bit vectors of the randen state (there are 16 such vectors).
            // The seed data is merged into the state offset by 128-bits, which
            // implies preferring seed bytes [16..31, ..., 208..223]. Since the
            // buffer is 32-bit values, we swap the corresponding buffer positions in
            // 128-bit chunks.
            let mut dst = buffer_size;
            while dst > 7 {
                // leave the odd bucket as-is.
                dst -= 4;
                let mut src = dst >> 1;
                // swap 128-bits into the even bucket
                dst = dst.wrapping_sub(1);
                src = src.wrapping_sub(1);
                swap_mut((*buffer).0.p().cast::<u32>().add(dst), (*buffer).0.p().cast::<u32>().add(src));
                dst = dst.wrapping_sub(1);
                src = src.wrapping_sub(1);
                swap_mut((*buffer).0.p().cast::<u32>().add(dst), (*buffer).0.p().cast::<u32>().add(src));
                dst = dst.wrapping_sub(1);
                src = src.wrapping_sub(1);
                swap_mut((*buffer).0.p().cast::<u32>().add(dst), (*buffer).0.p().cast::<u32>().add(src));
                dst = dst.wrapping_sub(1);
                src = src.wrapping_sub(1);
                swap_mut((*buffer).0.p().cast::<u32>().add(dst), (*buffer).0.p().cast::<u32>().add(src));
            }
        } else {
            seq.generate((*buffer).0.p().cast(), (*buffer).0.p().cast::<u32>().add(buffer_size));
        }
        self.impl_.absorb((*buffer).0.p().cast(), self.state().cast());
        // Generate will be called when operator() is called
        self.m().next = 32;
    }

    /// Returns the state array pointer, which is aligned to 16 bytes.
    /// The first kCapacityT are the `inner' sponge; the remainder are available.
    #[inline]
    pub unsafe fn state(&self) -> Ptr<usize> {
        (if (self.raw_state.p().raw() as usize & 0xf) != 0 {
            self.raw_state.p().cast::<i8>().add(8)
        } else {
            self.raw_state.p().cast::<i8>()
        })
        .cast()
    }
}
