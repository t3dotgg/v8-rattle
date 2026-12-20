//===-- A class to manipulate wide integers. --------------------*- C++ -*-===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/llvm-libc/src/src/__support/big_int.h

use crate::third_party::llvm_libc::src::src::__support::math_extras;
use crate::third_party::llvm_libc::src::src::__support::CPP::bit;
use crate::third_party::llvm_libc::src::src::__support::CPP::array::array;
use crate::third_party::llvm_libc::src::src::__support::CPP::bit::bit_cast;
use crate::third_party::llvm_libc::src::src::__support::CPP::limits::numeric_limits_impl;

/// An array of two elements that can be used in multiword operations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleWide {
    pub base: array<2>,
}

impl DoubleWide {
    #[inline]
    pub unsafe fn new(lo: usize, hi: usize) -> Self { Self { base: array::<2> { data: [lo, hi] } } }
}

/// Converts an unsigned value into a DoubleWide<half_width_t<T>>.
#[inline(always)]
pub unsafe fn split(value: u128) -> DoubleWide {
    DoubleWide::new(value as usize, (value >> numeric_limits_impl::DIGITS) as usize)
}

/// The high part of a DoubleWide value.
#[inline(always)]
pub unsafe fn hi(value: *const DoubleWide) -> usize { *array::<2>::index_const(value as *const array<2>, 1) }

/// The high part of an unsigned value.
#[inline(always)]
pub unsafe fn hi_u128(value: u128) -> usize { hi(&split(value)) }

/// Returns 'a' times 'b' in a DoubleWide<word>. Cannot overflow by construction.
#[inline]
pub unsafe fn mul2(a: usize, b: usize) -> DoubleWide { split((a as u128).wrapping_mul(b as u128)) }

/// In-place 'dst op= rhs' with operation with carry propagation. Returns carry.
#[inline]
pub unsafe fn inplace_binop<const N: usize>(
    op_with_carry: Option<unsafe fn(usize, usize, usize, *mut usize) -> usize>,
    dst: *mut array<N>,
    rhs: *const array<N>,
) -> usize {
    let mut carry_out: usize = 0;
    for i in 0..N {
        let has_rhs_value = i < N;
        let rhs_value: usize = if has_rhs_value { *array::<N>::index_const(rhs, i) } else { 0 };
        let carry_in = carry_out;
        *array::<N>::index(dst, i) =
            rt::known(op_with_carry)(*array::<N>::index(dst, i), rhs_value, carry_in, &raw mut carry_out);
        // stop early when rhs is over and no carry is to be propagated.
        if !has_rhs_value && carry_out == 0 {
            break;
        }
    }
    carry_out
}

/// In-place addition. Returns carry.
#[inline]
pub unsafe fn add_with_carry<const N: usize>(dst: *mut array<N>, rhs: *const array<N>) -> usize {
    inplace_binop::<N>(Some(math_extras::add_with_carry), dst, rhs)
}

/// In-place subtraction. Returns borrow.
#[inline]
pub unsafe fn sub_with_borrow<const N: usize>(dst: *mut array<N>, rhs: *const array<N>) -> usize {
    inplace_binop::<N>(Some(math_extras::sub_with_borrow), dst, rhs)
}

/// In-place multiply-add. Returns carry.
/// i.e., 'dst += b * c'
#[inline]
pub unsafe fn mul_add_with_carry(dst: *mut array<2>, b: usize, c: usize) -> usize {
    add_with_carry::<2>(dst, &mul2(b, c).base)
}

/// An array of two elements serving as an accumulator during multiword
/// computations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Accumulator {
    pub base: array<2>,
}

impl Accumulator {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: array::<2> { data: [0, 0] } } }

    #[inline]
    pub unsafe fn advance(this: *mut Self, carry_in: usize) -> usize {
        let result = *array::<2>::front(this as *mut array<2>);
        *array::<2>::front(this as *mut array<2>) = *array::<2>::back::<1>(this as *mut array<2>);
        *array::<2>::back::<1>(this as *mut array<2>) = carry_in;
        result
    }

    #[inline]
    pub unsafe fn sum(this: *const Self) -> usize { *array::<2>::front_const(this as *const array<2>) }

    #[inline]
    pub unsafe fn carry(this: *const Self) -> usize { *array::<2>::back_const(this as *const array<2>) }
}

