//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
///
/// \file
/// This file contains the declaration of 256-bit unsigned fractional type.
///
//===----------------------------------------------------------------------===//
//
// From third_party/llvm-libc/src/src/__support/frac256.h
use crate::third_party::llvm_libc::src::src::__support::CPP::array::array;
use crate::third_party::llvm_libc::src::src::__support::big_int::BigInt;
use crate::third_party::llvm_libc::src::src::__support::frac128::Frac128;
use crate::third_party::llvm_libc::src::src::__support::frac64::Frac64;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Frac256 {
    pub base: BigInt<256, 4>,
}

impl Frac256 {
    #[inline]
    pub unsafe fn new(p1: *const array<4>) -> Self { Self { base: BigInt::<256, 4>::from_256(p1) } }

    #[inline]
    pub unsafe fn construct_from_usize(this: *mut Self, p1: *const [usize; 4]) {
        BigInt::<256, 4>::construct::<{ BigInt::<256, 4>::WORD_COUNT }>(this as *mut BigInt<256, 4>, p1);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, p1: i32) {
        BigInt::<256, 4>::construct_from_v::<{ BigInt::<256, 4>::WORD_COUNT }>(this as *mut BigInt<256, 4>, p1);
    }

    /// Convert Frac256 number to Frac128 with truncation.
    #[inline]
    pub unsafe fn to_frac128(this: *const Self) -> Frac128 {
        let mut t = rt::room!([usize; 2]);
        {
            rt::local!(v, Frac128);
            t = [
                *array::<4>::index_const(&raw const (*this).base.val, 2),
                *array::<4>::index_const(&raw const (*this).base.val, 3),
            ];
            Frac128::construct_from_usize(v, &raw const t);
            *v
        }
    }

    /// Convert Frac256 number to Frac64 with truncation.
    #[inline]
    pub unsafe fn to_frac64(this: *const Self) -> Frac64 {
        rt::local!(v = Frac64::construct(*array::<4>::index_const(&raw const (*this).base.val, 3)));
        *v
    }

    #[inline]
    pub unsafe fn add(this: *const Self, other: *const Self) -> Self {
        let r = BigInt::<256, 4>::add(&{ (*this).base }, &mut { (*other).base });
        Self::new(&raw const r.val)
    }

    #[inline]
    pub unsafe fn sub(this: *const Self, other: *const Self) -> Self {
        let r = BigInt::<256, 4>::sub_move(&{ (*this).base }, &mut { (*other).base });
        Self::new(&raw const r.val)
    }

    #[inline]
    pub unsafe fn mul(this: *const Self, other: *const Self) -> Self {
        let r = BigInt::<256, 4>::quick_mul_hi(this as *const BigInt<256, 4>, &{ (*other).base });
        Self::new(&raw const r.val)
    }

    #[inline]
    pub unsafe fn shl(this: *const Self, s: usize) -> Self {
        Self::new(&BigInt::<256, 4>::shl(&{ (*this).base }, s).val)
    }
}
