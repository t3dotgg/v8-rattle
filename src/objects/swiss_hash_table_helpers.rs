// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/swiss-hash-table-helpers.h

use crate::src::base::memory::read_little_endian_value;
use crate::src::copies::base::bits::count_trailing_zeros_non_zero_u32;
use crate::test_::unittests::objects::swiss_hash_table_helpers_unittest::{Match, MatchEmpty, New};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{End, Inc, NeWithValue};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::ToBool;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::src::objects::swiss_hash_table_helpers;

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
pub struct ProbeSequence {
    /// Used for modulo calculation.
    pub mask: u32,
    /// The index/offset into the control table, meaning that {ctrl[offset]} is
    /// the start of the group currently being probed, assuming that |ctrl| is the
    /// pointer to the beginning of the control table.
    pub offset: u32,
    /// States the number of probes that have been performed (starting at 0),
    /// multiplied by GroupSize.
    pub index: u32,
}

impl ProbeSequence {
    #[inline]
    pub unsafe fn new(hash: u32, mask: u32) -> Self {
        let mut this = Self { mask: 0, offset: 0, index: 0 };
        // Mask must be a power of 2 minus 1.
        // DCHECK_EQ(0, ((mask + 1) & mask));
        this.mask = mask;
        this.offset = hash & this.mask;
        this
    }

    #[inline]
    pub unsafe fn offset(self) -> u32 { self.offset }

    #[inline]
    pub unsafe fn offset_with_i32(self, i: i32) -> u32 { self.offset.wrapping_add(i as u32) & self.mask }

