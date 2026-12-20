// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/utils/boxed-float.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::__math::traits::{isinf, isnan, isnan_f64};
use crate::src::base::hashing::hash_value_usize;
use crate::src::base::macros::base_bit_cast_T_144_2b5b3;
use crate::src::base::numbers::double::{Double, double_to_uint64};
use crate::src::common::globals::{kHoleNanInt64, kUndefinedNanInt64};
use crate::src::utils::ostreams::AsHex;

// TODO(ahaas): Make these classes with the one in double.h

/// Safety wrapper for a 32-bit floating-point value to make sure we don't lose
/// the exact bit pattern during deoptimization when passing this value.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Float32 {
    pub bit_pattern_: u32,
}

impl Float32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { bit_pattern_: 0 } }

    /// This constructor does not guarantee that bit pattern of the input value
    /// is preserved if the input is a NaN.
    #[inline]
    pub unsafe fn new_f32(value: f32) -> Self {
        // Check that the provided value is not a NaN, because the bit pattern of a
        // NaN may be changed by a base::bit_cast, e.g. for signalling NaNs on
        // ia32.
        Self { bit_pattern_: base_bit_cast_T_144_2b5b3::<f32, u32>(&raw const value) }
    }

    #[inline]
    pub unsafe fn get_bits(self) -> u32 { self.bit_pattern_ }

    #[inline]
    pub unsafe fn get_scalar(this: *const Self) -> f32 {
        base_bit_cast_T_144_2b5b3::<u32, f32>(&raw const (*this).bit_pattern_)
    }

    #[inline]
    pub unsafe fn is_nan(this: *const Self) -> bool {
        // Even though {get_scalar()} might set the quiet NaN bit, it's ok here,
        // because this does not change the is_nan property.
        let nan = isnan(Self::get_scalar(this));
        nan
    }

    #[inline]
    pub unsafe fn is_quiet_nan(this: *const Self) -> bool {
        Self::is_nan(this) && ((*this).bit_pattern_ & Self::kQuietNanBit) != 0
    }

    #[inline]
    pub unsafe fn is_inf(this: *const Self) -> bool {
        let inf = isinf(Self::get_scalar(this));
        inf
    }

    #[inline]
    pub unsafe fn to_quiet_nan(self) -> Self {
        let quiet_nan = Self::new_u32(self.bit_pattern_ | Self::kQuietNanBit);
        quiet_nan
    }

    #[inline]
    pub unsafe fn to_negative(self) -> Self { Self::FromBits(self.bit_pattern_ | Self::kSignBit) }

    #[inline]
    pub unsafe fn op_eq(self, p1: Self) -> bool { self.bit_pattern_ == p1.bit_pattern_ }

    #[inline]
    pub unsafe fn FromBits(bits: u32) -> Self { Self::new_u32(bits) }

    /// This static constructor allows passing NaNs, but as the signalling bit
    /// might get lost when passing the float parameter we explicitly put this in
    /// the method name, and still DCHECK for it (which might not trigger if a
    /// signalling NaN is implicitly silenced when passed here).
    #[inline]
    pub unsafe fn FromNonSignallingFloat(value: f32) -> Self {
        let result = Self::FromBits(base_bit_cast_T_144_2b5b3::<f32, u32>(&raw const value));
        result
    }

    #[inline]
    pub unsafe fn quiet_nan() -> Self { Self::FromBits((0xff << Self::kExponentShift) | Self::kQuietNanBit) }

    #[inline]
    pub unsafe fn new_u32(bit_pattern: u32) -> Self { Self { bit_pattern_: bit_pattern } }

    pub const kExponentShift: i32 = 23;

    pub const kQuietNanBit: u32 = 1 << 22;

    pub const kSignBit: u32 = 1 << 31;
}

#[inline]
pub unsafe fn op_shl(os: *mut ostream, float32: *const Float32) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(
        crate::src::utils::ostreams::op_shl(
            op_shl_char_traits_i8_i8_ptr(ostream::op_shl_f32(os, Float32::get_scalar(float32)), c" (".as_ptr()),
            &AsHex::new((*float32).get_bits() as usize, 8, true),
        ),
        c")".as_ptr(),
    )
}

