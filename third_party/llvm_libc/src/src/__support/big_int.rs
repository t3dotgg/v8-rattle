//===-- A class to manipulate wide integers. --------------------*- C++ -*-===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/llvm-libc/src/src/__support/big_int.h

use crate::third_party::llvm_libc::src::src::__support::CPP::bit;
use crate::third_party::llvm_libc::src::src::__support::CPP::array::array;
use crate::third_party::llvm_libc::src::src::__support::CPP::bit::bit_cast;
use crate::third_party::llvm_libc::src::src::__support::CPP::limits::numeric_limits_impl;
use crate::third_party::llvm_libc::src::src::__support::FPUtil::dyadic_float::{Construct, Sub};
use crate::third_party::llvm_libc::src::src::__support::math_extras::{add_with_carry_plain, sub_with_borrow_plain};
use rt::{Place as _, Ptr, Text as _};

/// An array of two elements that can be used in multiword operations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleWide {
    pub base: array<2>,
}

rt::derives!(DoubleWide, base: array<2>);

impl DoubleWide {
    #[inline]
    pub unsafe fn new(lo: usize, hi: usize) -> Self { Self { base: array::<2> { data: [lo, hi] } } }
}

/// Converts an unsigned value into a DoubleWide<half_width_t<T>>.
#[inline(always)]
pub unsafe fn split(value: u128) -> DoubleWide {
    DoubleWide::new(value as usize, value.wrapping_shr(numeric_limits_impl::DIGITS as u32) as usize)
}

/// The high part of a DoubleWide value.
#[inline(always)]
pub unsafe fn hi(value: Ptr<DoubleWide>) -> usize { *value.index(1) }

/// The high part of an unsigned value.
#[inline(always)]
pub unsafe fn hi_u128(value: u128) -> usize { hi(Ptr::to(&mut split(value))) }

/// Returns 'a' times 'b' in a DoubleWide<word>. Cannot overflow by construction.
#[inline]
pub unsafe fn mul2(a: usize, b: usize) -> DoubleWide { split((a as u128).wrapping_mul(b as u128)) }

/// In-place 'dst op= rhs' with operation with carry propagation. Returns carry.
#[inline]
pub unsafe fn inplace_binop<const N: usize>(
    op_with_carry: Option<unsafe fn(usize, usize, usize, *mut usize) -> usize>,
    dst: Ptr<array<N>>,
    rhs: Ptr<array<N>>,
) -> usize {
    let mut carry_out: usize = 0;
    for i in 0..N {
        let has_rhs_value = i < N;
        let rhs_value: usize = if has_rhs_value { *rhs.index(i) } else { 0 };
        let carry_in = carry_out;
        *dst.index_mut(i).m() = rt::known(op_with_carry)(*dst.index_mut(i), rhs_value, carry_in, carry_out.p().raw());
        // stop early when rhs is over and no carry is to be propagated.
        if !has_rhs_value && carry_out == 0 {
            break;
        }
    }
    carry_out
}

/// In-place addition. Returns carry.
#[inline]
pub unsafe fn add_with_carry<const N: usize>(dst: Ptr<array<N>>, rhs: Ptr<array<N>>) -> usize {
    inplace_binop(Some(add_with_carry_plain), dst, rhs)
}

/// In-place subtraction. Returns borrow.
#[inline]
pub unsafe fn sub_with_borrow<const N: usize>(dst: Ptr<array<N>>, rhs: Ptr<array<N>>) -> usize {
    inplace_binop(Some(sub_with_borrow_plain), dst, rhs)
}

/// In-place multiply-add. Returns carry.
/// i.e., 'dst += b * c'
#[inline]
pub unsafe fn mul_add_with_carry(dst: Ptr<array<2>>, b: usize, c: usize) -> usize {
    add_with_carry(dst, Ptr::to(&mut mul2(b, c).base))
}

/// An array of two elements serving as an accumulator during multiword
/// computations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Accumulator {
    pub base: array<2>,
}

rt::derives!(Accumulator, base: array<2>);