    #[inline]
    pub unsafe fn next(this: *mut Self) {
        (*this).index = (*this).index.wrapping_add(16);
        (*this).offset = (*this).offset.wrapping_add((*this).index);
        (*this).offset &= (*this).mask;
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
pub struct BitMask<T, const SIGNIFICANT_BITS: i32, const SHIFT: i32 = 0> {
    pub mask: T,
}

impl<T: Copy, const SIGNIFICANT_BITS: i32, const SHIFT: i32> BitMask<T, SIGNIFICANT_BITS, SHIFT> {
    #[inline]
    pub unsafe fn new(mask: T) -> Self { Self { mask } }

    #[inline]
    pub unsafe fn deref(self) -> i32
    where
        Self: TrailingZeros,
    {
        self.lowest_bit_set()
    }

    #[inline]
    pub unsafe fn lowest_bit_set(self) -> i32
    where
        Self: TrailingZeros,
    {
        <Self as TrailingZeros>::trailing_zeros(self)
    }

    #[inline]
    pub unsafe fn begin(self) -> Self { self }
}

impl BitMask<u32, 16> {
    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        // Clear the least significant bit that is set.
        (*this).mask &= (*this).mask.wrapping_sub(1);
        this
    }

    #[inline]
    pub unsafe fn to_bool(self) -> bool { self.mask != 0 }

    #[inline]
    pub unsafe fn end(self) -> Self { Self::new(0) }

    #[inline]
    // DCHECK_NE(mask, 0);
    pub unsafe fn trailing_zeros(self) -> i32 { count_trailing_zeros_non_zero_u32(self.mask) as i32 }
}

#[inline]
pub unsafe fn ne(a: BitMask<u32, 16>, b: BitMask<u32, 16>) -> bool { a.mask != b.mask }

rt::forward!(BitMask<u32, 16> as Inc: inc(this: *mut Self) -> *mut Self = Self::inc);
#[cfg(feature = "unittests")]
rt::forward!(BitMask<usize, 8, 3> as Inc: inc(this: *mut Self) -> *mut Self = Self::inc);
rt::forward!(BitMask<u32, 16> as ToBool: to_bool(this: Self) -> bool = Self::to_bool);
#[cfg(feature = "unittests")]
rt::forward!(BitMask<usize, 8, 3> as ToBool: to_bool(this: Self) -> bool = Self::to_bool);

pub trait TrailingZeros: Sized {
    unsafe fn trailing_zeros(this: Self) -> i32;
}

rt::forward!(BitMask<u32, 16> as End: end(this: Self) -> Self = Self::end);
#[cfg(feature = "unittests")]
rt::forward!(BitMask<usize, 8, 3> as End: end(this: Self) -> Self = Self::end);
rt::forward!(BitMask<u32, 16> as TrailingZeros: trailing_zeros(this: Self) -> i32 = Self::trailing_zeros);
#[cfg(feature = "unittests")]
rt::forward!(BitMask<usize, 8, 3> as TrailingZeros: trailing_zeros(this: Self) -> i32 = Self::trailing_zeros);
rt::forward!(BitMask<u32, 16> as NeWithValue: ne(a: Self, b: Self) -> bool = ne);
#[cfg(feature = "unittests")]
rt::forward!(BitMask<usize, 8, 3> as NeWithValue: ne(a: Self, b: Self) -> bool = swiss_hash_table_helpers::ne);

/// The values here are selected for maximum performance. See the static asserts
/// below for details.
pub type Ctrl = i8;
/// 0b10000000
pub const EMPTY: Ctrl = -128;
/// 0b11111110
pub const DELETED: Ctrl = -2;
/// 0b11111111
pub const SENTINEL: Ctrl = -1;

const _: () = assert!(
    (EMPTY as i32 & DELETED as i32 & SENTINEL as i32 & 0x80) != 0,
    "Special markers need to have the MSB to make checking for them efficient"
);

const _: () = assert!(
    (EMPTY as i32) < SENTINEL as i32 && (DELETED as i32) < SENTINEL as i32,
    "kEmpty and kDeleted must be smaller than kSentinel to make the SIMD test of IsEmptyOrDeleted() efficient"
);

const _: () = assert!(
    SENTINEL as i32 == -1,
    "kSentinel must be -1 to elide loading it from memory into SIMD registers (pcmpeqd xmm, xmm)"
);

const _: () = assert!(
    EMPTY as i32 == -128,
    "kEmpty must be -128 to make the SIMD check for its existence efficient (psignb xmm, xmm)"
);

const _: () = assert!(
    (!(EMPTY as i32) & !(DELETED as i32) & SENTINEL as i32 & 0x7F) != 0,
    "kEmpty and kDeleted must share an unset bit that is not shared by kSentinel to make the scalar test for MatchEmptyOrDeleted() efficient"
);

const _: () = assert!(
    DELETED as i32 == -2,
    "kDeleted must be -2 to make the implementation of ConvertSpecialToEmptyAndFullToDeleted efficient"
);

/// See below for explanation of H2. Just here for documentation purposes, Swiss
/// Table implementations rely on this being 7.
pub const H2_BITS: i32 = 7;

pub const NOT_FULL_MASK: i32 = 1 << H2_BITS;

const _: () = assert!(
    (EMPTY as i32 & DELETED as i32 & SENTINEL as i32 & NOT_FULL_MASK) != 0,
    "Special markers need to have the MSB to make checking for them efficient"
);

/// Extracts H1 from the given overall hash, which means discarding the lowest 7
/// bits of the overall hash. H1 is used to determine the first group to probe.
#[inline]
pub unsafe fn h1(hash: u32) -> u32 { hash >> H2_BITS }

/// Extracts H2 from the given overall hash, which means using only the lowest 7
/// bits of the overall hash. H2 is stored in the control table byte for each
/// present entry.
#[inline]
pub unsafe fn h2(hash: u32) -> i8 { (hash & ((1i32 << H2_BITS) - 1) as u32) as i8 }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GroupSse2Impl {
    pub ctrl: rt::x86::__m128i,
}

impl GroupSse2Impl {
    /// the number of slots per group
    pub const WIDTH: usize = 16;

    #[inline]
    pub unsafe fn new(pos: *const i8) -> Self {
        Self { ctrl: rt::x86::_mm_loadu_si128(pos as *const rt::x86::__m128i) }
    }

    /// Returns a bitmask representing the positions of slots that match |hash|.
    #[inline]
    pub unsafe fn match_(self, hash: u8) -> BitMask<u32, 16> {
        let match_: rt::x86::__m128i = rt::x86::_mm_set1_epi8(hash as i8);
        BitMask::new(rt::x86::_mm_movemask_epi8(rt::x86::_mm_cmpeq_epi8(match_, self.ctrl)) as u32)
    }

