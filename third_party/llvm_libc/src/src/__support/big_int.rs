//===-- A class to manipulate wide integers. --------------------*- C++ -*-===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/llvm-libc/src/src/__support/big_int.h

use crate::third_party::llvm_libc::src::src::__support::CPP::array::{
    array_usize_1, array_usize_2, array_usize_3, array_usize_4,
};
use crate::third_party::llvm_libc::src::src::__support::CPP::bit::{
    bit_cast_array_usize_2_u128, bit_cast_u128_array_usize_2, countl_zero_usize,
};
use crate::third_party::llvm_libc::src::src::__support::CPP::limits::numeric_limits_impl_usize_1;
use crate::third_party::llvm_libc::src::src::__support::macros::optimization::expects_bool_condition_bool;
use crate::third_party::llvm_libc::src::src::__support::math_extras::{add_with_carry_usize, sub_with_borrow_usize};

// An array of two elements that can be used in multiword operations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleWide_usize {
    pub base: array_usize_2,
}

impl DoubleWide_usize {
    #[inline]
    pub unsafe fn new(lo: usize, hi: usize) -> Self { Self { base: array_usize_2 { Data: [lo, hi] } } }
}

// Converts an unsigned value into a DoubleWide<half_width_t<T>>.
#[inline(always)]
pub unsafe fn split_u128(value: u128) -> DoubleWide_usize {
    DoubleWide_usize::new(value as usize, value.wrapping_shr(numeric_limits_impl_usize_1::digits as u32) as usize)
}

// The high part of a DoubleWide value.
#[inline(always)]
pub unsafe fn hi_usize(value: *const DoubleWide_usize) -> usize {
    *array_usize_2::op_index_const(value as *const array_usize_2, 1)
}

// The high part of an unsigned value.
#[inline(always)]
pub unsafe fn hi_u128(value: u128) -> usize { hi_usize(&split_u128(value)) }

// Returns 'a' times 'b' in a DoubleWide<word>. Cannot overflow by construction.
#[inline]
pub unsafe fn mul2_usize(a: usize, b: usize) -> DoubleWide_usize { split_u128((a as u128).wrapping_mul(b as u128)) }

// In-place 'dst op= rhs' with operation with carry propagation. Returns carry.
#[inline]
pub unsafe fn inplace_binop_fn_usize_2_2(
    op_with_carry: Option<unsafe fn(usize, usize, usize, *mut usize) -> usize>,
    dst: *mut array_usize_2,
    rhs: *const array_usize_2,
) -> usize {
    let mut carry_out: usize = 0;
    for i in 0..2usize {
        let has_rhs_value: bool = i < 2;
        let rhs_value: usize = if has_rhs_value { *array_usize_2::op_index_const(rhs, i) } else { 0 };
        let carry_in = carry_out;
        *array_usize_2::op_index(dst, i) =
            rt::known(op_with_carry)(*array_usize_2::op_index(dst, i), rhs_value, carry_in, &raw mut carry_out);
        // stop early when rhs is over and no carry is to be propagated.
        if !has_rhs_value && carry_out == 0 {
            break;
        }
    }
    carry_out
}

#[inline]
pub unsafe fn inplace_binop_fn_usize_4_4(
    op_with_carry: Option<unsafe fn(usize, usize, usize, *mut usize) -> usize>,
    dst: *mut array_usize_4,
    rhs: *const array_usize_4,
) -> usize {
    let mut carry_out: usize = 0;
    for i in 0..4usize {
        let has_rhs_value: bool = i < 4;
        let rhs_value: usize = if has_rhs_value { *array_usize_4::op_index_const(rhs, i) } else { 0 };
        let carry_in = carry_out;
        *array_usize_4::op_index(dst, i) =
            rt::known(op_with_carry)(*array_usize_4::op_index(dst, i), rhs_value, carry_in, &raw mut carry_out);
        // stop early when rhs is over and no carry is to be propagated.
        if !has_rhs_value && carry_out == 0 {
            break;
        }
    }
    carry_out
}

// In-place addition. Returns carry.
#[inline]
pub unsafe fn add_with_carry_usize_2_2(dst: *mut array_usize_2, rhs: *const array_usize_2) -> usize {
    inplace_binop_fn_usize_2_2(Some(add_with_carry_usize), dst, rhs)
}

#[inline]
pub unsafe fn add_with_carry_usize_4_4(dst: *mut array_usize_4, rhs: *const array_usize_4) -> usize {
    inplace_binop_fn_usize_4_4(Some(add_with_carry_usize), dst, rhs)
}

// In-place subtraction. Returns borrow.
#[inline]
pub unsafe fn sub_with_borrow_usize_2_2(dst: *mut array_usize_2, rhs: *const array_usize_2) -> usize {
    inplace_binop_fn_usize_2_2(Some(sub_with_borrow_usize), dst, rhs)
}

#[inline]
pub unsafe fn sub_with_borrow_usize_4_4(dst: *mut array_usize_4, rhs: *const array_usize_4) -> usize {
    inplace_binop_fn_usize_4_4(Some(sub_with_borrow_usize), dst, rhs)
}

