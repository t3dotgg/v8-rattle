// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/numbers/double.h

use crate::src::base::macros::{bit_cast_f64_usize, bit_cast_usize_f64};
use crate::src::base::numbers::diy_fp::DiyFp;

// We assume that doubles and uint64_t have the same endianness.
#[inline]
pub unsafe fn double_to_uint64(d: f64) -> usize { bit_cast_usize_f64(&raw const d) }

#[inline]
pub unsafe fn uint64_to_double(d64: usize) -> f64 { bit_cast_f64_usize(&raw const d64) }

// Helper functions for doubles.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Double {
    // The field d64_ is not marked as const to permit the usage of the copy
    // constructor.
    pub d64_: usize,
}

impl Double {
    pub const kSignMask: usize = 0x8000_0000_0000_0000;

    pub const kExponentMask: usize = 0x7FF0_0000_0000_0000;

    pub const kSignificandMask: usize = 0x000F_FFFF_FFFF_FFFF;

    pub const kHiddenBit: usize = 0x0010_0000_0000_0000;

    pub const kPhysicalSignificandSize: i32 = 52;

    pub const kSignificandSize: i32 = 53;

    #[inline]
    pub unsafe fn new(d: f64) -> Self { Self { d64_: double_to_uint64(d) } }

    #[inline]
    pub unsafe fn new_usize(d64: usize) -> Self { Self { d64_: d64 } }

    // The value encoded by this Double must be greater or equal to +0.0.
    // It must not be special (infinity, or NaN).
    #[inline]
    pub unsafe fn AsDiyFp(self) -> DiyFp { DiyFp::new_usize(self.Significand(), self.Exponent()) }

    // The value encoded by this Double must be strictly greater than 0.
    #[inline]
    pub unsafe fn AsNormalizedDiyFp(self) -> DiyFp {
        let mut f: usize = self.Significand();
        let mut e: i32 = self.Exponent();
        // The current double could be a denormal.
        while (f & Self::kHiddenBit) == 0 {
            f <<= 1;
            e = e.wrapping_sub(1);
        }
        // Do the final shifts in one go.
        f = f.wrapping_shl((DiyFp::kSignificandSize - Self::kSignificandSize) as u32);
        e = e.wrapping_sub(DiyFp::kSignificandSize - Self::kSignificandSize);
        DiyFp::new_usize(f, e)
    }

    // Returns the double's bit as uint64.
    #[inline]
    pub unsafe fn AsUint64(self) -> usize { self.d64_ }

    // Returns the next greater double. Returns +infinity on input +infinity.
    #[inline]
    pub unsafe fn NextDouble(self) -> f64 {
        if self.d64_ == Self::kInfinity {
            return Self::new_usize(Self::kInfinity).value();
        }
        if self.Sign() < 0 && self.Significand() == 0 {
            // -0.0
            return 0.0;
        }
        if self.Sign() < 0 {
            Self::new_usize(self.d64_.wrapping_sub(1)).value()
        } else {
            Self::new_usize(self.d64_.wrapping_add(1)).value()
        }
    }

    #[inline]
    pub unsafe fn Exponent(self) -> i32 {
        if self.IsDenormal() {
            return Self::kDenormalExponent;
        }
        let d64: usize = self.AsUint64();
        let biased_e = (d64 & Self::kExponentMask).wrapping_shr(Self::kPhysicalSignificandSize as u32) as i32;
        biased_e.wrapping_sub(Self::kExponentBias)
    }

    #[inline]
    pub unsafe fn Significand(self) -> usize {
        let d64: usize = self.AsUint64();
        let significand: usize = d64 & Self::kSignificandMask;
        if !self.IsDenormal() { significand.wrapping_add(Self::kHiddenBit) } else { significand }
    }

    // Returns true if the double is a denormal.
    #[inline]
    pub unsafe fn IsDenormal(self) -> bool {
        let d64: usize = self.AsUint64();
        (d64 & Self::kExponentMask) == 0
    }

    // We consider denormals not to be special.
    // Hence only Infinity and NaN are special.
    #[inline]
    pub unsafe fn IsSpecial(self) -> bool {
        let d64: usize = self.AsUint64();
        (d64 & Self::kExponentMask) == Self::kExponentMask
    }

    #[inline]
    pub unsafe fn IsInfinite(self) -> bool {
        let d64: usize = self.AsUint64();
        (d64 & Self::kExponentMask) == Self::kExponentMask && (d64 & Self::kSignificandMask) == 0
    }

    #[inline]
    pub unsafe fn Sign(self) -> i32 {
        let d64: usize = self.AsUint64();
        if (d64 & Self::kSignMask) == 0 { 1 } else { -1 }
    }

    // Returns the two boundaries of this.
    // The bigger boundary (m_plus) is normalized. The lower boundary has the same
    // exponent as m_plus.
    // Precondition: the value encoded by this Double must be greater than 0.
    #[inline]
    pub unsafe fn NormalizedBoundaries(self, out_m_minus: *mut DiyFp, out_m_plus: *mut DiyFp) {
        let v: DiyFp = self.AsDiyFp();
        let m_plus = DiyFp::Normalize_DiyFp_ref(DiyFp::new_usize((v.f() << 1).wrapping_add(1), v.e().wrapping_sub(1)));
        let mut m_minus = DiyFp::new();
        if (self.AsUint64() & Self::kSignificandMask) == 0 && v.e() != Self::kDenormalExponent {
            // The boundary is closer. Think of v = 1000e10 and v- = 9999e9.
            // Then the boundary (== (v - v-)/2) is not just at a distance of 1e9 but
            // at a distance of 1e8.
            // The only exception is for the smallest normal: the largest denormal is
            // at the same distance as its successor.
            // Note: denormals have the same exponent as the smallest normals.
            m_minus = DiyFp::new_usize((v.f() << 2).wrapping_sub(1), v.e().wrapping_sub(2));
        } else {
            m_minus = DiyFp::new_usize((v.f() << 1).wrapping_sub(1), v.e().wrapping_sub(1));
        }
        DiyFp::set_f(&raw mut m_minus, m_minus.f().wrapping_shl(m_minus.e().wrapping_sub(m_plus.e()) as u32));
        DiyFp::set_e(&raw mut m_minus, m_plus.e());
        DiyFp::base_op_assign_DiyFp_ref_0308a(out_m_plus, &raw const m_plus);
        DiyFp::base_op_assign_DiyFp_ref_0308a(out_m_minus, &raw const m_minus);
    }

    #[inline]
    pub unsafe fn value(self) -> f64 { uint64_to_double(self.d64_) }

    pub const kExponentBias: i32 = 0x3FF + Self::kPhysicalSignificandSize;

    pub const kDenormalExponent: i32 = -Self::kExponentBias + 1;

    pub const kInfinity: usize = 0x7FF0_0000_0000_0000;
}
