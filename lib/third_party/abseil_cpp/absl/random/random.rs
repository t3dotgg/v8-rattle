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
// -----------------------------------------------------------------------------
// File: random.h
// -----------------------------------------------------------------------------
//
// This header defines the recommended Uniform Random Bit Generator (URBG)
// types for use within the Abseil Random library. These types are not
// suitable for security-related use-cases, but should suffice for most other
// uses of generating random values.
//
// The Abseil random library provides the following URBG types:
//
//   * BitGen, a good general-purpose bit generator, optimized for generating
//     random (but not cryptographically secure) values
//   * InsecureBitGen, a slightly faster, though less random, bit generator, for
//     cases where the existing BitGen is a drag on performance.
//
// From third_party/abseil-cpp/absl/random/random.h

use crate::lib::third_party::abseil_cpp::absl::random::internal::nonsecure_base::NonsecureURBGBase_randen_engine_usize;

/// -----------------------------------------------------------------------------
/// absl::BitGen
/// -----------------------------------------------------------------------------
///
/// `absl::BitGen` is a general-purpose random bit generator for generating
/// random values for use within the Abseil random library. Typically, you use a
/// bit generator in combination with a distribution to provide random values.
///
/// Example:
///
///   // Create an absl::BitGen. There is no need to seed this bit generator.
///   absl::BitGen gen;
///
///   // Generate an integer value in the closed interval [1,6]
///   int die_roll = absl::uniform_int_distribution<int>(1, 6)(gen);
///
/// `absl::BitGen` is seeded by default with non-deterministic data to produce
/// different sequences of random values across different instances, including
/// different binary invocations. This behavior is different than the standard
/// library bit generators, which use golden values as their seeds. Default
/// construction intentionally provides no stability guarantees, to avoid
/// accidental dependence on such a property.
///
/// `absl::BitGen` may be constructed with an optional seed sequence type,
/// conforming to [rand.req.seed_seq], which will be mixed with additional
/// non-deterministic data as detailed below.
///
/// Example:
///
///  // Create an absl::BitGen using an std::seed_seq seed sequence
///  std::seed_seq seq{1,2,3};
///  absl::BitGen gen_with_seed(seq);
///
///  // Generate an integer value in the closed interval [1,6]
///  int die_roll2 = absl::uniform_int_distribution<int>(1, 6)(gen_with_seed);
///
/// Constructing two `absl::BitGen`s with the same seed sequence in the same
/// process will produce the same sequence of variates, but need not do so across
/// multiple processes even if they're executing the same binary.
///
/// `absl::BitGen` meets the requirements of the Uniform Random Bit Generator
/// (URBG) concept as per the C++17 standard [rand.req.urng] though differs
/// slightly with [rand.req.eng]. Like its standard library equivalents (e.g.
/// `std::mersenne_twister_engine`) `absl::BitGen` is not cryptographically
/// secure.
///
/// This type has been optimized to perform better than Mersenne Twister
/// (https://en.wikipedia.org/wiki/Mersenne_Twister) and many other complex URBG
/// types on modern x86, ARM, and PPC architectures.
///
/// This type is thread-compatible, but not thread-safe.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitGen {
    pub base: NonsecureURBGBase_randen_engine_usize,
}

impl BitGen {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        NonsecureURBGBase_randen_engine_usize::ctor(this as *mut NonsecureURBGBase_randen_engine_usize);
    }
}
