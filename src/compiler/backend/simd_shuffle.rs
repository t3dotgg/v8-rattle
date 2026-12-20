// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/backend/simd-shuffle.cc, src/compiler/backend/simd-shuffle.h

use crate::lib::algorithm::{all_of_2, equal_wrap_iter};
use crate::lib::array::{array, array_53};
use crate::lib::iterator::{WrapIterU8Array, eq_wrap_iter_wrap_iter};
use crate::lib::optional::optional;
use crate::lib::type_traits::CallWithArgsAndArgs;
use crate::lib::utility::pair;
use crate::src::base::memory::read_unaligned_value_str;
use crate::src::common::globals::{SIMD128_SIZE, SIMD256_SIZE};
use crate::src::compiler::backend::instruction_codes::ArchOpcode;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShuffleEntry16 {
    pub shuffle: [u8; SIMD128_SIZE as usize],
    pub opcode: ArchOpcode,
    pub src0_needs_reg: bool,
    pub src1_needs_reg: bool,
    /// If AVX is supported, this shuffle can use AVX's three-operand encoding,
    /// so does not require same as first. We conservatively set this to false
    /// (original behavior), and selectively enable for specific arch shuffles.
    pub no_same_as_first_if_avx: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShuffleEntry32 {
    pub shuffle: [u8; SIMD256_SIZE as usize],
    pub opcode: ArchOpcode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffle {
    pub _empty: u8,
}

/// For reverse canonical shuffles, the numeric 'size' prefix represents the
/// chunk size being reversed, not the total size of the shuffle. The full
/// 128-bit register is always shuffled.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CanonicalShuffle {
    Unknown,
    Identity,
    S64x2Even,
    S64x2Odd,
    S64x2ReverseBytes,
    S64x2Reverse,
    S32x4Even,
    S32x4Odd,
    S32x4InterleaveLowHalves,
    S32x4InterleaveHighHalves,
    S32x4ReverseBytes,
    S32x4Reverse,
    S32x2Reverse,
    S32x4TransposeEven,
    S32x4TransposeOdd,
    S16x8Even,
    S16x8Odd,
    S16x8InterleaveLowHalves,
    S16x8InterleaveHighHalves,
    S16x4InterleaveHighHalves,
    S16x8ReverseBytes,
    S16x8TransposeEven,
    S16x8TransposeOdd,
    S16x8TopBottomInterleave,
    S16x4DeinterleaveEvenEven,
    S16x4DeinterleaveOddEven,
    S16x4DeinterleaveEvenOdd,
    S16x4DeinterleaveOddOdd,
    S16x4Reverse,
    S16x2Reverse,
    S16x4Even,
    S16x4Odd,
    S8x16Even,
    S8x16Odd,
    S8x16InterleaveLowHalves,
    S8x16InterleaveHighHalves,
    S8x8InterleaveHighHalves,
    S8x16TransposeEven,
    S8x16TransposeOdd,
    S8x8Even,
    S8x8Odd,
    S8x8DeinterleaveEvenEven,
    S8x8DeinterleaveOddEven,
    S8x8DeinterleaveEvenOdd,
    S8x8DeinterleaveOddOdd,
    S8x4DeinterleaveEvenEvenEven,
    S8x4DeinterleaveOddEvenEven,
    S8x4DeinterleaveEvenOddEven,
    S8x4DeinterleaveOddOddEven,
    S8x4DeinterleaveEvenEvenOdd,
    S8x4DeinterleaveOddEvenOdd,
    S8x4DeinterleaveEvenOddOdd,
    S8x4DeinterleaveOddOddOdd,
}

impl SimdShuffle {
    /// is in the range [0 .. 15] (or [0 .. 31] if simd_size is SIMD256_SIZE). Set
    /// |inputs_equal| true if this is an explicit swizzle. Returns canonicalized
    /// |shuffle|, |needs_swap|, and |is_swizzle|. If |needs_swap| is true, inputs
    /// must be swapped. If |is_swizzle| is true, the second input can be ignored.
    #[inline]
    pub unsafe fn canonicalize_shuffle<const SHUFFLE_SIZE: i32>(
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
            let mut src0_is_used = false;
            let mut src1_is_used = false;
            for i in 0..SHUFFLE_SIZE {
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
                    for i in 0..SHUFFLE_SIZE {
                        *shuffle.offset(i as isize) ^= 16;
                    }
                }
            }
        }
        if *is_swizzle {
            for i in 0..SHUFFLE_SIZE {
                *shuffle.offset(i as isize) &= (16i32 - 1) as u8;
            }
        }
    }

    /// Tries to match a byte shuffle to a scalar splat operation. Returns the
    /// index of the lane if successful. `LANES` is the number of lanes in the
    /// input SIMD vector.
    #[inline]
    pub unsafe fn try_match_splat<const LANES: i32, const N: usize>(shuffle: *const u8, index: *mut i32) -> bool {
        let bytes_per_lane: i32 = 16 / LANES;
        let shuffle_lanes: i32 = LANES * 16 / 16;
        // Get the first lane's worth of bytes and check that indices start at a
        // lane boundary and are consecutive.
        let mut lane0 = rt::room::<[u8; N]>();
        lane0[0] = *shuffle.add(0);
        if lane0[0] as i32 % bytes_per_lane != 0 {
            return false;
        }
        for i in 1..bytes_per_lane {
            *(&raw mut lane0 as *mut u8).offset(i as isize) = *shuffle.offset(i as isize);
            if *(&raw mut lane0 as *mut u8).offset(i as isize) as i32 != (lane0[0] as i32).wrapping_add(i) {
                return false;
            }
        }
        // Now check that the other lanes are identical to lane0.
        for i in 1..shuffle_lanes {
            for j in 0..bytes_per_lane {
                if *(&raw mut lane0 as *mut u8).offset(j as isize)
                    != *shuffle.offset(i.wrapping_mul(bytes_per_lane).wrapping_add(j) as isize)
                {
                    return false;
                }
            }
        }
        *index = lane0[0] as i32 / bytes_per_lane;
        true
    }

    #[inline]
    pub unsafe fn try_match_splat_16(shuffle: *const u8, index: *mut i32) -> bool {
        let bytes_per_lane: i32 = 16 / 16;
        let shuffle_lanes: i32 = 16 * 16 / 16;
        // Get the first lane's worth of bytes and check that indices start at a
        // lane boundary and are consecutive.
        let mut lane0 = rt::room!([u8; 1]);
        lane0[0] = *shuffle.add(0);
        if lane0[0] as i32 % bytes_per_lane != 0 {
            return false;
        }
        for i in 1..bytes_per_lane {
            *(&raw mut lane0 as *mut u8).offset(i as isize) = *shuffle.offset(i as isize);
            if *(&raw mut lane0 as *mut u8).offset(i as isize) as i32 != (lane0[0] as i32).wrapping_add(i) {
                return false;
            }
        }
        // Now check that the other lanes are identical to lane0.
        for i in 1..shuffle_lanes {
            for j in 0..bytes_per_lane {
                if *(&raw mut lane0 as *mut u8).offset(j as isize)
                    != *shuffle.offset(i.wrapping_mul(bytes_per_lane).wrapping_add(j) as isize)
                {
                    return false;
                }
            }
        }
        *index = lane0[0] as i32;
        true
    }

    #[inline]
    pub unsafe fn try_match_splat_2(shuffle: *const u8, index: *mut i32) -> bool {
        let bytes_per_lane: i32 = 16 / 2;
        let shuffle_lanes: i32 = 2 * 16 / 16;
        // Get the first lane's worth of bytes and check that indices start at a
        // lane boundary and are consecutive.
        rt::local!(lane0, [u8; 8]);
        (*lane0)[0] = *shuffle.add(0);
        if (*lane0)[0] as i32 % bytes_per_lane != 0 {
            return false;
        }
        for i in 1..bytes_per_lane {
            *(lane0 as *mut u8).offset(i as isize) = *shuffle.offset(i as isize);
            if *(lane0 as *mut u8).offset(i as isize) as i32 != ((*lane0)[0] as i32).wrapping_add(i) {
                return false;
            }
        }
        // Now check that the other lanes are identical to lane0.
        for i in 1..shuffle_lanes {
            for j in 0..bytes_per_lane {
                if *(lane0 as *mut u8).offset(j as isize)
                    != *shuffle.offset(i.wrapping_mul(bytes_per_lane).wrapping_add(j) as isize)
                {
                    return false;
                }
            }
        }
        *index = (*lane0)[0] as i32 / bytes_per_lane;
        true
    }
}

