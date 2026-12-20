// Copyright 2025 The Abseil Authors
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// This file contains the implementation of the hashtable control bytes
// manipulation.
//
// From third_party/abseil-cpp/absl/container/internal/hashtable_control_bytes.h

use crate::lib::__bit::countl::countl_zero_u32;
use crate::lib::__bit::countr::{countr_zero, countr_zero_usize};
use crate::lib::third_party::abseil_cpp::absl::base::internal::endian::Load64;

#[inline]
pub unsafe fn TrailingZeros_u32(x: u32) -> u32 { countr_zero(x) as u32 }

#[inline]
pub unsafe fn TrailingZeros_usize(x: usize) -> u32 { countr_zero_usize(x) as u32 }

/// 8 bytes bitmask with most significant bit set for every byte.
pub const kMsbs8Bytes: usize = 0x8080808080808080;

/// An abstract bitmask, such as that emitted by a SIMD instruction.
///
/// Specifically, this type implements a simple bitset whose representation is
/// controlled by `SignificantBits` and `Shift`. `SignificantBits` is the number
/// of abstract bits in the bitset, while `Shift` is the log-base-two of the
/// width of an abstract bit in the representation.
/// This mask provides operations for any number of real bits set in an abstract
/// bit. To add iteration on top of that, implementation must guarantee no more
/// than the most significant real bit is set in a set abstract bit.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonIterableBitMask<T, const SignificantBits: i32, const Shift: i32 = 0> {
    pub mask_: T,
}

pub type NonIterableBitMask_usize_8_3 = NonIterableBitMask<usize, 8, 3>;

impl<T: Copy, const SignificantBits: i32, const Shift: i32> NonIterableBitMask<T, SignificantBits, Shift> {
    #[inline]
    pub unsafe fn new(mask: T) -> Self { Self { mask_: mask } }
}

impl NonIterableBitMask<u32, 16> {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { self.mask_ != 0 }

    /// Returns the index of the lowest *abstract* bit set in `self`.
    #[inline]
    pub unsafe fn container_internal_LowestBitSet_const_51005(self) -> u32 { TrailingZeros_u32(self.mask_) }

    /// Returns the number of trailing zero *abstract* bits.
    #[inline]
    pub unsafe fn TrailingZeros(self) -> u32 { TrailingZeros_u32(self.mask_) }

    /// Returns the number of leading zero *abstract* bits.
    #[inline]
    pub unsafe fn LeadingZeros(self) -> u32 {
        let extra_bits = (size_of::<u32>() * 8 - (16 << 0)) as i32;
        countl_zero_u32(self.mask_ << extra_bits) as u32
    }
}

impl NonIterableBitMask_usize_8_3 {
    #[inline]
    pub unsafe fn container_internal_LowestBitSet_const_b8a72(self) -> u32 { TrailingZeros_usize(self.mask_) >> 3 }
}

/// Mask that can be iterable
///
/// For example, when `SignificantBits` is 16 and `Shift` is zero, this is just
/// an ordinary 16-bit bitset occupying the low 16 bits of `mask`. When
/// `SignificantBits` is 8 and `Shift` is 3, abstract bits are represented as
/// the bytes `0x00` and `0x80`, and it occupies all 64 bits of the bitmask.
/// If NullifyBitsOnIteration is true (only allowed for Shift == 3),
/// non zero abstract bit is allowed to have additional bits
/// (e.g., `0xff`, `0x83` and `0x9c` are ok, but `0x6f` is not).
///
/// For example:
///   for (int i : BitMask<uint32_t, 16>(0b101)) -> yields 0, 2
///   for (int i : BitMask<uint64_t, 8, 3>(0x0000000080800000)) -> yields 2, 3
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitMask<T, const SignificantBits: i32, const Shift: i32 = 0> {
    pub base: NonIterableBitMask<T, SignificantBits, Shift>,
}

pub type BitMask_usize_8_3 = BitMask<usize, 8, 3>;