/// Safety wrapper for a 64-bit floating-point value to make sure we don't lose
/// the exact bit pattern during deoptimization when passing this value.
/// TODO(ahaas): Unify this class with Double in double.h
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Float64 {
    pub bit_pattern_: usize,
}

impl Float64 {
    #[inline]
    pub unsafe fn new() -> Self { Self { bit_pattern_: 0 } }

    /// This constructor does not guarantee that bit pattern of the input value
    /// is preserved if the input is a NaN.
    #[inline]
    pub unsafe fn new_f64(value: f64) -> Self {
        // Check that the provided value is not a NaN, because the bit pattern of a
        // NaN may be changed by a base::bit_cast, e.g. for signalling NaNs on
        // ia32.
        Self { bit_pattern_: base_bit_cast_T_144_2b5b3::<f64, usize>(&raw const value) }
    }

    #[inline]
    pub unsafe fn new_Double(value: Double) -> Self { Self { bit_pattern_: value.AsUint64() } }

    #[inline]
    pub unsafe fn quiet_nan() -> Self { Self::FromBits(double_to_uint64(f64::NAN)) }

    #[inline]
    pub unsafe fn hole_nan() -> Self { Self::FromBits(kHoleNanInt64) }

    #[inline]
    pub unsafe fn undefined_nan() -> Self { Self::FromBits(kUndefinedNanInt64) }

    #[inline]
    pub unsafe fn get_bits(self) -> usize { self.bit_pattern_ }

    #[inline]
    pub unsafe fn get_scalar(this: *const Self) -> f64 {
        base_bit_cast_T_144_2b5b3::<usize, f64>(&raw const (*this).bit_pattern_)
    }

    #[inline]
    pub unsafe fn is_hole_nan(self) -> bool { self.bit_pattern_ == kHoleNanInt64 }

    #[inline]
    pub unsafe fn is_undefined_nan(self) -> bool { self.bit_pattern_ == kUndefinedNanInt64 }

    #[inline]
    pub unsafe fn is_undefined_or_hole_nan(self) -> bool { self.is_undefined_nan() || self.is_hole_nan() }

    #[inline]
    pub unsafe fn is_nan(this: *const Self) -> bool {
        // Even though {get_scalar()} might set the quiet NaN bit, it's ok here,
        // because this does not change the is_nan property.
        let nan = isnan_f64(Self::get_scalar(this));
        nan
    }

    #[inline]
    pub unsafe fn is_quiet_nan(this: *const Self) -> bool {
        Self::is_nan(this) && ((*this).bit_pattern_ & (1 << 51)) != 0
    }

    #[inline]
    pub unsafe fn is_signalling_nan(this: *const Self) -> bool { Self::is_nan(this) && !Self::is_quiet_nan(this) }

    #[inline]
    pub unsafe fn to_quiet_nan(self) -> Self {
        let quiet_nan = Self::new_usize(self.bit_pattern_ | (1 << 51));
        quiet_nan
    }

    #[inline]
    pub unsafe fn FromBits(bits: usize) -> Self { Self::new_usize(bits) }

    /// Explicit static constructor that allows NaN values, when we don't care
    /// about the NaN bitpattern.
    #[inline]
    pub unsafe fn FromMaybeNaN(value: f64) -> Self {
        let ret_ = Self::new_usize(double_to_uint64(value));
        ret_
    }

    #[inline]
    pub unsafe fn op_eq(self, p1: Self) -> bool { self.bit_pattern_ == p1.bit_pattern_ }

    #[inline]
    pub unsafe fn hash_value(self) -> usize { hash_value_usize(self.bit_pattern_) }

    #[inline]
    pub unsafe fn new_usize(bit_pattern: usize) -> Self { Self { bit_pattern_: bit_pattern } }
}

#[inline]
pub unsafe fn op_shl_Float64_ref(os: *mut ostream, float64: *const Float64) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(
        crate::src::utils::ostreams::op_shl(
            op_shl_char_traits_i8_i8_ptr(ostream::op_shl_f64(os, Float64::get_scalar(float64)), c" (".as_ptr()),
            &AsHex::new((*float64).get_bits(), 16, true),
        ),
        c")".as_ptr(),
    )
}
