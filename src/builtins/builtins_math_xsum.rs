// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// Adapted from xsum.c and xsum.h by Radford M. Neal.
// https://gitlab.com/radfordneal/xsum
//
// Original license header:
//
// Copyright 2015, 2018, 2021 Radford M. Neal
//
// Permission is hereby granted, free of charge, to any person obtaining
// a copy of this software and associated documentation files (the
// "Software"), to deal in the Software without restriction, including
// without limitation the rights to use, copy, modify, merge, publish,
// distribute, sublicense, and/or sell copies of the Software, and to
// permit persons to whom the Software is furnished to do so, subject to
// the following conditions:
//
// The above copyright notice and this permission notice shall be
// included in all copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
// EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
// MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
// NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE
// LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION
// OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION
// WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
//
// From src/builtins/builtins-math-xsum.cc, src/builtins/builtins-math-xsum.h

use crate::lib::array::__Cr_array_b7f31;
use crate::lib::tuple::tuple_Result__f64;
use crate::src::base::macros::base_bit_cast_T_144_2b5b3;
use crate::src::numbers::conversions::IsMinusZero;

impl Xsum {
    // Adapted from xsum.c and xsum.h by Radford M. Neal.
    // https://gitlab.com/radfordneal/xsum
    //
    // Original license header:
    //
    // Copyright 2015, 2018, 2021 Radford M. Neal
    //
    // Permission is hereby granted, free of charge, to any person obtaining
    // a copy of this software and associated documentation files (the
    // "Software"), to deal in the Software without restriction, including
    // without limitation the rights to use, copy, modify, merge, publish,
    // distribute, sublicense, and/or sell copies of the Software, and to
    // permit persons to whom the Software is furnished to do so, subject to
    // the following conditions:
    //
    // The above copyright notice and this permission notice shall be
    // included in all copies or substantial portions of the Software.
    //
    // THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
    // EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
    // MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
    // NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE
    // LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION
    // OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION
    // WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.

    pub unsafe fn ctor(this: *mut Self) {
        (*this).inf_ = 0;
        (*this).nan_ = 0;
        (*this).adds_until_propagate_ = Self::kSmallCarryTerms;
        (*this).minus_zero_ = true;
        (*this).inf_sign_change_ = false;
        __Cr_array_b7f31::<isize, 67>::fill(&raw mut (*this).chunk_, &0);
    }

    pub unsafe fn AddInfNan(this: *mut Self, ivalue: isize) {
        let mantissa = ivalue & Self::kMantissaMask;
        if mantissa == 0 {
            // Inf
            if (*this).inf_ == 0 {
                // no previous Inf
                (*this).inf_ = ivalue;
            } else if (*this).inf_ != ivalue {
                // previous Inf was opposite sign
                let mut fltv = base_bit_cast_T_144_2b5b3::<isize, f64>(&raw const ivalue);
                fltv = fltv - fltv; // result will be a NaN
                (*this).inf_ = base_bit_cast_T_144_2b5b3::<f64, isize>(&raw const fltv);
                (*this).inf_sign_change_ = true;
            }
        } else {
            // NaN
            // Choose the NaN with the bigger payload and clear its sign.  Using <=
            // ensures that we will choose the first NaN over the previous zero.
            if ((*this).nan_ & Self::kMantissaMask) <= mantissa {
                (*this).nan_ = ivalue & !(Self::kSignMask as isize);
            }
        }
    }