// In-place multiply-add. Returns carry.
// i.e., 'dst += b * c'
#[inline]
pub unsafe fn mul_add_with_carry_usize_2(dst: *mut array_usize_2, b: usize, c: usize) -> usize {
    add_with_carry_usize_2_2(dst, &mul2_usize(b, c).base)
}

// An array of two elements serving as an accumulator during multiword
// computations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Accumulator_usize {
    pub base: array_usize_2,
}

impl Accumulator_usize {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: array_usize_2 { Data: [0, 0] } } }

    #[inline]
    pub unsafe fn advance(this: *mut Self, carry_in: usize) -> usize {
        let result = *array_usize_2::front(this as *mut array_usize_2);
        *array_usize_2::front(this as *mut array_usize_2) = *array_usize_2::back(this as *mut array_usize_2);
        *array_usize_2::back(this as *mut array_usize_2) = carry_in;
        result
    }

    #[inline]
    pub unsafe fn sum(this: *const Self) -> usize { *array_usize_2::front_const(this as *const array_usize_2) }

    #[inline]
    pub unsafe fn carry(this: *const Self) -> usize { *array_usize_2::back_const(this as *const array_usize_2) }
}

// Multiplication of 'lhs' by 'rhs' into 'dst'. Returns carry.
// This function is safe to use for signed numbers.
// https://stackoverflow.com/a/20793834
// https://pages.cs.wisc.edu/%7Emarkhill/cs354/Fall2008/beyond354/int.mult.html
#[inline]
pub unsafe fn multiply_with_carry_usize_2_1_1(
    dst: *mut array_usize_2,
    lhs: *const array_usize_1,
    rhs: *const array_usize_1,
) -> usize {
    let mut acc = Accumulator_usize::new();
    let step = multiply_with_carry_usize_2_1_1_Lambda { acc: &raw mut acc, lhs, rhs, dst };
    for i in 0..2usize {
        multiply_with_carry_usize_2_1_1_Lambda::call(&raw const step, i);
    }
    Accumulator_usize::carry(&raw const acc)
}

#[inline]
pub unsafe fn multiply_with_carry_usize_4_3_1(
    dst: *mut array_usize_4,
    lhs: *const array_usize_3,
    rhs: *const array_usize_1,
) -> usize {
    let mut acc = Accumulator_usize::new();
    let step = multiply_with_carry_usize_4_3_1_Lambda { acc: &raw mut acc, lhs, rhs, dst };
    for i in 0..4usize {
        multiply_with_carry_usize_4_3_1_Lambda::call(&raw const step, i);
    }
    Accumulator_usize::carry(&raw const acc)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct multiply_with_carry_usize_4_3_1_Lambda {
    pub acc: *mut Accumulator_usize,
    pub lhs: *const array_usize_3,
    pub rhs: *const array_usize_1,
    pub dst: *mut array_usize_4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct multiply_with_carry_usize_2_1_1_Lambda {
    pub acc: *mut Accumulator_usize,
    pub lhs: *const array_usize_1,
    pub rhs: *const array_usize_1,
    pub dst: *mut array_usize_2,
}

impl multiply_with_carry_usize_2_1_1_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, i: usize) {
        let lower_idx: usize = if i < 1 { 0 } else { i.wrapping_sub(1).wrapping_add(1) };
        let upper_idx: usize = if i < 1 { i } else { 1 - 1 };
        let mut carry: usize = 0;
        let mut j = lower_idx;
        while j <= upper_idx {
            carry = carry.wrapping_add(mul_add_with_carry_usize_2(
                (*this).acc as *mut array_usize_2,
                *array_usize_1::op_index_const((*this).lhs, j),
                *array_usize_1::op_index_const((*this).rhs, i.wrapping_sub(j)),
            ));
            j = j.wrapping_add(1);
        }
        *array_usize_2::op_index((*this).dst, i) = Accumulator_usize::advance((*this).acc, carry);
    }
}

impl multiply_with_carry_usize_4_3_1_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, i: usize) {
        let lower_idx: usize = if i < 1 { 0 } else { i.wrapping_sub(1).wrapping_add(1) };
        let upper_idx: usize = if i < 3 { i } else { 3 - 1 };
        let mut carry: usize = 0;
        let mut j = lower_idx;
        while j <= upper_idx {
            carry = carry.wrapping_add(mul_add_with_carry_usize_2(
                (*this).acc as *mut array_usize_2,
                *array_usize_3::op_index((*this).lhs, j),
                *array_usize_1::op_index_const((*this).rhs, i.wrapping_sub(j)),
            ));
            j = j.wrapping_add(1);
        }
        *array_usize_4::op_index((*this).dst, i) = Accumulator_usize::advance((*this).acc, carry);
    }
}

#[inline(always)]
pub unsafe fn quick_mul_hi_usize_1(dst: *mut array_usize_1, lhs: *const array_usize_1, rhs: *const array_usize_1) {
    *array_usize_1::op_index(dst, 0) = hi_u128(
        (*array_usize_1::op_index_const(lhs, 0) as u128).wrapping_mul(*array_usize_1::op_index_const(rhs, 0) as u128),
    );
}

