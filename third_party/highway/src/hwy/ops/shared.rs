// Copyright 2020 Google LLC
// SPDX-License-Identifier: Apache-2.0
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/highway/src/hwy/ops/shared-inl.h

use rt::{Place as _, Text as _};
use std::marker::PhantomData;
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

/// Highway operations are implemented as overloaded functions selected using a
/// zero-sized tag type D := Simd<T, N, kPow2>. T denotes the lane type.
///
/// N defines how many lanes are in a 'full' vector, typically equal to
/// HWY_LANES(T) (which is the actual count on targets with vectors of known
/// size, and an upper bound in case of scalable vectors), otherwise a
/// user-specified limit at most that large.
///
/// 2^kPow2 is a _subsequently_ applied scaling factor that indicates the
/// desired fraction of a 'full' vector: 0 means full, -1 means half; 1,2,3
/// means two/four/eight full vectors ganged together. The largest supported
/// kPow2 is `HWY_MAX_POW2` and the aliases below take care of clamping
/// user-specified values to that. Note that `Simd<T, 1, 0>` and `Simd<T, 2, -1>`
/// have the same `max_lanes` and `Lanes`.
///
/// We can theoretically keep halving Lanes(), but recursive instantiations of
/// kPow2 - 1 will eventually fail e.g. because -64 is not a valid shift count.
/// Users must terminate such compile-time recursions at or above HWY_MIN_POW2.
///
/// WARNING: do not use N directly because it may be a special representation of
/// a fractional max_lanes. This arises when we Rebind Simd<uint8_t, 1, 0> to
/// Simd<uint32_t, ??, 2>. RVV requires that the last argument (kPow2) be two,
/// but we want MaxLanes to be the same in both cases. Hence ?? is a
/// fixed-point encoding of 1/4.
///
/// Instead of referring to Simd<> directly, users create D via aliases:
/// - ScalableTag<T> for a full vector;
/// - ScalableTag<T, kPow2>() for a fraction/group, where `kPow2` is
///   interpreted as `HWY_MIN(kPow2, HWY_MAX_POW2)`;
/// - CappedTag<T, kLimit> for a vector with up to kLimit lanes; or
/// - FixedTag<T, kNumLanes> for a vector with exactly kNumLanes lanes.
///
/// Instead of N, use Lanes(D()) for the actual number of lanes at runtime and
/// D().max_lanes() for a constexpr upper bound. Both are powers of two.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Simd<Lane, const N: usize> {
    pub _empty: u8,
    pub _of: PhantomData<Lane>,
}

/// 20 bits are sufficient for any HWY_MAX_BYTES. This is the 'normal' value of
/// N when kFrac == 0, otherwise it is one (see FracN).
pub const SIMD_WHOLE: usize = 16 & 0xFFFFF;

impl Simd<u16, 8> {
    pub const WHOLE: usize = 8 & 0xFFFFF;

    /// Fractional part is in the bits above WHOLE.
    pub const FRAC: i32 = 8 >> 20;

    // However, do NOT verify kPow2 <= HWY_MAX_POW2 - users should be able to
    // Rebind<uint64_t, ScalableTag<uint8_t, 3>> in order to discover that its
    // kPow2 is out of bounds.

    /// Upper bound on the number of lanes (tight if !HWY_HAVE_SCALABLE). In the
    /// common case, N == WHOLE, but if FRAC is nonzero, we deduct it from kPow2.
    /// E.g. Rebind<uint32_t, Simd<uint8_t, 1, 0>> is Simd<uint32_t, 0x200001, 2>.
    /// The resulting number of lanes is still 1 because this N represents 1/4
    /// (the ratio of the sizes). Note that RVV requires kPow2 to be the ratio of
    /// the sizes so that the correct LMUL overloads are chosen, even if N is
    /// small enough that it would fit in an LMUL=1 vector.
    ///
    /// Cannot be an enum because GCC warns when using enums and non-enums in the
    /// same expression. Cannot be a static constexpr function (MSVC limitation).
    /// Rounded up to one so this is a valid array length.
    ///
    /// Do not use this directly - only 'public' so it is visible from the accessor
    /// macro required by MSVC.
    pub const PRIVATE_LANES: usize = if 1usize
        > if 0 - Self::FRAC >= 0 { Self::WHOLE << (0 - Self::FRAC) } else { Self::WHOLE >> -(0 - Self::FRAC) }
    {
        1
    } else if 0 - Self::FRAC >= 0 {
        Self::WHOLE << (0 - Self::FRAC)
    } else {
        Self::WHOLE >> -(0 - Self::FRAC)
    };
}

pub const SIMD_FRAC: i32 = 16 >> 20;

impl Simd<i8, 16> {
    pub const PRIVATE_LANES: usize =
        if 1usize > if 0 - SIMD_FRAC >= 0 { SIMD_WHOLE << (0 - SIMD_FRAC) } else { SIMD_WHOLE >> -(0 - SIMD_FRAC) } {
            1
        } else if 0 - SIMD_FRAC >= 0 {
            SIMD_WHOLE << (0 - SIMD_FRAC)
        } else {
            SIMD_WHOLE >> -(0 - SIMD_FRAC)
        };
}

impl Simd<u8, 16> {
    pub const PRIVATE_LANES: usize =
        if 1usize > if 0 - SIMD_FRAC >= 0 { SIMD_WHOLE << (0 - SIMD_FRAC) } else { SIMD_WHOLE >> -(0 - SIMD_FRAC) } {
            1
        } else if 0 - SIMD_FRAC >= 0 {
            SIMD_WHOLE << (0 - SIMD_FRAC)
        } else {
            SIMD_WHOLE >> -(0 - SIMD_FRAC)
        };
}

impl<Lane: Copy, const N: usize> Simd<Lane, N> {
    #[inline]
    pub unsafe fn max_lanes<const M: usize>(self) -> usize { M }

    pub unsafe fn max_lanes_raw<const M: usize>(p0: Self) -> usize { p0.max_lanes::<M>() }
}