/// Multiplication of 'lhs' by 'rhs' into 'dst'. Returns carry.
/// This function is safe to use for signed numbers.
/// https://stackoverflow.com/a/20793834
/// https://pages.cs.wisc.edu/%7Emarkhill/cs354/Fall2008/beyond354/int.mult.html
#[inline]
pub unsafe fn multiply_with_carry<const O: usize, const M: usize>(
    dst: *mut array<O>,
    lhs: *const array<M>,
    rhs: *const array<1>,
) -> usize {
    let mut acc = Accumulator::new();
    let step = MultiplyWithCarryClosure::<O, M> { acc: &raw mut acc, lhs, rhs, dst };
    for i in 0..O {
        MultiplyWithCarryClosure::<O, M>::call(&raw const step, i);
    }
    Accumulator::carry(&raw const acc)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultiplyWithCarryClosure<const O: usize, const M: usize> {
    pub acc: *mut Accumulator,
    pub lhs: *const array<M>,
    pub rhs: *const array<1>,
    pub dst: *mut array<O>,
}

impl<const O: usize, const M: usize> MultiplyWithCarryClosure<O, M> {
    #[inline]
    pub unsafe fn call(this: *const Self, i: usize) {
        let lower_idx: usize = if i < 1 { 0 } else { i - 1 + 1 };
        let upper_idx: usize = if i < M { i } else { M - 1 };
        let mut carry: usize = 0;
        let mut j = lower_idx;
        while j <= upper_idx {
            carry = carry.wrapping_add(mul_add_with_carry(
                (*this).acc as *mut array<2>,
                *array::<M>::index_const((*this).lhs, j),
                *array::<1>::index_const((*this).rhs, i.wrapping_sub(j)),
            ));
            j = j.wrapping_add(1);
        }
        *array::<O>::index((*this).dst, i) = Accumulator::advance((*this).acc, carry);
    }
}

pub trait QuickMulHi<const N: usize>: Sized {
    unsafe fn quick_mul_hi(dst: Self, lhs: *const array<N>, rhs: *const array<N>);
}

#[inline(always)]
pub unsafe fn quick_mul_hi_1(dst: *mut array<1>, lhs: *const array<1>, rhs: *const array<1>) {
    // LIBC_TYPES_HAS_INT64
    // LIBC_TYPES_HAS_INT128
    *array::<1>::index(dst, 0) =
        hi_u128((*array::<1>::index_const(lhs, 0) as u128).wrapping_mul(*array::<1>::index_const(rhs, 0) as u128));
}

#[inline(always)]
pub unsafe fn quick_mul_hi<const N: usize, const M: usize>(
    dst: *mut array<N>,
    lhs: *const array<N>,
    rhs: *const array<N>,
) {
    let mut acc = Accumulator::new();
    let mut carry: usize = 0;
    // First round of accumulation for those at N - 1 in the full product.
    for i in 0..N {
        carry = carry.wrapping_add(mul_add_with_carry(
            &raw mut acc.base,
            *array::<N>::index_const(lhs, i),
            *array::<N>::index_const(rhs, N - 1 - i),
        ));
    }
    for i in N..2usize * N - 1 {
        Accumulator::advance(&raw mut acc, carry);
        carry = 0;
        for j in i - N + 1..N {
            carry = carry.wrapping_add(mul_add_with_carry(
                &raw mut acc.base,
                *array::<N>::index_const(lhs, j),
                *array::<N>::index_const(rhs, i - j),
            ));
        }
        *array::<N>::index(dst, i - N) = Accumulator::sum(&raw const acc);
    }
    *array::<N>::back::<M>(dst) = Accumulator::carry(&raw const acc);
}

impl QuickMulHi<1> for *mut array<1> {
    #[inline(always)]
    unsafe fn quick_mul_hi(dst: Self, lhs: *const array<1>, rhs: *const array<1>) { quick_mul_hi_1(dst, lhs, rhs) }
}

impl QuickMulHi<2> for *mut array<2> {
    #[inline(always)]
    unsafe fn quick_mul_hi(dst: Self, lhs: *const array<2>, rhs: *const array<2>) {
        quick_mul_hi::<2, 1>(dst, lhs, rhs)
    }
}

impl QuickMulHi<4> for *mut array<4> {
    #[inline(always)]
    unsafe fn quick_mul_hi(dst: Self, lhs: *const array<4>, rhs: *const array<4>) {
        quick_mul_hi::<4, 3>(dst, lhs, rhs)
    }
}

/// An enum for the shift function below.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    LEFT,
    RIGHT,
}