#[inline(always)]
pub unsafe fn quick_mul_hi_usize_2(dst: *mut array_usize_2, lhs: *const array_usize_2, rhs: *const array_usize_2) {
    let mut acc = Accumulator_usize::new();
    let mut carry: usize = 0;
    // First round of accumulation for those at N - 1 in the full product.
    for i in 0..2usize {
        carry = carry.wrapping_add(mul_add_with_carry_usize_2(
            &raw mut acc.base,
            *array_usize_2::op_index_const(lhs, i),
            *array_usize_2::op_index_const(rhs, (2usize - 1).wrapping_sub(i)),
        ));
    }
    for i in 2..2usize * 2 - 1 {
        Accumulator_usize::advance(&raw mut acc, carry);
        carry = 0;
        for j in i.wrapping_sub(2).wrapping_add(1)..2 {
            carry = carry.wrapping_add(mul_add_with_carry_usize_2(
                &raw mut acc.base,
                *array_usize_2::op_index_const(lhs, j),
                *array_usize_2::op_index_const(rhs, i.wrapping_sub(j)),
            ));
        }
        *array_usize_2::op_index(dst, i.wrapping_sub(2)) = Accumulator_usize::sum(&raw const acc);
    }
    *array_usize_2::back(dst) = Accumulator_usize::carry(&raw const acc);
}

#[inline(always)]
pub unsafe fn quick_mul_hi_usize_4(dst: *mut array_usize_4, lhs: *const array_usize_4, rhs: *const array_usize_4) {
    let mut acc = Accumulator_usize::new();
    let mut carry: usize = 0;
    // First round of accumulation for those at N - 1 in the full product.
    for i in 0..4usize {
        carry = carry.wrapping_add(mul_add_with_carry_usize_2(
            &raw mut acc.base,
            *array_usize_4::op_index_const(lhs, i),
            *array_usize_4::op_index_const(rhs, (4usize - 1).wrapping_sub(i)),
        ));
    }
    for i in 4..2usize * 4 - 1 {
        Accumulator_usize::advance(&raw mut acc, carry);
        carry = 0;
        for j in i.wrapping_sub(4).wrapping_add(1)..4 {
            carry = carry.wrapping_add(mul_add_with_carry_usize_2(
                &raw mut acc.base,
                *array_usize_4::op_index_const(lhs, j),
                *array_usize_4::op_index_const(rhs, i.wrapping_sub(j)),
            ));
        }
        *array_usize_4::op_index(dst, i.wrapping_sub(4)) = Accumulator_usize::sum(&raw const acc);
    }
    *array_usize_4::back(dst) = Accumulator_usize::carry(&raw const acc);
}

// A bitwise shift on an array of elements.
// 'offset' must be less than TOTAL_BITS (i.e., sizeof(word) * CHAR_BIT * N)
// otherwise the behavior is undefined.
#[inline]
pub unsafe fn shift_0_0_usize_2(array: array_usize_2, offset: usize) -> array_usize_2 {
    let mut tmp = bit_cast_u128_array_usize_2(&raw const array);
    tmp = tmp.wrapping_shl(offset as u32);
    bit_cast_array_usize_2_u128(&raw const tmp)
}

#[inline]
pub unsafe fn shift_0_0_usize_4(mut array: array_usize_4, offset: usize) -> array_usize_4 {
    let WORD_BITS = numeric_limits_impl_usize_1::digits as usize;
    if expects_bool_condition_bool(offset == 0) {
        return array;
    }
    let at = shift_0_0_usize_4_Lambda_328 { _empty: 0 };
    let safe_get_at = shift_0_0_usize_4_Lambda_334 { at: &raw const at, array: &raw mut array };
    let index_offset: usize = offset / WORD_BITS;
    let bit_offset: usize = offset % WORD_BITS;
    let mut out = array_usize_4 { Data: [0; 4] };
    for index in 0..4usize {
        let part1 = shift_0_0_usize_4_Lambda_334::call(&raw const safe_get_at, index.wrapping_add(index_offset));
        let part2 = shift_0_0_usize_4_Lambda_334::call(
            &raw const safe_get_at,
            index.wrapping_add(index_offset).wrapping_add(1),
        );
        let dst: *mut usize = array_usize_4::op_index(
            &raw mut out,
            shift_0_0_usize_4_Lambda_328::call(&raw const at, index) as u32 as usize,
        );
        if bit_offset == 0 {
            *dst = part1;
        } else {
            *dst =
                part1.wrapping_shl(bit_offset as u32) | part2.wrapping_shr(WORD_BITS.wrapping_sub(bit_offset) as u32);
        }
    }
    out
}

#[inline]
pub unsafe fn shift_1_0_usize_2(array: array_usize_2, offset: usize) -> array_usize_2 {
    let mut tmp = bit_cast_u128_array_usize_2(&raw const array);
    tmp = tmp.wrapping_shr(offset as u32);
    bit_cast_array_usize_2_u128(&raw const tmp)
}