    /// Returns a bitmask representing the positions of empty slots.
    #[inline]
    pub unsafe fn match_empty(self) -> BitMask<u32, 16> {
        // This only works because kEmpty is -128.
        BitMask::new(rt::x86::_mm_movemask_epi8(rt::x86::_mm_abs_epi8(self.ctrl)) as u32)
    }
}

rt::forward!(GroupSse2Impl as New: new(pos: *const i8) -> Self = Self::new);
rt::forward!(GroupSse2Impl as Match<u32, 16, 0>: match_(this: Self, hash: u8) -> BitMask<u32, 16> = Self::match_);
rt::forward!(GroupSse2Impl as MatchEmpty<u32, 16, 0>: match_empty(this: Self) -> BitMask<u32, 16> = Self::match_empty);

/// A portable, inefficient version of GroupSse2Impl. This exists so SSE2-less
/// hosts can generate snapshots for SSE2-capable targets.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GroupSse2Polyfill {
    pub ctrl: [i8; GroupSse2Polyfill::WIDTH],
}

impl GroupSse2Polyfill {
    /// the number of slots per group
    pub const WIDTH: usize = 16;

    #[inline]
    pub unsafe fn new(pos: *const i8) -> Self {
        let mut this = Self { ctrl: rt::room!([i8; 16]) };
        rt::memcpy_inline(&raw mut this.ctrl as *mut rt::c_void, pos as *const rt::c_void, Self::WIDTH);
        this
    }

    /// Returns a bitmask representing the positions of slots that match |hash|.
    #[inline]
    pub unsafe fn match_(self, hash: u8) -> BitMask<u32, 16> {
        let mut mask: u32 = 0;
        for i in 0..Self::WIDTH {
            if *(&raw const self.ctrl as *const i8).add(i) as u8 == hash {
                mask |= 1 << i;
            }
        }
        BitMask::new(mask)
    }

    /// Returns a bitmask representing the positions of empty slots.
    #[inline]
    pub unsafe fn match_empty(self) -> BitMask<u32, 16> { self.match_(EMPTY as u8) }
}

rt::forward!(GroupSse2Polyfill as New: new(pos: *const i8) -> Self = Self::new);
rt::forward!(GroupSse2Polyfill as Match<u32, 16, 0>: match_(this: Self, hash: u8) -> BitMask<u32, 16> = Self::match_);
rt::forward!(GroupSse2Polyfill as MatchEmpty<u32, 16, 0>: match_empty(this: Self) -> BitMask<u32, 16> = Self::match_empty);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GroupPortableImpl {
    pub ctrl: usize,
}

impl GroupPortableImpl {
    /// the number of slots per group
    pub const WIDTH: usize = 8;

    #[inline]
    pub unsafe fn new(pos: *const i8) -> Self { Self { ctrl: read_little_endian_value(pos as *mut i8 as usize) } }

    pub const MSBS: usize = 0x8080808080808080;

    pub const LSBS: usize = 0x0101010101010101;

    /// Returns a bitmask representing the positions of slots that match |hash|.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn match_(self, hash: u8) -> BitMask<usize, 8, 3> {
        // For the technique, see:
        // http://graphics.stanford.edu/~seander/bithacks.html##ValueInWord
        // (Determine if a word has a byte equal to n).
        //
        // Caveat: there are false positives but:
        // - they only occur if |hash| actually appears elsewhere in |ctrl|
        // - they never occur on kEmpty, DELETED, kSentinel
        // - they will be handled gracefully by subsequent checks in code
        //
        // Example:
        //   v = 0x1716151413121110
        //   hash = 0x12
        //   retval = (v - lsbs) & ~v & msbs = 0x0000000080800000
        let x = self.ctrl ^ (Self::LSBS * hash as usize);
        BitMask::new(x.wrapping_sub(Self::LSBS) & !x & Self::MSBS)
    }

    /// Returns a bitmask representing the positions of empty slots.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn match_empty(self) -> BitMask<usize, 8, 3> { BitMask::new(self.ctrl & (!self.ctrl << 6) & Self::MSBS) }
}

rt::forward!(GroupPortableImpl as New: new(pos: *const i8) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(GroupPortableImpl as Match<usize, 8, 3>: match_(this: Self, hash: u8) -> BitMask<usize, 8, 3> = Self::match_);
#[cfg(feature = "unittests")]
rt::forward!(GroupPortableImpl as MatchEmpty<usize, 8, 3>: match_empty(this: Self) -> BitMask<usize, 8, 3> = Self::match_empty);