impl<T: Copy, const SignificantBits: i32, const Shift: i32> BitMask<T, SignificantBits, Shift> {
    #[inline]
    pub unsafe fn new(mask: T) -> Self { Self { base: NonIterableBitMask::<T, SignificantBits, Shift>::new(mask) } }

    #[inline]
    pub unsafe fn begin(self) -> Self { self }
}

impl BitMask<u32, 16> {
    #[inline]
    pub unsafe fn container_internal_op_inc_2d63d(this: *mut Self) -> *mut Self {
        (*this).base.mask_ &= (*this).base.mask_.wrapping_sub(1);
        this
    }

    #[inline]
    pub unsafe fn container_internal_op_deref_const_a6164(self) -> u32 {
        self.base.container_internal_LowestBitSet_const_51005()
    }

    #[inline]
    pub unsafe fn container_internal_end_const_ddf3a(self) -> Self { Self::new(0) }
}

impl BitMask_usize_8_3 {
    #[inline]
    pub unsafe fn container_internal_op_inc_8bb74(this: *mut Self) -> *mut Self {
        (*this).base.mask_ &= (*this).base.mask_.wrapping_sub(1);
        this
    }

    #[inline]
    pub unsafe fn container_internal_op_deref_const_6c724(self) -> u32 {
        self.base.container_internal_LowestBitSet_const_b8a72()
    }

    #[inline]
    pub unsafe fn container_internal_end_const_905e5(self) -> Self { Self::new(0) }
}

#[inline]
pub unsafe fn op_ne(a: BitMask<u32, 16>, b: BitMask<u32, 16>) -> bool { a.base.mask_ != b.base.mask_ }

#[inline]
pub unsafe fn op_ne_BitMask_usize_8_3_ref(a: BitMask_usize_8_3, b: BitMask_usize_8_3) -> bool {
    a.base.mask_ != b.base.mask_
}

// The values here are selected for maximum performance. See the static asserts
// below for details.

/// A `ctrl_t` is a single control byte, which can have one of four
/// states: empty, deleted, full (which has an associated seven-bit h2_t value)
/// and the sentinel. They have the following bit patterns:
///
///      empty: 1 0 0 0 0 0 0 0
///    deleted: 1 1 1 1 1 1 1 0
///       full: 0 h h h h h h h  // h represents the hash bits.
///   sentinel: 1 1 1 1 1 1 1 1
///
/// These values are specifically tuned for SSE-flavored SIMD.
/// The static_asserts below detail the source of these choices.
///
/// We use an enum class so that when strict aliasing is enabled, the compiler
/// knows ctrl_t doesn't alias other types.
pub type ctrl_t = i8;
pub mod ctrl_t_ {
    /// 0b10000000
    pub const kEmpty: i8 = -128;
    /// 0b11111110
    pub const kDeleted: i8 = -2;
    /// 0b11111111
    pub const kSentinel: i8 = -1;
    /// Special value used in the slow path of resizing.
    pub const kMarkedForSlowTransfer: i8 = -3;
}

const _: () = assert!(
    (ctrl_t_::kEmpty as i32 & ctrl_t_::kDeleted as i32 & ctrl_t_::kSentinel as i32 & 0x80) != 0,
    "Special markers need to have the MSB to make checking for them efficient"
);

const _: () = assert!(
    ctrl_t_::kEmpty < ctrl_t_::kSentinel && ctrl_t_::kDeleted < ctrl_t_::kSentinel,
    "ctrl_t::kEmpty and ctrl_t::kDeleted must be smaller than ctrl_t::kSentinel to make the SIMD test of IsEmptyOrDeleted() efficient"
);

const _: () = assert!(
    ctrl_t_::kSentinel == -1,
    "ctrl_t::kSentinel must be -1 to elide loading it from memory into SIMD registers (pcmpeqd xmm, xmm)"
);

const _: () = assert!(
    ctrl_t_::kEmpty == -128,
    "ctrl_t::kEmpty must be -128 to make the SIMD check for its existence efficient (psignb xmm, xmm)"
);

