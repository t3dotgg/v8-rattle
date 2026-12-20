// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/backend/simd-shuffle.cc, src/compiler/backend/simd-shuffle.h

use crate::src::base::memory::{
    ReadUnalignedValue_u16_u8_ptr, ReadUnalignedValue_u32_u8_ptr, ReadUnalignedValue_usize_u8_ptr,
};
use crate::src::common::globals::kSimd128Size;
use crate::src::compiler::backend::instruction_codes::{
    ArchOpcode, kX64S16x8UnpackHigh, kX64S16x8UnpackLow, kX64S16x8UnzipHigh, kX64S16x8UnzipLow, kX64S32x4UnpackHigh,
    kX64S32x4UnpackLow, kX64S32x8UnpackHigh, kX64S32x8UnpackLow, kX64S64x2UnpackHigh, kX64S64x2UnpackLow,
    kX64S8x16TransposeHigh, kX64S8x16TransposeLow, kX64S8x16UnpackHigh, kX64S8x16UnpackLow, kX64S8x16UnzipHigh,
    kX64S8x16UnzipLow, kX64S8x2Reverse, kX64S8x4Reverse, kX64S8x8Reverse,
};
use crate::src::copies::lib::__algorithm::all_of::all_of___wrap_iter_u8_ptr_Lambda;
use crate::src::copies::lib::__algorithm::equal::equal_cd9a;
use crate::src::copies::lib::__iterator::wrap_iter::{__wrap_iter_7d33, op_eq___wrap_iter_7d33_ref};
use crate::src::copies::lib::__optional::optional::optional_array_u8_16;
use crate::src::copies::lib::__utility::pair::{get_0_fb6f, get_1_bdb5, pair_b633};
use crate::src::copies::lib::array::{array_96eb, array_array_u8_8_4, array_u8_16, array_u8_4, array_u8_8};

