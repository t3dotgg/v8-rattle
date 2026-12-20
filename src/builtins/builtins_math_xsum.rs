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

use crate::lib::array::array;
use crate::src::base::macros::bit_cast;
use crate::src::copies::lib::tuple::TupleXsumResult;
use crate::src::numbers::conversions::is_minus_zero;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Xsum {
    pub chunk: array<isize, 67>,
    pub inf: isize,
    pub nan: isize,
    pub adds_until_propagate: i32,
    pub minus_zero: bool,
    pub inf_sign_change: bool,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum XsumResult {
    MinusZero,
    Finite,
    PlusInfinity,
    MinusInfinity,
    NaN,
}

impl Xsum {
    /// Default xsum algo.
    #[inline]
    pub unsafe fn add(this: *mut Self, value: f64) {
        if (*this).adds_until_propagate == 0 {
            Self::carry_propagate(this);
        }
        Self::add1_no_carry(this, value);
        (*this).adds_until_propagate = (*this).adds_until_propagate.wrapping_sub(1);
    }

    /// Variant used in Math.sumPrecise.
    #[inline]
    pub unsafe fn add_for_sum_precise(this: *mut Self, value: f64) {
        // Math.sumPrecise treats all NaN the same.
        if (*this).nan != 0 {
            return;
        }
        // Empty lists or lists with only -0 result in -0.
        if !is_minus_zero(value) {
            (*this).minus_zero = false;
        }
        Self::add(this, value);
    }

    #[inline]
    pub unsafe fn get_sum_precise(this: *mut Self) -> TupleXsumResult {
        if (*this).minus_zero {
            return TupleXsumResult::new_i32(XsumResult::MinusZero, 0);
        }
        if (*this).nan != 0 || (*this).inf_sign_change {
            return TupleXsumResult::new_i32(XsumResult::NaN, 0);
        }
        if (*this).inf != 0 {
            return TupleXsumResult::new_i32(
                if bit_cast::<isize, f64>(&raw const (*this).inf) > 0.0 {
                    XsumResult::PlusInfinity
                } else {
                    XsumResult::MinusInfinity
                },
                0,
            );
        }
        TupleXsumResult::new_f64(XsumResult::Finite, Self::round(this))
    }

    pub const MANTISSA_BITS: i32 = 52;

    pub const EXP_BITS: i32 = 11;

    pub const MANTISSA_MASK: isize = (1 << Self::MANTISSA_BITS) - 1;

    pub const EXP_MASK: isize = ((1i32 << Self::EXP_BITS) - 1) as isize;

    pub const EXP_BIAS: isize = ((1i32 << (Self::EXP_BITS - 1)) - 1) as isize;

    pub const SIGN_BIT: i32 = Self::MANTISSA_BITS + Self::EXP_BITS;

    pub const SIGN_MASK: usize = 1 << Self::SIGN_BIT;

    pub const SCHUNK_BITS: i32 = 64;

    pub const LOW_EXP_BITS: i32 = 5;

    pub const LOW_EXP_MASK: i32 = (1 << Self::LOW_EXP_BITS) - 1;

    pub const HIGH_EXP_BITS: i32 = Self::EXP_BITS - Self::LOW_EXP_BITS;

    /// 67
    pub const SCHUNKS: i32 = (1 << Self::HIGH_EXP_BITS) + 3;

    /// 32
    pub const LOW_MANTISSA_BITS: i32 = 1 << Self::LOW_EXP_BITS;

    pub const LOW_MANTISSA_MASK: isize = (1 << Self::LOW_MANTISSA_BITS) - 1;

    /// 11
    pub const SMALL_CARRY_BITS: i32 = Self::SCHUNK_BITS - 1 - Self::MANTISSA_BITS;

    /// 2047
    pub const SMALL_CARRY_TERMS: i32 = (1 << Self::SMALL_CARRY_BITS) - 1;

    #[inline]
    pub unsafe fn add1_no_carry(this: *mut Self, value: f64) {
        let ivalue = bit_cast::<f64, isize>(&{ value });
        let mut exp = (ivalue >> Self::MANTISSA_BITS) & Self::EXP_MASK;
        let mut mantissa = ivalue & Self::MANTISSA_MASK;
        let high_exp = exp >> Self::LOW_EXP_BITS;
        let mut low_exp = exp & Self::LOW_EXP_MASK as isize;
        if exp == 0 {
            // Zero or denormalized.
            if mantissa == 0 {
                return;
            }
            low_exp = 1;
            exp = 1;
        } else if exp == Self::EXP_MASK {
            // Inf or NaN.
            Self::add_inf_nan(this, ivalue);
            return;
        } else {
            // Normalized.
            mantissa |= 1 << Self::MANTISSA_BITS;
        }
        let chunk_it = array::<isize, 67>::begin_mut(&raw mut (*this).chunk).add(high_exp);
        let mut split_mantissa = rt::room!([isize; 2]);
        split_mantissa[0] = (mantissa as usize).wrapping_shl(low_exp as u32) as isize & Self::LOW_MANTISSA_MASK;
        split_mantissa[1] = mantissa.wrapping_shr((Self::LOW_MANTISSA_BITS as isize).wrapping_sub(low_exp) as u32);
        if ivalue < 0 {
            let p = chunk_it.deref();
            *p = (*p).wrapping_sub(split_mantissa[0]);
            let p_2 = chunk_it.add(1).deref();
            *p_2 = (*p_2).wrapping_sub(split_mantissa[1]);
        } else {
            let p = chunk_it.deref();
            *p = (*p).wrapping_add(split_mantissa[0]);
            let p_2 = chunk_it.add(1).deref();
            *p_2 = (*p_2).wrapping_add(split_mantissa[1]);
        }
    }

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

    pub unsafe fn construct(this: *mut Self) {
        (*this).inf = 0;
        (*this).nan = 0;
        (*this).adds_until_propagate = Self::SMALL_CARRY_TERMS;
        (*this).minus_zero = true;
        (*this).inf_sign_change = false;
        array::<isize, 67>::fill(&raw mut (*this).chunk, &0);
    }

    pub unsafe fn add_inf_nan(this: *mut Self, ivalue: isize) {
        let mantissa = ivalue & Self::MANTISSA_MASK;
        if mantissa == 0 {
            // Inf
            if (*this).inf == 0 {
                // no previous Inf
                (*this).inf = ivalue;
            } else if (*this).inf != ivalue {
                // previous Inf was opposite sign
                let mut fltv = bit_cast::<isize, f64>(&raw const ivalue);
                fltv = fltv - fltv; // result will be a NaN
                (*this).inf = bit_cast::<f64, isize>(&raw const fltv);
                (*this).inf_sign_change = true;
            }
        } else {
            // NaN
            // Choose the NaN with the bigger payload and clear its sign.  Using <=
            // ensures that we will choose the first NaN over the previous zero.
            if ((*this).nan & Self::MANTISSA_MASK) <= mantissa {
                (*this).nan = ivalue & !(Self::SIGN_MASK as isize);
            }
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn carry_propagate(this: *mut Self) -> i32 {
        let mut u = Self::SCHUNKS - 1;
        // Search for the uppermost non-zero chunk.
        // Unrolling the check for the first few chunks (66, 65, 64)
        // so that the loop can handle groups of 4 starting from 63.
        const { assert!(Self::SCHUNKS == 67, "Logic assumes kSchunks is 67") };
        'once: {
            if *array::<isize, 67>::index_mut(&raw mut (*this).chunk, u as usize) != 0 {
                break 'once;
            }
            u = u.wrapping_sub(1);
            if *array::<isize, 67>::index_mut(&raw mut (*this).chunk, u as usize) != 0 {
                break 'once;
            }
            u = u.wrapping_sub(1);
            if *array::<isize, 67>::index_mut(&raw mut (*this).chunk, u as usize) != 0 {
                break 'once;
            }
            u = u.wrapping_sub(1);
            // Now u is 63.

            // Search downwards in groups of 4.
            while u >= 0 {
                // Here, u should be a multiple of 4 minus one, and at least 3.
                if (*array::<isize, 67>::index_mut(&raw mut (*this).chunk, u as usize)
                    | *array::<isize, 67>::index_mut(&raw mut (*this).chunk, (u - 1) as usize)
                    | *array::<isize, 67>::index_mut(&raw mut (*this).chunk, (u - 2) as usize)
                    | *array::<isize, 67>::index_mut(&raw mut (*this).chunk, (u - 3) as usize))
                    != 0
                {
                    break;
                }
                u -= 4;
            }
            // Number is zero.
            if u < 0 {
                (*this).adds_until_propagate = Self::SMALL_CARRY_TERMS - 1;
                return 0;
            }
            if *array::<isize, 67>::index_mut(&raw mut (*this).chunk, u as usize) != 0 {
                break 'once;
            }
            u -= 1;
            if *array::<isize, 67>::index_mut(&raw mut (*this).chunk, u as usize) != 0 {
                break 'once;
            }
            u = u.wrapping_sub(1);
            if *array::<isize, 67>::index_mut(&raw mut (*this).chunk, u as usize) != 0 {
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
            if (*array::<isize, 67>::index_mut(&raw mut (*this).chunk, i as usize)
                | *array::<isize, 67>::index_mut(&raw mut (*this).chunk, i.wrapping_add(1) as usize)
                | *array::<isize, 67>::index_mut(&raw mut (*this).chunk, i.wrapping_add(2) as usize)
                | *array::<isize, 67>::index_mut(&raw mut (*this).chunk, i.wrapping_add(3) as usize))
                != 0
            {
                break;
            }
            i = i.wrapping_add(4);
        }
        let mut uix: i32 = -1; // Index of uppermost non-zero chunk found so far.
        'outer: loop {
            'next: {
                let mut c = *array::<isize, 67>::index_mut(&raw mut (*this).chunk, i as usize);
                if c == 0 {
                    i = i.wrapping_add(1);
                    // Find the next non-zero chunk.
                    // We know u is the upper bound, but it might have changed to 0.
                    while i <= u && *array::<isize, 67>::index_mut(&raw mut (*this).chunk, i as usize) == 0 {
                        i = i.wrapping_add(1);
                    }
                    if i > u {
                        break 'outer;
                    }
                    c = *array::<isize, 67>::index_mut(&raw mut (*this).chunk, i as usize);
                }
                let chigh = c >> Self::LOW_MANTISSA_BITS;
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
                let clow = c & Self::LOW_MANTISSA_MASK;
                if clow != 0 {
                    uix = i;
                }
                *array::<isize, 67>::index_mut(&raw mut (*this).chunk, i as usize) = clow;
                if i.wrapping_add(1) >= Self::SCHUNKS {
                    Self::add_inf_nan(this, (Self::EXP_MASK << Self::MANTISSA_BITS) | Self::MANTISSA_MASK);
                    u = i;
                } else {
                    let p = array::<isize, 67>::index_mut(&raw mut (*this).chunk, i.wrapping_add(1) as usize);
                    *p = (*p).wrapping_add(chigh);
                }
                i = i.wrapping_add(1);
            }
            if i > u {
                break;
            }
        }
        if uix < 0 {
            (*this).adds_until_propagate = Self::SMALL_CARRY_TERMS - 1;
            return 0;
        }
        // While the uppermost chunk is negative, with value -1, combine it with
        // the chunk below.
        while *array::<isize, 67>::index_mut(&raw mut (*this).chunk, uix as usize) == -1 && uix > 0 {
            let p = array::<isize, 67>::index_mut(&raw mut (*this).chunk, (uix - 1) as usize);
            *p = (*p).wrapping_add(-1 * (1 << Self::LOW_MANTISSA_BITS));
            *array::<isize, 67>::index_mut(&raw mut (*this).chunk, uix as usize) = 0;
            uix -= 1;
        }
        (*this).adds_until_propagate = Self::SMALL_CARRY_TERMS - 1;
        uix
    }

    pub unsafe fn round(this: *mut Self) -> f64 {
        if (*this).nan != 0 {
            return bit_cast::<isize, f64>(&raw const (*this).nan);
        }
        if (*this).inf != 0 {
            return bit_cast::<isize, f64>(&raw const (*this).inf);
        }
        let i = Self::carry_propagate(this);
        let mut ivalue = *array::<isize, 67>::index_mut(&raw mut (*this).chunk, i as usize);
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
                    intv |= Self::SIGN_MASK as isize;
                }
                return bit_cast::<isize, f64>(&raw const intv);
            } else {
                intv = ivalue
                    .wrapping_mul(1 << (Self::LOW_MANTISSA_BITS - 1))
                    .wrapping_add(*array::<isize, 67>::index_mut(&raw mut (*this).chunk, 0) >> 1);
                if intv < 0 {
                    if intv > -(1 << Self::MANTISSA_BITS) {
                        intv = intv.wrapping_neg() | Self::SIGN_MASK as isize;
                        return bit_cast::<isize, f64>(&raw const intv);
                    }
                } else if (intv as usize) < 1 << Self::MANTISSA_BITS {
                    return bit_cast::<isize, f64>(&raw const intv);
                }
            }
        }
        let fltv = ivalue as f64;
        let mut intv = bit_cast::<f64, isize>(&raw const fltv);
        let mut e = ((intv >> Self::MANTISSA_BITS) & Self::EXP_MASK) as i32;
        let mut more: i32 = (2 + Self::MANTISSA_BITS + Self::EXP_BIAS as i32).wrapping_sub(e);
        ivalue = ivalue.wrapping_mul(1isize.wrapping_shl(more as u32));
        let mut j = i.wrapping_sub(1);
        let mut lower = *array::<isize, 67>::index_mut(&raw mut (*this).chunk, j as usize);
        if more >= Self::LOW_MANTISSA_BITS {
            more -= Self::LOW_MANTISSA_BITS;
            ivalue = ivalue.wrapping_add(lower.wrapping_shl(more as u32));
            j = j.wrapping_sub(1);
            lower = if j < 0 { 0 } else { *array::<isize, 67>::index_mut(&raw mut (*this).chunk, j as usize) };
        }
        ivalue = ivalue.wrapping_add(lower.wrapping_shr(Self::LOW_MANTISSA_BITS.wrapping_sub(more) as u32));
        lower &= 1isize.wrapping_shl(Self::LOW_MANTISSA_BITS.wrapping_sub(more) as u32).wrapping_sub(1);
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
                            j -= 1;
                            if *array::<isize, 67>::index_mut(&raw mut (*this).chunk, j as usize) != 0 {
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
            if (ivalue.wrapping_neg() & (1 << (Self::MANTISSA_BITS + 2))) == 0 {
                let pos: isize = 1isize.wrapping_shl((Self::LOW_MANTISSA_BITS - 1).wrapping_sub(more) as u32);
                ivalue = ivalue.wrapping_mul(2);
                if (lower & pos) != 0 {
                    ivalue = ivalue.wrapping_add(1);
                    lower &= !pos;
                }
                e = e.wrapping_sub(1);
            }
            intv = Self::SIGN_MASK as isize;
            ivalue = ivalue.wrapping_neg();
            if (ivalue & 3) == 3 {
                round_away = true;
            } else if (ivalue & 3) > 1 && (ivalue & 4) != 0 {
                if lower == 0 {
                    while j > 0 {
                        j -= 1;
                        if *array::<isize, 67>::index_mut(&raw mut (*this).chunk, j as usize) != 0 {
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
            if (ivalue & (1 << (Self::MANTISSA_BITS + 3))) != 0 {
                ivalue >>= 1;
                e = e.wrapping_add(1);
            }
        }
        ivalue >>= 2;
        e = e.wrapping_add(
            (i << Self::LOW_EXP_BITS).wrapping_sub(Self::EXP_BIAS as i32).wrapping_sub(Self::MANTISSA_BITS),
        );
        if e as isize >= Self::EXP_MASK {
            intv |= Self::EXP_MASK << Self::MANTISSA_BITS;
            return bit_cast::<isize, f64>(&raw const intv);
        }
        intv = intv.wrapping_add((e as isize) << Self::MANTISSA_BITS);
        intv = intv.wrapping_add(ivalue & Self::MANTISSA_MASK);
        bit_cast::<isize, f64>(&raw const intv)
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/builtins/builtins_math_xsum.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