/// Shuffles that map to architecture-specific instruction sequences. These are
/// matched very early, so we shouldn't include shuffles that match better in
/// later tests, like 32x4 and 16x8 shuffles. In general, these patterns should
/// map to either a single instruction, or be finer grained, such as zip/unzip
/// or transpose patterns.
pub static ARCH_SHUFFLES128: rt::Const<[ShuffleEntry16; 17]> = rt::Const::new([
    ShuffleEntry16 {
        shuffle: [0, 1, 2, 3, 4, 5, 6, 7, 16, 17, 18, 19, 20, 21, 22, 23],
        opcode: ArchOpcode::X64S64x2UnpackLow,
        src0_needs_reg: true,
        src1_needs_reg: true,
        no_same_as_first_if_avx: true,
    },
    ShuffleEntry16 {
        shuffle: [8, 9, 10, 11, 12, 13, 14, 15, 24, 25, 26, 27, 28, 29, 30, 31],
        opcode: ArchOpcode::X64S64x2UnpackHigh,
        src0_needs_reg: true,
        src1_needs_reg: true,
        no_same_as_first_if_avx: true,
    },
    ShuffleEntry16 {
        shuffle: [0, 1, 2, 3, 16, 17, 18, 19, 4, 5, 6, 7, 20, 21, 22, 23],
        opcode: ArchOpcode::X64S32x4UnpackLow,
        src0_needs_reg: true,
        src1_needs_reg: true,
        no_same_as_first_if_avx: true,
    },
    ShuffleEntry16 {
        shuffle: [8, 9, 10, 11, 24, 25, 26, 27, 12, 13, 14, 15, 28, 29, 30, 31],
        opcode: ArchOpcode::X64S32x4UnpackHigh,
        src0_needs_reg: true,
        src1_needs_reg: true,
        no_same_as_first_if_avx: true,
    },
    ShuffleEntry16 {
        shuffle: [0, 1, 16, 17, 2, 3, 18, 19, 4, 5, 20, 21, 6, 7, 22, 23],
        opcode: ArchOpcode::X64S16x8UnpackLow,
        src0_needs_reg: true,
        src1_needs_reg: true,
        no_same_as_first_if_avx: true,
    },
    ShuffleEntry16 {
        shuffle: [8, 9, 24, 25, 10, 11, 26, 27, 12, 13, 28, 29, 14, 15, 30, 31],
        opcode: ArchOpcode::X64S16x8UnpackHigh,
        src0_needs_reg: true,
        src1_needs_reg: true,
        no_same_as_first_if_avx: true,
    },
    ShuffleEntry16 {
        shuffle: [0, 16, 1, 17, 2, 18, 3, 19, 4, 20, 5, 21, 6, 22, 7, 23],
        opcode: ArchOpcode::X64S8x16UnpackLow,
        src0_needs_reg: true,
        src1_needs_reg: true,
        no_same_as_first_if_avx: true,
    },
    ShuffleEntry16 {
        shuffle: [8, 24, 9, 25, 10, 26, 11, 27, 12, 28, 13, 29, 14, 30, 15, 31],
        opcode: ArchOpcode::X64S8x16UnpackHigh,
        src0_needs_reg: true,
        src1_needs_reg: true,
        no_same_as_first_if_avx: true,
    },
    ShuffleEntry16 {
        shuffle: [0, 1, 4, 5, 8, 9, 12, 13, 16, 17, 20, 21, 24, 25, 28, 29],
        opcode: ArchOpcode::X64S16x8UnzipLow,
        src0_needs_reg: true,
        src1_needs_reg: true,
        no_same_as_first_if_avx: false,
    },
    ShuffleEntry16 {
        shuffle: [2, 3, 6, 7, 10, 11, 14, 15, 18, 19, 22, 23, 26, 27, 30, 31],
        opcode: ArchOpcode::X64S16x8UnzipHigh,
        src0_needs_reg: true,
        src1_needs_reg: true,
        no_same_as_first_if_avx: false,
    },
    ShuffleEntry16 {
        shuffle: [0, 2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 22, 24, 26, 28, 30],
        opcode: ArchOpcode::X64S8x16UnzipLow,
        src0_needs_reg: true,
        src1_needs_reg: true,
        no_same_as_first_if_avx: false,
    },
    ShuffleEntry16 {
        shuffle: [1, 3, 5, 7, 9, 11, 13, 15, 17, 19, 21, 23, 25, 27, 29, 31],
        opcode: ArchOpcode::X64S8x16UnzipHigh,
        src0_needs_reg: true,
        src1_needs_reg: true,
        no_same_as_first_if_avx: false,
    },
    ShuffleEntry16 {
        shuffle: [0, 16, 2, 18, 4, 20, 6, 22, 8, 24, 10, 26, 12, 28, 14, 30],
        opcode: ArchOpcode::X64S8x16TransposeLow,
        src0_needs_reg: true,
        src1_needs_reg: true,
        no_same_as_first_if_avx: false,
    },
    ShuffleEntry16 {
        shuffle: [1, 17, 3, 19, 5, 21, 7, 23, 9, 25, 11, 27, 13, 29, 15, 31],
        opcode: ArchOpcode::X64S8x16TransposeHigh,
        src0_needs_reg: true,
        src1_needs_reg: true,
        no_same_as_first_if_avx: false,
    },
    ShuffleEntry16 {
        shuffle: [7, 6, 5, 4, 3, 2, 1, 0, 15, 14, 13, 12, 11, 10, 9, 8],
        opcode: ArchOpcode::X64S8x8Reverse,
        src0_needs_reg: true,
        src1_needs_reg: true,
        no_same_as_first_if_avx: false,
    },
    ShuffleEntry16 {
        shuffle: [3, 2, 1, 0, 7, 6, 5, 4, 11, 10, 9, 8, 15, 14, 13, 12],
        opcode: ArchOpcode::X64S8x4Reverse,
        src0_needs_reg: true,
        src1_needs_reg: true,
        no_same_as_first_if_avx: false,
    },
    ShuffleEntry16 {
        shuffle: [1, 0, 3, 2, 5, 4, 7, 6, 9, 8, 11, 10, 13, 12, 15, 14],
        opcode: ArchOpcode::X64S8x2Reverse,
        src0_needs_reg: true,
        src1_needs_reg: true,
        no_same_as_first_if_avx: false,
    },
]);

