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
use crate::third_party::llvm_libc::src::src::__support::CPP::array::array_usize_1;
use crate::third_party::llvm_libc::src::src::__support::big_int::BigInt_64_0;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Frac64 {
    pub base: BigInt_64_0,
}

impl Frac64 {
    #[inline]
    pub unsafe fn new(p1: array_usize_1) -> Self { Self { base: BigInt_64_0::new(p1) } }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: usize) { BigInt_64_0::ctor_usize_void(this as *mut BigInt_64_0, p1); }

    #[inline(always)]
    pub unsafe fn op_add(this: *const Self, mut other: Self) -> Self {
        let mut v_1 = rt::room!(Self);
        Self::ctor(
            &raw mut v_1,
            (*array_usize_1::op_index_const(&raw const (*this).base.val, 0))
                .wrapping_add(*array_usize_1::op_index(&raw mut other.base.val, 0)),
        );
        v_1
    }

    #[inline(always)]
    pub unsafe fn op_sub(this: *const Self, mut other: Self) -> Self {
        let mut v_1 = rt::room!(Self);
        Self::ctor(
            &raw mut v_1,
            (*array_usize_1::op_index_const(&raw const (*this).base.val, 0))
                .wrapping_sub(*array_usize_1::op_index(&raw mut other.base.val, 0)),
        );
        v_1
    }

    #[inline(always)]
    pub unsafe fn op_mul(this: *const Self, other: Self) -> Self {
        Self::new(BigInt_64_0::quick_mul_hi(this as *const BigInt_64_0, &raw const other.base).val)
    }

    #[inline(always)]
    pub unsafe fn op_shl(this: *const Self, s: usize) -> Self {
        let mut v_1 = rt::room!(Self);
        Self::ctor(
            &raw mut v_1,
            (*array_usize_1::op_index_const(&raw const (*this).base.val, 0)).wrapping_shl(s as u32),
        );
        v_1
    }
}