#[inline]
pub unsafe fn shift_1_0_usize_4(mut array: array_usize_4, offset: usize) -> array_usize_4 {
    let WORD_BITS = numeric_limits_impl_usize_1::digits as usize;
    if expects_bool_condition_bool(offset == 0) {
        return array;
    }
    let at = shift_1_0_usize_4_Lambda_328 { _empty: 0 };
    let safe_get_at = shift_1_0_usize_4_Lambda_334 { at: &raw const at, array: &raw mut array };
    let index_offset: usize = offset / WORD_BITS;
    let bit_offset: usize = offset % WORD_BITS;
    let mut out = array_usize_4 { Data: [0; 4] };
    for index in 0..4usize {
        let part1 = shift_1_0_usize_4_Lambda_334::call(&raw const safe_get_at, index.wrapping_add(index_offset));
        let part2 = shift_1_0_usize_4_Lambda_334::call(
            &raw const safe_get_at,
            index.wrapping_add(index_offset).wrapping_add(1),
        );
        let dst: *mut usize = array_usize_4::op_index(
            &raw mut out,
            shift_1_0_usize_4_Lambda_328::call(&raw const at, index) as u32 as usize,
        );
        if bit_offset == 0 {
            *dst = part1;
        } else {
            *dst =
                part1.wrapping_shr(bit_offset as u32) | part2.wrapping_shl(WORD_BITS.wrapping_sub(bit_offset) as u32);
        }
    }
    out
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shift_0_0_usize_4_Lambda_328 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shift_1_0_usize_4_Lambda_328 {
    pub _empty: u8,
}

impl shift_0_0_usize_4_Lambda_328 {
    #[inline]
    pub unsafe fn call(this: *const Self, index: usize) -> i32 {
        // reverse iteration when direction == LEFT.
        4i32.wrapping_sub(index as i32).wrapping_sub(1)
    }
}

impl shift_1_0_usize_4_Lambda_328 {
    #[inline]
    pub unsafe fn call(this: *const Self, index: usize) -> i32 {
        // reverse iteration when direction == LEFT.
        index as i32
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shift_0_0_usize_4_Lambda_334 {
    pub at: *const shift_0_0_usize_4_Lambda_328,
    pub array: *mut array_usize_4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shift_1_0_usize_4_Lambda_334 {
    pub at: *const shift_1_0_usize_4_Lambda_328,
    pub array: *mut array_usize_4,
}

impl shift_1_0_usize_4_Lambda_334 {
    #[inline]
    pub unsafe fn call(this: *const Self, index: usize) -> usize {
        // return appropriate value when accessing out of bound elements.
        let i = shift_1_0_usize_4_Lambda_328::call((*this).at, index);
        if i < 0 {
            return 0;
        }
        if i >= 4 {
            return 0;
        }
        *array_usize_4::op_index((*this).array, i as u32 as usize)
    }
}

impl shift_0_0_usize_4_Lambda_334 {
    #[inline]
    pub unsafe fn call(this: *const Self, index: usize) -> usize {
        // return appropriate value when accessing out of bound elements.
        let i = shift_0_0_usize_4_Lambda_328::call((*this).at, index);
        if i < 0 {
            return 0;
        }
        if i >= 4 {
            return 0;
        }
        *array_usize_4::op_index((*this).array, i as u32 as usize)
    }
}

#[inline]
pub unsafe fn countl_zero_usize_2(val: *const array_usize_2) -> i32 {
    let mut bit_count: i32 = 0;
    for i in 0..2usize {
        let word_count = countl_zero_usize(*array_usize_2::op_index_const(val, 2usize.wrapping_sub(i).wrapping_sub(1)));
        bit_count = bit_count.wrapping_add(word_count);
        if word_count != numeric_limits_impl_usize_1::digits {
            break;
        }
    }
    bit_count
}

#[inline]
pub unsafe fn countl_zero_usize_4(val: *const array_usize_4) -> i32 {
    let mut bit_count: i32 = 0;
    for i in 0..4usize {
        let word_count = countl_zero_usize(*array_usize_4::op_index_const(val, 4usize.wrapping_sub(i).wrapping_sub(1)));
        bit_count = bit_count.wrapping_add(word_count);
        if word_count != numeric_limits_impl_usize_1::digits {
            break;
        }
    }
    bit_count
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigInt_128_0 {
    pub val: array_usize_2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigInt_192_0 {
    pub val: array_usize_3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigInt_256_0 {
    pub val: array_usize_4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigInt_64_0 {
    pub val: array_usize_1,
}

impl BigInt_128_0 {
    pub const BITS: usize = 128;
}

impl BigInt_256_0 {
    pub const BITS: usize = 256;
}

impl BigInt_128_0 {
    pub const WORD_SIZE: usize = size_of::<usize>() * 8;
}

impl BigInt_256_0 {
    pub const WORD_SIZE: usize = size_of::<usize>() * 8;
}

impl BigInt_64_0 {
    pub const WORD_SIZE: usize = size_of::<usize>() * 8;
}

impl BigInt_128_0 {
    pub const WORD_COUNT: usize = 128 / Self::WORD_SIZE;
}

impl BigInt_256_0 {
    pub const WORD_COUNT: usize = 256 / Self::WORD_SIZE;
}

impl BigInt_64_0 {
    pub const WORD_COUNT: usize = 64 / Self::WORD_SIZE;
}

impl BigInt_128_0 {
    // Construct a BigInt from a C array.
    #[inline]
    pub unsafe fn ctor_2(this: *mut Self, nums: *const [usize; 2]) {
        (*this).val = array_usize_2 { Data: [0; 2] };
        for i in 0..Self::WORD_COUNT {
            *array_usize_2::op_index(&raw mut (*this).val, i) = *(nums as *const usize).add(i);
        }
    }
}

impl BigInt_256_0 {
    #[inline]
    pub unsafe fn ctor_4(this: *mut Self, nums: *const [usize; 4]) {
        (*this).val = array_usize_4 { Data: [0; 4] };
        for i in 0..Self::WORD_COUNT {
            *array_usize_4::op_index(&raw mut (*this).val, i) = *(nums as *const usize).add(i);
        }
    }
}

impl BigInt_128_0 {
    #[inline]
    pub unsafe fn new(words: array_usize_2) -> Self {
        let mut this = Self { val: array_usize_2 { Data: [0; 2] } };
        this.val = words;
        this
    }
}

impl BigInt_256_0 {
    #[inline]
    pub unsafe fn new(words: *const array_usize_4) -> Self {
        let mut this = Self { val: array_usize_4 { Data: [0; 4] } };
        this.val = *words;
        this
    }
}

impl BigInt_64_0 {
    #[inline]
    pub unsafe fn new(words: array_usize_1) -> Self {
        let mut this = Self { val: array_usize_1 { Data: [0; 1] } };
        this.val = words;
        this
    }
}

impl BigInt_128_0 {
    // Initialize the first word to |v| and the rest to 0.
    #[inline]
    pub unsafe fn ctor_i32_void(this: *mut Self, mut v: i32) {
        (*this).val = array_usize_2 { Data: [0; 2] };
        let T_SIZE: usize = size_of::<i32>() * 8;
        let is_neg: bool = v < 0;
        for i in 0..Self::WORD_COUNT {
            if v == 0 {
                Self::extend(this, i, is_neg);
                return;
            }
            *array_usize_2::op_index(&raw mut (*this).val, i) = v as usize;
            v = 0;
        }
    }

    #[inline]
    pub unsafe fn ctor_u128_void(this: *mut Self, mut v: u128) {
        (*this).val = array_usize_2 { Data: [0; 2] };
        let T_SIZE: usize = size_of::<u128>() * 8;
        let is_neg: bool = v < 0;
        for i in 0..Self::WORD_COUNT {
            if v == 0 {
                Self::extend(this, i, is_neg);
                return;
            }
            *array_usize_2::op_index(&raw mut (*this).val, i) = v as usize;
            v = v.wrapping_shr(Self::WORD_SIZE as u32);
        }
    }

    #[inline]
    pub unsafe fn ctor_u32_void(this: *mut Self, mut v: u32) {
        (*this).val = array_usize_2 { Data: [0; 2] };
        let T_SIZE: usize = size_of::<u32>() * 8;
        let is_neg: bool = v < 0;
        for i in 0..Self::WORD_COUNT {
            if v == 0 {
                Self::extend(this, i, is_neg);
                return;
            }
            *array_usize_2::op_index(&raw mut (*this).val, i) = v as usize;
            v = 0;
        }
    }

    #[inline]
    pub unsafe fn ctor_usize_void(this: *mut Self, mut v: usize) {
        (*this).val = array_usize_2 { Data: [0; 2] };
        let T_SIZE: usize = size_of::<usize>() * 8;
        let is_neg: bool = v < 0;
        for i in 0..Self::WORD_COUNT {
            if v == 0 {
                Self::extend(this, i, is_neg);
                return;
            }
            *array_usize_2::op_index(&raw mut (*this).val, i) = v;
            v = 0;
        }
    }
}

impl BigInt_256_0 {
    #[inline]
    pub unsafe fn ctor_i32_void(this: *mut Self, mut v: i32) {
        (*this).val = array_usize_4 { Data: [0; 4] };
        let T_SIZE: usize = size_of::<i32>() * 8;
        let is_neg: bool = v < 0;
        for i in 0..Self::WORD_COUNT {
            if v == 0 {
                Self::extend(this, i, is_neg);
                return;
            }
            *array_usize_4::op_index(&raw mut (*this).val, i) = v as usize;
            v = 0;
        }
    }

    #[inline]
    pub unsafe fn ctor_usize_void(this: *mut Self, mut v: usize) {
        (*this).val = array_usize_4 { Data: [0; 4] };
        let T_SIZE: usize = size_of::<usize>() * 8;
        let is_neg: bool = v < 0;
        for i in 0..Self::WORD_COUNT {
            if v == 0 {
                Self::extend(this, i, is_neg);
                return;
            }
            *array_usize_4::op_index(&raw mut (*this).val, i) = v;
            v = 0;
        }
    }
}

impl BigInt_64_0 {
    #[inline]
    pub unsafe fn ctor_usize_void(this: *mut Self, mut v: usize) {
        (*this).val = array_usize_1 { Data: [0; 1] };
        let T_SIZE: usize = size_of::<usize>() * 8;
        let is_neg: bool = v < 0;
        for i in 0..Self::WORD_COUNT {
            if v == 0 {
                Self::extend(this, i, is_neg);
                return;
            }
            *array_usize_1::op_index(&raw mut (*this).val, i) = v;
            v = 0;
        }
    }
}

impl BigInt_128_0 {
    #[inline]
    pub unsafe fn to_usize_usize(this: *const Self) -> usize { Self::to_usize(this) }
}

impl BigInt_256_0 {
    #[inline]
    pub unsafe fn to_usize_usize(this: *const Self) -> usize { Self::to_usize(this) }
}

impl BigInt_128_0 {
    #[inline]
    pub unsafe fn to_usize(this: *const Self) -> usize {
        let T_SIZE: usize = size_of::<usize>() * 8;
        let lo = *array_usize_2::op_index_const(&raw const (*this).val, 0);
        lo
    }
}

impl BigInt_256_0 {
    #[inline]
    pub unsafe fn to_usize(this: *const Self) -> usize {
        let T_SIZE: usize = size_of::<usize>() * 8;
        let lo = *array_usize_4::op_index_const(&raw const (*this).val, 0);
        lo
    }
}

impl BigInt_128_0 {
    #[inline]
    pub unsafe fn is_zero(this: *const Self) -> bool {
        for part in rt::values(array_usize_2::begin(&raw const (*this).val), array_usize_2::end(&raw const (*this).val))
        {
            if part != 0 {
                return false;
            }
        }
        true
    }
}

impl BigInt_256_0 {
    #[inline]
    pub unsafe fn is_zero(this: *const Self) -> bool {
        for part in rt::values(array_usize_4::begin(&raw const (*this).val), array_usize_4::end(&raw const (*this).val))
        {
            if part != 0 {
                return false;
            }
        }
        true
    }
}

impl BigInt_128_0 {
    #[inline]
    pub unsafe fn add_overflow(this: *mut Self, rhs: *const Self) -> usize {
        add_with_carry_usize_2_2(&raw mut (*this).val, &raw const (*rhs).val)
    }
}

impl BigInt_256_0 {
    #[inline]
    pub unsafe fn add_overflow(this: *mut Self, rhs: *const Self) -> usize {
        add_with_carry_usize_4_4(&raw mut (*this).val, &raw const (*rhs).val)
    }
}

impl BigInt_128_0 {
    #[inline]
    pub unsafe fn op_add(this: *const Self, other: *mut Self) -> Self {
        // We use addition commutativity to reuse 'other' and prevent allocation.
        Self::add_overflow(other, this);
        *other
    }
}

impl BigInt_256_0 {
    #[inline]
    pub unsafe fn op_add(this: *const Self, other: *mut Self) -> Self {
        // We use addition commutativity to reuse 'other' and prevent allocation.
        Self::add_overflow(other, this);
        *other
    }
}

impl BigInt_128_0 {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, other: *const Self) -> *mut Self {
        Self::add_overflow(this, other);
        this
    }

    #[inline]
    pub unsafe fn sub_overflow(this: *mut Self, rhs: *const Self) -> usize {
        sub_with_borrow_usize_2_2(&raw mut (*this).val, &raw const (*rhs).val)
    }
}

impl BigInt_256_0 {
    #[inline]
    pub unsafe fn sub_overflow(this: *mut Self, rhs: *const Self) -> usize {
        sub_with_borrow_usize_4_4(&raw mut (*this).val, &raw const (*rhs).val)
    }
}

impl BigInt_128_0 {
    #[inline]
    pub unsafe fn __llvm_libc_cr_op_sub_BigInt_128_0_ref_const_37126(self, other: *const Self) -> Self {
        let mut result = self;
        Self::sub_overflow(&raw mut result, other);
        result
    }
}

impl BigInt_256_0 {
    #[inline]
    pub unsafe fn __llvm_libc_cr_op_sub_BigInt_256_0_ref_const_163ff(this: *const Self, other: *const Self) -> Self {
        let mut result = *this;
        Self::sub_overflow(&raw mut result, other);
        result
    }
}

impl BigInt_128_0 {
    #[inline]
    pub unsafe fn __llvm_libc_cr_op_sub_BigInt_128_0_ref_const_c1813(self, other: *mut Self) -> Self {
        let mut result = self;
        Self::sub_overflow(&raw mut result, other);
        result
    }
}

impl BigInt_256_0 {
    #[inline]
    pub unsafe fn __llvm_libc_cr_op_sub_BigInt_256_0_ref_const_5ee2d(this: *const Self, other: *mut Self) -> Self {
        let mut result = *this;
        Self::sub_overflow(&raw mut result, other);
        result
    }
}

impl BigInt_192_0 {
    // Return the full product.
    #[inline]
    pub unsafe fn ful_mul_64(this: *const Self, other: *const BigInt_64_0) -> BigInt_256_0 {
        let mut result: BigInt_256_0 = rt::zeroed!(BigInt_256_0);
        multiply_with_carry_usize_4_3_1(&raw mut result.val, &raw const (*this).val, &raw const (*other).val);
        result
    }
}

impl BigInt_64_0 {
    #[inline]
    pub unsafe fn ful_mul_64(this: *const Self, other: *const Self) -> BigInt_128_0 {
        let mut result: BigInt_128_0 = rt::zeroed!(BigInt_128_0);
        multiply_with_carry_usize_2_1_1(&raw mut result.val, &raw const (*this).val, &raw const (*other).val);
        result
    }
}

impl BigInt_128_0 {
    #[inline(always)]
    pub unsafe fn quick_mul_hi(this: *const Self, other: *const Self) -> Self {
        let mut result: Self = rt::zeroed!(Self);
        quick_mul_hi_usize_2(&raw mut result.val, &raw const (*this).val, &raw const (*other).val);
        result
    }
}

impl BigInt_256_0 {
    #[inline(always)]
    pub unsafe fn quick_mul_hi(this: *const Self, other: *const Self) -> Self {
        let mut result: Self = rt::zeroed!(Self);
        quick_mul_hi_usize_4(&raw mut result.val, &raw const (*this).val, &raw const (*other).val);
        result
    }
}

impl BigInt_64_0 {
    #[inline(always)]
    pub unsafe fn quick_mul_hi(this: *const Self, other: *const Self) -> Self {
        let mut result: Self = rt::zeroed!(Self);
        quick_mul_hi_usize_1(&raw mut result.val, &raw const (*this).val, &raw const (*other).val);
        result
    }
}

impl BigInt_128_0 {
    #[inline]
    pub unsafe fn op_shl_assign(this: *mut Self, s: usize) -> *mut Self {
        (*this).val = shift_0_0_usize_2((*this).val, s);
        this
    }
}

impl BigInt_256_0 {
    #[inline]
    pub unsafe fn op_shl_assign(this: *mut Self, s: usize) -> *mut Self {
        (*this).val = shift_0_0_usize_4((*this).val, s);
        this
    }
}

impl BigInt_128_0 {
    #[inline]
    pub unsafe fn op_shl(self, s: usize) -> Self { Self::new(shift_0_0_usize_2(self.val, s)) }
}

impl BigInt_256_0 {
    #[inline]
    pub unsafe fn op_shl(this: *const Self, s: usize) -> Self { Self::new(&shift_0_0_usize_4((*this).val, s)) }
}

impl BigInt_128_0 {
    #[inline]
    pub unsafe fn op_shr_assign(this: *mut Self, s: usize) -> *mut Self {
        (*this).val = shift_1_0_usize_2((*this).val, s);
        this
    }
}

impl BigInt_256_0 {
    #[inline]
    pub unsafe fn op_shr_assign(this: *mut Self, s: usize) -> *mut Self {
        (*this).val = shift_1_0_usize_4((*this).val, s);
        this
    }
}

impl BigInt_128_0 {
    #[inline]
    pub unsafe fn op_shr(self, s: usize) -> Self { Self::new(shift_1_0_usize_2(self.val, s)) }
}

impl BigInt_256_0 {
    #[inline]
    pub unsafe fn op_shr(this: *const Self, s: usize) -> Self { Self::new(&shift_1_0_usize_4((*this).val, s)) }
}

#[inline]
pub unsafe fn op_and_BigInt_256_0_ref(lhs: *const BigInt_256_0, rhs: *const BigInt_256_0) -> BigInt_256_0 {
    let mut result: BigInt_256_0 = rt::zeroed!(BigInt_256_0);
    for i in 0..BigInt_256_0::WORD_COUNT {
        *BigInt_256_0::op_index(&raw mut result, i) =
            *BigInt_256_0::op_index_const(lhs, i) & *BigInt_256_0::op_index_const(rhs, i);
    }
    result
}

#[inline]
pub unsafe fn op_and(lhs: *const BigInt_128_0, rhs: *const BigInt_128_0) -> BigInt_128_0 {
    let mut result: BigInt_128_0 = rt::zeroed!(BigInt_128_0);
    for i in 0..BigInt_128_0::WORD_COUNT {
        *BigInt_128_0::op_index(&raw mut result, i) =
            *BigInt_128_0::op_index_const(lhs, i) & *BigInt_128_0::op_index_const(rhs, i);
    }
    result
}

#[inline]
pub unsafe fn op_and_assign(lhs: *mut BigInt_128_0, rhs: *const BigInt_128_0) -> BigInt_128_0 {
    for i in 0..BigInt_128_0::WORD_COUNT {
        *BigInt_128_0::op_index(lhs, i) &= *BigInt_128_0::op_index_const(rhs, i);
    }
    *lhs
}

#[inline]
pub unsafe fn op_or(lhs: *const BigInt_128_0, rhs: *const BigInt_128_0) -> BigInt_128_0 {
    let mut result: BigInt_128_0 = rt::zeroed!(BigInt_128_0);
    for i in 0..BigInt_128_0::WORD_COUNT {
        *BigInt_128_0::op_index(&raw mut result, i) =
            *BigInt_128_0::op_index_const(lhs, i) | *BigInt_128_0::op_index_const(rhs, i);
    }
    result
}

impl BigInt_128_0 {
    #[inline]
    pub unsafe fn op_not(this: *const Self) -> Self {
        let mut result: Self = rt::zeroed!(Self);
        for i in 0..Self::WORD_COUNT {
            *Self::op_index(&raw mut result, i) = !*array_usize_2::op_index_const(&raw const (*this).val, i);
        }
        result
    }
}

#[inline]
pub unsafe fn op_ge_BigInt_256_0_ref(lhs: *const BigInt_256_0, rhs: *const BigInt_256_0) -> bool {
    cmp_BigInt_256_0_ref(lhs, rhs) >= 0
}

#[inline]
pub unsafe fn op_ge(lhs: *const BigInt_128_0, rhs: *const BigInt_128_0) -> bool { cmp(lhs, rhs) >= 0 }

#[inline]
pub unsafe fn op_lt(lhs: *const BigInt_128_0, rhs: *const BigInt_128_0) -> bool { cmp(lhs, rhs) < 0 }

#[inline]
pub unsafe fn op_le(lhs: *const BigInt_128_0, rhs: *const BigInt_128_0) -> bool { cmp(lhs, rhs) <= 0 }

impl BigInt_128_0 {
    #[inline]
    pub unsafe fn op_index_const(this: *const Self, i: usize) -> *const usize {
        array_usize_2::op_index_const(&raw const (*this).val, i)
    }
}

impl BigInt_256_0 {
    #[inline]
    pub unsafe fn op_index_const(this: *const Self, i: usize) -> *const usize {
        array_usize_4::op_index_const(&raw const (*this).val, i)
    }
}

impl BigInt_128_0 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, i: usize) -> *mut usize { array_usize_2::op_index(&raw mut (*this).val, i) }
}

impl BigInt_256_0 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, i: usize) -> *mut usize { array_usize_4::op_index(&raw mut (*this).val, i) }
}

#[inline]
pub unsafe fn cmp_BigInt_256_0_ref(lhs: *const BigInt_256_0, rhs: *const BigInt_256_0) -> i32 {
    let compare = __llvm_libc_cr_cmp_Lambda_1014_6d2ac { _empty: 0 };
    let mut i: usize = BigInt_256_0::WORD_COUNT;
    while {
        let v_1 = i;
        i = v_1.wrapping_sub(1);
        v_1
    } > 0
    {
        let cmp = __llvm_libc_cr_cmp_Lambda_1014_6d2ac::call(
            &raw const compare,
            *BigInt_256_0::op_index_const(lhs, i),
            *BigInt_256_0::op_index_const(rhs, i),
        );
        if cmp != 0 {
            return cmp;
        }
    }
    0
}

#[inline]
pub unsafe fn cmp(lhs: *const BigInt_128_0, rhs: *const BigInt_128_0) -> i32 {
    let compare = __llvm_libc_cr_cmp_Lambda_1014_fe1f0 { _empty: 0 };
    let mut i: usize = BigInt_128_0::WORD_COUNT;
    while {
        let v_1 = i;
        i = v_1.wrapping_sub(1);
        v_1
    } > 0
    {
        let cmp = __llvm_libc_cr_cmp_Lambda_1014_fe1f0::call(
            &raw const compare,
            *BigInt_128_0::op_index_const(lhs, i),
            *BigInt_128_0::op_index_const(rhs, i),
        );
        if cmp != 0 {
            return cmp;
        }
    }
    0
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __llvm_libc_cr_cmp_Lambda_1014_fe1f0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __llvm_libc_cr_cmp_Lambda_1014_6d2ac {
    pub _empty: u8,
}

impl __llvm_libc_cr_cmp_Lambda_1014_fe1f0 {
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

impl __llvm_libc_cr_cmp_Lambda_1014_6d2ac {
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

impl BigInt_128_0 {
    #[inline]
    pub unsafe fn extend(this: *mut Self, index: usize, is_neg: bool) {
        let value: usize = if is_neg { numeric_limits_impl_usize_1::max() } else { numeric_limits_impl_usize_1::min() };
        for i in index..Self::WORD_COUNT {
            *array_usize_2::op_index(&raw mut (*this).val, i) = value;
        }
    }
}

impl BigInt_256_0 {
    #[inline]
    pub unsafe fn extend(this: *mut Self, index: usize, is_neg: bool) {
        let value: usize = if is_neg { numeric_limits_impl_usize_1::max() } else { numeric_limits_impl_usize_1::min() };
        for i in index..Self::WORD_COUNT {
            *array_usize_4::op_index(&raw mut (*this).val, i) = value;
        }
    }
}

impl BigInt_64_0 {
    #[inline]
    pub unsafe fn extend(this: *mut Self, index: usize, is_neg: bool) {
        let value: usize = if is_neg { numeric_limits_impl_usize_1::max() } else { numeric_limits_impl_usize_1::min() };
        for i in index..Self::WORD_COUNT {
            *array_usize_1::op_index(&raw mut (*this).val, i) = value;
        }
    }
}

// Specialization of cpp::countl_zero ('bit.h') for BigInt.
#[inline]
pub unsafe fn countl_zero_BigInt_128_0(value: *const BigInt_128_0) -> i32 {
    countl_zero_usize_2(&raw const (*value).val)
}

#[inline]
pub unsafe fn countl_zero_BigInt_256_0(value: *const BigInt_256_0) -> i32 {
    countl_zero_usize_4(&raw const (*value).val)
}
