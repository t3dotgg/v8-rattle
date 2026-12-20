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
    pub unsafe fn ctor_usize_array_ref(this: *mut Self, p1: *const [usize; 2]) {
        BigInt::<128, 2>::ctor_usize_array_ref::<{ BigInt::<128, 2>::__llvm_libc_cr_WORD_COUNT_20684 }>(
            this as *mut BigInt<128, 2>,
            p1,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: i32) {
        BigInt::<128, 2>::ctor::<{ BigInt::<128, 2>::__llvm_libc_cr_WORD_COUNT_20684 }>(
            this as *mut BigInt<128, 2>,
            p1,
        );
    }

    /// Convert Frac128 number to Frac64 with truncation.
    #[inline]
    pub unsafe fn to_frac64(this: *const Self) -> Frac64 {
        rt::local!(v_1, Frac64);
        Frac64::ctor(v_1, *array::<2>::op_index_const(&raw const (*this).base.val, 1));
        *v_1
    }

    #[inline]
    pub unsafe fn op_not(this: *const Self) -> Self {
        let mut r: Self = rt::zeroed!(Self);
        *array::<2>::op_index(&raw mut r.base.val, 0) = !*array::<2>::op_index_const(&raw const (*this).base.val, 0);
        *array::<2>::op_index(&raw mut r.base.val, 1) = !*array::<2>::op_index_const(&raw const (*this).base.val, 1);
        r
    }

    #[inline]
    pub unsafe fn op_add(self, other: Self) -> Self {
        let r = BigInt::<128, 2>::op_add(&{ self.base }, &mut { other.base });
        Self::new(r.val)
    }

    #[inline]
    pub unsafe fn op_sub(self, other: Self) -> Self {
        let r = self.base.__llvm_libc_cr_op_sub_BigInt_128_0_ref_const_c1813(&mut { other.base });
        Self::new(r.val)
    }

    #[inline]
    pub unsafe fn op_mul(this: *const Self, other: Self) -> Self {
        let r = BigInt::<128, 2>::quick_mul_hi::<1>(this as *const BigInt<128, 2>, &{ other.base });
        Self::new(r.val)
    }

    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, other: Self) -> *mut Self {
        *this = (*this).op_add(other);
        this
    }

    #[inline]
    pub unsafe fn op_shl(self, s: usize) -> Self { Self::new(self.base.__llvm_libc_cr_op_shl_usize_const_1f221(s).val) }

    #[inline]
    pub unsafe fn op_shr(self, s: usize) -> Self { Self::new(self.base.__llvm_libc_cr_op_shr_usize_const_e7c8a(s).val) }
}