impl Accumulator {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: array::<2> { data: [0, 0] } } }

    #[inline]
    pub unsafe fn advance(&self, carry_in: usize) -> usize {
        let result = *self.front_mut();
        *self.front_mut().m() = *self.back_mut();
        *self.back_mut().m() = carry_in;
        result
    }

    #[inline]
    pub unsafe fn sum(&self) -> usize { *self.front() }

    #[inline]
    pub unsafe fn carry(&self) -> usize { *self.back() }
}

/// Multiplication of 'lhs' by 'rhs' into 'dst'. Returns carry.
/// This function is safe to use for signed numbers.
/// https://stackoverflow.com/a/20793834
/// https://pages.cs.wisc.edu/%7Emarkhill/cs354/Fall2008/beyond354/int.mult.html
#[inline]
pub unsafe fn multiply_with_carry<const O: usize, const M: usize>(
    dst: Ptr<array<O>>,
    lhs: Ptr<array<M>>,
    rhs: Ptr<array<1>>,
) -> usize {
    let mut acc = Accumulator::new();
    let step = {
        let acc = acc.p();
        move |i: usize| {
            let lower_idx: usize = if i < 1 { 0 } else { i.wrapping_sub(1).wrapping_add(1) };
            let upper_idx: usize = if i < M { i } else { M - 1 };
            let mut carry: usize = 0;
            let mut j = lower_idx;
            while j <= upper_idx {
                carry =
                    carry.wrapping_add(mul_add_with_carry(acc.cast(), *lhs.index(j), *rhs.index(i.wrapping_sub(j))));
                j = j.wrapping_add(1);
            }
            *dst.index_mut(i).m() = acc.advance(carry);
        }
    };
    for i in 0..O {
        step(i);
    }
    acc.carry()
}

#[inline(always)]
pub unsafe fn quick_mul_hi_1(dst: Ptr<array<1>>, lhs: Ptr<array<1>>, rhs: Ptr<array<1>>) {
    // LIBC_TYPES_HAS_INT64
    // LIBC_TYPES_HAS_INT128
    *dst.index_mut(0).m() = hi_u128((*lhs.index(0) as u128).wrapping_mul(*rhs.index(0) as u128));
}

#[inline(always)]
pub unsafe fn quick_mul_hi<const N: usize>(dst: Ptr<array<N>>, lhs: Ptr<array<N>>, rhs: Ptr<array<N>>) {
    let mut acc = Accumulator::new();
    let mut carry: usize = 0;
    // First round of accumulation for those at N - 1 in the full product.
    for i in 0..N {
        carry =
            carry.wrapping_add(mul_add_with_carry(acc.base.p(), *lhs.index(i), *rhs.index((N - 1).wrapping_sub(i))));
    }
    for i in N..2usize * N - 1 {
        acc.advance(carry);
        carry = 0;
        for j in i.wrapping_sub(N).wrapping_add(1)..N {
            carry = carry.wrapping_add(mul_add_with_carry(acc.base.p(), *lhs.index(j), *rhs.index(i.wrapping_sub(j))));
        }
        *dst.index_mut(i.wrapping_sub(N)).m() = acc.sum();
    }
    *dst.back_mut().m() = acc.carry();
}

rt::forward!(Ptr<array<1>> as QuickMulHi: quick_mul_hi(dst: Self, lhs: Self, rhs: Self) = quick_mul_hi_1);
rt::forward!(Ptr<array<2>> as QuickMulHi: quick_mul_hi(dst: Self, lhs: Self, rhs: Self) = quick_mul_hi::<2>);
rt::forward!(Ptr<array<4>> as QuickMulHi: quick_mul_hi(dst: Self, lhs: Self, rhs: Self) = quick_mul_hi::<4>);

/// A bitwise shift on an array of elements.
/// 'offset' must be less than TOTAL_BITS (i.e., sizeof(word) * CHAR_BIT * N)
/// otherwise the behavior is undefined.
#[inline]
pub unsafe fn shift_left_2(array: array<2>, offset: usize) -> array<2> {
    let mut tmp = bit_cast::<u128, _>(array.p());
    tmp = tmp.wrapping_shl(offset as u32);
    bit_cast(tmp.p())
}

