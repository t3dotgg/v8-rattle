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
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Frac128 {
    pub base: BigInt<128, 2>,
}

rt::derives!(Frac128, base: BigInt<128, 2>);

impl Frac128 {
    #[inline]
    pub unsafe fn construct_from_usize(&self, p1: Ptr<[usize; 2]>) {
        BigInt::<128, 2>::construct::<{ BigInt::<128, 2>::WORD_COUNT }>(self, p1);
    }

    #[inline]
    pub unsafe fn construct(&self, p1: i32) {
        BigInt::<128, 2>::construct_from_value::<{ BigInt::<128, 2>::WORD_COUNT }>(self, p1);
    }

    #[inline]
    pub unsafe fn new(p1: array<2>) -> Self { Self { base: BigInt::new(p1) } }

    /// Convert Frac128 number to Frac64 with truncation.
    #[inline]
    pub unsafe fn to_frac64(&self) -> Frac64 {
        rt::local!(v = Frac64::construct(*self.val.index(1)));
        *v
    }

    #[inline]
    pub unsafe fn bitnot(&self) -> Self {
        let r: Self = rt::zeroed!(Self);
        *r.val.index_mut(0).m() = !*self.val.index(0);
        *r.val.index_mut(1).m() = !*self.val.index(1);
        r
    }

    #[inline]
    pub unsafe fn add(self, other: Self) -> Self {
        let r = ({ self.base }).add(Ptr::to(&mut { other.base }));
        Self::new(r.val)
    }

    #[inline]
    pub unsafe fn sub(self, other: Self) -> Self {
        let r = self.base.sub(Ptr::to(&mut { other.base }));
        Self::new(r.val)
    }

    #[inline]
    pub unsafe fn mul(&self, other: Self) -> Self {
        let r = self.quick_mul_hi(Ptr::to(&mut { other.base }));
        Self::new(r.val)
    }

    #[inline]
    pub unsafe fn add_assign(&self, other: Self) -> Ptr<Self> {
        *self.m() = (*self).add(other);
        self.p()
    }

    #[inline]
    pub unsafe fn shl(self, s: usize) -> Self { Self::new(self.base.shl(s).val) }

    #[inline]
    pub unsafe fn shr(self, s: usize) -> Self { Self::new(self.base.shr(s).val) }
}
