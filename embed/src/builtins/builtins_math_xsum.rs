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
// What libv8.so has in another form than src/builtins/builtins_math_xsum.rs, or alone.

use super::*;

impl Xsum {
    /// Returns the index of the uppermost non-zero chunk.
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
}
