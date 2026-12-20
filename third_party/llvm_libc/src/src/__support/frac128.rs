//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
///
/// \file
/// This file contains the declaration of 128-bit unsigned fractional type.
///
//===----------------------------------------------------------------------===//
//
// From third_party/llvm-libc/src/src/__support/frac128.h
use crate::third_party::llvm_libc::src::src::__support::CPP::array::array;
use crate::third_party::llvm_libc::src::src::__support::big_int::BigInt;
use crate::third_party::llvm_libc::src::src::__support::frac64::Frac64;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Frac128 {
    pub base: BigInt<128, 2>,
}

impl Frac128 {
    #[inline]
    pub unsafe fn new(p1: array<2>) -> Self { Self { base: BigInt::<128, 2>::new(p1) } }

    #[inline]
    pub unsafe fn construct_from_usize(this: *mut Self, p1: *const [usize; 2]) {
        BigInt::<128, 2>::construct::<{ BigInt::<128, 2>::WORD_COUNT }>(this as *mut BigInt<128, 2>, p1);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, p1: i32) {
        BigInt::<128, 2>::construct_from_v::<{ BigInt::<128, 2>::WORD_COUNT }>(this as *mut BigInt<128, 2>, p1);
    }

    /// Convert Frac128 number to Frac64 with truncation.
    #[inline]
    pub unsafe fn to_frac64(this: *const Self) -> Frac64 {
        rt::local!(v = Frac64::construct(*array::<2>::index_const(&raw const (*this).base.val, 1)));
        *v
    }

    #[inline]
    pub unsafe fn bitnot(this: *const Self) -> Self {
        let mut r: Self = rt::zeroed!(Self);
        *array::<2>::index(&raw mut r.base.val, 0) = !*array::<2>::index_const(&raw const (*this).base.val, 0);
        *array::<2>::index(&raw mut r.base.val, 1) = !*array::<2>::index_const(&raw const (*this).base.val, 1);
        r
    }

    #[inline]
    pub unsafe fn add(self, other: Self) -> Self {
        let r = BigInt::<128, 2>::add(&{ self.base }, &mut { other.base });
        Self::new(r.val)
    }

    #[inline]
    pub unsafe fn sub(self, other: Self) -> Self {
        let r = self.base.sub_move(&mut { other.base });
        Self::new(r.val)
    }

    #[inline]
    pub unsafe fn mul(this: *const Self, other: Self) -> Self {
        let r = BigInt::<128, 2>::quick_mul_hi(this as *const BigInt<128, 2>, &{ other.base });
        Self::new(r.val)
    }

    #[inline]
    pub unsafe fn add_assign(this: *mut Self, other: Self) -> *mut Self {
        *this = (*this).add(other);
        this
    }

    #[inline]
    pub unsafe fn shl(self, s: usize) -> Self { Self::new(self.base.shl(s).val) }

    #[inline]
    pub unsafe fn shr(self, s: usize) -> Self { Self::new(self.base.shr(s).val) }
}