#[inline]
pub unsafe fn shift_left_4(mut array: array<4>, offset: usize) -> array<4> {
    let word_bits = numeric_limits_impl::DIGITS as usize;
    if offset == 0 {
        return array;
    }
    let is_neg = false;
    let at = |index: usize| -> i32 {
        // reverse iteration when direction == LEFT.
        4i32.wrapping_sub(index as i32).wrapping_sub(1)
    };
    let array = array.p();
    let safe_get_at = move |index: usize| -> usize {
        // return appropriate value when accessing out of bound elements.
        let i: i32 = at(index);
        if i < 0 {
            return 0;
        }
        if i >= 4 {
            return if is_neg { numeric_limits_impl::max() } else { 0 };
        }
        *array.index_mut(i as u32 as usize)
    };
    let index_offset = offset / word_bits;
    let bit_offset = offset % word_bits;
    let out = array::<4> { data: [0; 4] };
    for index in 0..4usize {
        let part1: usize = safe_get_at(index.wrapping_add(index_offset));
        let part2: usize = safe_get_at(index.wrapping_add(index_offset).wrapping_add(1));
        let dst = out.index_mut(at(index) as u32 as usize);
        if bit_offset == 0 {
            *dst.m() = part1; // no crosstalk between parts.
        } else {
            *dst.m() =
                part1.wrapping_shl(bit_offset as u32) | part2.wrapping_shr(word_bits.wrapping_sub(bit_offset) as u32);
        }
    }
    out
}

#[inline]
pub unsafe fn shift_right_2(array: array<2>, offset: usize) -> array<2> {
    let mut tmp = bit_cast::<u128, _>(array.p());
    tmp = tmp.wrapping_shr(offset as u32);
    bit_cast(tmp.p())
}

#[inline]
pub unsafe fn shift_right_4(mut array: array<4>, offset: usize) -> array<4> {
    let word_bits = numeric_limits_impl::DIGITS as usize;
    if offset == 0 {
        return array;
    }
    let is_neg = false;
    let at = |index: usize| -> i32 {
        // reverse iteration when direction == LEFT.
        index as i32
    };
    let array = array.p();
    let safe_get_at = move |index: usize| -> usize {
        // return appropriate value when accessing out of bound elements.
        let i: i32 = at(index);
        if i < 0 {
            return 0;
        }
        if i >= 4 {
            return if is_neg { numeric_limits_impl::max() } else { 0 };
        }
        *array.index_mut(i as u32 as usize)
    };
    let index_offset = offset / word_bits;
    let bit_offset = offset % word_bits;
    let out = array::<4> { data: [0; 4] };
    for index in 0..4usize {
        let part1: usize = safe_get_at(index.wrapping_add(index_offset));
        let part2: usize = safe_get_at(index.wrapping_add(index_offset).wrapping_add(1));
        let dst = out.index_mut(at(index) as u32 as usize);
        if bit_offset == 0 {
            *dst.m() = part1; // no crosstalk between parts.
        } else {
            *dst.m() =
                part1.wrapping_shr(bit_offset as u32) | part2.wrapping_shl(word_bits.wrapping_sub(bit_offset) as u32);
        }
    }
    out
}

rt::forward!(array<2> as Shift: shift(array: Self, offset: usize) -> Self = shift_left_2);
rt::forward!(array<4> as Shift: shift(array: Self, offset: usize) -> Self = shift_left_4);
rt::forward!(array<2> as Shift_2: shift(array: Self, offset: usize) -> Self = shift_right_2);
rt::forward!(array<4> as Shift_2: shift(array: Self, offset: usize) -> Self = shift_right_4);

