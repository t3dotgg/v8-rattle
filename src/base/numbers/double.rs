// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/numbers/double.h

use crate::src::base::macros::bit_cast;
use crate::src::base::numbers::diy_fp::DiyFp;

/// We assume that doubles and uint64_t have the same endianness.
#[inline]
pub unsafe fn double_to_uint64(d: f64) -> usize { bit_cast(&raw const d) }

#[inline]
pub unsafe fn uint64_to_double(d64: usize) -> f64 { bit_cast(&raw const d64) }

/// Helper functions for doubles.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Double {
    /// The field d64 is not marked as const to permit the usage of the copy
    /// constructor.
    pub d64: usize,
}

impl Double {
    pub const SIGN_MASK: usize = 0x8000_0000_0000_0000;

    pub const EXPONENT_MASK: usize = 0x7FF0_0000_0000_0000;

    pub const SIGNIFICAND_MASK: usize = 0x000F_FFFF_FFFF_FFFF;

    pub const HIDDEN_BIT: usize = 0x0010_0000_0000_0000;

    /// Excludes the hidden bit.
    pub const PHYSICAL_SIGNIFICAND_SIZE: i32 = 52;

    pub const SIGNIFICAND_SIZE: i32 = 53;

    #[inline]
    pub unsafe fn new(d: f64) -> Self { Self { d64: double_to_uint64(d) } }

    #[inline]
    pub unsafe fn from_usize(d64: usize) -> Self { Self { d64 } }

    /// The value encoded by this Double must be greater or equal to +0.0.
    /// It must not be special (infinity, or NaN).
    #[inline]
    // DCHECK_GT(Sign(), 0);
    // DCHECK(!is_special());
    pub unsafe fn as_diy_fp(self) -> DiyFp { DiyFp::with_usize(self.significand(), self.exponent()) }

    /// The value encoded by this Double must be strictly greater than 0.
    #[inline]
    pub unsafe fn as_normalized_diy_fp(self) -> DiyFp {
        rt::dcheck!(self.value() > 0.0);
        let mut f = self.significand();
        let mut e = self.exponent();
        // The current double could be a denormal.
        while (f & Self::HIDDEN_BIT) == 0 {
            f <<= 1;
            e = e.wrapping_sub(1);
        }
        // Do the final shifts in one go.
        f <<= DiyFp::SIGNIFICAND_SIZE - Self::SIGNIFICAND_SIZE;
        e = e.wrapping_sub(DiyFp::SIGNIFICAND_SIZE - Self::SIGNIFICAND_SIZE);
        DiyFp::with_usize(f, e)
    }

    /// Returns the double's bit as uint64.
    #[inline]
    pub unsafe fn as_uint64(self) -> usize { self.d64 }

    /// Returns the next greater double. Returns +infinity on input +infinity.
    #[inline]
    pub unsafe fn next_double(self) -> f64 {
        if self.d64 == Self::INFINITY {
            return Self::from_usize(Self::INFINITY).value();
        }
        if self.sign() < 0 && self.significand() == 0 {
            // -0.0
            return 0.0;
        }
        if self.sign() < 0 {
            Self::from_usize(self.d64.wrapping_sub(1)).value()
        } else {
            Self::from_usize(self.d64.wrapping_add(1)).value()
        }
    }

    #[inline]
    pub unsafe fn exponent(self) -> i32 {
        if self.is_denormal() {
            return Self::DENORMAL_EXPONENT;
        }
        let d64 = self.as_uint64();
        let biased_e = ((d64 & Self::EXPONENT_MASK) >> Self::PHYSICAL_SIGNIFICAND_SIZE) as i32;
        biased_e - Self::EXPONENT_BIAS
    }

    #[inline]
    pub unsafe fn significand(self) -> usize {
        let d64 = self.as_uint64();
        let significand = d64 & Self::SIGNIFICAND_MASK;
        if !self.is_denormal() { significand + Self::HIDDEN_BIT } else { significand }
    }

    /// Returns true if the double is a denormal.
    #[inline]
    pub unsafe fn is_denormal(self) -> bool {
        let d64 = self.as_uint64();
        (d64 & Self::EXPONENT_MASK) == 0
    }

    /// We consider denormals not to be special.
    /// Hence only Infinity and NaN are special.
    #[inline]
    pub unsafe fn is_special(self) -> bool {
        let d64 = self.as_uint64();
        (d64 & Self::EXPONENT_MASK) == Self::EXPONENT_MASK
    }

    #[inline]
    pub unsafe fn is_infinite(self) -> bool {
        let d64 = self.as_uint64();
        (d64 & Self::EXPONENT_MASK) == Self::EXPONENT_MASK && (d64 & Self::SIGNIFICAND_MASK) == 0
    }

    #[inline]
    pub unsafe fn sign(self) -> i32 {
        let d64 = self.as_uint64();
        if (d64 & Self::SIGN_MASK) == 0 { 1 } else { -1 }
    }

    /// Returns the two boundaries of this.
    /// The bigger boundary (m_plus) is normalized. The lower boundary has the same
    /// exponent as m_plus.
    /// Precondition: the value encoded by this Double must be greater than 0.
    #[inline]
    pub unsafe fn normalized_boundaries(self, out_m_minus: *mut DiyFp, out_m_plus: *mut DiyFp) {
        rt::dcheck!(self.value() > 0.0);
        let v = self.as_diy_fp();
        let m_plus =
            DiyFp::normalize_with_diy_fp(DiyFp::with_usize((v.f() << 1).wrapping_add(1), v.e().wrapping_sub(1)));
        let mut m_minus: DiyFp = if (self.as_uint64() & Self::SIGNIFICAND_MASK) == 0 && v.e() != Self::DENORMAL_EXPONENT
        {
            // The boundary is closer. Think of v = 1000e10 and v- = 9999e9.
            // Then the boundary (== (v - v-)/2) is not just at a distance of 1e9 but
            // at a distance of 1e8.
            // The only exception is for the smallest normal: the largest denormal is
            // at the same distance as its successor.
            // Note: denormals have the same exponent as the smallest normals.
            DiyFp::with_usize((v.f() << 2).wrapping_sub(1), v.e().wrapping_sub(2))
        } else {
            DiyFp::with_usize((v.f() << 1).wrapping_sub(1), v.e().wrapping_sub(1))
        };
        DiyFp::set_f(&raw mut m_minus, m_minus.f().wrapping_shl(m_minus.e().wrapping_sub(m_plus.e()) as u32));
        DiyFp::set_e(&raw mut m_minus, m_plus.e());
        DiyFp::assign(out_m_plus, &raw const m_plus);
        DiyFp::assign(out_m_minus, &raw const m_minus);
    }

    #[inline]
    pub unsafe fn value(self) -> f64 { uint64_to_double(self.d64) }

    pub const EXPONENT_BIAS: i32 = 0x3FF + Self::PHYSICAL_SIGNIFICAND_SIZE;

    pub const DENORMAL_EXPONENT: i32 = -Self::EXPONENT_BIAS + 1;

    pub const INFINITY: usize = 0x7FF0_0000_0000_0000;
}