pub trait Shift: Sized {
    unsafe fn shift(array: Self, offset: usize) -> Self;
}

/// A bitwise shift on an array of elements.
/// 'offset' must be less than TOTAL_BITS (i.e., sizeof(word) * CHAR_BIT * N)
/// otherwise the behavior is undefined.
#[inline]
pub unsafe fn shift_left_2(array: array<2>, offset: usize) -> array<2> {
    let mut tmp = bit_cast::<array<2>, u128>(&raw const array);
    tmp = tmp.wrapping_shl(offset as u32);
    bit_cast::<u128, array<2>>(&raw const tmp)
}

#[inline]
pub unsafe fn shift_left_4(mut array: array<4>, offset: usize) -> array<4> {
    let word_bits = numeric_limits_impl::DIGITS as usize;
    if offset == 0 {
        return array;
    }
    let at = ShiftClosure::<{ Direction::LEFT as u32 }> { _empty: 0 };
    let safe_get_at = ShiftClosure_2::<{ Direction::LEFT as u32 }> { at: &raw const at, array: &raw mut array };
    let index_offset = offset / word_bits;
    let bit_offset = offset % word_bits;
    let mut out = array::<4> { data: [0; 4] };
    for index in 0..4usize {
        let part1 = ShiftClosure_2::<{ Direction::LEFT as u32 }>::call(&raw const safe_get_at, index + index_offset);
        let part2 =
            ShiftClosure_2::<{ Direction::LEFT as u32 }>::call(&raw const safe_get_at, index + index_offset + 1);
        let dst = array::<4>::index(
            &raw mut out,
            ShiftClosure::<{ Direction::LEFT as u32 }>::call(&raw const at, index) as u32 as usize,
        );
        if bit_offset == 0 {
            *dst = part1; // no crosstalk between parts.
        } else {
            *dst = (part1 << bit_offset) | (part2 >> (word_bits - bit_offset));
        }
    }
    out
}

pub trait Shift_2: Sized {
    unsafe fn shift(array: Self, offset: usize) -> Self;
}

#[inline]
pub unsafe fn shift_right_2(array: array<2>, offset: usize) -> array<2> {
    let mut tmp = bit_cast::<array<2>, u128>(&raw const array);
    tmp = tmp.wrapping_shr(offset as u32);
    bit_cast::<u128, array<2>>(&raw const tmp)
}

#[inline]
pub unsafe fn shift_right_4(mut array: array<4>, offset: usize) -> array<4> {
    let word_bits = numeric_limits_impl::DIGITS as usize;
    if offset == 0 {
        return array;
    }
    let at = ShiftClosure::<{ Direction::RIGHT as u32 }> { _empty: 0 };
    let safe_get_at = ShiftClosure_2::<{ Direction::RIGHT as u32 }> { at: &raw const at, array: &raw mut array };
    let index_offset = offset / word_bits;
    let bit_offset = offset % word_bits;
    let mut out = array::<4> { data: [0; 4] };
    for index in 0..4usize {
        let part1 = ShiftClosure_2::<{ Direction::RIGHT as u32 }>::call(&raw const safe_get_at, index + index_offset);
        let part2 =
            ShiftClosure_2::<{ Direction::RIGHT as u32 }>::call(&raw const safe_get_at, index + index_offset + 1);
        let dst = array::<4>::index(
            &raw mut out,
            ShiftClosure::<{ Direction::RIGHT as u32 }>::call(&raw const at, index) as u32 as usize,
        );
        if bit_offset == 0 {
            *dst = part1; // no crosstalk between parts.
        } else {
            *dst = (part1 >> bit_offset) | (part2 << (word_bits - bit_offset));
        }
    }
    out
}

impl Shift for array<2> {
    #[inline(always)]
    unsafe fn shift(array: Self, offset: usize) -> Self { shift_left_2(array, offset) }
}