    pub unsafe fn CarryPropagate(this: *mut Self) -> i32 {
        let mut u = Self::kSchunks - 1;
        // Search for the uppermost non-zero chunk.
        // Unrolling the check for the first few chunks (66, 65, 64)
        // so that the loop can handle groups of 4 starting from 63.
        const { assert!(Self::kSchunks == 67, "Logic assumes kSchunks is 67") };
        'once: {
            if *__Cr_array_b7f31::<isize, 67>::op_index(&raw mut (*this).chunk_, u as usize) != 0 {
                break 'once;
            }
            u = u.wrapping_sub(1);
            if *__Cr_array_b7f31::<isize, 67>::op_index(&raw mut (*this).chunk_, u as usize) != 0 {
                break 'once;
            }
            u = u.wrapping_sub(1);
            if *__Cr_array_b7f31::<isize, 67>::op_index(&raw mut (*this).chunk_, u as usize) != 0 {
                break 'once;
            }
            u = u.wrapping_sub(1);
            // Now u is 63.

            // Search downwards in groups of 4.
            while u >= 0 {
                // Here, u should be a multiple of 4 minus one, and at least 3.
                if (*__Cr_array_b7f31::<isize, 67>::op_index(&raw mut (*this).chunk_, u as usize)
                    | *__Cr_array_b7f31::<isize, 67>::op_index(&raw mut (*this).chunk_, u.wrapping_sub(1) as usize)
                    | *__Cr_array_b7f31::<isize, 67>::op_index(&raw mut (*this).chunk_, u.wrapping_sub(2) as usize)
                    | *__Cr_array_b7f31::<isize, 67>::op_index(&raw mut (*this).chunk_, u.wrapping_sub(3) as usize))
                    != 0
                {
                    break;
                }
                u = u.wrapping_sub(4);
            }
            // Number is zero.
            if u < 0 {
                (*this).adds_until_propagate_ = Self::kSmallCarryTerms - 1;
                return 0;
            }
            if *__Cr_array_b7f31::<isize, 67>::op_index(&raw mut (*this).chunk_, u as usize) != 0 {
                break 'once;
            }
            u = u.wrapping_sub(1);
            if *__Cr_array_b7f31::<isize, 67>::op_index(&raw mut (*this).chunk_, u as usize) != 0 {
                break 'once;
            }
            u = u.wrapping_sub(1);
            if *__Cr_array_b7f31::<isize, 67>::op_index(&raw mut (*this).chunk_, u as usize) != 0 {
                break 'once;
            }
            u = u.wrapping_sub(1);
        }
        // Propagate carries.
        // i is the index of the next non-zero chunk from the bottom.
        let mut i: i32 = 0;
        // Quickly skip over unused low-order chunks.
        let limit = u.wrapping_sub(3);
        while i <= limit {
            if (*__Cr_array_b7f31::<isize, 67>::op_index(&raw mut (*this).chunk_, i as usize)
                | *__Cr_array_b7f31::<isize, 67>::op_index(&raw mut (*this).chunk_, i.wrapping_add(1) as usize)
                | *__Cr_array_b7f31::<isize, 67>::op_index(&raw mut (*this).chunk_, i.wrapping_add(2) as usize)
                | *__Cr_array_b7f31::<isize, 67>::op_index(&raw mut (*this).chunk_, i.wrapping_add(3) as usize))
                != 0
            {
                break;
            }
            i = i.wrapping_add(4);
        }
        let mut uix: i32 = -1; // Index of uppermost non-zero chunk found so far.
        'outer: loop {
            'next: {
                let mut c = *__Cr_array_b7f31::<isize, 67>::op_index(&raw mut (*this).chunk_, i as usize);
                if c == 0 {
                    i = i.wrapping_add(1);
                    // Find the next non-zero chunk.
                    // We know u is the upper bound, but it might have changed to 0.
                    while i <= u && *__Cr_array_b7f31::<isize, 67>::op_index(&raw mut (*this).chunk_, i as usize) == 0 {
                        i = i.wrapping_add(1);
                    }
                    if i > u {
                        break 'outer;
                    }
                    c = *__Cr_array_b7f31::<isize, 67>::op_index(&raw mut (*this).chunk_, i as usize);
                }
                let chigh = c.wrapping_shr(Self::kLowMantissaBits as u32);
                if chigh == 0 {
                    uix = i;
                    i = i.wrapping_add(1);
                    break 'next;
                }
                if u == i {
                    if chigh == -1 {
                        uix = i;
                        // Don't propagate -1 into the region of all zeros above.
                        break 'outer;
                    }
                    u = i.wrapping_add(1);
                }
                let clow = c & Self::kLowMantissaMask;
                if clow != 0 {
                    uix = i;
                }
                *__Cr_array_b7f31::<isize, 67>::op_index(&raw mut (*this).chunk_, i as usize) = clow;
                if i.wrapping_add(1) >= Self::kSchunks {
                    Self::AddInfNan(this, (Self::kExpMask << Self::kMantissaBits) | Self::kMantissaMask);
                    u = i;
                } else {
                    let p_1 =
                        __Cr_array_b7f31::<isize, 67>::op_index(&raw mut (*this).chunk_, i.wrapping_add(1) as usize);
                    *p_1 = (*p_1).wrapping_add(chigh);
                }
                i = i.wrapping_add(1);
            }
            if i > u {
                break;
            }
        }
        if uix < 0 {
            (*this).adds_until_propagate_ = Self::kSmallCarryTerms - 1;
            return 0;
        }
        // While the uppermost chunk is negative, with value -1, combine it with
        // the chunk below.
        while *__Cr_array_b7f31::<isize, 67>::op_index(&raw mut (*this).chunk_, uix as usize) == -1 && uix > 0 {
            let p_2 = __Cr_array_b7f31::<isize, 67>::op_index(&raw mut (*this).chunk_, uix.wrapping_sub(1) as usize);
            *p_2 = (*p_2).wrapping_add(-1 * (1 << Self::kLowMantissaBits));
            *__Cr_array_b7f31::<isize, 67>::op_index(&raw mut (*this).chunk_, uix as usize) = 0;
            uix = uix.wrapping_sub(1);
        }
        (*this).adds_until_propagate_ = Self::kSmallCarryTerms - 1;
        uix
    }

    pub unsafe fn Round(this: *mut Self) -> f64 {
        if (*this).nan_ != 0 {
            return base_bit_cast_T_144_2b5b3::<isize, f64>(&raw const (*this).nan_);
        }
        if (*this).inf_ != 0 {
            return base_bit_cast_T_144_2b5b3::<isize, f64>(&raw const (*this).inf_);
        }
        let i = Self::CarryPropagate(this);
        let mut ivalue = *__Cr_array_b7f31::<isize, 67>::op_index(&raw mut (*this).chunk_, i as usize);
        // Handle a possible denormalized number, including zero.
        if i <= 1 {
            if ivalue == 0 {
                return 0.0;
            }
            let mut intv: isize;
            if i == 0 {
                intv = if ivalue >= 0 { ivalue } else { ivalue.wrapping_neg() };
                intv >>= 1;
                if ivalue < 0 {
                    intv |= Self::kSignMask as isize;
                }
                return base_bit_cast_T_144_2b5b3::<isize, f64>(&raw const intv);
            } else {
                intv = ivalue
                    .wrapping_mul(1 << (Self::kLowMantissaBits - 1))
                    .wrapping_add(*__Cr_array_b7f31::<isize, 67>::op_index(&raw mut (*this).chunk_, 0) >> 1);
                if intv < 0 {
                    if intv > -(1 << Self::kMantissaBits) {
                        intv = intv.wrapping_neg() | Self::kSignMask as isize;
                        return base_bit_cast_T_144_2b5b3::<isize, f64>(&raw const intv);
                    }
                } else if (intv as usize) < 1 << Self::kMantissaBits {
                    return base_bit_cast_T_144_2b5b3::<isize, f64>(&raw const intv);
                }
            }
        }
        let fltv = ivalue as f64;
        let mut intv = base_bit_cast_T_144_2b5b3::<f64, isize>(&raw const fltv);
        let mut e = (intv.wrapping_shr(Self::kMantissaBits as u32) & Self::kExpMask) as i32;
        let mut more: i32 = (2 + Self::kMantissaBits + Self::kExpBias as i32).wrapping_sub(e);
        ivalue = ivalue.wrapping_mul(1isize.wrapping_shl(more as u32));
        let mut j = i.wrapping_sub(1);
        let mut lower = *__Cr_array_b7f31::<isize, 67>::op_index(&raw mut (*this).chunk_, j as usize);
        if more >= Self::kLowMantissaBits {
            more = more.wrapping_sub(Self::kLowMantissaBits);
            ivalue = ivalue.wrapping_add(lower.wrapping_shl(more as u32));
            j = j.wrapping_sub(1);
            lower =
                if j < 0 { 0 } else { *__Cr_array_b7f31::<isize, 67>::op_index(&raw mut (*this).chunk_, j as usize) };
        }
        ivalue = ivalue.wrapping_add(lower.wrapping_shr(Self::kLowMantissaBits.wrapping_sub(more) as u32));
        lower &= 1isize.wrapping_shl(Self::kLowMantissaBits.wrapping_sub(more) as u32).wrapping_sub(1);
        let mut round_away = false;
        if ivalue >= 0 {
            intv = 0;
            if (ivalue & 2) != 0 {
                if (ivalue & 1) != 0 {
                    round_away = true;
                } else if (ivalue & 4) != 0 {
                    round_away = true;
                } else {
                    if lower == 0 {
                        while j > 0 {
                            j = j.wrapping_sub(1);
                            if *__Cr_array_b7f31::<isize, 67>::op_index(&raw mut (*this).chunk_, j as usize) != 0 {
                                lower = 1;
                                break;
                            }
                        }
                    }
                    if lower != 0 {
                        round_away = true;
                    }
                }
            }
        } else {
            if (ivalue.wrapping_neg() & (1 << (Self::kMantissaBits + 2))) == 0 {
                let pos: isize = 1isize.wrapping_shl((Self::kLowMantissaBits - 1).wrapping_sub(more) as u32);
                ivalue = ivalue.wrapping_mul(2);
                if (lower & pos) != 0 {
                    ivalue = ivalue.wrapping_add(1);
                    lower &= !pos;
                }
                e = e.wrapping_sub(1);
            }
            intv = Self::kSignMask as isize;
            ivalue = ivalue.wrapping_neg();
            if (ivalue & 3) == 3 {
                round_away = true;
            } else if (ivalue & 3) > 1 && (ivalue & 4) != 0 {
                if lower == 0 {
                    while j > 0 {
                        j = j.wrapping_sub(1);
                        if *__Cr_array_b7f31::<isize, 67>::op_index(&raw mut (*this).chunk_, j as usize) != 0 {
                            lower = 1;
                            break;
                        }
                    }
                }
                if lower == 0 {
                    round_away = true;
                }
            }
        }
        if round_away {
            ivalue = ivalue.wrapping_add(4);
            if (ivalue & (1 << (Self::kMantissaBits + 3))) != 0 {
                ivalue >>= 1;
                e = e.wrapping_add(1);
            }
        }
        ivalue >>= 2;
        e = e.wrapping_add(
            i.wrapping_shl(Self::kLowExpBits as u32)
                .wrapping_sub(Self::kExpBias as i32)
                .wrapping_sub(Self::kMantissaBits),
        );
        if e as isize >= Self::kExpMask {
            intv |= Self::kExpMask << Self::kMantissaBits;
            return base_bit_cast_T_144_2b5b3::<isize, f64>(&raw const intv);
        }
        intv = intv.wrapping_add((e as isize).wrapping_shl(Self::kMantissaBits as u32));
        intv = intv.wrapping_add(ivalue & Self::kMantissaMask);
        base_bit_cast_T_144_2b5b3::<isize, f64>(&raw const intv)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Xsum {
    pub chunk_: __Cr_array_b7f31<isize, 67>,
    pub inf_: isize,
    pub nan_: isize,
    pub adds_until_propagate_: i32,
    pub minus_zero_: bool,
    pub inf_sign_change_: bool,
}

impl Xsum {
    /// Default xsum algo.
    #[inline]
    pub unsafe fn Add_f64(this: *mut Self, value: f64) {
        if (*this).adds_until_propagate_ == 0 {
            Self::CarryPropagate(this);
        }
        Self::Add1NoCarry_f64(this, value);
        (*this).adds_until_propagate_ = (*this).adds_until_propagate_.wrapping_sub(1);
    }

    /// Variant used in Math.sumPrecise.
    #[inline]
    pub unsafe fn AddForSumPrecise(this: *mut Self, value: f64) {
        // Math.sumPrecise treats all NaN the same.
        if (*this).nan_ != 0 {
            return;
        }
        // Empty lists or lists with only -0 result in -0.
        if !IsMinusZero(value) {
            (*this).minus_zero_ = false;
        }
        Self::Add_f64(this, value);
    }
}

pub type Xsum_Result_ = i32;
pub mod xsum_result_ {
    pub const kMinusZero: i32 = 0;
    pub const kFinite: i32 = 1;
    pub const kPlusInfinity: i32 = 2;
    pub const kMinusInfinity: i32 = 3;
    pub const kNaN: i32 = 4;
}

impl Xsum {
    #[inline]
    pub unsafe fn GetSumPrecise(this: *mut Self) -> tuple_Result__f64 {
        if (*this).minus_zero_ {
            return tuple_Result__f64::new_Result__i32_0(xsum_result_::kMinusZero, 0);
        }
        if (*this).nan_ != 0 || (*this).inf_sign_change_ {
            return tuple_Result__f64::new_Result__i32_0(xsum_result_::kNaN, 0);
        }
        if (*this).inf_ != 0 {
            return tuple_Result__f64::new_Result__i32_0(
                if base_bit_cast_T_144_2b5b3::<isize, f64>(&raw const (*this).inf_) > 0.0 {
                    xsum_result_::kPlusInfinity
                } else {
                    xsum_result_::kMinusInfinity
                },
                0,
            );
        }
        tuple_Result__f64::new_Result__f64_0(xsum_result_::kFinite, Self::Round(this))
    }

    pub const kMantissaBits: i32 = 52;

    pub const kExpBits: i32 = 11;

    pub const kMantissaMask: isize = (1 << Self::kMantissaBits) - 1;

    pub const kExpMask: isize = ((1i32 << Self::kExpBits) - 1) as isize;

    pub const kExpBias: isize = ((1i32 << (Self::kExpBits - 1)) - 1) as isize;

    pub const kSignBit: i32 = Self::kMantissaBits + Self::kExpBits;

    pub const kSignMask: usize = 1 << Self::kSignBit;

    pub const kSchunkBits: i32 = 64;

    pub const kLowExpBits: i32 = 5;

    pub const kLowExpMask: i32 = (1 << Self::kLowExpBits) - 1;

    pub const kHighExpBits: i32 = Self::kExpBits - Self::kLowExpBits;

    /// 67
    pub const kSchunks: i32 = (1 << Self::kHighExpBits) + 3;

    /// 32
    pub const kLowMantissaBits: i32 = 1 << Self::kLowExpBits;

    pub const kLowMantissaMask: isize = (1 << Self::kLowMantissaBits) - 1;

    /// 11
    pub const kSmallCarryBits: i32 = Self::kSchunkBits - 1 - Self::kMantissaBits;

    /// 2047
    pub const kSmallCarryTerms: i32 = (1 << Self::kSmallCarryBits) - 1;

    #[inline]
    pub unsafe fn Add1NoCarry_f64(this: *mut Self, value: f64) {
        let ivalue = base_bit_cast_T_144_2b5b3::<f64, isize>(&{ value });
        let mut exp = ivalue.wrapping_shr(Self::kMantissaBits as u32) & Self::kExpMask;
        let mut mantissa = ivalue & Self::kMantissaMask;
        let high_exp = exp.wrapping_shr(Self::kLowExpBits as u32);
        let mut low_exp = exp & Self::kLowExpMask as isize;
        if exp == 0 {
            // Zero or denormalized.
            if mantissa == 0 {
                return;
            }
            low_exp = 1;
            exp = 1;
        } else if exp == Self::kExpMask {
            // Inf or NaN.
            Self::AddInfNan(this, ivalue);
            return;
        } else {
            // Normalized.
            mantissa |= 1 << Self::kMantissaBits;
        }
        let chunk_it =
            __Cr_array_b7f31::<isize, 67>::begin(&raw mut (*this).chunk_).__Cr_op_add_isize_const_972f5(high_exp);
        let mut split_mantissa = rt::room!([isize; 2]);
        split_mantissa[0] = (mantissa as usize).wrapping_shl(low_exp as u32) as isize & Self::kLowMantissaMask;
        split_mantissa[1] = mantissa.wrapping_shr((Self::kLowMantissaBits as isize).wrapping_sub(low_exp) as u32);
        if ivalue < 0 {
            let p_1 = chunk_it.op_deref();
            *p_1 = (*p_1).wrapping_sub(split_mantissa[0]);
            let p_2 = chunk_it.__Cr_op_add_isize_const_972f5(1).op_deref();
            *p_2 = (*p_2).wrapping_sub(split_mantissa[1]);
        } else {
            let p_3 = chunk_it.op_deref();
            *p_3 = (*p_3).wrapping_add(split_mantissa[0]);
            let p_4 = chunk_it.__Cr_op_add_isize_const_972f5(1).op_deref();
            *p_4 = (*p_4).wrapping_add(split_mantissa[1]);
        }
    }
}
