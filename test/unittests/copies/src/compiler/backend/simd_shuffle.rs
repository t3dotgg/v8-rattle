// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/backend/simd-shuffle.h

use crate::src::compiler::backend::simd_shuffle::SimdShuffle;

impl SimdShuffle {
    // is in the range [0 .. 15] (or [0 .. 31] if simd_size is kSimd256Size). Set
    // |inputs_equal| true if this is an explicit swizzle. Returns canonicalized
    // |shuffle|, |needs_swap|, and |is_swizzle|. If |needs_swap| is true, inputs
    // must be swapped. If |is_swizzle| is true, the second input can be ignored.
    #[inline]
    pub unsafe fn CanonicalizeShuffle_16_8(
        inputs_equal: bool,
        shuffle: *mut u8,
        needs_swap: *mut bool,
        is_swizzle: *mut bool,
    ) {
        *needs_swap = false;
        // Inputs equal, then it's a swizzle.
        if inputs_equal {
            *is_swizzle = true;
        } else {
            // Inputs are distinct; check that both are required.
            let mut src0_is_used: bool = false;
            let mut src1_is_used: bool = false;
            for i in 0..8i32 {
                if *shuffle.offset(i as isize) < 16 {
                    src0_is_used = true;
                } else {
                    src1_is_used = true;
                }
            }
            if src0_is_used && !src1_is_used {
                *is_swizzle = true;
            } else if src1_is_used && !src0_is_used {
                *needs_swap = true;
                *is_swizzle = true;
            } else {
                *is_swizzle = false;
                // Canonicalize general 2 input shuffles so that the first input lanes
                // are encountered first. This makes architectural shuffle pattern
                // matching easier, since we only need to consider 1 input ordering
                // instead of 2.
                if *shuffle.add(0) >= 16 {
                    // The second operand is used first. Swap inputs and adjust the
                    // shuffle.
                    *needs_swap = true;
                    for i in 0..8i32 {
                        *shuffle.offset(i as isize) ^= 16;
                    }
                }
            }
        }
        if *is_swizzle {
            for i in 0..8i32 {
                *shuffle.offset(i as isize) &= (16i32 - 1) as u8;
            }
        }
    }
}
