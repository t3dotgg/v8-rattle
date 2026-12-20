//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__mutex/once_flag.h

use crate::lib::tuple::__Cr_tuple_39ed7;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct once_flag {
    pub __state_: usize,
}

impl once_flag {
    #[inline]
    pub unsafe fn new() -> Self { Self { __state_: Self::_Unset } }

    pub const _Unset: usize = 0;

    pub const _Complete: usize = !0;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __call_once_param<_Fp> {
    pub __f_: *mut _Fp,
}

impl<T: Copy> __call_once_param<__Cr_tuple_39ed7<*mut T>> {
    #[inline]
    pub unsafe fn new(__f: *mut __Cr_tuple_39ed7<*mut T>) -> Self { Self { __f_: __f } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __call_once_param_call_Lambda<_Fp> {
    pub this_: *mut __call_once_param<_Fp>,
}
