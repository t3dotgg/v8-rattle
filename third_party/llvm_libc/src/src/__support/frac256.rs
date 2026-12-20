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
    pub unsafe fn new(p1: *const array<4>) -> Self { Self { base: BigInt::<256, 4>::new_array_usize_4_ref(p1) } }

    #[inline]
    pub unsafe fn ctor_usize_array_ref(this: *mut Self, p1: *const [usize; 4]) {
        BigInt::<256, 4>::ctor_usize_array_ref::<{ BigInt::<256, 4>::__llvm_libc_cr_WORD_COUNT_d24bf }>(
            this as *mut BigInt<256, 4>,
            p1,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: i32) {
        BigInt::<256, 4>::ctor::<{ BigInt::<256, 4>::__llvm_libc_cr_WORD_COUNT_d24bf }>(
            this as *mut BigInt<256, 4>,
            p1,
        );
    }

    /// Convert Frac256 number to Frac128 with truncation.
    #[inline]
    pub unsafe fn to_frac128(this: *const Self) -> Frac128 {
        let mut t_2 = rt::room!([usize; 2]);
        {
            rt::local!(v_1, Frac128);
            t_2 = [
                *array::<4>::op_index_const(&raw const (*this).base.val, 2),
                *array::<4>::op_index_const(&raw const (*this).base.val, 3),
            ];
            Frac128::ctor_usize_array_ref(v_1, &raw const t_2);
            *v_1
        }
    }

    /// Convert Frac256 number to Frac64 with truncation.
    #[inline]
    pub unsafe fn to_frac64(this: *const Self) -> Frac64 {
        rt::local!(v_1, Frac64);
        Frac64::ctor(v_1, *array::<4>::op_index_const(&raw const (*this).base.val, 3));
        *v_1
    }

    #[inline]
    pub unsafe fn op_add(this: *const Self, other: *const Self) -> Self {
        let r = BigInt::<256, 4>::op_add(&{ (*this).base }, &mut { (*other).base });
        Self::new(&raw const r.val)
    }

    #[inline]
    pub unsafe fn op_sub(this: *const Self, other: *const Self) -> Self {
        let r = BigInt::<256, 4>::__llvm_libc_cr_op_sub_BigInt_256_0_ref_const_5ee2d(&{ (*this).base }, &mut {
            (*other).base
        });
        Self::new(&raw const r.val)
    }

    #[inline]
    pub unsafe fn op_mul(this: *const Self, other: *const Self) -> Self {
        let r = BigInt::<256, 4>::quick_mul_hi::<3>(this as *const BigInt<256, 4>, &{ (*other).base });
        Self::new(&raw const r.val)
    }

    #[inline]
    pub unsafe fn op_shl(this: *const Self, s: usize) -> Self {
        Self::new(&BigInt::<256, 4>::__llvm_libc_cr_op_shl_usize_const_af6fc(&{ (*this).base }, s).val)
    }
}
