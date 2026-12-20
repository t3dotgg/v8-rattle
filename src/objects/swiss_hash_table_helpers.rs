// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/swiss-hash-table-helpers.h

use crate::src::base::memory::ReadLittleEndianValue_usize;
use crate::src::copies::base::bits::CountTrailingZerosNonZero_u32_32;

// Unlike Abseil, we cannot select SSE purely by host capabilities. When
// creating a snapshot, the group width must be compatible. The SSE
// implementation uses a group width of 16, whereas the non-SSE version uses 8.
// Thus we select the group size based on target capabilities and, if the host
// does not match, select a polyfill implementation. This means, in supported
// cross-compiling configurations, we must be able to determine matching target
// capabilities from the host.

// x64 always has SSE2, and ia32 without SSE2 is not supported by V8.

// All definitions below are taken from Abseil's raw_hash_set.h with only minor
// changes, like using existing V8 versions of certain helper functions.

/// Denotes the group of the control table currently being probed.
/// Implements quadratic probing by advancing by i groups after the i-th
/// (unsuccessful) probe.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProbeSequence_16 {
    /// Used for modulo calculation.
    pub mask_: u32,
    /// The index/offset into the control table, meaning that {ctrl[offset_]} is
    /// the start of the group currently being probed, assuming that |ctrl| is the
    /// pointer to the beginning of the control table.
    pub offset_: u32,
    /// States the number of probes that have been performed (starting at 0),
    /// multiplied by GroupSize.
    pub index_: u32,
}

impl ProbeSequence_16 {
    #[inline]
    pub unsafe fn new(hash: u32, mask: u32) -> Self {
        let mut this = Self { mask_: 0, offset_: 0, index_: 0 };
        // Mask must be a power of 2 minus 1.
        this.mask_ = mask;
        this.offset_ = hash & this.mask_;
        this
    }

    #[inline]
    pub unsafe fn offset(self) -> u32 { self.offset_ }

    #[inline]
    pub unsafe fn offset_i32(self, i: i32) -> u32 { self.offset_.wrapping_add(i as u32) & self.mask_ }

    #[inline]
    pub unsafe fn next(this: *mut Self) {
        (*this).index_ = (*this).index_.wrapping_add(16);
        (*this).offset_ = (*this).offset_.wrapping_add((*this).index_);
        (*this).offset_ &= (*this).mask_;
    }
}

/// An abstraction over a bitmask. It provides an easy way to iterate through the
/// indexes of the set bits of a bitmask. When Shift=0 (platforms with SSE),
/// this is a true bitmask.
/// When Shift=3 (used on non-SSE platforms), we obtain a "byte mask", where each
/// logical bit is represented by a full byte. The logical bit 0 is represented
/// as 0x00, whereas 1 is represented as 0x80. Other values must not appear.
///
/// For example:
///   for (int i : BitMask<uint32_t, 16>(0x5)) -> yields 0, 2
///   for (int i : BitMask<uint64_t, 8, 3>(0x0000000080800000)) -> yields 2, 3
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitMask<T, const SignificantBits: i32, const Shift: i32 = 0> {
    pub mask_: T,
}

pub type BitMask_usize_8_3 = BitMask<usize, 8, 3>;

impl<T: Copy, const SignificantBits: i32, const Shift: i32> BitMask<T, SignificantBits, Shift> {
    #[inline]
    pub unsafe fn new(mask: T) -> Self { Self { mask_: mask } }

    #[inline]
    pub unsafe fn begin(self) -> Self { self }
}

impl BitMask<u32, 16> {
    #[inline]
    pub unsafe fn swiss_table_op_inc_5c417(this: *mut Self) -> *mut Self {
        // Clear the least significant bit that is set.
        (*this).mask_ &= (*this).mask_.wrapping_sub(1);
        this
    }

    #[inline]
    pub unsafe fn swiss_table_to_bool_const_34caa(self) -> bool { self.mask_ != 0 }

    #[inline]
    pub unsafe fn swiss_table_op_deref_const_b9213(self) -> i32 { self.swiss_table_LowestBitSet_const_2aea7() }

    #[inline]
    pub unsafe fn swiss_table_LowestBitSet_const_2aea7(self) -> i32 { self.swiss_table_TrailingZeros_const_45bd9() }

    #[inline]
    pub unsafe fn swiss_table_end_const_335d4(self) -> Self { Self::new(0) }

    #[inline]
    pub unsafe fn swiss_table_TrailingZeros_const_45bd9(self) -> i32 {
        CountTrailingZerosNonZero_u32_32(self.mask_) as i32
    }
}

#[inline]
pub unsafe fn op_ne(a: BitMask<u32, 16>, b: BitMask<u32, 16>) -> bool { a.mask_ != b.mask_ }

/// The values here are selected for maximum performance. See the static asserts
/// below for details.
pub type Ctrl = i8;
/// 0b10000000
pub const kEmpty: Ctrl = -128;
/// 0b11111110
pub const kDeleted: Ctrl = -2;
/// 0b11111111
pub const kSentinel: Ctrl = -1;

const _: () = assert!(
    (kEmpty as i32 & kDeleted as i32 & kSentinel as i32 & 0x80) != 0,
    "Special markers need to have the MSB to make checking for them efficient"
);

const _: () = assert!(
    (kEmpty as i32) < kSentinel as i32 && (kDeleted as i32) < kSentinel as i32,
    "kEmpty and kDeleted must be smaller than kSentinel to make the SIMD test of IsEmptyOrDeleted() efficient"
);

const _: () = assert!(
    kSentinel as i32 == -1,
    "kSentinel must be -1 to elide loading it from memory into SIMD registers (pcmpeqd xmm, xmm)"
);