const _: () = assert!(
    (!(ctrl_t_::kEmpty as i32) & !(ctrl_t_::kDeleted as i32) & ctrl_t_::kSentinel as i32 & 0x7F) != 0,
    "ctrl_t::kEmpty and ctrl_t::kDeleted must share an unset bit that is not shared by ctrl_t::kSentinel to make the scalar test for MaskEmptyOrDeleted() efficient"
);

const _: () = assert!(
    ctrl_t_::kDeleted == -2,
    "ctrl_t::kDeleted must be -2 to make the implementation of ConvertSpecialToEmptyAndFullToDeleted efficient"
);

const _: () = assert!(
    ctrl_t_::kEmpty == -128,
    "ctrl_t::kEmpty must be -128 to use saturated subtraction in ConvertSpecialToEmptyAndFullToDeleted"
);

/// Helpers for checking the state of a control byte.
#[inline]
pub unsafe fn IsEmpty(c: ctrl_t) -> bool { c == ctrl_t_::kEmpty }

#[inline]
pub unsafe fn IsFull(c: ctrl_t) -> bool {
    // Cast `c` to the underlying type instead of casting `0` to `ctrl_t` as `0`
    // is not a value in the enum. Both ways are equivalent, but this way makes
    // linters happier.
    c >= 0
}

#[inline]
pub unsafe fn IsDeleted(c: ctrl_t) -> bool { c == ctrl_t_::kDeleted }

#[inline]
pub unsafe fn IsEmptyOrDeleted(c: ctrl_t) -> bool { c < ctrl_t_::kSentinel }

// Quick reference guide for intrinsics used below:
//
// * __m128i: An XMM (128-bit) word.
//
// * _mm_setzero_si128: Returns a zero vector.
// * _mm_set1_epi8:     Returns a vector with the same i8 in each lane.
//
// * _mm_subs_epi8:    Saturating-subtracts two i8 vectors.
// * _mm_and_si128:    Ands two i128s together.
// * _mm_or_si128:     Ors two i128s together.
// * _mm_andnot_si128: And-nots two i128s together.
//
// * _mm_cmpeq_epi8: Component-wise compares two i8 vectors for equality,
//                   filling each lane with 0x00 or 0xff.
// * _mm_cmpgt_epi8: Same as above, but using > rather than ==.
//
// * _mm_loadu_si128:  Performs an unaligned load of an i128.
// * _mm_storeu_si128: Performs an unaligned store of an i128.
//
// * _mm_sign_epi8:     Retains, negates, or zeroes each i8 lane of the first
//                      argument if the corresponding lane of the second
//                      argument is positive, negative, or zero, respectively.
// * _mm_movemask_epi8: Selects the sign bit out of each i8 lane and produces a
//                      bitmask consisting of those bits.
// * _mm_shuffle_epi8:  Selects i8s from the first argument, using the low
//                      four bits of each i8 lane in the second argument as
//                      indices.