/// iterating backward
#[inline]
pub unsafe fn countl_zero<const N: usize>(val: Ptr<array<N>>) -> i32 {
    // iterating backward
    let mut bit_count: i32 = 0;
    for i in 0..N {
        let word_count = bit::countl_zero(*val.index(N.wrapping_sub(i).wrapping_sub(1)));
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
    pub unsafe fn construct_from_value_u128(&self, mut v: u128) {
        self.m().val = array::<2> { data: [0; 2] };
        let is_neg = v < 0;
        for i in 0..Self::WORD_COUNT {
            if v == 0 {
                self.extend::<{ Self::WORD_COUNT }>(i, is_neg);
                return;
            }
            *self.val.index_mut(i).m() = v as usize;
            v = v.wrapping_shr(WORD_SIZE as u32);
        }
    }

    #[inline]
    pub unsafe fn construct_from_value_u32(&self, mut v: u32) {
        self.m().val = array::<2> { data: [0; 2] };
        let is_neg = v < 0;
        for i in 0..Self::WORD_COUNT {
            if v == 0 {
                self.extend::<{ Self::WORD_COUNT }>(i, is_neg);
                return;
            }
            *self.val.index_mut(i).m() = v as usize;
            v = 0;
        }
    }

    #[inline]
    pub unsafe fn add_assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.add_overflow(other); // Returned carry value is ignored.
        self.p()
    }

    #[inline]
    pub unsafe fn sub_copy(self, other: Ptr<Self>) -> Self {
        let result = self;
        result.sub_overflow(other); // Returned carry value is ignored.
        result
    }

    #[inline]
    pub unsafe fn sub(self, other: Ptr<Self>) -> Self {
        let result = self;
        result.sub_overflow(other); // Returned carry value is ignored.
        result
    }

    #[inline]
    pub unsafe fn shl(self, s: usize) -> Self { Self::new(shift_left_2(self.val, s)) }

    #[inline]
    pub unsafe fn shr(self, s: usize) -> Self { Self::new(shift_right_2(self.val, s)) }

    #[inline]
    pub unsafe fn bitnot(&self) -> Self {
        let result: Self = rt::zeroed!(Self);
        for i in 0..Self::WORD_COUNT {
            *result.index_mut(i).m() = !*self.val.index(i);
        }
        result
    }
}

impl BigInt<256, 4> {
    pub const BITS: usize = 256;

    pub const WORD_COUNT: usize = 256 / WORD_SIZE;

    #[inline]
    pub unsafe fn from_256(words: Ptr<array<4>>) -> Self {
        let mut this = Self { val: array::<4> { data: [0; 4] } };
        this.val = *words;
        this
    }

    #[inline]
    pub unsafe fn sub_copy(&self, other: Ptr<Self>) -> Self {
        let result = *self;
        result.sub_overflow(other); // Returned carry value is ignored.
        result
    }

    #[inline]
    pub unsafe fn sub(&self, other: Ptr<Self>) -> Self {
        let result = *self;
        result.sub_overflow(other); // Returned carry value is ignored.
        result
    }

    #[inline]
    pub unsafe fn shl(&self, s: usize) -> Self { Self::from_256(Ptr::to(&mut shift_left_4(self.val, s))) }

    #[inline]
    pub unsafe fn shr(&self, s: usize) -> Self { Self::from_256(Ptr::to(&mut shift_right_4(self.val, s))) }
}

pub const WORD_SIZE: usize = size_of::<usize>() * 8;

impl BigInt<64, 1> {
    pub const WORD_COUNT: usize = 64 / WORD_SIZE;
}

impl<const BITS: usize, const N: usize> BigInt<BITS, N> {
    /// Construct a BigInt from a C array.
    #[inline]
    pub unsafe fn construct<const M: usize>(&self, nums: Ptr<[usize; N]>) {
        self.m().val = array::<N> { data: [0; N] };
        for i in 0..M {
            *self.val.index_mut(i).m() = *nums.cast::<usize>().add(i);
        }
    }

    #[inline]
    pub unsafe fn new(words: array<N>) -> Self {
        let mut this = Self { val: array::<N> { data: [0; N] } };
        this.val = words;
        this
    }

    #[inline]
    pub unsafe fn construct_from_value<const M: usize>(&self, mut v: i32) {
        self.m().val = array::<N> { data: [0; N] };
        let is_neg = v < 0;
        for i in 0..M {
            if v == 0 {
                self.extend::<M>(i, is_neg);
                return;
            }
            *self.val.index_mut(i).m() = v as usize;
            v = 0;
        }
    }

