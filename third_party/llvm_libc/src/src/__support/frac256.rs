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
use crate::third_party::llvm_libc::src::src::__support::CPP::array::array_usize_4;
use crate::third_party::llvm_libc::src::src::__support::big_int::BigInt_256_0;
use crate::third_party::llvm_libc::src::src::__support::frac128::Frac128;
use crate::third_party::llvm_libc::src::src::__support::frac64::Frac64;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Frac256 {
    pub base: BigInt_256_0,
}

impl Frac256 {
    #[inline]
    pub unsafe fn new(p1: *const array_usize_4) -> Self { Self { base: BigInt_256_0::new(p1) } }

    #[inline]
    pub unsafe fn ctor_usize_array_ref(this: *mut Self, p1: *const [usize; 4]) {
        BigInt_256_0::ctor_4(this as *mut BigInt_256_0, p1);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: i32) { BigInt_256_0::ctor_i32_void(this as *mut BigInt_256_0, p1); }

    #[inline]
    pub unsafe fn to_frac128(this: *const Self) -> Frac128 {
        let mut t_2 = rt::room!([usize; 2]);
        {
            let mut v_1 = rt::room!(Frac128);
            t_2 = [
                *array_usize_4::op_index_const(&raw const (*this).base.val, 2),
                *array_usize_4::op_index_const(&raw const (*this).base.val, 3),
            ];
            Frac128::ctor_usize_array_ref(&raw mut v_1, &raw const t_2);
            v_1
        }
    }

    #[inline]
    pub unsafe fn to_frac64(this: *const Self) -> Frac64 {
        let mut v_1 = rt::room!(Frac64);
        Frac64::ctor(&raw mut v_1, *array_usize_4::op_index_const(&raw const (*this).base.val, 3));
        v_1
    }

    #[inline]
    pub unsafe fn op_add(this: *const Self, other: *const Self) -> Self {
        let r = BigInt_256_0::op_add(&{ (*this).base }, &mut { (*other).base });
        Self::new(&raw const r.val)
    }

    #[inline]
    pub unsafe fn op_sub(this: *const Self, other: *const Self) -> Self {
        let r =
            BigInt_256_0::__llvm_libc_cr_op_sub_BigInt_256_0_ref_const_5ee2d(&{ (*this).base }, &mut { (*other).base });
        Self::new(&raw const r.val)
    }

    #[inline]
    pub unsafe fn op_mul(this: *const Self, other: *const Self) -> Self {
        let r = BigInt_256_0::quick_mul_hi(this as *const BigInt_256_0, &{ (*other).base });
        Self::new(&raw const r.val)
    }

    #[inline]
    pub unsafe fn op_shl(this: *const Self, s: usize) -> Self {
        Self::new(&BigInt_256_0::op_shl(&{ (*this).base }, s).val)
    }
}
