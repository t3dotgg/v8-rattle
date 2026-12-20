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
use crate::third_party::llvm_libc::src::src::__support::CPP::array::array_usize_2;
use crate::third_party::llvm_libc::src::src::__support::big_int::BigInt_128_0;
use crate::third_party::llvm_libc::src::src::__support::frac64::Frac64;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Frac128 {
    pub base: BigInt_128_0,
}

impl Frac128 {
    #[inline]
    pub unsafe fn new(p1: array_usize_2) -> Self { Self { base: BigInt_128_0::new(p1) } }

    #[inline]
    pub unsafe fn ctor_usize_array_ref(this: *mut Self, p1: *const [usize; 2]) {
        BigInt_128_0::ctor_2(this as *mut BigInt_128_0, p1);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: i32) { BigInt_128_0::ctor_i32_void(this as *mut BigInt_128_0, p1); }

    #[inline]
    pub unsafe fn to_frac64(this: *const Self) -> Frac64 {
        let mut v_1 = rt::room!(Frac64);
        Frac64::ctor(&raw mut v_1, *array_usize_2::op_index_const(&raw const (*this).base.val, 1));
        v_1
    }

    #[inline]
    pub unsafe fn op_not(this: *const Self) -> Self {
        let mut r: Self = rt::zeroed!(Self);
        *array_usize_2::op_index(&raw mut r.base.val, 0) =
            !*array_usize_2::op_index_const(&raw const (*this).base.val, 0);
        *array_usize_2::op_index(&raw mut r.base.val, 1) =
            !*array_usize_2::op_index_const(&raw const (*this).base.val, 1);
        r
    }

    #[inline]
    pub unsafe fn op_add(self, other: Self) -> Self {
        let r = BigInt_128_0::op_add(&{ self.base }, &mut { other.base });
        Self::new(r.val)
    }

    #[inline]
    pub unsafe fn op_sub(self, other: Self) -> Self {
        let r: BigInt_128_0 = self.base.__llvm_libc_cr_op_sub_BigInt_128_0_ref_const_c1813(&mut { other.base });
        Self::new(r.val)
    }

    #[inline]
    pub unsafe fn op_mul(this: *const Self, other: Self) -> Self {
        let r = BigInt_128_0::quick_mul_hi(this as *const BigInt_128_0, &{ other.base });
        Self::new(r.val)
    }

    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, other: Self) -> *mut Self {
        *this = (*this).op_add(other);
        this
    }

    #[inline]
    pub unsafe fn op_shl(self, s: usize) -> Self { Self::new(self.base.op_shl(s).val) }

    #[inline]
    pub unsafe fn op_shr(self, s: usize) -> Self { Self::new(self.base.op_shr(s).val) }
}