    #[inline]
    pub unsafe fn construct_from_value_usize<const M: usize>(&self, mut v: usize) {
        self.m().val = array::<N> { data: [0; N] };
        let is_neg = v < 0;
        for i in 0..M {
            if v == 0 {
                self.extend::<M>(i, is_neg);
                return;
            }
            *self.val.index_mut(i).m() = v;
            v = 0;
        }
    }

    #[inline]
    pub unsafe fn to_value(&self) -> usize { self.to() }

    #[inline]
    pub unsafe fn to(&self) -> usize {
        let lo = *self.val.index(0);
        lo
    }

    #[inline]
    pub unsafe fn is_zero(&self) -> bool {
        for part in rt::values(self.val.begin(), self.val.end()) {
            if part != 0 {
                return false;
            }
        }
        true
    }

    /// Add 'rhs' to this number and store the result in this number.
    /// Returns the carry value produced by the addition operation.
    #[inline]
    pub unsafe fn add_overflow(&self, rhs: Ptr<Self>) -> usize { add_with_carry(self.val.p(), rhs.val.p()) }

    /// This will only apply when initializing a variable from constant values, so
    /// it will always use the constexpr version of add_with_carry.
    #[inline]
    pub unsafe fn add(&self, other: Ptr<Self>) -> Self {
        // We use addition commutativity to reuse 'other' and prevent allocation.
        other.add_overflow(self.p()); // Returned carry value is ignored.
        *other
    }

    /// Subtract 'rhs' to this number and store the result in this number.
    /// Returns the carry value produced by the subtraction operation.
    #[inline]
    pub unsafe fn sub_overflow(&self, rhs: Ptr<Self>) -> usize { sub_with_borrow(self.val.p(), rhs.val.p()) }

