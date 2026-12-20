//===-- A class to manipulate wide integers. --------------------*- C++ -*-===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/llvm-libc/src/src/__support/big_int.h

use crate::third_party::llvm_libc::src::src::__support::CPP::array::array;
use crate::third_party::llvm_libc::src::src::__support::CPP::bit::{bit_cast, countl_zero_usize};
use crate::third_party::llvm_libc::src::src::__support::CPP::limits::numeric_limits_impl_usize_1;
use crate::third_party::llvm_libc::src::src::__support::math_extras::{add_with_carry_usize, sub_with_borrow_usize};

/// An array of two elements that can be used in multiword operations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleWide_usize {
    pub base: array<2>,
}

impl DoubleWide_usize {
    #[inline]
    pub unsafe fn new(lo: usize, hi: usize) -> Self { Self { base: array::<2> { Data: [lo, hi] } } }
}

/// Converts an unsigned value into a DoubleWide<half_width_t<T>>.
#[inline(always)]
pub unsafe fn split_u128(value: u128) -> DoubleWide_usize {
    DoubleWide_usize::new(value as usize, value.wrapping_shr(numeric_limits_impl_usize_1::digits as u32) as usize)
}

/// The high part of a DoubleWide value.
#[inline(always)]
pub unsafe fn hi_usize(value: *const DoubleWide_usize) -> usize {
    *array::<2>::op_index_const(value as *const array<2>, 1)
}

/// The high part of an unsigned value.
#[inline(always)]
pub unsafe fn hi_u128(value: u128) -> usize { hi_usize(&split_u128(value)) }

/// Returns 'a' times 'b' in a DoubleWide<word>. Cannot overflow by construction.
#[inline]
pub unsafe fn mul2_usize(a: usize, b: usize) -> DoubleWide_usize { split_u128((a as u128).wrapping_mul(b as u128)) }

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
        let rhs_value: usize = if has_rhs_value { *array::<N>::op_index_const(rhs, i) } else { 0 };
        let carry_in = carry_out;
        *array::<N>::op_index(dst, i) =
            rt::known(op_with_carry)(*array::<N>::op_index(dst, i), rhs_value, carry_in, &raw mut carry_out);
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
    inplace_binop::<N>(Some(add_with_carry_usize), dst, rhs)
}

/// In-place subtraction. Returns borrow.
#[inline]
pub unsafe fn sub_with_borrow<const N: usize>(dst: *mut array<N>, rhs: *const array<N>) -> usize {
    inplace_binop::<N>(Some(sub_with_borrow_usize), dst, rhs)
}

/// In-place multiply-add. Returns carry.
/// i.e., 'dst += b * c'
#[inline]
pub unsafe fn mul_add_with_carry_usize_2(dst: *mut array<2>, b: usize, c: usize) -> usize {
    add_with_carry::<2>(dst, &mul2_usize(b, c).base)
}

/// An array of two elements serving as an accumulator during multiword
/// computations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Accumulator_usize {
    pub base: array<2>,
}

impl Accumulator_usize {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: array::<2> { Data: [0, 0] } } }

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
    let mut acc = Accumulator_usize::new();
    let step = multiply_with_carry_Lambda::<O, M> { acc: &raw mut acc, lhs, rhs, dst };
    for i in 0..O {
        multiply_with_carry_Lambda::<O, M>::call(&raw const step, i);
    }
    Accumulator_usize::carry(&raw const acc)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct multiply_with_carry_Lambda<const O: usize, const M: usize> {
    pub acc: *mut Accumulator_usize,
    pub lhs: *const array<M>,
    pub rhs: *const array<1>,
    pub dst: *mut array<O>,
}

impl<const O: usize, const M: usize> multiply_with_carry_Lambda<O, M> {
    #[inline]
    pub unsafe fn call(this: *const Self, i: usize) {
        let lower_idx: usize = if i < 1 { 0 } else { i.wrapping_sub(1).wrapping_add(1) };
        let upper_idx: usize = if i < M { i } else { M - 1 };
        let mut carry: usize = 0;
        let mut j = lower_idx;
        while j <= upper_idx {
            carry = carry.wrapping_add(mul_add_with_carry_usize_2(
                (*this).acc as *mut array<2>,
                *array::<M>::op_index_const((*this).lhs, j),
                *array::<1>::op_index_const((*this).rhs, i.wrapping_sub(j)),
            ));
            j = j.wrapping_add(1);
        }
        *array::<O>::op_index((*this).dst, i) = Accumulator_usize::advance((*this).acc, carry);
    }
}