impl Shift for array<4> {
    #[inline(always)]
    unsafe fn shift(array: Self, offset: usize) -> Self { shift_left_4(array, offset) }
}

impl Shift_2 for array<2> {
    #[inline(always)]
    unsafe fn shift(array: Self, offset: usize) -> Self { shift_right_2(array, offset) }
}

impl Shift_2 for array<4> {
    #[inline(always)]
    unsafe fn shift(array: Self, offset: usize) -> Self { shift_right_4(array, offset) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftClosure<const DIRECTION: u32> {
    pub _empty: u8,
}

impl ShiftClosure<{ Direction::LEFT as u32 }> {
    #[inline]
    pub unsafe fn call(this: *const Self, index: usize) -> i32 {
        // reverse iteration when direction == LEFT.
        4i32.wrapping_sub(index as i32).wrapping_sub(1)
    }
}

impl ShiftClosure<{ Direction::RIGHT as u32 }> {
    #[inline]
    pub unsafe fn call(this: *const Self, index: usize) -> i32 {
        // reverse iteration when direction == LEFT.
        index as i32
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftClosure_2<const DIRECTION: u32> {
    pub at: *const ShiftClosure<DIRECTION>,
    pub array: *mut array<4>,
}

impl<const DIRECTION: u32> ShiftClosure_2<DIRECTION> {
    #[inline]
    pub unsafe fn call(this: *const Self, index: usize) -> usize
    where
        ShiftClosure<DIRECTION>: Call,
    {
        // return appropriate value when accessing out of bound elements.
        let i = <ShiftClosure<DIRECTION> as Call>::call((*this).at, index);
        if i < 0 {
            return 0;
        }
        if i >= 4 {
            return 0;
        }
        *array::<4>::index((*this).array, i as u32 as usize)
    }
}

pub trait Call: Sized {
    unsafe fn call(this: *const Self, index: usize) -> i32;
}

impl Call for ShiftClosure<{ Direction::LEFT as u32 }> {
    #[inline(always)]
    unsafe fn call(this: *const Self, index: usize) -> i32 {
        ShiftClosure::<{ Direction::LEFT as u32 }>::call(this, index)
    }
}

impl Call for ShiftClosure<{ Direction::RIGHT as u32 }> {
    #[inline(always)]
    unsafe fn call(this: *const Self, index: usize) -> i32 {
        ShiftClosure::<{ Direction::RIGHT as u32 }>::call(this, index)
    }
}

/// iterating backward
#[inline]
pub unsafe fn countl_zero<const N: usize>(val: *const array<N>) -> i32 {
    // iterating backward
    let mut bit_count: i32 = 0;
    for i in 0..N {
        let word_count = bit::countl_zero(*array::<N>::index_const(val, N - i - 1));
        bit_count = bit_count.wrapping_add(word_count);
        if word_count != numeric_limits_impl::DIGITS {
            break;
        }
    }
    bit_count
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigInt<const BITS: usize, const N: usize> {
    pub val: array<N>,
}

impl BigInt<128, 2> {
    pub const BITS: usize = 128;

    pub const WORD_COUNT: usize = 128 / WORD_SIZE;

    /// Initialize the first word to |v| and the rest to 0.
    #[inline]
    pub unsafe fn construct_from_v_u128(this: *mut Self, mut v: u128) {
        (*this).val = array::<2> { data: [0; 2] };
        let is_neg = v < 0;
        for i in 0..Self::WORD_COUNT {
            if v == 0 {
                Self::extend::<{ Self::WORD_COUNT }>(this, i, is_neg);
                return;
            }
            *array::<2>::index(&raw mut (*this).val, i) = v as usize;
            v = v.wrapping_shr(WORD_SIZE as u32);
        }
    }

    #[inline]
    pub unsafe fn construct_from_v_u32(this: *mut Self, mut v: u32) {
        (*this).val = array::<2> { data: [0; 2] };
        let is_neg = v < 0;
        for i in 0..Self::WORD_COUNT {
            if v == 0 {
                Self::extend::<{ Self::WORD_COUNT }>(this, i, is_neg);
                return;
            }
            *array::<2>::index(&raw mut (*this).val, i) = v as usize;
            v = 0;
        }
    }

    #[inline]
    pub unsafe fn add_assign(this: *mut Self, other: *const Self) -> *mut Self {
        Self::add_overflow(this, other); // Returned carry value is ignored.
        this
    }

    #[inline]
    pub unsafe fn sub(self, other: *const Self) -> Self {
        let mut result = self;
        Self::sub_overflow(&raw mut result, other); // Returned carry value is ignored.
        result
    }

    #[inline]
    pub unsafe fn sub_move(self, other: *mut Self) -> Self {
        let mut result = self;
        Self::sub_overflow(&raw mut result, other); // Returned carry value is ignored.
        result
    }

    #[inline]
    pub unsafe fn shl(self, s: usize) -> Self { Self::new(shift_left_2(self.val, s)) }

    #[inline]
    pub unsafe fn shr(self, s: usize) -> Self { Self::new(shift_right_2(self.val, s)) }

    #[inline]
    pub unsafe fn bitnot(this: *const Self) -> Self {
        let mut result: Self = rt::zeroed!(Self);
        for i in 0..Self::WORD_COUNT {
            *Self::index_mut(&raw mut result, i) = !*array::<2>::index_const(&raw const (*this).val, i);
        }
        result
    }
}

impl BigInt<256, 4> {
    pub const BITS: usize = 256;

    pub const WORD_COUNT: usize = 256 / WORD_SIZE;

    #[inline]
    pub unsafe fn from_256(words: *const array<4>) -> Self {
        let mut this = Self { val: array::<4> { data: [0; 4] } };
        this.val = *words;
        this
    }

    #[inline]
    pub unsafe fn sub(this: *const Self, other: *const Self) -> Self {
        let mut result = *this;
        Self::sub_overflow(&raw mut result, other); // Returned carry value is ignored.
        result
    }

    #[inline]
    pub unsafe fn sub_move(this: *const Self, other: *mut Self) -> Self {
        let mut result = *this;
        Self::sub_overflow(&raw mut result, other); // Returned carry value is ignored.
        result
    }

    #[inline]
    pub unsafe fn shl(this: *const Self, s: usize) -> Self { Self::from_256(&shift_left_4((*this).val, s)) }

    #[inline]
    pub unsafe fn shr(this: *const Self, s: usize) -> Self { Self::from_256(&shift_right_4((*this).val, s)) }
}

pub const WORD_SIZE: usize = size_of::<usize>() * 8;

impl BigInt<64, 1> {
    pub const WORD_COUNT: usize = 64 / WORD_SIZE;
}

impl<const BITS: usize, const N: usize> BigInt<BITS, N> {
    /// Construct a BigInt from a C array.
    #[inline]
    pub unsafe fn construct<const M: usize>(this: *mut Self, nums: *const [usize; N]) {
        (*this).val = array::<N> { data: [0; N] };
        for i in 0..M {
            *array::<N>::index(&raw mut (*this).val, i) = *(nums as *const usize).add(i);
        }
    }

    #[inline]
    pub unsafe fn new(words: array<N>) -> Self {
        let mut this = Self { val: array::<N> { data: [0; N] } };
        this.val = words;
        this
    }

    #[inline]
    pub unsafe fn construct_from_v<const M: usize>(this: *mut Self, mut v: i32) {
        (*this).val = array::<N> { data: [0; N] };
        let is_neg = v < 0;
        for i in 0..M {
            if v == 0 {
                Self::extend::<M>(this, i, is_neg);
                return;
            }
            *array::<N>::index(&raw mut (*this).val, i) = v as usize;
            v = 0;
        }
    }

    #[inline]
    pub unsafe fn construct_from_v_usize<const M: usize>(this: *mut Self, mut v: usize) {
        (*this).val = array::<N> { data: [0; N] };
        let is_neg = v < 0;
        for i in 0..M {
            if v == 0 {
                Self::extend::<M>(this, i, is_neg);
                return;
            }
            *array::<N>::index(&raw mut (*this).val, i) = v;
            v = 0;
        }
    }

    #[inline]
    pub unsafe fn to_usize(this: *const Self) -> usize { Self::to(this) }

    #[inline]
    pub unsafe fn to(this: *const Self) -> usize {
        let lo = *array::<N>::index_const(&raw const (*this).val, 0);
        lo
    }

    #[inline]
    pub unsafe fn is_zero(this: *const Self) -> bool {
        for part in rt::values(array::<N>::begin(&raw const (*this).val), array::<N>::end(&raw const (*this).val)) {
            if part != 0 {
                return false;
            }
        }
        true
    }

    /// Add 'rhs' to this number and store the result in this number.
    /// Returns the carry value produced by the addition operation.
    #[inline]
    pub unsafe fn add_overflow(this: *mut Self, rhs: *const Self) -> usize {
        add_with_carry::<N>(&raw mut (*this).val, &raw const (*rhs).val)
    }

    /// This will only apply when initializing a variable from constant values, so
    /// it will always use the constexpr version of add_with_carry.
    #[inline]
    pub unsafe fn add(this: *const Self, other: *mut Self) -> Self {
        // We use addition commutativity to reuse 'other' and prevent allocation.
        Self::add_overflow(other, this); // Returned carry value is ignored.
        *other
    }

    /// Subtract 'rhs' to this number and store the result in this number.
    /// Returns the carry value produced by the subtraction operation.
    #[inline]
    pub unsafe fn sub_overflow(this: *mut Self, rhs: *const Self) -> usize {
        sub_with_borrow::<N>(&raw mut (*this).val, &raw const (*rhs).val)
    }

    /// Return the full product.
    #[inline]
    pub unsafe fn ful_mul<const M: usize, const K: usize>(
        this: *const Self,
        other: *const BigInt<64, 1>,
    ) -> BigInt<M, K> {
        let mut result: BigInt<M, K> = rt::zeroed::<BigInt<M, K>>();
        multiply_with_carry::<K, N>(&raw mut result.val, &raw const (*this).val, &raw const (*other).val);
        result
    }

    /// Fast hi part of the full product.  The normal product `operator*` returns
    /// `Bits` least significant bits of the full product, while this function will
    /// approximate `Bits` most significant bits of the full product with errors
    /// bounded by:
    ///   0 <= (a.full_mul(b) >> Bits) - a.quick_mul_hi(b)) <= max(WORD_COUNT - 1,
    ///   1)
    /// (when WORD_COUNT == 1 and WordType is natively supported by a double-width
    /// integer type, the error is 0; otherwise when split into half-words, the
    /// error is bounded by 1).
    ///
    /// An example usage of this is to quickly (but less accurately) compute the
    /// product of (normalized) mantissas of floating point numbers:
    ///   (mant_1, mant_2) -> quick_mul_hi -> normalize leading bit
    /// is much more efficient than:
    ///   (mant_1, mant_2) -> ful_mul -> normalize leading bit
    ///                    -> convert back to same Bits width by shifting/rounding,
    /// especially for higher precisions.
    ///
    /// Performance summary:
    ///   Number of 64-bit x 64-bit -> 128-bit multiplications performed.
    ///   Bits  WORD_COUNT  ful_mul  quick_mul_hi  Error bound
    ///     64      1         1           1            0 (1 without int128)
    ///    128      2         4           3            1
    ///    196      3         9           6            2
    ///    256      4        16          10            3
    ///    512      8        64          36            7
    #[inline(always)]
    pub unsafe fn quick_mul_hi(this: *const Self, other: *const Self) -> Self
    where
        *mut array<N>: QuickMulHi<N>,
    {
        let mut result: Self = rt::zeroed::<BigInt<BITS, N>>();
        <*mut array<N> as QuickMulHi<N>>::quick_mul_hi(
            &raw mut result.val,
            &raw const (*this).val,
            &raw const (*other).val,
        );
        result
    }

    #[inline]
    pub unsafe fn shl_assign(this: *mut Self, s: usize) -> *mut Self
    where
        array<N>: Shift,
    {
        (*this).val = <array<N> as Shift>::shift((*this).val, s);
        this
    }

    #[inline]
    pub unsafe fn shr_assign(this: *mut Self, s: usize) -> *mut Self
    where
        array<N>: Shift_2,
    {
        (*this).val = <array<N> as Shift_2>::shift((*this).val, s);
        this
    }

    /// Return the i-th word of the number.
    #[inline]
    pub unsafe fn index(this: *const Self, i: usize) -> *const usize {
        array::<N>::index_const(&raw const (*this).val, i)
    }

    /// Return the i-th word of the number.
    #[inline]
    pub unsafe fn index_mut(this: *mut Self, i: usize) -> *mut usize { array::<N>::index(&raw mut (*this).val, i) }

    #[inline]
    pub unsafe fn extend<const M: usize>(this: *mut Self, index: usize, is_neg: bool) {
        let value: usize = if is_neg { numeric_limits_impl::max() } else { numeric_limits_impl::min() };
        for i in index..M {
            *array::<N>::index(&raw mut (*this).val, i) = value;
        }
    }
}

/// & and &=
#[inline]
pub unsafe fn bitand<const BITS: usize, const N: usize, const M: usize>(
    lhs: *const BigInt<BITS, N>,
    rhs: *const BigInt<BITS, N>,
) -> BigInt<BITS, N> {
    // & and &=
    let mut result: BigInt<BITS, N> = rt::zeroed::<BigInt<BITS, N>>();
    for i in 0..M {
        *BigInt::<BITS, N>::index_mut(&raw mut result, i) =
            *BigInt::<BITS, N>::index(lhs, i) & *BigInt::<BITS, N>::index(rhs, i);
    }
    result
}

#[inline]
pub unsafe fn bitand_assign(lhs: *mut BigInt<128, 2>, rhs: *const BigInt<128, 2>) -> BigInt<128, 2> {
    // & and &=
    for i in 0..BigInt::<128, 2>::WORD_COUNT {
        *BigInt::<128, 2>::index_mut(lhs, i) &= *BigInt::<128, 2>::index(rhs, i);
    }
    *lhs
}

/// | and |=
#[inline]
pub unsafe fn bitor(lhs: *const BigInt<128, 2>, rhs: *const BigInt<128, 2>) -> BigInt<128, 2> {
    // | and |=
    let mut result: BigInt<128, 2> = rt::zeroed!(BigInt<128, 2>);
    for i in 0..BigInt::<128, 2>::WORD_COUNT {
        *BigInt::<128, 2>::index_mut(&raw mut result, i) =
            *BigInt::<128, 2>::index(lhs, i) | *BigInt::<128, 2>::index(rhs, i);
    }
    result
}

#[inline]
pub unsafe fn ge<const BITS: usize, const N: usize, const M: usize>(
    lhs: *const BigInt<BITS, N>,
    rhs: *const BigInt<BITS, N>,
) -> bool {
    cmp::<BITS, N, M>(lhs, rhs) >= 0
}

#[inline]
pub unsafe fn lt(lhs: *const BigInt<128, 2>, rhs: *const BigInt<128, 2>) -> bool {
    cmp::<128, 2, { BigInt::<128, 2>::WORD_COUNT }>(lhs, rhs) < 0
}

#[inline]
pub unsafe fn le(lhs: *const BigInt<128, 2>, rhs: *const BigInt<128, 2>) -> bool {
    cmp::<128, 2, { BigInt::<128, 2>::WORD_COUNT }>(lhs, rhs) <= 0
}

#[inline]
pub unsafe fn cmp<const BITS: usize, const N: usize, const M: usize>(
    lhs: *const BigInt<BITS, N>,
    rhs: *const BigInt<BITS, N>,
) -> i32 {
    let compare = CmpClosure::<BITS> { _empty: 0 };
    let mut i = M;
    while {
        let v = i;
        i = v.wrapping_sub(1);
        v
    } > 0
    {
        let cmp = CmpClosure::<BITS>::call(
            &raw const compare,
            *BigInt::<BITS, N>::index(lhs, i),
            *BigInt::<BITS, N>::index(rhs, i),
        );
        if cmp != 0 {
            return cmp;
        }
    }
    0
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CmpClosure<const BITS: usize> {
    pub _empty: u8,
}

impl<const BITS: usize> CmpClosure<BITS> {
    #[inline]
    pub unsafe fn call(this: *const Self, a: usize, b: usize) -> i32 {
        if a == b {
            0
        } else if a > b {
            1
        } else {
            -1
        }
    }
}

/// Specialization of cpp::countl_zero ('bit.h') for BigInt.
#[inline]
pub unsafe fn countl_zero_bigint<const N: usize, const M: usize>(value: *const BigInt<N, M>) -> i32 {
    countl_zero::<M>(&raw const (*value).val)
}