const _: () = assert!(
    kEmpty as i32 == -128,
    "kEmpty must be -128 to make the SIMD check for its existence efficient (psignb xmm, xmm)"
);

const _: () = assert!(
    (!(kEmpty as i32) & !(kDeleted as i32) & kSentinel as i32 & 0x7F) != 0,
    "kEmpty and kDeleted must share an unset bit that is not shared by kSentinel to make the scalar test for MatchEmptyOrDeleted() efficient"
);

const _: () = assert!(
    kDeleted as i32 == -2,
    "kDeleted must be -2 to make the implementation of ConvertSpecialToEmptyAndFullToDeleted efficient"
);

/// See below for explanation of H2. Just here for documentation purposes, Swiss
/// Table implementations rely on this being 7.
pub const kH2Bits: i32 = 7;

pub const kNotFullMask: i32 = 1 << kH2Bits;

const _: () = assert!(
    (kEmpty as i32 & kDeleted as i32 & kSentinel as i32 & kNotFullMask) != 0,
    "Special markers need to have the MSB to make checking for them efficient"
);

/// Extracts H1 from the given overall hash, which means discarding the lowest 7
/// bits of the overall hash. H1 is used to determine the first group to probe.
#[inline]
pub unsafe fn H1(hash: u32) -> u32 { hash >> kH2Bits }

/// Extracts H2 from the given overall hash, which means using only the lowest 7
/// bits of the overall hash. H2 is stored in the control table byte for each
/// present entry.
#[inline]
pub unsafe fn H2(hash: u32) -> i8 { (hash & ((1i32 << kH2Bits) - 1) as u32) as i8 }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GroupSse2Impl {
    pub ctrl: rt::x86::__m128i,
}

impl GroupSse2Impl {
    /// the number of slots per group
    pub const kWidth: usize = 16;

    #[inline]
    pub unsafe fn new(pos: *const i8) -> Self {
        Self { ctrl: rt::x86::_mm_loadu_si128(pos as *const rt::x86::__m128i) }
    }

    /// Returns a bitmask representing the positions of slots that match |hash|.
    #[inline]
    pub unsafe fn Match(self, hash: u8) -> BitMask<u32, 16> {
        let match_: rt::x86::__m128i = rt::x86::_mm_set1_epi8(hash as i8);
        <BitMask<u32, 16>>::new(rt::x86::_mm_movemask_epi8(rt::x86::_mm_cmpeq_epi8(match_, self.ctrl)) as u32)
    }

    /// Returns a bitmask representing the positions of empty slots.
    #[inline]
    pub unsafe fn MatchEmpty(self) -> BitMask<u32, 16> {
        // This only works because kEmpty is -128.
        <BitMask<u32, 16>>::new(rt::x86::_mm_movemask_epi8(rt::x86::_mm_abs_epi8(self.ctrl)) as u32)
    }
}

/// A portable, inefficient version of GroupSse2Impl. This exists so SSE2-less
/// hosts can generate snapshots for SSE2-capable targets.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GroupSse2Polyfill {
    pub ctrl_: [i8; GroupSse2Polyfill::kWidth],
}

impl GroupSse2Polyfill {
    /// the number of slots per group
    pub const kWidth: usize = 16;

    #[inline]
    pub unsafe fn new(pos: *const i8) -> Self {
        let mut this = Self { ctrl_: rt::room!([i8; 16]) };
        rt::memcpy_inline(&raw mut this.ctrl_ as *mut rt::c_void, pos as *const rt::c_void, Self::kWidth);
        this
    }

    /// Returns a bitmask representing the positions of slots that match |hash|.
    #[inline]
    pub unsafe fn Match(self, hash: u8) -> BitMask<u32, 16> {
        let mut mask: u32 = 0;
        for i in 0..Self::kWidth {
            if *(&raw const self.ctrl_ as *const i8).add(i) as u8 == hash {
                mask |= 1 << i;
            }
        }
        <BitMask<u32, 16>>::new(mask)
    }

    /// Returns a bitmask representing the positions of empty slots.
    #[inline]
    pub unsafe fn MatchEmpty(self) -> BitMask<u32, 16> { self.Match(kEmpty as u8) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GroupPortableImpl {
    pub ctrl: usize,
}

impl GroupPortableImpl {
    /// the number of slots per group
    pub const kWidth: usize = 8;

    #[inline]
    pub unsafe fn new(pos: *const i8) -> Self {
        Self { ctrl: ReadLittleEndianValue_usize::<usize>(pos as *mut i8 as usize) }
    }

    pub const kMsbs: usize = 0x8080808080808080;

    pub const kLsbs: usize = 0x0101010101010101;

    /// Returns a bitmask representing the positions of slots that match |hash|.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn Match(self, hash: u8) -> BitMask_usize_8_3 {
        // For the technique, see:
        // http://graphics.stanford.edu/~seander/bithacks.html##ValueInWord
        // (Determine if a word has a byte equal to n).
        //
        // Caveat: there are false positives but:
        // - they only occur if |hash| actually appears elsewhere in |ctrl|
        // - they never occur on kEmpty, kDeleted, kSentinel
        // - they will be handled gracefully by subsequent checks in code
        //
        // Example:
        //   v = 0x1716151413121110
        //   hash = 0x12
        //   retval = (v - lsbs) & ~v & msbs = 0x0000000080800000
        let x = self.ctrl ^ (Self::kLsbs * hash as usize);
        BitMask_usize_8_3::new(x.wrapping_sub(Self::kLsbs) & !x & Self::kMsbs)
    }

    /// Returns a bitmask representing the positions of empty slots.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn MatchEmpty(self) -> BitMask_usize_8_3 {
        BitMask_usize_8_3::new(self.ctrl & (!self.ctrl << 6) & Self::kMsbs)
    }
}
