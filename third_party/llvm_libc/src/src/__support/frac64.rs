//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
///
/// \file
/// This file contains the declaration of 64-bit unsigned fractional type.
///
//===----------------------------------------------------------------------===//
//
// From third_party/llvm-libc/src/src/__support/frac64.h
use crate::third_party::llvm_libc::src::src::__support::CPP::array::array;
use crate::third_party::llvm_libc::src::src::__support::big_int::BigInt;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Frac64 {
    pub base: BigInt<64, 1>,
}

impl Frac64 {
    #[inline]
    pub unsafe fn new(p1: array<1>) -> Self { Self { base: BigInt::<64, 1>::new(p1) } }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: usize) {
        BigInt::<64, 1>::ctor_usize::<{ BigInt::<64, 1>::__llvm_libc_cr_WORD_COUNT_a7428 }>(
            this as *mut BigInt<64, 1>,
            p1,
        );
    }

    #[inline(always)]
    pub unsafe fn op_add(this: *const Self, mut other: Self) -> Self {
        rt::local!(v_1, Self);
        Self::ctor(
            v_1,
            (*array::<1>::op_index_const(&raw const (*this).base.val, 0))
                .wrapping_add(*array::<1>::op_index(&raw mut other.base.val, 0)),
        );
        *v_1
    }

    #[inline(always)]
    pub unsafe fn op_sub(this: *const Self, mut other: Self) -> Self {
        rt::local!(v_1, Self);
        Self::ctor(
            v_1,
            (*array::<1>::op_index_const(&raw const (*this).base.val, 0))
                .wrapping_sub(*array::<1>::op_index(&raw mut other.base.val, 0)),
        );
        *v_1
    }

    /// Fast hi part of the 128-bit product:
    ///   0 <= ((a * b) >> 64) - (Frac64(a) * Frac64(b)).val[0] <= 1.
    #[inline(always)]
    pub unsafe fn op_mul(this: *const Self, other: Self) -> Self {
        Self::new(
            BigInt::<64, 1>::quick_mul_hi_BigInt_64_0_ref(this as *const BigInt<64, 1>, &raw const other.base).val,
        )
    }

    #[inline(always)]
    pub unsafe fn op_shl(this: *const Self, s: usize) -> Self {
        rt::local!(v_1, Self);
        Self::ctor(v_1, (*array::<1>::op_index_const(&raw const (*this).base.val, 0)).wrapping_shl(s as u32));
        *v_1
    }
}