#[inline(always)]
pub unsafe fn quick_mul_hi_usize_1(dst: *mut array<1>, lhs: *const array<1>, rhs: *const array<1>) {
    // LIBC_TYPES_HAS_INT64
    // LIBC_TYPES_HAS_INT128
    *array::<1>::op_index(dst, 0) = hi_u128(
        (*array::<1>::op_index_const(lhs, 0) as u128).wrapping_mul(*array::<1>::op_index_const(rhs, 0) as u128),
    );
}

#[inline(always)]
pub unsafe fn quick_mul_hi<const N: usize, const M: usize>(
    dst: *mut array<N>,
    lhs: *const array<N>,
    rhs: *const array<N>,
) {
    let mut acc = Accumulator_usize::new();
    let mut carry: usize = 0;
    // First round of accumulation for those at N - 1 in the full product.
    for i in 0..N {
        carry = carry.wrapping_add(mul_add_with_carry_usize_2(
            &raw mut acc.base,
            *array::<N>::op_index_const(lhs, i),
            *array::<N>::op_index_const(rhs, (N - 1).wrapping_sub(i)),
        ));
    }
    for i in N..2usize * N - 1 {
        Accumulator_usize::advance(&raw mut acc, carry);
        carry = 0;
        for j in i.wrapping_sub(N).wrapping_add(1)..N {
            carry = carry.wrapping_add(mul_add_with_carry_usize_2(
                &raw mut acc.base,
                *array::<N>::op_index_const(lhs, j),
                *array::<N>::op_index_const(rhs, i.wrapping_sub(j)),
            ));
        }
        *array::<N>::op_index(dst, i.wrapping_sub(N)) = Accumulator_usize::sum(&raw const acc);
    }
    *array::<N>::back::<M>(dst) = Accumulator_usize::carry(&raw const acc);
}

/// A bitwise shift on an array of elements.
/// 'offset' must be less than TOTAL_BITS (i.e., sizeof(word) * CHAR_BIT * N)
/// otherwise the behavior is undefined.
#[inline]
pub unsafe fn shift_0_0_usize_2(array: array<2>, offset: usize) -> array<2> {
    let mut tmp = bit_cast::<array<2>, u128>(&raw const array);
    tmp = tmp.wrapping_shl(offset as u32);
    bit_cast::<u128, array<2>>(&raw const tmp)
}

#[inline]
pub unsafe fn shift_0_0_usize_4(mut array: array<4>, offset: usize) -> array<4> {
    let WORD_BITS = numeric_limits_impl_usize_1::digits as usize;
    if offset == 0 {
        return array;
    }
    let at = shift_Lambda_328::<0> { _empty: 0 };
    let safe_get_at = shift_Lambda_334::<0> { at: &raw const at, array: &raw mut array };
    let index_offset = offset / WORD_BITS;
    let bit_offset = offset % WORD_BITS;
    let mut out = array::<4> { Data: [0; 4] };
    for index in 0..4usize {
        let part1 = shift_Lambda_334::<0>::multiword_call_usize_const_90cb0(
            &raw const safe_get_at,
            index.wrapping_add(index_offset),
        );
        let part2 = shift_Lambda_334::<0>::multiword_call_usize_const_90cb0(
            &raw const safe_get_at,
            index.wrapping_add(index_offset).wrapping_add(1),
        );
        let dst = array::<4>::op_index(
            &raw mut out,
            shift_Lambda_328::<0>::multiword_call_usize_const_6bc60(&raw const at, index) as u32 as usize,
        );
        if bit_offset == 0 {
            *dst = part1; // no crosstalk between parts.
        } else {
            *dst =
                part1.wrapping_shl(bit_offset as u32) | part2.wrapping_shr(WORD_BITS.wrapping_sub(bit_offset) as u32);
        }
    }
    out
}