/// https://github.com/abseil/abseil-cpp/issues/209
/// https://gcc.gnu.org/bugzilla/show_bug.cgi?id=87853
/// _mm_cmpgt_epi8 is broken under GCC with -funsigned-char
/// Work around this by using the portable implementation of Group
/// when using -funsigned-char under GCC.
#[inline]
pub unsafe fn _mm_cmpgt_epi8_fixed(a: rt::x86::__m128i, b: rt::x86::__m128i) -> rt::x86::__m128i {
    rt::x86::_mm_cmpgt_epi8(a, b)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GroupSse2Impl {
    pub ctrl: rt::x86::__m128i,
}

impl GroupSse2Impl {
    /// the number of slots per group
    pub const kWidth: usize = 16;

    #[inline]
    pub unsafe fn new(pos: *const ctrl_t) -> Self {
        Self { ctrl: rt::x86::_mm_loadu_si128(pos as *const rt::x86::__m128i) }
    }

    /// Returns a bitmask representing the positions of slots that match hash.
    #[inline]
    pub unsafe fn Match(self, hash: u8) -> BitMask<u32, 16> {
        let match_: rt::x86::__m128i = rt::x86::_mm_set1_epi8(hash as i8);
        let mask: u32 = Self::MoveMask(rt::x86::_mm_cmpeq_epi8(match_, self.ctrl));
        // TODO(b/472522597): Without the inline asm, clang ends up generating an
        // unnecessary movzx to zero the upper bits of the output when iterating
        // over matches, even though those bits are already zero. See
        // https://godbolt.org/z/G6xW1Ecbx.
        <BitMask<u32, 16>>::new(mask)
    }

    /// Returns a bitmask representing the positions of empty slots.
    #[inline]
    pub unsafe fn MaskEmpty(self) -> NonIterableBitMask<u32, 16> {
        // This only works because ctrl_t::kEmpty is -128.
        <NonIterableBitMask<u32, 16>>::new(Self::MoveMask(rt::x86::_mm_abs_epi8(self.ctrl)))
    }

    /// Returns a bitmask representing the positions of full slots.
    /// Note: for `is_small()` tables group may contain the "same" slot twice:
    /// original and mirrored.
    #[inline]
    pub unsafe fn MaskFull(self) -> BitMask<u32, 16> { <BitMask<u32, 16>>::new(Self::MoveMask(self.ctrl) ^ 0xffff) }

    /// Returns a bitmask representing the positions of non full slots.
    /// Note: this includes: kEmpty, kDeleted, kSentinel.
    /// It is useful in contexts when kSentinel is not present.
    #[inline]
    pub unsafe fn MaskNonFull(self) -> BitMask<u32, 16> { <BitMask<u32, 16>>::new(Self::MoveMask(self.ctrl)) }

    /// Returns a bitmask representing the positions of empty or deleted slots.
    #[inline]
    pub unsafe fn MaskEmptyOrDeleted(self) -> NonIterableBitMask<u32, 16> {
        let special: rt::x86::__m128i = rt::x86::_mm_set1_epi8(ctrl_t_::kSentinel);
        <NonIterableBitMask<u32, 16>>::new(Self::MoveMask(_mm_cmpgt_epi8_fixed(special, self.ctrl)))
    }

    #[inline]
    pub unsafe fn ConvertSpecialToEmptyAndFullToDeleted(self, dst: *mut ctrl_t) {
        // Take advantage of the fact that kEmpty is already the smallest signed
        // char value, and using a saturated subtraction will not affect it.
        // All special values have the MSB set, so after an AND with MSBS, we
        // are left with -128 for special values and 0 for full. After applying
        // subs 2, we arrive at the result of -128(kEmpty) for special and
        // -2(kDeleted) for full.
        let msbs: rt::x86::__m128i = rt::x86::_mm_set1_epi8(-128i8);
        let twos: rt::x86::__m128i = rt::x86::_mm_set1_epi8(2i8);
        let res: rt::x86::__m128i = rt::x86::_mm_subs_epi8(rt::x86::_mm_and_si128(msbs, self.ctrl), twos);
        rt::x86::_mm_storeu_si128(dst as *mut rt::x86::__m128i, res);
    }

    #[inline]
    pub unsafe fn MoveMask(xmm: rt::x86::__m128i) -> u32 { rt::x86::_mm_movemask_epi8(xmm) as u32 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GroupPortableImpl {
    pub ctrl: usize,
}

impl GroupPortableImpl {
    #[inline]
    pub unsafe fn new(pos: *const ctrl_t) -> Self { Self { ctrl: Load64(pos as *const rt::c_void) } }

    /// Returns a bitmask representing the positions of full slots.
    /// Note: for `is_small()` tables group may contain the "same" slot twice:
    /// original and mirrored.
    #[inline]
    pub unsafe fn MaskFull(self) -> BitMask_usize_8_3 {
        BitMask_usize_8_3::new((self.ctrl ^ kMsbs8Bytes) & kMsbs8Bytes)
    }
}
