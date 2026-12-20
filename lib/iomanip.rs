// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/iomanip

use crate::copies::lib::__ostream::basic_ostream::ostream;
use crate::lib::ios::{ios, ios_base};
#[cfg(feature = "v8")]
use crate::src::copies::lib::iomanip::__quoted_output_i8_char_traits_i8;

// setfill

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __iom_t4_i8 {
    pub __fill_: i8,
}

impl __iom_t4_i8 {
    #[inline]
    pub unsafe fn new(__c: i8) -> Self { Self { __fill_: __c } }
}

#[inline]
pub unsafe fn op_shl_char_traits_i8(__os: *mut ostream, __x: __iom_t4_i8) -> *mut ostream {
    ios::fill(rt::virtual_base::<ostream, ios>(__os, -3), __x.__fill_);
    __os
}

#[inline]
pub unsafe fn setfill_i8(__c: i8) -> __iom_t4_i8 { __iom_t4_i8::new(__c) }

// setprecision

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __iom_t5 {
    pub __n_: i32,
}

impl __iom_t5 {
    #[inline]
    pub unsafe fn __Cr_new_i32_ab2e9(__n: i32) -> Self { Self { __n_: __n } }

    #[inline]
    pub unsafe fn __Cr_new_i32_aface(__n: i32) -> Self { Self { __n_: __n } }
}

#[inline]
pub unsafe fn op_shl___iom_t5_ref(__os: *mut ostream, __x: __iom_t5) -> *mut ostream {
    ios_base::precision_isize(rt::virtual_base::<ostream, ios_base>(__os, -3), __x.__n_ as isize);
    __os
}

#[inline]
pub unsafe fn __Cr_setprecision_i32_5d1db(__n: i32) -> __iom_t5 { __iom_t5::__Cr_new_i32_aface(__n) }

#[inline]
pub unsafe fn __Cr_setprecision_i32_62ece(__n: i32) -> __iom_t5 { __iom_t5::__Cr_new_i32_ab2e9(__n) }

// setw

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __iom_t6 {
    pub __n_: i32,
}

impl __iom_t6 {
    #[inline]
    pub unsafe fn new(__n: i32) -> Self { Self { __n_: __n } }
}

#[inline]
pub unsafe fn op_shl_i8_char_traits_i8(__os: *mut ostream, __x: __iom_t6) -> *mut ostream {
    ios_base::width_isize(rt::virtual_base::<ostream, ios_base>(__os, -3), __x.__n_ as isize);
    __os
}

#[inline]
pub unsafe fn setw(__n: i32) -> __iom_t6 { __iom_t6::new(__n) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __quoted_output_proxy<_Traits> {
    pub __first_: *const i8,
    pub __last_: *const i8,
    pub __delim_: i8,
    pub __escape_: i8,
    pub _of: std::marker::PhantomData<_Traits>,
}

impl<_Traits: Copy> __quoted_output_proxy<_Traits> {
    #[inline]
    pub unsafe fn new(__f: *const i8, __l: *const i8, __d: i8, __e: i8) -> Self {
        Self { __first_: __f, __last_: __l, __delim_: __d, __escape_: __e, _of: std::marker::PhantomData }
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn op_shl<_Traits: Copy>(__os: *mut ostream, __p: *const __quoted_output_proxy<_Traits>) -> *mut ostream {
    __quoted_output_i8_char_traits_i8(__os, (*__p).__first_, (*__p).__last_, (*__p).__delim_, (*__p).__escape_)
}