pub static canonical_shuffle_list: rt::Const<array_96eb> = rt::Const::new(array_96eb {
    __elems_: [
        pair_b633 {
            first: array_u8_16 { __elems_: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15] },
            second: simd_shuffle_canonical_shuffle::kIdentity,
        },
        pair_b633 {
            first: array_u8_16 { __elems_: [0, 1, 2, 3, 4, 5, 6, 7, 255, 255, 255, 255, 255, 255, 255, 255] },
            second: simd_shuffle_canonical_shuffle::kIdentity,
        },
        pair_b633 {
            first: array_u8_16 { __elems_: [0, 1, 2, 3, 4, 5, 6, 7, 16, 17, 18, 19, 20, 21, 22, 23] },
            second: simd_shuffle_canonical_shuffle::kS64x2Even,
        },
        pair_b633 {
            first: array_u8_16 { __elems_: [8, 9, 10, 11, 12, 13, 14, 15, 24, 25, 26, 27, 28, 29, 30, 31] },
            second: simd_shuffle_canonical_shuffle::kS64x2Odd,
        },
        pair_b633 {
            first: array_u8_16 { __elems_: [8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7] },
            second: simd_shuffle_canonical_shuffle::kS64x2Reverse,
        },
        pair_b633 {
            first: array_u8_16 { __elems_: [0, 1, 2, 3, 8, 9, 10, 11, 16, 17, 18, 19, 24, 25, 26, 27] },
            second: simd_shuffle_canonical_shuffle::kS32x4Even,
        },
        pair_b633 {
            first: array_u8_16 { __elems_: [4, 5, 6, 7, 12, 13, 14, 15, 20, 21, 22, 23, 28, 29, 30, 31] },
            second: simd_shuffle_canonical_shuffle::kS32x4Odd,
        },
        pair_b633 {
            first: array_u8_16 { __elems_: [0, 1, 2, 3, 16, 17, 18, 19, 4, 5, 6, 7, 20, 21, 22, 23] },
            second: simd_shuffle_canonical_shuffle::kS32x4InterleaveLowHalves,
        },
        pair_b633 {
            first: array_u8_16 { __elems_: [8, 9, 10, 11, 24, 25, 26, 27, 12, 13, 14, 15, 28, 29, 30, 31] },
            second: simd_shuffle_canonical_shuffle::kS32x4InterleaveHighHalves,
        },
        pair_b633 {
            first: array_u8_16 { __elems_: [12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3] },
            second: simd_shuffle_canonical_shuffle::kS32x4Reverse,
        },
        pair_b633 {
            first: array_u8_16 { __elems_: [0, 1, 2, 3, 16, 17, 18, 19, 8, 9, 10, 11, 24, 25, 26, 27] },
            second: simd_shuffle_canonical_shuffle::kS32x4TransposeEven,
        },
        pair_b633 {
            first: array_u8_16 { __elems_: [4, 5, 6, 7, 20, 21, 22, 23, 12, 13, 14, 15, 28, 29, 30, 31] },
            second: simd_shuffle_canonical_shuffle::kS32x4TransposeOdd,
        },
        pair_b633 {
            first: array_u8_16 { __elems_: [4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11] },
            second: simd_shuffle_canonical_shuffle::kS32x2Reverse,
        },
        pair_b633 {
            first: array_u8_16 { __elems_: [0, 1, 4, 5, 16, 17, 20, 21, 255, 255, 255, 255, 255, 255, 255, 255] },
            second: simd_shuffle_canonical_shuffle::kS16x4Even,
        },
        pair_b633 {
            first: array_u8_16 { __elems_: [2, 3, 6, 7, 18, 19, 22, 23, 255, 255, 255, 255, 255, 255, 255, 255] },
            second: simd_shuffle_canonical_shuffle::kS16x4Odd,
        },
        pair_b633 {
            first: array_u8_16 { __elems_: [0, 1, 4, 5, 8, 9, 12, 13, 16, 17, 20, 21, 24, 25, 28, 29] },
            second: simd_shuffle_canonical_shuffle::kS16x8Even,
        },
        pair_b633 {
            first: array_u8_16 { __elems_: [2, 3, 6, 7, 10, 11, 14, 15, 18, 19, 22, 23, 26, 27, 30, 31] },
            second: simd_shuffle_canonical_shuffle::kS16x8Odd,
        },
        pair_b633 {
            first: array_u8_16 { __elems_: [0, 1, 16, 17, 2, 3, 18, 19, 4, 5, 20, 21, 6, 7, 22, 23] },
            second: simd_shuffle_canonical_shuffle::kS16x8InterleaveLowHalves,
        },
        pair_b633 {
            first: array_u8_16 { __elems_: [4, 5, 20, 21, 6, 7, 22, 23, 255, 255, 255, 255, 255, 255, 255, 255] },
            second: simd_shuffle_canonical_shuffle::kS16x4InterleaveHighHalves,
        },
        pair_b633 {
            first: array_u8_16 { __elems_: [8, 9, 24, 25, 10, 11, 26, 27, 12, 13, 28, 29, 14, 15, 30, 31] },
            second: simd_shuffle_canonical_shuffle::kS16x8InterleaveHighHalves,
        },
        pair_b633 {
            first: array_u8_16 { __elems_: [0, 1, 16, 17, 4, 5, 20, 21, 8, 9, 24, 25, 12, 13, 28, 29] },
            second: simd_shuffle_canonical_shuffle::kS16x8TransposeEven,
        },
        pair_b633 {
            first: array_u8_16 { __elems_: [2, 3, 18, 19, 6, 7, 22, 23, 10, 11, 26, 27, 14, 15, 30, 31] },
            second: simd_shuffle_canonical_shuffle::kS16x8TransposeOdd,
        },
        pair_b633 {
            first: array_u8_16 { __elems_: [0, 1, 8, 9, 2, 3, 10, 11, 4, 5, 12, 13, 6, 7, 14, 15] },
            second: simd_shuffle_canonical_shuffle::kS16x8TopBottomInterleave,
        },
        pair_b633 {
            first: array_u8_16 { __elems_: [2, 3, 0, 1, 6, 7, 4, 5, 10, 11, 8, 9, 14, 15, 12, 13] },
            second: simd_shuffle_canonical_shuffle::kS16x2Reverse,
        },
        pair_b633 {
            first: array_u8_16 { __elems_: [6, 7, 4, 5, 2, 3, 0, 1, 14, 15, 12, 13, 10, 11, 8, 9] },
            second: simd_shuffle_canonical_shuffle::kS16x4Reverse,
        },
        pair_b633 {
            first: array_u8_16 { __elems_: [7, 6, 5, 4, 3, 2, 1, 0, 15, 14, 13, 12, 11, 10, 9, 8] },
            second: simd_shuffle_canonical_shuffle::kS64x2ReverseBytes,
        },
        pair_b633 {
            first: array_u8_16 { __elems_: [3, 2, 1, 0, 7, 6, 5, 4, 11, 10, 9, 8, 15, 14, 13, 12] },
            second: simd_shuffle_canonical_shuffle::kS32x4ReverseBytes,
        },
        pair_b633 {
            first: array_u8_16 { __elems_: [1, 0, 3, 2, 5, 4, 7, 6, 9, 8, 11, 10, 13, 12, 15, 14] },
            second: simd_shuffle_canonical_shuffle::kS16x8ReverseBytes,
        },
        pair_b633 {
            first: array_u8_16 { __elems_: [0, 16, 1, 17, 2, 18, 3, 19, 4, 20, 5, 21, 6, 22, 7, 23] },
            second: simd_shuffle_canonical_shuffle::kS8x16InterleaveLowHalves,
        },
        pair_b633 {
            first: array_u8_16 { __elems_: [4, 20, 5, 21, 6, 22, 7, 23, 255, 255, 255, 255, 255, 255, 255, 255] },
            second: simd_shuffle_canonical_shuffle::kS8x8InterleaveHighHalves,
        },
        pair_b633 {
            first: array_u8_16 { __elems_: [8, 24, 9, 25, 10, 26, 11, 27, 12, 28, 13, 29, 14, 30, 15, 31] },
            second: simd_shuffle_canonical_shuffle::kS8x16InterleaveHighHalves,
        },
        pair_b633 {
            first: array_u8_16 { __elems_: [0, 2, 4, 6, 16, 18, 20, 22, 255, 255, 255, 255, 255, 255, 255, 255] },
            second: simd_shuffle_canonical_shuffle::kS8x8Even,
        },
        pair_b633 {
            first: array_u8_16 { __elems_: [1, 3, 5, 7, 17, 19, 21, 23, 255, 255, 255, 255, 255, 255, 255, 255] },
            second: simd_shuffle_canonical_shuffle::kS8x8Odd,
        },
        pair_b633 {
            first: array_u8_16 { __elems_: [0, 2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 22, 24, 26, 28, 30] },
            second: simd_shuffle_canonical_shuffle::kS8x16Even,
        },
        pair_b633 {
            first: array_u8_16 { __elems_: [1, 3, 5, 7, 9, 11, 13, 15, 17, 19, 21, 23, 25, 27, 29, 31] },
            second: simd_shuffle_canonical_shuffle::kS8x16Odd,
        },
        pair_b633 {
            first: array_u8_16 { __elems_: [0, 16, 2, 18, 4, 20, 6, 22, 8, 24, 10, 26, 12, 28, 14, 30] },
            second: simd_shuffle_canonical_shuffle::kS8x16TransposeEven,
        },
        pair_b633 {
            first: array_u8_16 { __elems_: [1, 17, 3, 19, 5, 21, 7, 23, 9, 25, 11, 27, 13, 29, 15, 31] },
            second: simd_shuffle_canonical_shuffle::kS8x16TransposeOdd,
        },
        pair_b633 {
            first: array_u8_16 { __elems_: [0, 4, 8, 12, 16, 20, 24, 28, 255, 255, 255, 255, 255, 255, 255, 255] },
            second: simd_shuffle_canonical_shuffle::kS8x8DeinterleaveEvenEven,
        },
        pair_b633 {
            first: array_u8_16 { __elems_: [1, 5, 9, 13, 17, 21, 25, 29, 255, 255, 255, 255, 255, 255, 255, 255] },
            second: simd_shuffle_canonical_shuffle::kS8x8DeinterleaveOddEven,
        },
        pair_b633 {
            first: array_u8_16 { __elems_: [2, 6, 10, 14, 18, 22, 26, 30, 255, 255, 255, 255, 255, 255, 255, 255] },
            second: simd_shuffle_canonical_shuffle::kS8x8DeinterleaveEvenOdd,
        },
        pair_b633 {
            first: array_u8_16 { __elems_: [3, 7, 11, 15, 19, 23, 27, 31, 255, 255, 255, 255, 255, 255, 255, 255] },
            second: simd_shuffle_canonical_shuffle::kS8x8DeinterleaveOddOdd,
        },
        pair_b633 {
            first: array_u8_16 { __elems_: [0, 1, 8, 9, 16, 17, 24, 25, 255, 255, 255, 255, 255, 255, 255, 255] },
            second: simd_shuffle_canonical_shuffle::kS16x4DeinterleaveEvenEven,
        },
        pair_b633 {
            first: array_u8_16 { __elems_: [2, 3, 10, 11, 18, 19, 26, 27, 255, 255, 255, 255, 255, 255, 255, 255] },
            second: simd_shuffle_canonical_shuffle::kS16x4DeinterleaveOddEven,
        },
        pair_b633 {
            first: array_u8_16 { __elems_: [4, 5, 12, 13, 20, 21, 28, 29, 255, 255, 255, 255, 255, 255, 255, 255] },
            second: simd_shuffle_canonical_shuffle::kS16x4DeinterleaveEvenOdd,
        },
        pair_b633 {
            first: array_u8_16 { __elems_: [6, 7, 14, 15, 22, 23, 30, 31, 255, 255, 255, 255, 255, 255, 255, 255] },
            second: simd_shuffle_canonical_shuffle::kS16x4DeinterleaveOddOdd,
        },
        pair_b633 {
            first: array_u8_16 { __elems_: [0, 8, 16, 24, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255] },
            second: simd_shuffle_canonical_shuffle::kS8x4DeinterleaveEvenEvenEven,
        },
        pair_b633 {
            first: array_u8_16 { __elems_: [1, 9, 17, 25, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255] },
            second: simd_shuffle_canonical_shuffle::kS8x4DeinterleaveOddEvenEven,
        },
        pair_b633 {
            first: array_u8_16 {
                __elems_: [2, 10, 18, 26, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
            },
            second: simd_shuffle_canonical_shuffle::kS8x4DeinterleaveEvenOddEven,
        },
        pair_b633 {
            first: array_u8_16 {
                __elems_: [3, 11, 19, 27, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
            },
            second: simd_shuffle_canonical_shuffle::kS8x4DeinterleaveOddOddEven,
        },
        pair_b633 {
            first: array_u8_16 {
                __elems_: [4, 12, 20, 28, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
            },
            second: simd_shuffle_canonical_shuffle::kS8x4DeinterleaveEvenEvenOdd,
        },
        pair_b633 {
            first: array_u8_16 {
                __elems_: [5, 13, 21, 29, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
            },
            second: simd_shuffle_canonical_shuffle::kS8x4DeinterleaveOddEvenOdd,
        },
        pair_b633 {
            first: array_u8_16 {
                __elems_: [6, 14, 22, 30, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
            },
            second: simd_shuffle_canonical_shuffle::kS8x4DeinterleaveEvenOddOdd,
        },
        pair_b633 {
            first: array_u8_16 {
                __elems_: [7, 15, 23, 31, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
            },
            second: simd_shuffle_canonical_shuffle::kS8x4DeinterleaveOddOddOdd,
        },
    ],
});

// A single matcher for both full- and half-size shuffles, where the half-size
// only shuffles are padded with the sentinel value. Half-size shuffles
// only match the first half of each shuffle pattern.
pub unsafe fn TryMatchCanonicalImpl_16(shuffle: *const array_u8_16) -> SimdShuffle_CanonicalShuffle {
    let mut begin_1 = array_96eb::begin(canonical_shuffle_list.p());
    let end_1 = array_96eb::end(canonical_shuffle_list.p());
    while !op_eq___wrap_iter_7d33_ref(begin_1, end_1) {
        let parts: *const pair_b633 = begin_1.op_deref();
        let lanes: *const array_u8_16 = get_0_fb6f(parts);
        let canonical: *const SimdShuffle_CanonicalShuffle = get_1_bdb5(parts);
        if equal_cd9a(
            array_u8_16::begin_const(lanes),
            array_u8_16::begin_const(lanes).op_add(16),
            array_u8_16::begin_const(shuffle),
        ) {
            return *canonical;
        }
        __wrap_iter_7d33::op_inc(&raw mut begin_1);
    }
    simd_shuffle_canonical_shuffle::kUnknown
}

pub unsafe fn TryMatchCanonicalImpl_4(shuffle: *const array_u8_4) -> SimdShuffle_CanonicalShuffle {
    let mut begin_1 = array_96eb::begin(canonical_shuffle_list.p());
    let end_1 = array_96eb::end(canonical_shuffle_list.p());
    while !op_eq___wrap_iter_7d33_ref(begin_1, end_1) {
        let parts: *const pair_b633 = begin_1.op_deref();
        let lanes: *const array_u8_16 = get_0_fb6f(parts);
        let canonical: *const SimdShuffle_CanonicalShuffle = get_1_bdb5(parts);
        if equal_cd9a(
            array_u8_16::begin_const(lanes),
            array_u8_16::begin_const(lanes).op_add(4),
            array_u8_4::begin_const(shuffle),
        ) {
            return *canonical;
        }
        __wrap_iter_7d33::op_inc(&raw mut begin_1);
    }
    simd_shuffle_canonical_shuffle::kUnknown
}

pub unsafe fn TryMatchCanonicalImpl_8(shuffle: *const array_u8_8) -> SimdShuffle_CanonicalShuffle {
    let mut begin_1 = array_96eb::begin(canonical_shuffle_list.p());
    let end_1 = array_96eb::end(canonical_shuffle_list.p());
    while !op_eq___wrap_iter_7d33_ref(begin_1, end_1) {
        let parts: *const pair_b633 = begin_1.op_deref();
        let lanes: *const array_u8_16 = get_0_fb6f(parts);
        let canonical: *const SimdShuffle_CanonicalShuffle = get_1_bdb5(parts);
        if equal_cd9a(
            array_u8_16::begin_const(lanes),
            array_u8_16::begin_const(lanes).op_add(8),
            array_u8_8::begin(shuffle),
        ) {
            return *canonical;
        }
        __wrap_iter_7d33::op_inc(&raw mut begin_1);
    }
    simd_shuffle_canonical_shuffle::kUnknown
}

impl SimdShuffle {
    pub unsafe fn TryGetCanonicalMask(canonical: SimdShuffle_CanonicalShuffle) -> optional_array_u8_16 {
        let mut begin_1 = array_96eb::begin(canonical_shuffle_list.p());
        let end_1 = array_96eb::end(canonical_shuffle_list.p());
        while !op_eq___wrap_iter_7d33_ref(begin_1, end_1) {
            let parts: *const pair_b633 = begin_1.op_deref();
            let mask: *const array_u8_16 = get_0_fb6f(parts);
            let kind: *const SimdShuffle_CanonicalShuffle = get_1_bdb5(parts);
            if *kind == canonical {
                return optional_array_u8_16::__Cr_new_array_u8_16_ref_0_array_u8_16_ref_389_9f5ed(*mask);
            }
            __wrap_iter_7d33::op_inc(&raw mut begin_1);
        }
        optional_array_u8_16::new()
    }

    pub unsafe fn TryMatchCanonical_array_u8_16_ref(shuffle: *const array_u8_16) -> SimdShuffle_CanonicalShuffle {
        TryMatchCanonicalImpl_16(shuffle)
    }

    pub unsafe fn TryMatchCanonical_array_u8_8_ref(shuffle: *const array_u8_8) -> SimdShuffle_CanonicalShuffle {
        TryMatchCanonicalImpl_8(shuffle)
    }

    pub unsafe fn TryMatchCanonical(shuffle: *const array_u8_4) -> SimdShuffle_CanonicalShuffle {
        TryMatchCanonicalImpl_4(shuffle)
    }

    pub unsafe fn TryMatchIdentity(shuffle: *const u8) -> bool {
        for i in 0..kSimd128Size {
            if *shuffle.offset(i as isize) as i32 != i {
                return false;
            }
        }
        true
    }

    pub unsafe fn TryMatch32x4Rotate(shuffle: *const u8, shuffle32x4: *mut u8, is_swizzle: bool) -> bool {
        let mut offset: u8 = 0;
        let is_concat = Self::TryMatchConcat(shuffle, &raw mut offset);
        // Since we already have a concat shuffle, we know that the indices goes from:
        // [ offset, ..., 15, 0, ... ], it suffices to check that the offset points
        // to the low byte of a 32x4 element.
        if !is_concat || !is_swizzle || offset as i32 % 4 != 0 {
            return false;
        }
        let offset_32 = (offset as i32 / 4) as u8;
        for i in 0..4i32 {
            *shuffle32x4.offset(i as isize) = ((offset_32 as i32).wrapping_add(i) % 4) as u8;
        }
        true
    }

    pub unsafe fn TryMatch32x4Reverse(shuffle32x4: *const u8) -> bool {
        *shuffle32x4.add(0) == 3 && *shuffle32x4.add(1) == 2 && *shuffle32x4.add(2) == 1 && *shuffle32x4.add(3) == 0
    }

    pub unsafe fn TryMatch32x4OneLaneSwizzle(shuffle32x4: *const u8, from_lane: *mut u8, to_lane: *mut u8) -> bool {
        let mut pattern_idx: u32 = 0;
        let shuffle = ReadUnalignedValue_u32_u8_ptr(shuffle32x4);
        for from in 0..4u32 {
            for to in 0..4u32 {
                if from == to {
                    continue;
                }
                if shuffle
                    == *(SimdShuffle_TryMatch32x4OneLaneSwizzle_patterns.p() as *const u32).offset(pattern_idx as isize)
                {
                    *from_lane = from as u8;
                    *to_lane = to as u8;
                    return true;
                }
                pattern_idx = pattern_idx.wrapping_add(1);
            }
        }
        false
    }
}

pub static SimdShuffle_TryMatch32x4OneLaneSwizzle_patterns: rt::Const<[u32; 12]> = rt::Const::new([
    0x03020000, 0x03000100, 0x00020100, 0x03020101, 0x03010100, 0x01020100, 0x03020102, 0x03020200, 0x02020100,
    0x03020103, 0x03020300, 0x03030100,
]);

impl SimdShuffle {
    pub unsafe fn TryMatch64x2Shuffle(shuffle: *const u8, shuffle64x2: *mut u8) -> bool {
        for i in 0..2u32 {
            let element = ReadUnalignedValue_usize_u8_ptr(shuffle.offset(i.wrapping_mul(8) as isize));
            for j in 0..4u32 {
                let pattern = ReadUnalignedValue_usize_u8_ptr(array_u8_8::data_const(array_array_u8_8_4::op_index(
                    SimdShuffle_TryMatch64x2Shuffle_element_patterns.p(),
                    j as usize,
                )));
                if pattern == element {
                    *shuffle64x2.offset(i as isize) = j as u8;
                    break;
                }
                if j == 3 {
                    return false;
                }
            }
        }
        true
    }
}

pub static SimdShuffle_TryMatch64x2Shuffle_element_patterns: rt::Const<array_array_u8_8_4> =
    rt::Const::new(array_array_u8_8_4 {
        __elems_: [
            array_u8_8 { __elems_: [0, 1, 2, 3, 4, 5, 6, 7] },
            array_u8_8 { __elems_: [8, 9, 10, 11, 12, 13, 14, 15] },
            array_u8_8 { __elems_: [16, 17, 18, 19, 20, 21, 22, 23] },
            array_u8_8 { __elems_: [24, 25, 26, 27, 28, 29, 30, 31] },
        ],
    });

pub unsafe fn MatchHelper_1_2(input: *const u8, output: *mut u8) -> bool {
    for i in 0..1i32 {
        if *input.offset(i.wrapping_mul(2) as isize) as i32 % 2 != 0 {
            return false;
        }
        for j in 1..2i32 {
            if (*input.offset(i.wrapping_mul(2).wrapping_add(j) as isize) as i32)
                .wrapping_sub(*input.offset(i.wrapping_mul(2).wrapping_add(j).wrapping_sub(1) as isize) as i32)
                != 1
            {
                return false;
            }
        }
        *output.offset(i as isize) = (*input.offset(i.wrapping_mul(2) as isize) as i32 / 2) as u8;
    }
    true
}

pub unsafe fn MatchHelper_1_4(input: *const u8, output: *mut u8) -> bool {
    for i in 0..1i32 {
        if *input.offset(i.wrapping_mul(4) as isize) as i32 % 4 != 0 {
            return false;
        }
        for j in 1..4i32 {
            if (*input.offset(i.wrapping_mul(4).wrapping_add(j) as isize) as i32)
                .wrapping_sub(*input.offset(i.wrapping_mul(4).wrapping_add(j).wrapping_sub(1) as isize) as i32)
                != 1
            {
                return false;
            }
        }
        *output.offset(i as isize) = (*input.offset(i.wrapping_mul(4) as isize) as i32 / 4) as u8;
    }
    true
}

pub unsafe fn MatchHelper_1_8(input: *const u8, output: *mut u8) -> bool {
    for i in 0..1i32 {
        if *input.offset(i.wrapping_mul(8) as isize) as i32 % 8 != 0 {
            return false;
        }
        for j in 1..8i32 {
            if (*input.offset(i.wrapping_mul(8).wrapping_add(j) as isize) as i32)
                .wrapping_sub(*input.offset(i.wrapping_mul(8).wrapping_add(j).wrapping_sub(1) as isize) as i32)
                != 1
            {
                return false;
            }
        }
        *output.offset(i as isize) = (*input.offset(i.wrapping_mul(8) as isize) as i32 / 8) as u8;
    }
    true
}

pub unsafe fn MatchHelper_2_2(input: *const u8, output: *mut u8) -> bool {
    for i in 0..2i32 {
        if *input.offset(i.wrapping_mul(2) as isize) as i32 % 2 != 0 {
            return false;
        }
        for j in 1..2i32 {
            if (*input.offset(i.wrapping_mul(2).wrapping_add(j) as isize) as i32)
                .wrapping_sub(*input.offset(i.wrapping_mul(2).wrapping_add(j).wrapping_sub(1) as isize) as i32)
                != 1
            {
                return false;
            }
        }
        *output.offset(i as isize) = (*input.offset(i.wrapping_mul(2) as isize) as i32 / 2) as u8;
    }
    true
}

pub unsafe fn MatchHelper_2_4(input: *const u8, output: *mut u8) -> bool {
    for i in 0..2i32 {
        if *input.offset(i.wrapping_mul(4) as isize) as i32 % 4 != 0 {
            return false;
        }
        for j in 1..4i32 {
            if (*input.offset(i.wrapping_mul(4).wrapping_add(j) as isize) as i32)
                .wrapping_sub(*input.offset(i.wrapping_mul(4).wrapping_add(j).wrapping_sub(1) as isize) as i32)
                != 1
            {
                return false;
            }
        }
        *output.offset(i as isize) = (*input.offset(i.wrapping_mul(4) as isize) as i32 / 4) as u8;
    }
    true
}

pub unsafe fn MatchHelper_4_2(input: *const u8, output: *mut u8) -> bool {
    for i in 0..4i32 {
        if *input.offset(i.wrapping_mul(2) as isize) as i32 % 2 != 0 {
            return false;
        }
        for j in 1..2i32 {
            if (*input.offset(i.wrapping_mul(2).wrapping_add(j) as isize) as i32)
                .wrapping_sub(*input.offset(i.wrapping_mul(2).wrapping_add(j).wrapping_sub(1) as isize) as i32)
                != 1
            {
                return false;
            }
        }
        *output.offset(i as isize) = (*input.offset(i.wrapping_mul(2) as isize) as i32 / 2) as u8;
    }
    true
}

pub unsafe fn MatchHelper_4_4(input: *const u8, output: *mut u8) -> bool {
    for i in 0..4i32 {
        if *input.offset(i.wrapping_mul(4) as isize) as i32 % 4 != 0 {
            return false;
        }
        for j in 1..4i32 {
            if (*input.offset(i.wrapping_mul(4).wrapping_add(j) as isize) as i32)
                .wrapping_sub(*input.offset(i.wrapping_mul(4).wrapping_add(j).wrapping_sub(1) as isize) as i32)
                != 1
            {
                return false;
            }
        }
        *output.offset(i as isize) = (*input.offset(i.wrapping_mul(4) as isize) as i32 / 4) as u8;
    }
    true
}

pub unsafe fn MatchHelper_8_2(input: *const u8, output: *mut u8) -> bool {
    for i in 0..8i32 {
        if *input.offset(i.wrapping_mul(2) as isize) as i32 % 2 != 0 {
            return false;
        }
        for j in 1..2i32 {
            if (*input.offset(i.wrapping_mul(2).wrapping_add(j) as isize) as i32)
                .wrapping_sub(*input.offset(i.wrapping_mul(2).wrapping_add(j).wrapping_sub(1) as isize) as i32)
                != 1
            {
                return false;
            }
        }
        *output.offset(i as isize) = (*input.offset(i.wrapping_mul(2) as isize) as i32 / 2) as u8;
    }
    true
}

pub unsafe fn MatchHelper_8_4(input: *const u8, output: *mut u8) -> bool {
    for i in 0..8i32 {
        if *input.offset(i.wrapping_mul(4) as isize) as i32 % 4 != 0 {
            return false;
        }
        for j in 1..4i32 {
            if (*input.offset(i.wrapping_mul(4).wrapping_add(j) as isize) as i32)
                .wrapping_sub(*input.offset(i.wrapping_mul(4).wrapping_add(j).wrapping_sub(1) as isize) as i32)
                != 1
            {
                return false;
            }
        }
        *output.offset(i as isize) = (*input.offset(i.wrapping_mul(4) as isize) as i32 / 4) as u8;
    }
    true
}

impl SimdShuffle {
    pub unsafe fn TryMatch64x1Shuffle(shuffle: *const u8, shuffle64x1: *mut u8) -> bool {
        MatchHelper_1_8(shuffle, shuffle64x1)
    }

    pub unsafe fn TryMatch32x1Shuffle(shuffle: *const u8, shuffle32x1: *mut u8) -> bool {
        MatchHelper_1_4(shuffle, shuffle32x1)
    }

    pub unsafe fn TryMatch32x2Shuffle(shuffle: *const u8, shuffle32x2: *mut u8) -> bool {
        MatchHelper_2_4(shuffle, shuffle32x2)
    }

    pub unsafe fn TryMatch32x4Shuffle(shuffle: *const u8, shuffle32x4: *mut u8) -> bool {
        MatchHelper_4_4(shuffle, shuffle32x4)
    }

    pub unsafe fn TryMatch32x8Shuffle(shuffle: *const u8, shuffle32x8: *mut u8) -> bool {
        MatchHelper_8_4(shuffle, shuffle32x8)
    }

    pub unsafe fn TryMatch16x1Shuffle(shuffle: *const u8, shuffle16x1: *mut u8) -> bool {
        MatchHelper_1_2(shuffle, shuffle16x1)
    }

    pub unsafe fn TryMatch16x2Shuffle(shuffle: *const u8, shuffle16x2: *mut u8) -> bool {
        MatchHelper_2_2(shuffle, shuffle16x2)
    }

    pub unsafe fn TryMatch16x4Shuffle(shuffle: *const u8, shuffle16x4: *mut u8) -> bool {
        MatchHelper_4_2(shuffle, shuffle16x4)
    }

    pub unsafe fn TryMatch16x8Shuffle(shuffle: *const u8, shuffle16x8: *mut u8) -> bool {
        MatchHelper_8_2(shuffle, shuffle16x8)
    }

    pub unsafe fn TryMatchConcat(shuffle: *const u8, offset: *mut u8) -> bool {
        // Don't match the identity shuffle (e.g. [0 1 2 ... 15]).
        let start = *shuffle.add(0);
        if start == 0 {
            return false;
        }
        // A concatenation is a series of consecutive indices, with at most one jump
        // in the middle from the last lane to the first.
        for i in 1..kSimd128Size {
            if *shuffle.offset(i as isize) as i32
                != (*shuffle.offset(i.wrapping_sub(1) as isize) as i32).wrapping_add(1)
            {
                if *shuffle.offset(i.wrapping_sub(1) as isize) != 15 {
                    return false;
                }
                if *shuffle.offset(i as isize) as i32 % kSimd128Size != 0 {
                    return false;
                }
            }
        }
        *offset = start;
        true
    }

    pub unsafe fn TryMatchBlend(shuffle: *const u8) -> bool {
        for i in 0..16i32 {
            if (*shuffle.offset(i as isize) & 0xF) as i32 != i {
                return false;
            }
        }
        true
    }

    pub unsafe fn TryMatchByteToDwordZeroExtend(shuffle: *const u8) -> bool {
        for i in 0..16i32 {
            if i % 4 != 0 && *shuffle.offset(i as isize) < 16 {
                return false;
            }
            if i % 4 == 0
                && (*shuffle.offset(i as isize) > 15
                    || *shuffle.offset(i as isize) as i32 != (*shuffle.add(0) as i32).wrapping_add(i / 4))
            {
                return false;
            }
        }
        true
    }
}

// Try to match the first step in a 32x4 pairwise shuffle.
pub unsafe fn TryMatch32x4Pairwise(shuffle: *const u8) -> bool {
    // Pattern to select 32-bit element 1.
    // And we'll check that element 1 is shuffled into element 0.
    let low_shuffle = ReadUnalignedValue_u32_u8_ptr(shuffle);
    // Pattern to select 32-bit element 3.
    // And we'll check that element 3 is shuffled into element 2.
    let high_shuffle = ReadUnalignedValue_u32_u8_ptr(shuffle.add(8));
    let low_pattern = ReadUnalignedValue_u32_u8_ptr(TryMatch32x4Pairwise_low_pattern_arr.p() as *const u8);
    let high_pattern = ReadUnalignedValue_u32_u8_ptr(TryMatch32x4Pairwise_high_pattern_arr.p() as *const u8);
    low_shuffle == low_pattern && high_shuffle == high_pattern
}

// Pattern to select 32-bit element 1.
pub static TryMatch32x4Pairwise_low_pattern_arr: rt::Const<[u8; 4]> = rt::Const::new([4, 5, 6, 7]);

// Pattern to select 32-bit element 3.
pub static TryMatch32x4Pairwise_high_pattern_arr: rt::Const<[u8; 4]> = rt::Const::new([12, 13, 14, 15]);

// Try to match the final step in a 32x4, now 32x2, pairwise shuffle.
pub unsafe fn TryMatch32x2Pairwise(shuffle: *const u8) -> bool {
    // Pattern to select 32-bit element 2.
    // And we'll check that element 2 is shuffled to element 0.
    let low_shuffle = ReadUnalignedValue_u32_u8_ptr(shuffle);
    let pattern = ReadUnalignedValue_u32_u8_ptr(TryMatch32x2Pairwise_pattern_arr.p() as *const u8);
    low_shuffle == pattern
}

// Pattern to select 32-bit element 2.
pub static TryMatch32x2Pairwise_pattern_arr: rt::Const<[u8; 4]> = rt::Const::new([8, 9, 10, 11]);

// Try to match the first step in a upper-to-lower half shuffle.
pub unsafe fn TryMatchUpperToLowerFirst(shuffle: *const u8) -> bool {
    // There's 16 'active' bytes, so the pattern to select the upper half starts
    // at byte 8.
    // And we'll check that the top half is shuffled into the lower.
    let low_shuffle = ReadUnalignedValue_usize_u8_ptr(shuffle);
    let low_pattern = ReadUnalignedValue_usize_u8_ptr(TryMatchUpperToLowerFirst_low_pattern_arr.p() as *const u8);
    low_shuffle == low_pattern
}

// There's 16 'active' bytes, so the pattern to select the upper half starts
// at byte 8.
pub static TryMatchUpperToLowerFirst_low_pattern_arr: rt::Const<[u8; 8]> =
    rt::Const::new([8, 9, 10, 11, 12, 13, 14, 15]);

// Try to match the second step in a upper-to-lower half shuffle.
pub unsafe fn TryMatchUpperToLowerSecond(shuffle: *const u8) -> bool {
    // There's 8 'active' bytes, so the pattern to select the upper half starts
    // at byte 4.
    // And we'll check that the top half is shuffled into the lower.
    let low_shuffle = ReadUnalignedValue_u32_u8_ptr(shuffle);
    let low_pattern = ReadUnalignedValue_u32_u8_ptr(TryMatchUpperToLowerSecond_low_pattern_arr.p() as *const u8);
    low_shuffle == low_pattern
}

// There's 8 'active' bytes, so the pattern to select the upper half starts
// at byte 4.
pub static TryMatchUpperToLowerSecond_low_pattern_arr: rt::Const<[u8; 4]> = rt::Const::new([4, 5, 6, 7]);

// Try to match the third step in a upper-to-lower half shuffle.
pub unsafe fn TryMatchUpperToLowerThird(shuffle: *const u8) -> bool {
    // The vector now has 4 'active' bytes, select the top two.
    // And check they're shuffled to the lower half.
    let low_shuffle = ReadUnalignedValue_u16_u8_ptr(shuffle);
    let low_pattern = ReadUnalignedValue_u16_u8_ptr(TryMatchUpperToLowerThird_low_pattern_arr.p() as *const u8);
    low_shuffle == low_pattern
}

// The vector now has 4 'active' bytes, select the top two.
pub static TryMatchUpperToLowerThird_low_pattern_arr: rt::Const<[u8; 2]> = rt::Const::new([2, 3]);

// Try to match the fourth step in a upper-to-lower half shuffle.
pub unsafe fn TryMatchUpperToLowerFourth(shuffle: *const u8) -> bool { *shuffle.add(0) == 1 }

impl SimdShuffle {
    pub unsafe fn TryMatch8x16UpperToLowerReduce(
        shuffle1: *const u8,
        shuffle2: *const u8,
        shuffle3: *const u8,
        shuffle4: *const u8,
    ) -> bool {
        TryMatchUpperToLowerFirst(shuffle1)
            && TryMatchUpperToLowerSecond(shuffle2)
            && TryMatchUpperToLowerThird(shuffle3)
            && TryMatchUpperToLowerFourth(shuffle4)
    }

    pub unsafe fn TryMatch16x8UpperToLowerReduce(
        shuffle1: *const u8,
        shuffle2: *const u8,
        shuffle3: *const u8,
    ) -> bool {
        TryMatchUpperToLowerFirst(shuffle1)
            && TryMatchUpperToLowerSecond(shuffle2)
            && TryMatchUpperToLowerThird(shuffle3)
    }

    pub unsafe fn TryMatch32x4UpperToLowerReduce(shuffle1: *const u8, shuffle2: *const u8) -> bool {
        TryMatchUpperToLowerFirst(shuffle1) && TryMatchUpperToLowerSecond(shuffle2)
    }

    pub unsafe fn TryMatch32x4PairwiseReduce(shuffle1: *const u8, shuffle2: *const u8) -> bool {
        TryMatch32x4Pairwise(shuffle1) && TryMatch32x2Pairwise(shuffle2)
    }

    pub unsafe fn TryMatch64x2Reduce(shuffle64x2: *const u8) -> bool { *shuffle64x2.add(0) == 1 }

    pub unsafe fn PackShuffle4(shuffle: *mut u8) -> u8 {
        (*shuffle.add(0) & 3)
            | ((*shuffle.add(1) & 3) << 2)
            | ((*shuffle.add(2) & 3) << 4)
            | ((*shuffle.add(3) & 3) << 6)
    }

    pub unsafe fn PackBlend8(shuffle16x8: *const u8) -> u8 {
        let mut result: i8 = 0;
        for i in 0..8i32 {
            result |= (if *shuffle16x8.offset(i as isize) >= 8 { 1i32 } else { 0i32 }).wrapping_shl(i as u32) as i8;
        }
        result as u8
    }

    pub unsafe fn PackBlend4(shuffle32x4: *const u8) -> u8 {
        let mut result: i8 = 0;
        for i in 0..4i32 {
            result |= (if *shuffle32x4.offset(i as isize) >= 4 { 3i32 } else { 0i32 })
                .wrapping_shl(i.wrapping_mul(2) as u32) as i8;
        }
        result as u8
    }

    pub unsafe fn Pack4Lanes(shuffle: *const u8) -> i32 {
        let mut result: i32 = 0;
        let mut i: i32 = 3;
        while i >= 0 {
            result <<= 8;
            result |= *shuffle.offset(i as isize) as i32;
            i = i.wrapping_sub(1);
        }
        result
    }

    pub unsafe fn Pack16Lanes(dst: *mut u32, shuffle: *const u8) {
        for i in 0..4i32 {
            *dst.offset(i as isize) = Self::Pack4Lanes(shuffle.offset(i.wrapping_mul(4) as isize)) as u32;
        }
    }

    // static
    pub unsafe fn TryMatchVpshufd(shuffle32x8: *const u8, control: *mut u8) -> bool {
        *control = 0;
        for i in 0..4i32 {
            let mut mask: u8 = 0;
            if *shuffle32x8.offset(i as isize) < 4
                && (*shuffle32x8.offset(i.wrapping_add(4) as isize) as i32)
                    .wrapping_sub(*shuffle32x8.offset(i as isize) as i32)
                    == 4
            {
                mask = *shuffle32x8.offset(i as isize);
                *control |= (mask as i32).wrapping_shl(2i32.wrapping_mul(i) as u32) as u8;
                continue;
            }
            return false;
        }
        true
    }

    // static
    pub unsafe fn TryMatchShufps256(shuffle32x8: *const u8, control: *mut u8) -> bool {
        *control = 0;
        for i in 0..4i32 {
            // low 128-bits and high 128-bits should have the same shuffle order.
            if (*shuffle32x8.offset(i.wrapping_add(4) as isize) as i32)
                .wrapping_sub(*shuffle32x8.offset(i as isize) as i32)
                == 4
            {
                // [63:0]   bits select from SRC1,
                // [127:64] bits select from SRC2
                if (i < 2 && *shuffle32x8.offset(i as isize) < 4)
                    || (i >= 2 && *shuffle32x8.offset(i as isize) >= 8 && *shuffle32x8.offset(i as isize) < 12)
                {
                    *control |=
                        (*shuffle32x8.offset(i as isize) as i32 % 4).wrapping_shl(2i32.wrapping_mul(i) as u32) as u8;
                    continue;
                }
                return false;
            }
            return false;
        }
        true
    }
}

impl SimdSwizzle {
    pub unsafe fn AllInRangeOrTopBitSet(mut shuffle: array_u8_16) -> bool {
        all_of___wrap_iter_u8_ptr_Lambda(
            array_u8_16::begin(&raw mut shuffle),
            array_u8_16::end(&raw mut shuffle),
            SimdSwizzle_AllInRangeOrTopBitSet_Lambda { _empty: 0 },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdSwizzle_AllInRangeOrTopBitSet_Lambda {
    pub _empty: u8,
}

impl SimdSwizzle_AllInRangeOrTopBitSet_Lambda {
    #[inline]
    pub unsafe fn call_u8(this: *const Self, i: u8) -> bool { (i as i32) < kSimd128Size || (i & 0x80) != 0 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShuffleEntry_16_void {
    pub shuffle: [u8; 16],
    pub opcode: ArchOpcode,
    pub src0_needs_reg: bool,
    pub src1_needs_reg: bool,
    // If AVX is supported, this shuffle can use AVX's three-operand encoding,
    // so does not require same as first. We conservatively set this to false
    // (original behavior), and selectively enable for specific arch shuffles.
    pub no_same_as_first_if_avx: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShuffleEntry_32_void {
    pub shuffle: [u8; 32],
    pub opcode: ArchOpcode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffle {
    pub _empty: u8,
}

impl SimdShuffle {
    // is in the range [0 .. 15] (or [0 .. 31] if simd_size is kSimd256Size). Set
    // |inputs_equal| true if this is an explicit swizzle. Returns canonicalized
    // |shuffle|, |needs_swap|, and |is_swizzle|. If |needs_swap| is true, inputs
    // must be swapped. If |is_swizzle| is true, the second input can be ignored.
    #[inline]
    pub unsafe fn CanonicalizeShuffle_16_16(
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
            for i in 0..16i32 {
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
                    for i in 0..16i32 {
                        *shuffle.offset(i as isize) ^= 16;
                    }
                }
            }
        }
        if *is_swizzle {
            for i in 0..16i32 {
                *shuffle.offset(i as isize) &= (16i32 - 1) as u8;
            }
        }
    }

    // Tries to match a byte shuffle to a scalar splat operation. Returns the
    // index of the lane if successful. `LANES` is the number of lanes in the
    // input SIMD vector.
    #[inline]
    pub unsafe fn TryMatchSplat_16_16_16(shuffle: *const u8, index: *mut i32) -> bool {
        let kBytesPerLane: i32 = 16 / 16;
        let kShuffleLanes: i32 = 16 * 16 / 16;
        // Get the first lane's worth of bytes and check that indices start at a
        // lane boundary and are consecutive.
        let mut lane0 = rt::room!([u8; 1]);
        lane0[0] = *shuffle.add(0);
        if lane0[0] as i32 % kBytesPerLane != 0 {
            return false;
        }
        for i in 1..kBytesPerLane {
            *(&raw mut lane0 as *mut u8).offset(i as isize) = *shuffle.offset(i as isize);
            if *(&raw mut lane0 as *mut u8).offset(i as isize) as i32 != (lane0[0] as i32).wrapping_add(i) {
                return false;
            }
        }
        // Now check that the other lanes are identical to lane0.
        for i in 1..kShuffleLanes {
            for j in 0..kBytesPerLane {
                if *(&raw mut lane0 as *mut u8).offset(j as isize)
                    != *shuffle.offset(i.wrapping_mul(kBytesPerLane).wrapping_add(j) as isize)
                {
                    return false;
                }
            }
        }
        *index = lane0[0] as i32;
        true
    }

    #[inline]
    pub unsafe fn TryMatchSplat_2_16_16(shuffle: *const u8, index: *mut i32) -> bool {
        let kBytesPerLane: i32 = 16 / 2;
        let kShuffleLanes: i32 = 2 * 16 / 16;
        // Get the first lane's worth of bytes and check that indices start at a
        // lane boundary and are consecutive.
        rt::large!(lane0, [u8; 8]);
        (*lane0)[0] = *shuffle.add(0);
        if (*lane0)[0] as i32 % kBytesPerLane != 0 {
            return false;
        }
        for i in 1..kBytesPerLane {
            *(lane0 as *mut u8).offset(i as isize) = *shuffle.offset(i as isize);
            if *(lane0 as *mut u8).offset(i as isize) as i32 != ((*lane0)[0] as i32).wrapping_add(i) {
                return false;
            }
        }
        // Now check that the other lanes are identical to lane0.
        for i in 1..kShuffleLanes {
            for j in 0..kBytesPerLane {
                if *(lane0 as *mut u8).offset(j as isize)
                    != *shuffle.offset(i.wrapping_mul(kBytesPerLane).wrapping_add(j) as isize)
                {
                    return false;
                }
            }
        }
        *index = (*lane0)[0] as i32 / kBytesPerLane;
        true
    }

    #[inline]
    pub unsafe fn TryMatchSplat_4_16_16(shuffle: *const u8, index: *mut i32) -> bool {
        let kBytesPerLane: i32 = 16 / 4;
        let kShuffleLanes: i32 = 4 * 16 / 16;
        // Get the first lane's worth of bytes and check that indices start at a
        // lane boundary and are consecutive.
        let mut lane0 = rt::room!([u8; 4]);
        lane0[0] = *shuffle.add(0);
        if lane0[0] as i32 % kBytesPerLane != 0 {
            return false;
        }
        for i in 1..kBytesPerLane {
            *(&raw mut lane0 as *mut u8).offset(i as isize) = *shuffle.offset(i as isize);
            if *(&raw mut lane0 as *mut u8).offset(i as isize) as i32 != (lane0[0] as i32).wrapping_add(i) {
                return false;
            }
        }
        // Now check that the other lanes are identical to lane0.
        for i in 1..kShuffleLanes {
            for j in 0..kBytesPerLane {
                if *(&raw mut lane0 as *mut u8).offset(j as isize)
                    != *shuffle.offset(i.wrapping_mul(kBytesPerLane).wrapping_add(j) as isize)
                {
                    return false;
                }
            }
        }
        *index = lane0[0] as i32 / kBytesPerLane;
        true
    }

    #[inline]
    pub unsafe fn TryMatchSplat_8_16_16(shuffle: *const u8, index: *mut i32) -> bool {
        let kBytesPerLane: i32 = 16 / 8;
        let kShuffleLanes: i32 = 8 * 16 / 16;
        // Get the first lane's worth of bytes and check that indices start at a
        // lane boundary and are consecutive.
        let mut lane0 = rt::room!([u8; 2]);
        lane0[0] = *shuffle.add(0);
        if lane0[0] as i32 % kBytesPerLane != 0 {
            return false;
        }
        for i in 1..kBytesPerLane {
            *(&raw mut lane0 as *mut u8).offset(i as isize) = *shuffle.offset(i as isize);
            if *(&raw mut lane0 as *mut u8).offset(i as isize) as i32 != (lane0[0] as i32).wrapping_add(i) {
                return false;
            }
        }
        // Now check that the other lanes are identical to lane0.
        for i in 1..kShuffleLanes {
            for j in 0..kBytesPerLane {
                if *(&raw mut lane0 as *mut u8).offset(j as isize)
                    != *shuffle.offset(i.wrapping_mul(kBytesPerLane).wrapping_add(j) as isize)
                {
                    return false;
                }
            }
        }
        *index = lane0[0] as i32 / kBytesPerLane;
        true
    }
}

// For reverse canonical shuffles, the numeric 'size' prefix represents the
// chunk size being reversed, not the total size of the shuffle. The full
// 128-bit register is always shuffled.
pub type SimdShuffle_CanonicalShuffle = u8;
pub mod simd_shuffle_canonical_shuffle {
    pub const kUnknown: u8 = 0;
    pub const kIdentity: u8 = 1;
    pub const kS64x2Even: u8 = 2;
    pub const kS64x2Odd: u8 = 3;
    pub const kS64x2ReverseBytes: u8 = 4;
    pub const kS64x2Reverse: u8 = 5;
    pub const kS32x4Even: u8 = 6;
    pub const kS32x4Odd: u8 = 7;
    pub const kS32x4InterleaveLowHalves: u8 = 8;
    pub const kS32x4InterleaveHighHalves: u8 = 9;
    pub const kS32x4ReverseBytes: u8 = 10;
    pub const kS32x4Reverse: u8 = 11;
    pub const kS32x2Reverse: u8 = 12;
    pub const kS32x4TransposeEven: u8 = 13;
    pub const kS32x4TransposeOdd: u8 = 14;
    pub const kS16x8Even: u8 = 15;
    pub const kS16x8Odd: u8 = 16;
    pub const kS16x8InterleaveLowHalves: u8 = 17;
    pub const kS16x8InterleaveHighHalves: u8 = 18;
    pub const kS16x4InterleaveHighHalves: u8 = 19;
    pub const kS16x8ReverseBytes: u8 = 20;
    pub const kS16x8TransposeEven: u8 = 21;
    pub const kS16x8TransposeOdd: u8 = 22;
    pub const kS16x8TopBottomInterleave: u8 = 23;
    pub const kS16x4DeinterleaveEvenEven: u8 = 24;
    pub const kS16x4DeinterleaveOddEven: u8 = 25;
    pub const kS16x4DeinterleaveEvenOdd: u8 = 26;
    pub const kS16x4DeinterleaveOddOdd: u8 = 27;
    pub const kS16x4Reverse: u8 = 28;
    pub const kS16x2Reverse: u8 = 29;
    pub const kS16x4Even: u8 = 30;
    pub const kS16x4Odd: u8 = 31;
    pub const kS8x16Even: u8 = 32;
    pub const kS8x16Odd: u8 = 33;
    pub const kS8x16InterleaveLowHalves: u8 = 34;
    pub const kS8x16InterleaveHighHalves: u8 = 35;
    pub const kS8x8InterleaveHighHalves: u8 = 36;
    pub const kS8x16TransposeEven: u8 = 37;
    pub const kS8x16TransposeOdd: u8 = 38;
    pub const kS8x8Even: u8 = 39;
    pub const kS8x8Odd: u8 = 40;
    pub const kS8x8DeinterleaveEvenEven: u8 = 41;
    pub const kS8x8DeinterleaveOddEven: u8 = 42;
    pub const kS8x8DeinterleaveEvenOdd: u8 = 43;
    pub const kS8x8DeinterleaveOddOdd: u8 = 44;
    pub const kS8x4DeinterleaveEvenEvenEven: u8 = 45;
    pub const kS8x4DeinterleaveOddEvenEven: u8 = 46;
    pub const kS8x4DeinterleaveEvenOddEven: u8 = 47;
    pub const kS8x4DeinterleaveOddOddEven: u8 = 48;
    pub const kS8x4DeinterleaveEvenEvenOdd: u8 = 49;
    pub const kS8x4DeinterleaveOddEvenOdd: u8 = 50;
    pub const kS8x4DeinterleaveEvenOddOdd: u8 = 51;
    pub const kS8x4DeinterleaveOddOddOdd: u8 = 52;
}

// Shuffles that map to architecture-specific instruction sequences. These are
// matched very early, so we shouldn't include shuffles that match better in
// later tests, like 32x4 and 16x8 shuffles. In general, these patterns should
// map to either a single instruction, or be finer grained, such as zip/unzip
// or transpose patterns.
pub static SimdShuffle_arch_shuffles128: rt::Const<[ShuffleEntry_16_void; 17]> = rt::Const::new([
    ShuffleEntry_16_void {
        shuffle: [0, 1, 2, 3, 4, 5, 6, 7, 16, 17, 18, 19, 20, 21, 22, 23],
        opcode: kX64S64x2UnpackLow,
        src0_needs_reg: true,
        src1_needs_reg: true,
        no_same_as_first_if_avx: true,
    },
    ShuffleEntry_16_void {
        shuffle: [8, 9, 10, 11, 12, 13, 14, 15, 24, 25, 26, 27, 28, 29, 30, 31],
        opcode: kX64S64x2UnpackHigh,
        src0_needs_reg: true,
        src1_needs_reg: true,
        no_same_as_first_if_avx: true,
    },
    ShuffleEntry_16_void {
        shuffle: [0, 1, 2, 3, 16, 17, 18, 19, 4, 5, 6, 7, 20, 21, 22, 23],
        opcode: kX64S32x4UnpackLow,
        src0_needs_reg: true,
        src1_needs_reg: true,
        no_same_as_first_if_avx: true,
    },
    ShuffleEntry_16_void {
        shuffle: [8, 9, 10, 11, 24, 25, 26, 27, 12, 13, 14, 15, 28, 29, 30, 31],
        opcode: kX64S32x4UnpackHigh,
        src0_needs_reg: true,
        src1_needs_reg: true,
        no_same_as_first_if_avx: true,
    },
    ShuffleEntry_16_void {
        shuffle: [0, 1, 16, 17, 2, 3, 18, 19, 4, 5, 20, 21, 6, 7, 22, 23],
        opcode: kX64S16x8UnpackLow,
        src0_needs_reg: true,
        src1_needs_reg: true,
        no_same_as_first_if_avx: true,
    },
    ShuffleEntry_16_void {
        shuffle: [8, 9, 24, 25, 10, 11, 26, 27, 12, 13, 28, 29, 14, 15, 30, 31],
        opcode: kX64S16x8UnpackHigh,
        src0_needs_reg: true,
        src1_needs_reg: true,
        no_same_as_first_if_avx: true,
    },
    ShuffleEntry_16_void {
        shuffle: [0, 16, 1, 17, 2, 18, 3, 19, 4, 20, 5, 21, 6, 22, 7, 23],
        opcode: kX64S8x16UnpackLow,
        src0_needs_reg: true,
        src1_needs_reg: true,
        no_same_as_first_if_avx: true,
    },
    ShuffleEntry_16_void {
        shuffle: [8, 24, 9, 25, 10, 26, 11, 27, 12, 28, 13, 29, 14, 30, 15, 31],
        opcode: kX64S8x16UnpackHigh,
        src0_needs_reg: true,
        src1_needs_reg: true,
        no_same_as_first_if_avx: true,
    },
    ShuffleEntry_16_void {
        shuffle: [0, 1, 4, 5, 8, 9, 12, 13, 16, 17, 20, 21, 24, 25, 28, 29],
        opcode: kX64S16x8UnzipLow,
        src0_needs_reg: true,
        src1_needs_reg: true,
        no_same_as_first_if_avx: false,
    },
    ShuffleEntry_16_void {
        shuffle: [2, 3, 6, 7, 10, 11, 14, 15, 18, 19, 22, 23, 26, 27, 30, 31],
        opcode: kX64S16x8UnzipHigh,
        src0_needs_reg: true,
        src1_needs_reg: true,
        no_same_as_first_if_avx: false,
    },
    ShuffleEntry_16_void {
        shuffle: [0, 2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 22, 24, 26, 28, 30],
        opcode: kX64S8x16UnzipLow,
        src0_needs_reg: true,
        src1_needs_reg: true,
        no_same_as_first_if_avx: false,
    },
    ShuffleEntry_16_void {
        shuffle: [1, 3, 5, 7, 9, 11, 13, 15, 17, 19, 21, 23, 25, 27, 29, 31],
        opcode: kX64S8x16UnzipHigh,
        src0_needs_reg: true,
        src1_needs_reg: true,
        no_same_as_first_if_avx: false,
    },
    ShuffleEntry_16_void {
        shuffle: [0, 16, 2, 18, 4, 20, 6, 22, 8, 24, 10, 26, 12, 28, 14, 30],
        opcode: kX64S8x16TransposeLow,
        src0_needs_reg: true,
        src1_needs_reg: true,
        no_same_as_first_if_avx: false,
    },
    ShuffleEntry_16_void {
        shuffle: [1, 17, 3, 19, 5, 21, 7, 23, 9, 25, 11, 27, 13, 29, 15, 31],
        opcode: kX64S8x16TransposeHigh,
        src0_needs_reg: true,
        src1_needs_reg: true,
        no_same_as_first_if_avx: false,
    },
    ShuffleEntry_16_void {
        shuffle: [7, 6, 5, 4, 3, 2, 1, 0, 15, 14, 13, 12, 11, 10, 9, 8],
        opcode: kX64S8x8Reverse,
        src0_needs_reg: true,
        src1_needs_reg: true,
        no_same_as_first_if_avx: false,
    },
    ShuffleEntry_16_void {
        shuffle: [3, 2, 1, 0, 7, 6, 5, 4, 11, 10, 9, 8, 15, 14, 13, 12],
        opcode: kX64S8x4Reverse,
        src0_needs_reg: true,
        src1_needs_reg: true,
        no_same_as_first_if_avx: false,
    },
    ShuffleEntry_16_void {
        shuffle: [1, 0, 3, 2, 5, 4, 7, 6, 9, 8, 11, 10, 13, 12, 15, 14],
        opcode: kX64S8x2Reverse,
        src0_needs_reg: true,
        src1_needs_reg: true,
        no_same_as_first_if_avx: false,
    },
]);

pub static SimdShuffle_arch_shuffles256: rt::Const<[ShuffleEntry_32_void; 2]> = rt::Const::new([
    ShuffleEntry_32_void {
        shuffle: [
            0, 1, 2, 3, 32, 33, 34, 35, 4, 5, 6, 7, 36, 37, 38, 39, 16, 17, 18, 19, 48, 49, 50, 51, 20, 21, 22, 23, 52,
            53, 54, 55,
        ],
        opcode: kX64S32x8UnpackLow,
    },
    ShuffleEntry_32_void {
        shuffle: [
            8, 9, 10, 11, 40, 41, 42, 43, 12, 13, 14, 15, 44, 45, 46, 47, 24, 25, 26, 27, 56, 57, 58, 59, 28, 29, 30,
            31, 60, 61, 62, 63,
        ],
        opcode: kX64S32x8UnpackHigh,
    },
]);

impl SimdShuffle {
    #[inline]
    pub unsafe fn TryMatchArchShuffle_16(
        shuffle: *const u8,
        is_swizzle: bool,
        arch_shuffle: *mut *const ShuffleEntry_16_void,
    ) -> bool {
        let mask = if is_swizzle { 16i32 - 1 } else { 2i32 * 16 - 1 } as u8;
        let table: *const ShuffleEntry_16_void = SimdShuffle_arch_shuffles128.p() as *const ShuffleEntry_16_void;
        let num_entries: usize = size_of::<[i8; 17]>();
        for i in 0..num_entries {
            let entry: *const ShuffleEntry_16_void = table.add(i);
            let mut j: i32 = 0;
            while j < 16 {
                if (*(&raw const (*entry).shuffle as *const u8).offset(j as isize) & mask)
                    != (*shuffle.offset(j as isize) & mask)
                {
                    break;
                }
                j = j.wrapping_add(1);
            }
            if j == 16 {
                *arch_shuffle = entry;
                return true;
            }
        }
        false
    }

    #[inline]
    pub unsafe fn TryMatchArchShuffle_32(
        shuffle: *const u8,
        is_swizzle: bool,
        arch_shuffle: *mut *const ShuffleEntry_32_void,
    ) -> bool {
        let mask = if is_swizzle { 32i32 - 1 } else { 2i32 * 32 - 1 } as u8;
        let table: *const ShuffleEntry_32_void = SimdShuffle_arch_shuffles256.p() as *const ShuffleEntry_32_void;
        let num_entries: usize = size_of::<[i8; 2]>();
        for i in 0..num_entries {
            let entry: *const ShuffleEntry_32_void = table.add(i);
            let mut j: i32 = 0;
            while j < 32 {
                if (*(&raw const (*entry).shuffle as *const u8).offset(j as isize) & mask)
                    != (*shuffle.offset(j as isize) & mask)
                {
                    break;
                }
                j = j.wrapping_add(1);
            }
            if j == 32 {
                *arch_shuffle = entry;
                return true;
            }
        }
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdSwizzle {
    pub _empty: u8,
}
