//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__type_traits/integral_constant.h

#[repr(C)]
#[derive(Clone, Copy)]
pub struct integral_constant<_Tp> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<_Tp>,
}

impl integral_constant<bool> {
    #[inline]
    pub unsafe fn to_bool<const __V: bool>(self) -> bool { __V }
}

impl integral_constant<usize> {
    #[inline]
    pub unsafe fn to_usize<const __V: usize>(self) -> usize { __V }
}
