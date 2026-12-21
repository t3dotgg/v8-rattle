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
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Frac256 {
    pub base: BigInt<256, 4>,
}

rt::derives!(Frac256, base: BigInt<256, 4>);

impl Frac256 {
    #[inline]
    pub unsafe fn construct_from_usize(&self, p1: Ptr<[usize; 4]>) {
        BigInt::<256, 4>::construct::<{ BigInt::<256, 4>::WORD_COUNT }>(self, p1);
    }

    #[inline]
    pub unsafe fn construct(&self, p1: i32) {
        BigInt::<256, 4>::construct_from_value::<{ BigInt::<256, 4>::WORD_COUNT }>(self, p1);
    }

    #[inline]
    pub unsafe fn new(p1: Ptr<array<4>>) -> Self { Self { base: BigInt::<256, 4>::from_256(p1) } }

    /// Convert Frac256 number to Frac128 with truncation.
    #[inline]
    pub unsafe fn to_frac128(&self) -> Frac128 {
        let mut t = rt::room!([usize; 2]);
        rt::local!(
            v = Frac128::construct_from_usize({
                t = [*self.val.index(2), *self.val.index(3)];
                t.p()
            })
        );
        *v
    }

    /// Convert Frac256 number to Frac64 with truncation.
    #[inline]
    pub unsafe fn to_frac64(&self) -> Frac64 {
        rt::local!(v = Frac64::construct(*self.val.index(3)));
        *v
    }

    #[inline]
    pub unsafe fn add(&self, other: Ptr<Self>) -> Self {
        let r = ({ self.base }).add(Ptr::to(&mut { other.base }));
        Self::new(r.val.p())
    }

    #[inline]
    pub unsafe fn sub(&self, other: Ptr<Self>) -> Self {
        let r = ({ self.base }).sub(Ptr::to(&mut { other.base }));
        Self::new(r.val.p())
    }

    #[inline]
    pub unsafe fn mul(&self, other: Ptr<Self>) -> Self {
        let r = self.quick_mul_hi(Ptr::to(&mut { other.base }));
        Self::new(r.val.p())
    }

    #[inline]
    pub unsafe fn shl(&self, s: usize) -> Self { Self::new(Ptr::to(&mut ({ self.base }).shl(s).val)) }
}