pub static ARCH_SHUFFLES256: rt::Const<[ShuffleEntry32; 2]> = rt::Const::new([
    ShuffleEntry32 {
        shuffle: [
            0, 1, 2, 3, 32, 33, 34, 35, 4, 5, 6, 7, 36, 37, 38, 39, 16, 17, 18, 19, 48, 49, 50, 51, 20, 21, 22, 23, 52,
            53, 54, 55,
        ],
        opcode: ArchOpcode::X64S32x8UnpackLow,
    },
    ShuffleEntry32 {
        shuffle: [
            8, 9, 10, 11, 40, 41, 42, 43, 12, 13, 14, 15, 44, 45, 46, 47, 24, 25, 26, 27, 56, 57, 58, 59, 28, 29, 30,
            31, 60, 61, 62, 63,
        ],
        opcode: ArchOpcode::X64S32x8UnpackHigh,
    },
]);

impl SimdShuffle {
    #[inline]
    pub unsafe fn try_match_arch_shuffle_16(
        shuffle: *const u8,
        is_swizzle: bool,
        arch_shuffle: *mut *const ShuffleEntry16,
    ) -> bool {
        let mask = if is_swizzle { 16i32 - 1 } else { 2i32 * 16 - 1 } as u8;
        let table = ARCH_SHUFFLES128.p() as *const ShuffleEntry16;
        let num_entries: usize = rt::len(ARCH_SHUFFLES128.p());
        for i in 0..num_entries {
            let entry = table.add(i);
            let mut j: i32 = 0;
            while j < 16 {
                if (*(&raw const (*entry).shuffle as *const u8).offset(j as isize) & mask)
                    != (*shuffle.offset(j as isize) & mask)
                {
                    break;
                }
                j += 1;
            }
            if j == 16 {
                *arch_shuffle = entry;
                return true;
            }
        }
        false
    }

