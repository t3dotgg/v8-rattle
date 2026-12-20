//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/comp.h

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __equal_to {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __less {
    pub _empty: u8,
}

impl __less {
    #[inline]
    pub unsafe fn __Cr_call_const_i8_ptr_const_i8_ptr_i8_ptr_ref_i8_ptr_ref_const_42_9c704(
        self,
        __lhs: *const i8,
        __rhs: *const i8,
    ) -> bool {
        __lhs < __rhs
    }

    #[inline]
    pub unsafe fn call_const_i32_ptr_const_i32_ptr(self, __lhs: *const i32, __rhs: *const i32) -> bool { __lhs < __rhs }
}