#[inline]
pub unsafe fn shift_1_0_usize_2(array: array<2>, offset: usize) -> array<2> {
    let mut tmp = bit_cast::<array<2>, u128>(&raw const array);
    tmp = tmp.wrapping_shr(offset as u32);
    bit_cast::<u128, array<2>>(&raw const tmp)
}

#[inline]
pub unsafe fn shift_1_0_usize_4(mut array: array<4>, offset: usize) -> array<4> {
    let WORD_BITS = numeric_limits_impl_usize_1::digits as usize;
    if offset == 0 {
        return array;
    }
    let at = shift_Lambda_328::<1> { _empty: 0 };
    let safe_get_at = shift_Lambda_334::<1> { at: &raw const at, array: &raw mut array };
    let index_offset = offset / WORD_BITS;
    let bit_offset = offset % WORD_BITS;
    let mut out = array::<4> { Data: [0; 4] };
    for index in 0..4usize {
        let part1 = shift_Lambda_334::<1>::multiword_call_usize_const_a0081(
            &raw const safe_get_at,
            index.wrapping_add(index_offset),
        );
        let part2 = shift_Lambda_334::<1>::multiword_call_usize_const_a0081(
            &raw const safe_get_at,
            index.wrapping_add(index_offset).wrapping_add(1),
        );
        let dst = array::<4>::op_index(
            &raw mut out,
            shift_Lambda_328::<1>::multiword_call_usize_const_54350(&raw const at, index) as u32 as usize,
        );
        if bit_offset == 0 {
            *dst = part1; // no crosstalk between parts.
        } else {
            *dst =
                part1.wrapping_shr(bit_offset as u32) | part2.wrapping_shl(WORD_BITS.wrapping_sub(bit_offset) as u32);
        }
    }
    out
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shift_Lambda_328<const DIRECTION: u32> {
    pub _empty: u8,
}

impl shift_Lambda_328<0> {
    #[inline]
    pub unsafe fn multiword_call_usize_const_6bc60(this: *const Self, index: usize) -> i32 {
        // reverse iteration when direction == LEFT.
        4i32.wrapping_sub(index as i32).wrapping_sub(1)
    }
}

impl shift_Lambda_328<1> {
    #[inline]
    pub unsafe fn multiword_call_usize_const_54350(this: *const Self, index: usize) -> i32 {
        // reverse iteration when direction == LEFT.
        index as i32
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shift_Lambda_334<const DIRECTION: u32> {
    pub at: *const shift_Lambda_328<DIRECTION>,
    pub array: *mut array<4>,
}

impl shift_Lambda_334<1> {
    #[inline]
    pub unsafe fn multiword_call_usize_const_a0081(this: *const Self, index: usize) -> usize {
        // return appropriate value when accessing out of bound elements.
        let i = shift_Lambda_328::<1>::multiword_call_usize_const_54350((*this).at, index);
        if i < 0 {
            return 0;
        }
        if i >= 4 {
            return 0;
        }
        *array::<4>::op_index((*this).array, i as u32 as usize)
    }
}

impl shift_Lambda_334<0> {
    #[inline]
    pub unsafe fn multiword_call_usize_const_90cb0(this: *const Self, index: usize) -> usize {
        // return appropriate value when accessing out of bound elements.
        let i = shift_Lambda_328::<0>::multiword_call_usize_const_6bc60((*this).at, index);
        if i < 0 {
            return 0;
        }
        if i >= 4 {
            return 0;
        }
        *array::<4>::op_index((*this).array, i as u32 as usize)
    }
}

/// iterating backward
#[inline]
pub unsafe fn countl_zero<const N: usize>(val: *const array<N>) -> i32 {
    // iterating backward
    let mut bit_count: i32 = 0;
    for i in 0..N {
        let word_count = countl_zero_usize(*array::<N>::op_index_const(val, N.wrapping_sub(i).wrapping_sub(1)));
        bit_count = bit_count.wrapping_add(word_count);
        if word_count != numeric_limits_impl_usize_1::digits {
            break;
        }
    }
    bit_count
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigInt<const Bits: usize, const N: usize> {
    pub val: array<N>,
}

impl BigInt<128, 2> {
    pub const __llvm_libc_cr_BITS_bc75d: usize = 128;

    pub const __llvm_libc_cr_WORD_COUNT_20684: usize = 128 / WORD_SIZE;

    /// Initialize the first word to |v| and the rest to 0.
    #[inline]
    pub unsafe fn ctor_u128_void(this: *mut Self, mut v: u128) {
        (*this).val = array::<2> { Data: [0; 2] };
        let is_neg = v < 0;
        for i in 0..Self::__llvm_libc_cr_WORD_COUNT_20684 {
            if v == 0 {
                Self::extend::<{ Self::__llvm_libc_cr_WORD_COUNT_20684 }>(this, i, is_neg);
                return;
            }
            *array::<2>::op_index(&raw mut (*this).val, i) = v as usize;
            v = v.wrapping_shr(WORD_SIZE as u32);
        }
    }

    #[inline]
    pub unsafe fn ctor_u32_void(this: *mut Self, mut v: u32) {
        (*this).val = array::<2> { Data: [0; 2] };
        let is_neg = v < 0;
        for i in 0..Self::__llvm_libc_cr_WORD_COUNT_20684 {
            if v == 0 {
                Self::extend::<{ Self::__llvm_libc_cr_WORD_COUNT_20684 }>(this, i, is_neg);
                return;
            }
            *array::<2>::op_index(&raw mut (*this).val, i) = v as usize;
            v = 0;
        }
    }

    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, other: *const Self) -> *mut Self {
        Self::add_overflow(this, other); // Returned carry value is ignored.
        this
    }

    #[inline]
    pub unsafe fn __llvm_libc_cr_op_sub_BigInt_128_0_ref_const_37126(self, other: *const Self) -> Self {
        let mut result = self;
        Self::sub_overflow(&raw mut result, other); // Returned carry value is ignored.
        result
    }

    #[inline]
    pub unsafe fn __llvm_libc_cr_op_sub_BigInt_128_0_ref_const_c1813(self, other: *mut Self) -> Self {
        let mut result = self;
        Self::sub_overflow(&raw mut result, other); // Returned carry value is ignored.
        result
    }

    #[inline]
    pub unsafe fn __llvm_libc_cr_op_shl_assign_usize_df13b(this: *mut Self, s: usize) -> *mut Self {
        (*this).val = shift_0_0_usize_2((*this).val, s);
        this
    }

    #[inline]
    pub unsafe fn __llvm_libc_cr_op_shl_usize_const_1f221(self, s: usize) -> Self {
        Self::new(shift_0_0_usize_2(self.val, s))
    }

    #[inline]
    pub unsafe fn __llvm_libc_cr_op_shr_assign_usize_daffb(this: *mut Self, s: usize) -> *mut Self {
        (*this).val = shift_1_0_usize_2((*this).val, s);
        this
    }

    #[inline]
    pub unsafe fn __llvm_libc_cr_op_shr_usize_const_e7c8a(self, s: usize) -> Self {
        Self::new(shift_1_0_usize_2(self.val, s))
    }

    #[inline]
    pub unsafe fn op_not(this: *const Self) -> Self {
        let mut result: Self = rt::zeroed!(Self);
        for i in 0..Self::__llvm_libc_cr_WORD_COUNT_20684 {
            *Self::op_index(&raw mut result, i) = !*array::<2>::op_index_const(&raw const (*this).val, i);
        }
        result
    }
}

impl BigInt<256, 4> {
    pub const __llvm_libc_cr_BITS_6db32: usize = 256;

    pub const __llvm_libc_cr_WORD_COUNT_d24bf: usize = 256 / WORD_SIZE;

    #[inline]
    pub unsafe fn new_array_usize_4_ref(words: *const array<4>) -> Self {
        let mut this = Self { val: array::<4> { Data: [0; 4] } };
        this.val = *words;
        this
    }

    #[inline]
    pub unsafe fn __llvm_libc_cr_op_sub_BigInt_256_0_ref_const_163ff(this: *const Self, other: *const Self) -> Self {
        let mut result = *this;
        Self::sub_overflow(&raw mut result, other); // Returned carry value is ignored.
        result
    }

    #[inline]
    pub unsafe fn __llvm_libc_cr_op_sub_BigInt_256_0_ref_const_5ee2d(this: *const Self, other: *mut Self) -> Self {
        let mut result = *this;
        Self::sub_overflow(&raw mut result, other); // Returned carry value is ignored.
        result
    }

    #[inline]
    pub unsafe fn __llvm_libc_cr_op_shl_assign_usize_13f2b(this: *mut Self, s: usize) -> *mut Self {
        (*this).val = shift_0_0_usize_4((*this).val, s);
        this
    }

    #[inline]
    pub unsafe fn __llvm_libc_cr_op_shl_usize_const_af6fc(this: *const Self, s: usize) -> Self {
        Self::new_array_usize_4_ref(&shift_0_0_usize_4((*this).val, s))
    }

    #[inline]
    pub unsafe fn __llvm_libc_cr_op_shr_assign_usize_ab2e7(this: *mut Self, s: usize) -> *mut Self {
        (*this).val = shift_1_0_usize_4((*this).val, s);
        this
    }

    #[inline]
    pub unsafe fn __llvm_libc_cr_op_shr_usize_const_6f452(this: *const Self, s: usize) -> Self {
        Self::new_array_usize_4_ref(&shift_1_0_usize_4((*this).val, s))
    }
}

pub const WORD_SIZE: usize = size_of::<usize>() * 8;

impl BigInt<64, 1> {
    pub const __llvm_libc_cr_WORD_COUNT_a7428: usize = 64 / WORD_SIZE;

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
    pub unsafe fn quick_mul_hi_BigInt_64_0_ref(this: *const Self, other: *const Self) -> Self {
        let mut result: Self = rt::zeroed!(Self);
        quick_mul_hi_usize_1(&raw mut result.val, &raw const (*this).val, &raw const (*other).val);
        result
    }
}

impl<const Bits: usize, const N: usize> BigInt<Bits, N> {
    /// Construct a BigInt from a C array.
    #[inline]
    pub unsafe fn ctor_usize_array_ref<const M: usize>(this: *mut Self, nums: *const [usize; N]) {
        (*this).val = array::<N> { Data: [0; N] };
        for i in 0..M {
            *array::<N>::op_index(&raw mut (*this).val, i) = *(nums as *const usize).add(i);
        }
    }

    #[inline]
    pub unsafe fn new(words: array<N>) -> Self {
        let mut this = Self { val: array::<N> { Data: [0; N] } };
        this.val = words;
        this
    }

    #[inline]
    pub unsafe fn ctor<const M: usize>(this: *mut Self, mut v: i32) {
        (*this).val = array::<N> { Data: [0; N] };
        let is_neg = v < 0;
        for i in 0..M {
            if v == 0 {
                Self::extend::<M>(this, i, is_neg);
                return;
            }
            *array::<N>::op_index(&raw mut (*this).val, i) = v as usize;
            v = 0;
        }
    }

    #[inline]
    pub unsafe fn ctor_usize<const M: usize>(this: *mut Self, mut v: usize) {
        (*this).val = array::<N> { Data: [0; N] };
        let is_neg = v < 0;
        for i in 0..M {
            if v == 0 {
                Self::extend::<M>(this, i, is_neg);
                return;
            }
            *array::<N>::op_index(&raw mut (*this).val, i) = v;
            v = 0;
        }
    }

    #[inline]
    pub unsafe fn to_usize(this: *const Self) -> usize { Self::to(this) }

    #[inline]
    pub unsafe fn to(this: *const Self) -> usize {
        let lo = *array::<N>::op_index_const(&raw const (*this).val, 0);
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
    pub unsafe fn op_add(this: *const Self, other: *mut Self) -> Self {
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

    #[inline(always)]
    pub unsafe fn quick_mul_hi<const M: usize>(this: *const Self, other: *const Self) -> Self {
        let mut result: Self = rt::zeroed::<BigInt<Bits, N>>();
        quick_mul_hi::<N, M>(&raw mut result.val, &raw const (*this).val, &raw const (*other).val);
        result
    }

    /// Return the i-th word of the number.
    #[inline]
    pub unsafe fn op_index_const(this: *const Self, i: usize) -> *const usize {
        array::<N>::op_index_const(&raw const (*this).val, i)
    }

    /// Return the i-th word of the number.
    #[inline]
    pub unsafe fn op_index(this: *mut Self, i: usize) -> *mut usize { array::<N>::op_index(&raw mut (*this).val, i) }

    #[inline]
    pub unsafe fn extend<const M: usize>(this: *mut Self, index: usize, is_neg: bool) {
        let value: usize = if is_neg { numeric_limits_impl_usize_1::max() } else { numeric_limits_impl_usize_1::min() };
        for i in index..M {
            *array::<N>::op_index(&raw mut (*this).val, i) = value;
        }
    }
}

/// & and &=
#[inline]
pub unsafe fn op_and<const Bits: usize, const N: usize, const M: usize>(
    lhs: *const BigInt<Bits, N>,
    rhs: *const BigInt<Bits, N>,
) -> BigInt<Bits, N> {
    // & and &=
    let mut result: BigInt<Bits, N> = rt::zeroed::<BigInt<Bits, N>>();
    for i in 0..M {
        *BigInt::<Bits, N>::op_index(&raw mut result, i) =
            *BigInt::<Bits, N>::op_index_const(lhs, i) & *BigInt::<Bits, N>::op_index_const(rhs, i);
    }
    result
}

#[inline]
pub unsafe fn op_and_assign(lhs: *mut BigInt<128, 2>, rhs: *const BigInt<128, 2>) -> BigInt<128, 2> {
    // & and &=
    for i in 0..BigInt::<128, 2>::__llvm_libc_cr_WORD_COUNT_20684 {
        *BigInt::<128, 2>::op_index(lhs, i) &= *BigInt::<128, 2>::op_index_const(rhs, i);
    }
    *lhs
}

/// | and |=
#[inline]
pub unsafe fn op_or(lhs: *const BigInt<128, 2>, rhs: *const BigInt<128, 2>) -> BigInt<128, 2> {
    // | and |=
    let mut result: BigInt<128, 2> = rt::zeroed!(BigInt<128, 2>);
    for i in 0..BigInt::<128, 2>::__llvm_libc_cr_WORD_COUNT_20684 {
        *BigInt::<128, 2>::op_index(&raw mut result, i) =
            *BigInt::<128, 2>::op_index_const(lhs, i) | *BigInt::<128, 2>::op_index_const(rhs, i);
    }
    result
}

#[inline]
pub unsafe fn op_ge<const Bits: usize, const N: usize, const M: usize>(
    lhs: *const BigInt<Bits, N>,
    rhs: *const BigInt<Bits, N>,
) -> bool {
    cmp::<Bits, N, M>(lhs, rhs) >= 0
}

#[inline]
pub unsafe fn op_lt(lhs: *const BigInt<128, 2>, rhs: *const BigInt<128, 2>) -> bool {
    cmp::<128, 2, { BigInt::<128, 2>::__llvm_libc_cr_WORD_COUNT_20684 }>(lhs, rhs) < 0
}

#[inline]
pub unsafe fn op_le(lhs: *const BigInt<128, 2>, rhs: *const BigInt<128, 2>) -> bool {
    cmp::<128, 2, { BigInt::<128, 2>::__llvm_libc_cr_WORD_COUNT_20684 }>(lhs, rhs) <= 0
}

#[inline]
pub unsafe fn cmp<const Bits: usize, const N: usize, const M: usize>(
    lhs: *const BigInt<Bits, N>,
    rhs: *const BigInt<Bits, N>,
) -> i32 {
    let compare = cmp_Lambda::<Bits> { _empty: 0 };
    let mut i = M;
    while {
        let v_1 = i;
        i = v_1.wrapping_sub(1);
        v_1
    } > 0
    {
        let cmp = cmp_Lambda::<Bits>::call(
            &raw const compare,
            *BigInt::<Bits, N>::op_index_const(lhs, i),
            *BigInt::<Bits, N>::op_index_const(rhs, i),
        );
        if cmp != 0 {
            return cmp;
        }
    }
    0
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cmp_Lambda<const Bits: usize> {
    pub _empty: u8,
}

impl<const Bits: usize> cmp_Lambda<Bits> {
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
pub unsafe fn countl_zero_1281<const N: usize, const M: usize>(value: *const BigInt<N, M>) -> i32 {
    countl_zero::<M>(&raw const (*value).val)
}