    #[inline]
    pub unsafe fn try_match_arch_shuffle_32(
        shuffle: *const u8,
        is_swizzle: bool,
        arch_shuffle: *mut *const ShuffleEntry32,
    ) -> bool {
        let mask = if is_swizzle { 32i32 - 1 } else { 2i32 * 32 - 1 } as u8;
        let table = ARCH_SHUFFLES256.p() as *const ShuffleEntry32;
        let num_entries: usize = rt::len(ARCH_SHUFFLES256.p());
        for i in 0..num_entries {
            let entry = table.add(i);
            let mut j: i32 = 0;
            while j < 32 {
                if (*(&raw const (*entry).shuffle as *const u8).offset(j as isize) & mask)
                    != (*shuffle.offset(j as isize) & mask)
                {
                    break;
                }
                j += 1;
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

pub static CANONICAL_SHUFFLE_LIST: rt::Const<array_53> = rt::Const::new(array_53 {
    __elems: [
        pair::<array<u8, 16>, CanonicalShuffle> {
            first: array::<u8, 16> { __elems: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15] },
            second: CanonicalShuffle::Identity,
        },
        pair::<array<u8, 16>, CanonicalShuffle> {
            first: array::<u8, 16> { __elems: [0, 1, 2, 3, 4, 5, 6, 7, 255, 255, 255, 255, 255, 255, 255, 255] },
            second: CanonicalShuffle::Identity,
        },
        pair::<array<u8, 16>, CanonicalShuffle> {
            first: array::<u8, 16> { __elems: [0, 1, 2, 3, 4, 5, 6, 7, 16, 17, 18, 19, 20, 21, 22, 23] },
            second: CanonicalShuffle::S64x2Even,
        },
        pair::<array<u8, 16>, CanonicalShuffle> {
            first: array::<u8, 16> { __elems: [8, 9, 10, 11, 12, 13, 14, 15, 24, 25, 26, 27, 28, 29, 30, 31] },
            second: CanonicalShuffle::S64x2Odd,
        },
        pair::<array<u8, 16>, CanonicalShuffle> {
            first: array::<u8, 16> { __elems: [8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7] },
            second: CanonicalShuffle::S64x2Reverse,
        },
        pair::<array<u8, 16>, CanonicalShuffle> {
            first: array::<u8, 16> { __elems: [0, 1, 2, 3, 8, 9, 10, 11, 16, 17, 18, 19, 24, 25, 26, 27] },
            second: CanonicalShuffle::S32x4Even,
        },
        pair::<array<u8, 16>, CanonicalShuffle> {
            first: array::<u8, 16> { __elems: [4, 5, 6, 7, 12, 13, 14, 15, 20, 21, 22, 23, 28, 29, 30, 31] },
            second: CanonicalShuffle::S32x4Odd,
        },
        pair::<array<u8, 16>, CanonicalShuffle> {
            first: array::<u8, 16> { __elems: [0, 1, 2, 3, 16, 17, 18, 19, 4, 5, 6, 7, 20, 21, 22, 23] },
            second: CanonicalShuffle::S32x4InterleaveLowHalves,
        },
        pair::<array<u8, 16>, CanonicalShuffle> {
            first: array::<u8, 16> { __elems: [8, 9, 10, 11, 24, 25, 26, 27, 12, 13, 14, 15, 28, 29, 30, 31] },
            second: CanonicalShuffle::S32x4InterleaveHighHalves,
        },
        pair::<array<u8, 16>, CanonicalShuffle> {
            first: array::<u8, 16> { __elems: [12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3] },
            second: CanonicalShuffle::S32x4Reverse,
        },
        pair::<array<u8, 16>, CanonicalShuffle> {
            first: array::<u8, 16> { __elems: [0, 1, 2, 3, 16, 17, 18, 19, 8, 9, 10, 11, 24, 25, 26, 27] },
            second: CanonicalShuffle::S32x4TransposeEven,
        },
        pair::<array<u8, 16>, CanonicalShuffle> {
            first: array::<u8, 16> { __elems: [4, 5, 6, 7, 20, 21, 22, 23, 12, 13, 14, 15, 28, 29, 30, 31] },
            second: CanonicalShuffle::S32x4TransposeOdd,
        },
        pair::<array<u8, 16>, CanonicalShuffle> {
            first: array::<u8, 16> { __elems: [4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11] },
            second: CanonicalShuffle::S32x2Reverse,
        },
        pair::<array<u8, 16>, CanonicalShuffle> {
            first: array::<u8, 16> { __elems: [0, 1, 4, 5, 16, 17, 20, 21, 255, 255, 255, 255, 255, 255, 255, 255] },
            second: CanonicalShuffle::S16x4Even,
        },
        pair::<array<u8, 16>, CanonicalShuffle> {
            first: array::<u8, 16> { __elems: [2, 3, 6, 7, 18, 19, 22, 23, 255, 255, 255, 255, 255, 255, 255, 255] },
            second: CanonicalShuffle::S16x4Odd,
        },
        pair::<array<u8, 16>, CanonicalShuffle> {
            first: array::<u8, 16> { __elems: [0, 1, 4, 5, 8, 9, 12, 13, 16, 17, 20, 21, 24, 25, 28, 29] },
            second: CanonicalShuffle::S16x8Even,
        },
        pair::<array<u8, 16>, CanonicalShuffle> {
            first: array::<u8, 16> { __elems: [2, 3, 6, 7, 10, 11, 14, 15, 18, 19, 22, 23, 26, 27, 30, 31] },
            second: CanonicalShuffle::S16x8Odd,
        },
        pair::<array<u8, 16>, CanonicalShuffle> {
            first: array::<u8, 16> { __elems: [0, 1, 16, 17, 2, 3, 18, 19, 4, 5, 20, 21, 6, 7, 22, 23] },
            second: CanonicalShuffle::S16x8InterleaveLowHalves,
        },
        pair::<array<u8, 16>, CanonicalShuffle> {
            first: array::<u8, 16> { __elems: [4, 5, 20, 21, 6, 7, 22, 23, 255, 255, 255, 255, 255, 255, 255, 255] },
            second: CanonicalShuffle::S16x4InterleaveHighHalves,
        },
        pair::<array<u8, 16>, CanonicalShuffle> {
            first: array::<u8, 16> { __elems: [8, 9, 24, 25, 10, 11, 26, 27, 12, 13, 28, 29, 14, 15, 30, 31] },
            second: CanonicalShuffle::S16x8InterleaveHighHalves,
        },
        pair::<array<u8, 16>, CanonicalShuffle> {
            first: array::<u8, 16> { __elems: [0, 1, 16, 17, 4, 5, 20, 21, 8, 9, 24, 25, 12, 13, 28, 29] },
            second: CanonicalShuffle::S16x8TransposeEven,
        },
        pair::<array<u8, 16>, CanonicalShuffle> {
            first: array::<u8, 16> { __elems: [2, 3, 18, 19, 6, 7, 22, 23, 10, 11, 26, 27, 14, 15, 30, 31] },
            second: CanonicalShuffle::S16x8TransposeOdd,
        },
        pair::<array<u8, 16>, CanonicalShuffle> {
            first: array::<u8, 16> { __elems: [0, 1, 8, 9, 2, 3, 10, 11, 4, 5, 12, 13, 6, 7, 14, 15] },
            second: CanonicalShuffle::S16x8TopBottomInterleave,
        },
        pair::<array<u8, 16>, CanonicalShuffle> {
            first: array::<u8, 16> { __elems: [2, 3, 0, 1, 6, 7, 4, 5, 10, 11, 8, 9, 14, 15, 12, 13] },
            second: CanonicalShuffle::S16x2Reverse,
        },
        pair::<array<u8, 16>, CanonicalShuffle> {
            first: array::<u8, 16> { __elems: [6, 7, 4, 5, 2, 3, 0, 1, 14, 15, 12, 13, 10, 11, 8, 9] },
            second: CanonicalShuffle::S16x4Reverse,
        },
        pair::<array<u8, 16>, CanonicalShuffle> {
            first: array::<u8, 16> { __elems: [7, 6, 5, 4, 3, 2, 1, 0, 15, 14, 13, 12, 11, 10, 9, 8] },
            second: CanonicalShuffle::S64x2ReverseBytes,
        },
        pair::<array<u8, 16>, CanonicalShuffle> {
            first: array::<u8, 16> { __elems: [3, 2, 1, 0, 7, 6, 5, 4, 11, 10, 9, 8, 15, 14, 13, 12] },
            second: CanonicalShuffle::S32x4ReverseBytes,
        },
        pair::<array<u8, 16>, CanonicalShuffle> {
            first: array::<u8, 16> { __elems: [1, 0, 3, 2, 5, 4, 7, 6, 9, 8, 11, 10, 13, 12, 15, 14] },
            second: CanonicalShuffle::S16x8ReverseBytes,
        },
        pair::<array<u8, 16>, CanonicalShuffle> {
            first: array::<u8, 16> { __elems: [0, 16, 1, 17, 2, 18, 3, 19, 4, 20, 5, 21, 6, 22, 7, 23] },
            second: CanonicalShuffle::S8x16InterleaveLowHalves,
        },
        pair::<array<u8, 16>, CanonicalShuffle> {
            first: array::<u8, 16> { __elems: [4, 20, 5, 21, 6, 22, 7, 23, 255, 255, 255, 255, 255, 255, 255, 255] },
            second: CanonicalShuffle::S8x8InterleaveHighHalves,
        },
        pair::<array<u8, 16>, CanonicalShuffle> {
            first: array::<u8, 16> { __elems: [8, 24, 9, 25, 10, 26, 11, 27, 12, 28, 13, 29, 14, 30, 15, 31] },
            second: CanonicalShuffle::S8x16InterleaveHighHalves,
        },
        pair::<array<u8, 16>, CanonicalShuffle> {
            first: array::<u8, 16> { __elems: [0, 2, 4, 6, 16, 18, 20, 22, 255, 255, 255, 255, 255, 255, 255, 255] },
            second: CanonicalShuffle::S8x8Even,
        },
        pair::<array<u8, 16>, CanonicalShuffle> {
            first: array::<u8, 16> { __elems: [1, 3, 5, 7, 17, 19, 21, 23, 255, 255, 255, 255, 255, 255, 255, 255] },
            second: CanonicalShuffle::S8x8Odd,
        },
        pair::<array<u8, 16>, CanonicalShuffle> {
            first: array::<u8, 16> { __elems: [0, 2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 22, 24, 26, 28, 30] },
            second: CanonicalShuffle::S8x16Even,
        },
        pair::<array<u8, 16>, CanonicalShuffle> {
            first: array::<u8, 16> { __elems: [1, 3, 5, 7, 9, 11, 13, 15, 17, 19, 21, 23, 25, 27, 29, 31] },
            second: CanonicalShuffle::S8x16Odd,
        },
        pair::<array<u8, 16>, CanonicalShuffle> {
            first: array::<u8, 16> { __elems: [0, 16, 2, 18, 4, 20, 6, 22, 8, 24, 10, 26, 12, 28, 14, 30] },
            second: CanonicalShuffle::S8x16TransposeEven,
        },
        pair::<array<u8, 16>, CanonicalShuffle> {
            first: array::<u8, 16> { __elems: [1, 17, 3, 19, 5, 21, 7, 23, 9, 25, 11, 27, 13, 29, 15, 31] },
            second: CanonicalShuffle::S8x16TransposeOdd,
        },
        pair::<array<u8, 16>, CanonicalShuffle> {
            first: array::<u8, 16> { __elems: [0, 4, 8, 12, 16, 20, 24, 28, 255, 255, 255, 255, 255, 255, 255, 255] },
            second: CanonicalShuffle::S8x8DeinterleaveEvenEven,
        },
        pair::<array<u8, 16>, CanonicalShuffle> {
            first: array::<u8, 16> { __elems: [1, 5, 9, 13, 17, 21, 25, 29, 255, 255, 255, 255, 255, 255, 255, 255] },
            second: CanonicalShuffle::S8x8DeinterleaveOddEven,
        },
        pair::<array<u8, 16>, CanonicalShuffle> {
            first: array::<u8, 16> { __elems: [2, 6, 10, 14, 18, 22, 26, 30, 255, 255, 255, 255, 255, 255, 255, 255] },
            second: CanonicalShuffle::S8x8DeinterleaveEvenOdd,
        },
        pair::<array<u8, 16>, CanonicalShuffle> {
            first: array::<u8, 16> { __elems: [3, 7, 11, 15, 19, 23, 27, 31, 255, 255, 255, 255, 255, 255, 255, 255] },
            second: CanonicalShuffle::S8x8DeinterleaveOddOdd,
        },
        pair::<array<u8, 16>, CanonicalShuffle> {
            first: array::<u8, 16> { __elems: [0, 1, 8, 9, 16, 17, 24, 25, 255, 255, 255, 255, 255, 255, 255, 255] },
            second: CanonicalShuffle::S16x4DeinterleaveEvenEven,
        },
        pair::<array<u8, 16>, CanonicalShuffle> {
            first: array::<u8, 16> { __elems: [2, 3, 10, 11, 18, 19, 26, 27, 255, 255, 255, 255, 255, 255, 255, 255] },
            second: CanonicalShuffle::S16x4DeinterleaveOddEven,
        },
        pair::<array<u8, 16>, CanonicalShuffle> {
            first: array::<u8, 16> { __elems: [4, 5, 12, 13, 20, 21, 28, 29, 255, 255, 255, 255, 255, 255, 255, 255] },
            second: CanonicalShuffle::S16x4DeinterleaveEvenOdd,
        },
        pair::<array<u8, 16>, CanonicalShuffle> {
            first: array::<u8, 16> { __elems: [6, 7, 14, 15, 22, 23, 30, 31, 255, 255, 255, 255, 255, 255, 255, 255] },
            second: CanonicalShuffle::S16x4DeinterleaveOddOdd,
        },
        pair::<array<u8, 16>, CanonicalShuffle> {
            first: array::<u8, 16> {
                __elems: [0, 8, 16, 24, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
            },
            second: CanonicalShuffle::S8x4DeinterleaveEvenEvenEven,
        },
        pair::<array<u8, 16>, CanonicalShuffle> {
            first: array::<u8, 16> {
                __elems: [1, 9, 17, 25, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
            },
            second: CanonicalShuffle::S8x4DeinterleaveOddEvenEven,
        },
        pair::<array<u8, 16>, CanonicalShuffle> {
            first: array::<u8, 16> {
                __elems: [2, 10, 18, 26, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
            },
            second: CanonicalShuffle::S8x4DeinterleaveEvenOddEven,
        },
        pair::<array<u8, 16>, CanonicalShuffle> {
            first: array::<u8, 16> {
                __elems: [3, 11, 19, 27, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
            },
            second: CanonicalShuffle::S8x4DeinterleaveOddOddEven,
        },
        pair::<array<u8, 16>, CanonicalShuffle> {
            first: array::<u8, 16> {
                __elems: [4, 12, 20, 28, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
            },
            second: CanonicalShuffle::S8x4DeinterleaveEvenEvenOdd,
        },
        pair::<array<u8, 16>, CanonicalShuffle> {
            first: array::<u8, 16> {
                __elems: [5, 13, 21, 29, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
            },
            second: CanonicalShuffle::S8x4DeinterleaveOddEvenOdd,
        },
        pair::<array<u8, 16>, CanonicalShuffle> {
            first: array::<u8, 16> {
                __elems: [6, 14, 22, 30, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
            },
            second: CanonicalShuffle::S8x4DeinterleaveEvenOddOdd,
        },
        pair::<array<u8, 16>, CanonicalShuffle> {
            first: array::<u8, 16> {
                __elems: [7, 15, 23, 31, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
            },
            second: CanonicalShuffle::S8x4DeinterleaveOddOddOdd,
        },
    ],
});

/// A single matcher for both full- and half-size shuffles, where the half-size
/// only shuffles are padded with the sentinel value. Half-size shuffles
/// only match the first half of each shuffle pattern.
pub unsafe fn try_match_canonical_impl<const N: usize, const M: isize>(
    shuffle: *const array<u8, N>,
) -> CanonicalShuffle {
    let mut begin = array_53::begin(CANONICAL_SHUFFLE_LIST.p());
    let end = array_53::end(CANONICAL_SHUFFLE_LIST.p());
    while !eq_wrap_iter_wrap_iter(begin, end) {
        let parts = begin.deref();
        let lanes = &raw const (*parts).first;
        let canonical = &raw const (*parts).second;
        if equal_wrap_iter(array::begin(lanes), array::begin(lanes).add(M), array::begin(shuffle)) {
            return *canonical;
        }
        WrapIterU8Array::inc(&raw mut begin);
    }
    CanonicalShuffle::Unknown
}

impl SimdShuffle {
    /// Matches a CanonicalShuffle to a byte mask
    pub unsafe fn try_get_canonical_mask(canonical: CanonicalShuffle) -> optional<array<u8, 16>> {
        let mut begin = array_53::begin(CANONICAL_SHUFFLE_LIST.p());
        let end = array_53::end(CANONICAL_SHUFFLE_LIST.p());
        while !eq_wrap_iter_wrap_iter(begin, end) {
            let parts = begin.deref();
            let mask = &raw const (*parts).first;
            let kind = &raw const (*parts).second;
            if *kind == canonical {
                return optional::from_value_2(*mask);
            }
            WrapIterU8Array::inc(&raw mut begin);
        }
        optional::new()
    }

    pub unsafe fn try_match_canonical(shuffle: *const array<u8, 16>) -> CanonicalShuffle {
        try_match_canonical_impl::<_, 16>(shuffle)
    }

    pub unsafe fn try_match_canonical_2(shuffle: *const array<u8, 8>) -> CanonicalShuffle {
        try_match_canonical_impl::<_, 8>(shuffle)
    }

    pub unsafe fn try_match_canonical_3(shuffle: *const array<u8, 4>) -> CanonicalShuffle {
        try_match_canonical_impl::<_, 4>(shuffle)
    }

    /// Tries to match an 8x16 byte shuffle to the identity shuffle, which is
    /// [0 1 ... 15]. This should be called after canonicalizing the shuffle, so
    /// the second identity shuffle, [16 17 .. 31] is converted to the first one.
    pub unsafe fn try_match_identity(shuffle: *const u8) -> bool {
        for i in 0..SIMD128_SIZE {
            if *shuffle.offset(i as isize) as i32 != i {
                return false;
            }
        }
        true
    }

    /// Tries to match a 32x4 rotate, only makes sense if the inputs are equal
    /// (is_swizzle). A rotation is a shuffle like [1, 2, 3, 0]. This will always
    /// match a Concat, but can have better codegen.
    pub unsafe fn try_match32x4_rotate(shuffle: *const u8, shuffle32x4: *mut u8, is_swizzle: bool) -> bool {
        let mut offset: u8 = 0;
        let is_concat = Self::try_match_concat(shuffle, &raw mut offset);
        rt::dcheck!(offset != 0); // 0 is identity, it should not be matched.
        // Since we already have a concat shuffle, we know that the indices goes from:
        // [ offset, ..., 15, 0, ... ], it suffices to check that the offset points
        // to the low byte of a 32x4 element.
        if !is_concat || !is_swizzle || offset as i32 % 4 != 0 {
            return false;
        }
        let offset_32 = (offset as i32 / 4) as u8;
        for i in 0..4i32 {
            *shuffle32x4.offset(i as isize) = ((offset_32 as i32 + i) % 4) as u8;
        }
        true
    }

    /// Tries to match a 32x4 reverse shuffle: [3, 2, 1, 0].
    pub unsafe fn try_match32x4_reverse(shuffle32x4: *const u8) -> bool {
        *shuffle32x4.add(0) == 3 && *shuffle32x4.add(1) == 2 && *shuffle32x4.add(2) == 1 && *shuffle32x4.add(3) == 0
    }

    /// Tries to match a one lane copy of 4x32.
    pub unsafe fn try_match32x4_one_lane_swizzle(shuffle32x4: *const u8, from_lane: *mut u8, to_lane: *mut u8) -> bool {
        let mut pattern_idx: u32 = 0;
        let shuffle = read_unaligned_value_str::<u32>(shuffle32x4);
        for from in 0..4u32 {
            for to in 0..4u32 {
                if from == to {
                    continue;
                }
                if shuffle == *(TRY_MATCH32X4_ONE_LANE_SWIZZLE_PATTERNS.p() as *const u32).offset(pattern_idx as isize)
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

pub static TRY_MATCH32X4_ONE_LANE_SWIZZLE_PATTERNS: rt::Const<[u32; 12]> = rt::Const::new([
    0x03020000, 0x03000100, 0x00020100, 0x03020101, 0x03010100, 0x01020100, 0x03020102, 0x03020200, 0x02020100,
    0x03020103, 0x03020300, 0x03030100,
]);

impl SimdShuffle {
    /// Tries to match an 8x16 byte shuffle to an equivalent 64x2 shuffle. If
    /// successful, it writes the 64x2 shuffle word indices. E.g.
    /// [8 9 10 11 12 13 14 15 0 1 2 3 4 5 6 7] == [1 0]
    pub unsafe fn try_match64x2_shuffle(shuffle: *const u8, shuffle64x2: *mut u8) -> bool {
        for i in 0..2u32 {
            let element = read_unaligned_value_str::<usize>(shuffle.offset((i * 8) as isize));
            for j in 0..4u32 {
                let pattern = read_unaligned_value_str::<usize>(array::data(array::<array<u8, 8>, 4>::index(
                    ELEMENT_PATTERNS.p(),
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

pub static ELEMENT_PATTERNS: rt::Const<array<array<u8, 8>, 4>> = rt::Const::new(array::<array<u8, 8>, 4> {
    __elems: [
        array::<u8, 8> { __elems: [0, 1, 2, 3, 4, 5, 6, 7] },
        array::<u8, 8> { __elems: [8, 9, 10, 11, 12, 13, 14, 15] },
        array::<u8, 8> { __elems: [16, 17, 18, 19, 20, 21, 22, 23] },
        array::<u8, 8> { __elems: [24, 25, 26, 27, 28, 29, 30, 31] },
    ],
});

pub unsafe fn match_helper<const LANES: i32, const LANE_BYTES: i32>(input: *const u8, output: *mut u8) -> bool {
    for i in 0..LANES {
        if *input.offset(i.wrapping_mul(LANE_BYTES) as isize) as i32 % LANE_BYTES != 0 {
            return false;
        }
        for j in 1..LANE_BYTES {
            if *input.offset(i.wrapping_mul(LANE_BYTES).wrapping_add(j) as isize) as i32
                - *input.offset(i.wrapping_mul(LANE_BYTES).wrapping_add(j).wrapping_sub(1) as isize) as i32
                != 1
            {
                return false;
            }
        }
        *output.offset(i as isize) = (*input.offset(i.wrapping_mul(LANE_BYTES) as isize) as i32 / LANE_BYTES) as u8;
    }
    true
}

impl SimdShuffle {
    /// Tries to match an 8x8 byte shuffle to an equivalent 64x1 shuffle. If
    /// successful, it writes the 64x1 shuffle word indices. E.g.
    /// [8 9 10 11 12 13 14 15] == [1]
    pub unsafe fn try_match64x1_shuffle(shuffle: *const u8, shuffle64x1: *mut u8) -> bool {
        match_helper::<1, 8>(shuffle, shuffle64x1)
    }

    /// Tries to match an 8x4 byte shuffle to an equivalent 32x1 shuffle. If
    /// successful, it writes the 32x1 shuffle word indices. E.g.
    /// [8 9 10 11] == [2]
    pub unsafe fn try_match32x1_shuffle(shuffle: *const u8, shuffle32x1: *mut u8) -> bool {
        match_helper::<1, 4>(shuffle, shuffle32x1)
    }

    /// Tries to match an 8x8 byte shuffle to an equivalent 32x2 shuffle. If
    /// successful, it writes the 32x2 shuffle word indices. E.g.
    /// [0 1 2 3 8 9 10 11] == [0 2]
    pub unsafe fn try_match32x2_shuffle(shuffle: *const u8, shuffle32x2: *mut u8) -> bool {
        match_helper::<2, 4>(shuffle, shuffle32x2)
    }

    /// Tries to match an 8x16 byte shuffle to an equivalent 32x4 shuffle. If
    /// successful, it writes the 32x4 shuffle word indices. E.g.
    /// [0 1 2 3 8 9 10 11 4 5 6 7 12 13 14 15] == [0 2 1 3]
    pub unsafe fn try_match32x4_shuffle(shuffle: *const u8, shuffle32x4: *mut u8) -> bool {
        match_helper::<4, 4>(shuffle, shuffle32x4)
    }

    /// Tries to match an 8x32 byte shuffle to an equivalent 32x8 shuffle. If
    /// successful, it writes the 32x8 shuffle word indices. E.g.
    /// [0 1 2 3 8 9 10 11 4 5 6 7 12 13 14 15 16 17 18 19 24 25 26 27 20 21 22 23
    ///  28 29 30 31 == [0 2 1 3 4 6 5 7]
    pub unsafe fn try_match32x8_shuffle(shuffle: *const u8, shuffle32x8: *mut u8) -> bool {
        match_helper::<8, 4>(shuffle, shuffle32x8)
    }

    /// Tries to match an 8x2 byte shuffle to an equivalent 16x1 shuffle. If
    /// successful, it writes the 16x1 shuffle word indices. E.g.
    /// [8 9] == [4]
    pub unsafe fn try_match16x1_shuffle(shuffle: *const u8, shuffle16x1: *mut u8) -> bool {
        match_helper::<1, 2>(shuffle, shuffle16x1)
    }

    /// Tries to match an 8x4 byte shuffle to an equivalent 16x2 shuffle. If
    /// successful, it writes the 16x2 shuffle word indices. E.g.
    /// [0 1 8 9] == [0 4]
    pub unsafe fn try_match16x2_shuffle(shuffle: *const u8, shuffle16x2: *mut u8) -> bool {
        match_helper::<2, 2>(shuffle, shuffle16x2)
    }

    /// Tries to match an 8x8 byte shuffle to an equivalent 16x4 shuffle. If
    /// successful, it writes the 16x4 shuffle word indices. E.g.
    /// [0 1 8 9 2 3 10 11] == [0 4 1 5]
    pub unsafe fn try_match16x4_shuffle(shuffle: *const u8, shuffle16x4: *mut u8) -> bool {
        match_helper::<4, 2>(shuffle, shuffle16x4)
    }

    /// Tries to match an 8x16 byte shuffle to an equivalent 16x8 shuffle. If
    /// successful, it writes the 16x8 shuffle word indices. E.g.
    /// [0 1 8 9 2 3 10 11 4 5 12 13 6 7 14 15] == [0 4 1 5 2 6 3 7]
    pub unsafe fn try_match16x8_shuffle(shuffle: *const u8, shuffle16x8: *mut u8) -> bool {
        match_helper::<8, 2>(shuffle, shuffle16x8)
    }

    /// Tries to match a byte shuffle to a concatenate operation, formed by taking
    /// 16 bytes from the 32 byte concatenation of the inputs.  If successful, it
    /// writes the byte offset. E.g. [4 5 6 7 .. 16 17 18 19] concatenates both
    /// source vectors with offset 4. The shuffle should be canonicalized.
    pub unsafe fn try_match_concat(shuffle: *const u8, offset: *mut u8) -> bool {
        // Don't match the identity shuffle (e.g. [0 1 2 ... 15]).
        let start = *shuffle.add(0);
        if start == 0 {
            return false;
        }
        rt::dcheck!(SIMD128_SIZE > start as i32); // The shuffle should be canonicalized.
        // A concatenation is a series of consecutive indices, with at most one jump
        // in the middle from the last lane to the first.
        for i in 1..SIMD128_SIZE {
            if *shuffle.offset(i as isize) as i32 != *shuffle.offset((i - 1) as isize) as i32 + 1 {
                if *shuffle.offset((i - 1) as isize) != 15 {
                    return false;
                }
                if *shuffle.offset(i as isize) as i32 % SIMD128_SIZE != 0 {
                    return false;
                }
            }
        }
        *offset = start;
        true
    }

    /// Tries to match a byte shuffle to a blend operation, which is a shuffle
    /// where no lanes change position. E.g. [0 9 2 11 .. 14 31] interleaves the
    /// even lanes of the first source with the odd lanes of the second.  The
    /// shuffle should be canonicalized.
    pub unsafe fn try_match_blend(shuffle: *const u8) -> bool {
        for i in 0..16i32 {
            if (*shuffle.offset(i as isize) & 0xF) as i32 != i {
                return false;
            }
        }
        true
    }

    /// Tries to match a byte shuffle to a packed byte to dword zero extend
    /// operation. E.g. [8 x x x 9 x x x 10 x x x 11 x x x ] (x is arbitrary value
    /// large than 15). The shuffle should be canonicalized. Its second input
    /// should be zero.
    pub unsafe fn try_match_byte_to_dword_zero_extend(shuffle: *const u8) -> bool {
        for i in 0..16i32 {
            if i % 4 != 0 && *shuffle.offset(i as isize) < 16 {
                return false;
            }
            if i % 4 == 0
                && (*shuffle.offset(i as isize) > 15
                    || *shuffle.offset(i as isize) as i32 != *shuffle.add(0) as i32 + i / 4)
            {
                return false;
            }
        }
        true
    }
}

/// Try to match the first step in a 32x4 pairwise shuffle.
pub unsafe fn try_match32x4_pairwise(shuffle: *const u8) -> bool {
    // Pattern to select 32-bit element 1.
    // And we'll check that element 1 is shuffled into element 0.
    let low_shuffle = read_unaligned_value_str::<u32>(shuffle);
    // Pattern to select 32-bit element 3.
    // And we'll check that element 3 is shuffled into element 2.
    let high_shuffle = read_unaligned_value_str::<u32>(shuffle.add(8));
    let low_pattern = read_unaligned_value_str::<u32>(LOW_PATTERN_ARR.p() as *const u8);
    let high_pattern = read_unaligned_value_str::<u32>(HIGH_PATTERN_ARR.p() as *const u8);
    low_shuffle == low_pattern && high_shuffle == high_pattern
}

/// Pattern to select 32-bit element 1.
pub static LOW_PATTERN_ARR: rt::Const<[u8; 4]> = rt::Const::new([4, 5, 6, 7]);

/// Pattern to select 32-bit element 3.
pub static HIGH_PATTERN_ARR: rt::Const<[u8; 4]> = rt::Const::new([12, 13, 14, 15]);

/// Try to match the final step in a 32x4, now 32x2, pairwise shuffle.
pub unsafe fn try_match32x2_pairwise(shuffle: *const u8) -> bool {
    // Pattern to select 32-bit element 2.
    // And we'll check that element 2 is shuffled to element 0.
    let low_shuffle = read_unaligned_value_str::<u32>(shuffle);
    let pattern = read_unaligned_value_str::<u32>(PATTERN_ARR.p() as *const u8);
    low_shuffle == pattern
}

/// Pattern to select 32-bit element 2.
pub static PATTERN_ARR: rt::Const<[u8; 4]> = rt::Const::new([8, 9, 10, 11]);

/// Try to match the first step in a upper-to-lower half shuffle.
pub unsafe fn try_match_upper_to_lower_first(shuffle: *const u8) -> bool {
    // There's 16 'active' bytes, so the pattern to select the upper half starts
    // at byte 8.
    // And we'll check that the top half is shuffled into the lower.
    let low_shuffle = read_unaligned_value_str::<usize>(shuffle);
    let low_pattern =
        read_unaligned_value_str::<usize>(TRY_MATCH_UPPER_TO_LOWER_FIRST_LOW_PATTERN_ARR.p() as *const u8);
    low_shuffle == low_pattern
}

/// There's 16 'active' bytes, so the pattern to select the upper half starts
/// at byte 8.
pub static TRY_MATCH_UPPER_TO_LOWER_FIRST_LOW_PATTERN_ARR: rt::Const<[u8; 8]> =
    rt::Const::new([8, 9, 10, 11, 12, 13, 14, 15]);

/// Try to match the second step in a upper-to-lower half shuffle.
pub unsafe fn try_match_upper_to_lower_second(shuffle: *const u8) -> bool {
    // There's 8 'active' bytes, so the pattern to select the upper half starts
    // at byte 4.
    // And we'll check that the top half is shuffled into the lower.
    let low_shuffle = read_unaligned_value_str::<u32>(shuffle);
    let low_pattern = read_unaligned_value_str::<u32>(TRY_MATCH_UPPER_TO_LOWER_SECOND_LOW_PATTERN_ARR.p() as *const u8);
    low_shuffle == low_pattern
}

/// There's 8 'active' bytes, so the pattern to select the upper half starts
/// at byte 4.
pub static TRY_MATCH_UPPER_TO_LOWER_SECOND_LOW_PATTERN_ARR: rt::Const<[u8; 4]> = rt::Const::new([4, 5, 6, 7]);

/// Try to match the third step in a upper-to-lower half shuffle.
pub unsafe fn try_match_upper_to_lower_third(shuffle: *const u8) -> bool {
    // The vector now has 4 'active' bytes, select the top two.
    // And check they're shuffled to the lower half.
    let low_shuffle = read_unaligned_value_str::<u16>(shuffle);
    let low_pattern = read_unaligned_value_str::<u16>(TRY_MATCH_UPPER_TO_LOWER_THIRD_LOW_PATTERN_ARR.p() as *const u8);
    low_shuffle == low_pattern
}

/// The vector now has 4 'active' bytes, select the top two.
pub static TRY_MATCH_UPPER_TO_LOWER_THIRD_LOW_PATTERN_ARR: rt::Const<[u8; 2]> = rt::Const::new([2, 3]);

/// Try to match the fourth step in a upper-to-lower half shuffle.
pub unsafe fn try_match_upper_to_lower_fourth(shuffle: *const u8) -> bool { *shuffle.add(0) == 1 }

impl SimdShuffle {
    /// Tries to match a four-step reduction shuffle where, in each step, the
    /// upper half of the vector is shuffled into the bottom half. This is only
    /// valid when only lane 0 of the final shuffle result is used.
    pub unsafe fn try_match8x16_upper_to_lower_reduce(
        shuffle1: *const u8,
        shuffle2: *const u8,
        shuffle3: *const u8,
        shuffle4: *const u8,
    ) -> bool {
        try_match_upper_to_lower_first(shuffle1)
            && try_match_upper_to_lower_second(shuffle2)
            && try_match_upper_to_lower_third(shuffle3)
            && try_match_upper_to_lower_fourth(shuffle4)
    }

    /// Tries to match a three-step reduction shuffle where, in each step, the
    /// upper half of the vector is shuffled into the bottom half. This is only
    /// valid when only lane 0 of the final shuffle result is used.
    pub unsafe fn try_match16x8_upper_to_lower_reduce(
        shuffle1: *const u8,
        shuffle2: *const u8,
        shuffle3: *const u8,
    ) -> bool {
        try_match_upper_to_lower_first(shuffle1)
            && try_match_upper_to_lower_second(shuffle2)
            && try_match_upper_to_lower_third(shuffle3)
    }

    /// Tries to match a two-step reduction shuffle where, in each step, the
    /// upper half of the vector is shuffled into the bottom half. This is only
    /// valid when only lane 0 of the final shuffle result is used.
    pub unsafe fn try_match32x4_upper_to_lower_reduce(shuffle1: *const u8, shuffle2: *const u8) -> bool {
        try_match_upper_to_lower_first(shuffle1) && try_match_upper_to_lower_second(shuffle2)
    }

    /// Tries to match a 32x4 pairwise shuffle chain where, in each step, every
    /// other element is shuffled into the lower adjacent position. This is only
    /// valid when only lane 0 of the final shuffle result is used.
    pub unsafe fn try_match32x4_pairwise_reduce(shuffle1: *const u8, shuffle2: *const u8) -> bool {
        try_match32x4_pairwise(shuffle1) && try_match32x2_pairwise(shuffle2)
    }

    /// Tries to match a 64-bit reduction, where element 1 is shuffled into 0.
    /// This is only valid when only lane 0 of the result is used.
    pub unsafe fn try_match64x2_reduce(shuffle64x2: *const u8) -> bool { *shuffle64x2.add(0) == 1 }

    /// Packs a 4 lane shuffle into a single imm8 suitable for use by pshufd,
    /// pshuflw, and pshufhw.
    pub unsafe fn pack_shuffle4(shuffle: *mut u8) -> u8 {
        (*shuffle.add(0) & 3)
            | ((*shuffle.add(1) & 3) << 2)
            | ((*shuffle.add(2) & 3) << 4)
            | ((*shuffle.add(3) & 3) << 6)
    }

    /// Gets an 8 bit lane mask suitable for 16x8 pblendw.
    pub unsafe fn pack_blend8(shuffle16x8: *const u8) -> u8 {
        let mut result: i8 = 0;
        for i in 0..8i32 {
            result |= (if *shuffle16x8.offset(i as isize) >= 8 { 1i32 } else { 0i32 } << i) as i8;
        }
        result as u8
    }

    /// Gets an 8 bit lane mask suitable for 32x4 pblendw.
    pub unsafe fn pack_blend4(shuffle32x4: *const u8) -> u8 {
        let mut result: i8 = 0;
        for i in 0..4i32 {
            result |= (if *shuffle32x4.offset(i as isize) >= 4 { 3i32 } else { 0i32 } << (i * 2)) as i8;
        }
        result as u8
    }

    /// Packs 4 bytes of shuffle into a 32 bit immediate.
    pub unsafe fn pack4_lanes(shuffle: *const u8) -> i32 {
        let mut result: i32 = 0;
        let mut i: i32 = 3;
        while i >= 0 {
            result <<= 8;
            result |= *shuffle.offset(i as isize) as i32;
            i -= 1;
        }
        result
    }

    /// Packs 16 bytes of shuffle into an array of 4 uint32_t.
    pub unsafe fn pack16_lanes(dst: *mut u32, shuffle: *const u8) {
        for i in 0..4i32 {
            *dst.offset(i as isize) = Self::pack4_lanes(shuffle.offset((i * 4) as isize)) as u32;
        }
    }

    /// If matching success, the corresponding instrution should be:
    /// vpshufd ymm, ymm, imm8
    /// The augument 'control' is 'imm8' in the instruction.
    pub unsafe fn try_match_vpshufd(shuffle32x8: *const u8, control: *mut u8) -> bool {
        *control = 0;
        for i in 0..4i32 {
            let mut mask: u8 = 0;
            if *shuffle32x8.offset(i as isize) < 4
                && *shuffle32x8.offset((i + 4) as isize) as i32 - *shuffle32x8.offset(i as isize) as i32 == 4
            {
                mask = *shuffle32x8.offset(i as isize);
                *control |= (mask as i32).wrapping_shl((2 * i) as u32) as u8;
                continue;
            }
            return false;
        }
        true
    }

    /// If matching success, the corresponding instrution should be:
    /// vshufps ymm, ymm, ymm, imm8
    /// The augument 'control' is 'imm8' in the instruction.
    pub unsafe fn try_match_shufps256(shuffle32x8: *const u8, control: *mut u8) -> bool {
        *control = 0;
        for i in 0..4i32 {
            // low 128-bits and high 128-bits should have the same shuffle order.
            if *shuffle32x8.offset((i + 4) as isize) as i32 - *shuffle32x8.offset(i as isize) as i32 == 4 {
                // [63:0]   bits select from SRC1,
                // [127:64] bits select from SRC2
                if (i < 2 && *shuffle32x8.offset(i as isize) < 4)
                    || (i >= 2 && *shuffle32x8.offset(i as isize) >= 8 && *shuffle32x8.offset(i as isize) < 12)
                {
                    *control |= (*shuffle32x8.offset(i as isize) as i32 % 4).wrapping_shl((2 * i) as u32) as u8;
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
    /// Checks if all the immediates are in range (< SIMD128_SIZE), and if they are
    /// not, the top bit is set.
    pub unsafe fn all_in_range_or_top_bit_set(mut shuffle: array<u8, 16>) -> bool {
        all_of_2(
            array::<u8, 16>::begin_mut_u8(&raw mut shuffle),
            array::<u8, 16>::end_mut_u8(&raw mut shuffle),
            AllInRangeOrTopBitSetClosure { _empty: 0 },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllInRangeOrTopBitSetClosure {
    pub _empty: u8,
}

impl AllInRangeOrTopBitSetClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, i: u8) -> bool { (i as i32) < SIMD128_SIZE || (i & 0x80) != 0 }
}

rt::forward!(AllInRangeOrTopBitSetClosure as CallWithArgsAndArgs<u8, bool, u8, (), 0, 0, 0>: call(this: *const Self, i: u8) -> bool = Self::call);
