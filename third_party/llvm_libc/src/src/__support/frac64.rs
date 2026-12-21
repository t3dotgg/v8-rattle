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
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Frac64 {
    pub base: BigInt<64, 1>,
}

rt::derives!(Frac64, base: BigInt<64, 1>);

impl Frac64 {
    #[inline]
    pub unsafe fn construct(&self, p1: usize) {
        BigInt::<64, 1>::construct_from_value_usize::<{ BigInt::<64, 1>::WORD_COUNT }>(self, p1);
    }

    #[inline]
    pub unsafe fn new(p1: array<1>) -> Self { Self { base: BigInt::new(p1) } }

    #[inline(always)]
    pub unsafe fn add(&self, other: Self) -> Self {
        rt::local!(v = Self::construct((*self.val.index(0)).wrapping_add(*other.val.index_mut(0))));
        *v
    }

    #[inline(always)]
    pub unsafe fn sub(&self, other: Self) -> Self {
        rt::local!(v = Self::construct((*self.val.index(0)).wrapping_sub(*other.val.index_mut(0))));
        *v
    }

    /// Fast hi part of the 128-bit product:
    ///   0 <= ((a * b) >> 64) - (Frac64(a) * Frac64(b)).val[0] <= 1.
    #[inline(always)]
    pub unsafe fn mul(&self, other: Self) -> Self { Self::new(self.quick_mul_hi(other.base.p()).val) }

    #[inline(always)]
    pub unsafe fn shl(&self, s: usize) -> Self {
        rt::local!(v = Self::construct((*self.val.index(0)).wrapping_shl(s as u32)));
        *v
    }
}