    /// Return the full product.
    #[inline]
    pub unsafe fn ful_mul<const M: usize, const K: usize>(&self, other: Ptr<BigInt<64, 1>>) -> BigInt<M, K> {
        let mut result: BigInt<M, K> = rt::zeroed::<BigInt<M, K>>();
        multiply_with_carry(result.val.p(), self.val.p(), other.val.p());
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
    pub unsafe fn quick_mul_hi(&self, other: Ptr<Self>) -> Self
    where
        Ptr<array<N>>: QuickMulHi,
    {
        let mut result: Self = rt::zeroed::<BigInt<BITS, N>>();
        <Ptr<array<N>> as QuickMulHi>::quick_mul_hi(result.val.p(), self.val.p(), other.val.p());
        result
    }

    #[inline]
    pub unsafe fn shl_assign(&self, s: usize) -> Ptr<Self>
    where
        array<N>: Shift,
    {
        self.m().val = <array<N> as Shift>::shift(self.val, s);
        self.p()
    }

    #[inline]
    pub unsafe fn shr_assign(&self, s: usize) -> Ptr<Self>
    where
        array<N>: Shift_2,
    {
        self.m().val = <array<N> as Shift_2>::shift(self.val, s);
        self.p()
    }

    /// Return the i-th word of the number.
    #[inline]
    pub unsafe fn index(&self, i: usize) -> Ptr<usize> { self.val.index(i) }

    /// Return the i-th word of the number.
    #[inline]
    pub unsafe fn index_mut(&self, i: usize) -> Ptr<usize> { self.val.index_mut(i) }

    #[inline]
    pub unsafe fn extend<const M: usize>(&self, index: usize, is_neg: bool) {
        let value: usize = if is_neg { numeric_limits_impl::max() } else { numeric_limits_impl::min() };
        for i in index..M {
            *self.val.index_mut(i).m() = value;
        }
    }
}

/// & and &=
#[inline]
pub unsafe fn bitand<const BITS: usize, const N: usize, const M: usize>(
    lhs: Ptr<BigInt<BITS, N>>,
    rhs: Ptr<BigInt<BITS, N>>,
) -> BigInt<BITS, N> {
    // & and &=
    let result: BigInt<BITS, N> = rt::zeroed::<BigInt<BITS, N>>();
    for i in 0..M {
        *result.index_mut(i).m() = *lhs.index(i) & *rhs.index(i);
    }
    result
}

#[inline]
pub unsafe fn bitand_assign(lhs: Ptr<BigInt<128, 2>>, rhs: Ptr<BigInt<128, 2>>) -> BigInt<128, 2> {
    // & and &=
    for i in 0..BigInt::<128, 2>::WORD_COUNT {
        *lhs.index_mut(i).m() &= *rhs.index(i);
    }
    *lhs
}

/// | and |=
#[inline]
pub unsafe fn bitor(lhs: Ptr<BigInt<128, 2>>, rhs: Ptr<BigInt<128, 2>>) -> BigInt<128, 2> {
    // | and |=
    let result: BigInt<128, 2> = rt::zeroed!(BigInt<128, 2>);
    for i in 0..BigInt::<128, 2>::WORD_COUNT {
        *result.index_mut(i).m() = *lhs.index(i) | *rhs.index(i);
    }
    result
}

#[inline]
pub unsafe fn ge<const BITS: usize, const N: usize, const M: usize>(
    lhs: Ptr<BigInt<BITS, N>>,
    rhs: Ptr<BigInt<BITS, N>>,
) -> bool {
    cmp::<_, _, M>(lhs, rhs) >= 0
}

#[inline]
pub unsafe fn lt(lhs: Ptr<BigInt<128, 2>>, rhs: Ptr<BigInt<128, 2>>) -> bool {
    cmp::<_, _, { BigInt::<128, 2>::WORD_COUNT }>(lhs, rhs) < 0
}

#[inline]
pub unsafe fn le(lhs: Ptr<BigInt<128, 2>>, rhs: Ptr<BigInt<128, 2>>) -> bool {
    cmp::<_, _, { BigInt::<128, 2>::WORD_COUNT }>(lhs, rhs) <= 0
}

#[inline]
pub unsafe fn cmp<const BITS: usize, const N: usize, const M: usize>(
    lhs: Ptr<BigInt<BITS, N>>,
    rhs: Ptr<BigInt<BITS, N>>,
) -> i32 {
    let compare = |a: usize, b: usize| {
        if a == b {
            0i32
        } else if a > b {
            1i32
        } else {
            -1i32
        }
    };
    let mut i = M;
    while {
        let v = i;
        i = v.wrapping_sub(1);
        v
    } > 0
    {
        let cmp: i32 = compare(*lhs.index(i), *rhs.index(i));
        if cmp != 0 {
            return cmp;
        }
    }
    0
}

rt::forward!(BigInt<128, 2> as Construct<u32, 0>: construct(&self, v: u32) = Self::construct_from_value_u32);

impl<const BITS: usize, const N: usize, const M: usize> Construct<usize, M> for BigInt<BITS, N> {
    #[inline(always)]
    unsafe fn construct(&self, v: usize) { BigInt::<BITS, N>::construct_from_value_usize::<M>(self, v) }
}

rt::forward!(BigInt<128, 2> as Sub: sub(self, other: Ptr<BigInt<128, 2>>) -> Self = Self::sub_copy);
rt::forward!(BigInt<256, 4> as Sub: sub(&self, other: Ptr<BigInt<256, 4>>) -> Self = Self::sub_copy);

pub trait QuickMulHi: Sized {
    unsafe fn quick_mul_hi(dst: Self, lhs: Self, rhs: Self);
}

pub trait Shift: Sized {
    unsafe fn shift(array: Self, offset: usize) -> Self;
}

pub trait Shift_2: Sized {
    unsafe fn shift(array: Self, offset: usize) -> Self;
}

/// Specialization of cpp::countl_zero ('bit.h') for BigInt.
#[inline]
pub unsafe fn countl_zero_bigint<const N: usize, const M: usize>(value: Ptr<BigInt<N, M>>) -> i32 {
    countl_zero(value.val.p())
}
