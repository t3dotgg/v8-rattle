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

use crate::lib::ios::{basic_ios, ios_base};
use crate::lib::ostream::basic_ostream;
use crate::lib::string::CharTraitsI8;
use crate::src::base::enum_set::PrintIomT5;
#[cfg(feature = "v8")]
use crate::src::copies::lib::iomanip::__quoted_output;

// setfill

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __iom_t4 {
    pub __fill: i8,
}

impl __iom_t4 {
    #[inline]
    pub unsafe fn new(__c: i8) -> Self { Self { __fill: __c } }
}

#[inline]
pub unsafe fn print_i8(__os: *mut basic_ostream, __x: __iom_t4) -> *mut basic_ostream {
    basic_ios::fill_with_ch(rt::virtual_base::<basic_ostream, basic_ios>(__os, -3), __x.__fill);
    __os
}

#[inline]
pub unsafe fn setfill(__c: i8) -> __iom_t4 { __iom_t4::new(__c) }

// setprecision

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __iom_t5 {
    pub __n: i32,
}

impl __iom_t5 {
    #[inline]
    pub unsafe fn new_2(__n: i32) -> Self { Self { __n } }

    #[inline]
    pub unsafe fn new(__n: i32) -> Self { Self { __n } }
}

#[inline]
pub unsafe fn print___iom_t5(__os: *mut basic_ostream, __x: __iom_t5) -> *mut basic_ostream {
    ios_base::precision_with_prec(rt::virtual_base::<basic_ostream, ios_base>(__os, -3), __x.__n as isize);
    __os
}

impl PrintIomT5<__iom_t5, i8, CharTraitsI8> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print___iom_t5(__os: Self, __x: __iom_t5) -> Self { print___iom_t5(__os, __x) }
}

#[inline]
pub unsafe fn setprecision(__n: i32) -> __iom_t5 { __iom_t5::new(__n) }

#[inline]
pub unsafe fn setprecision_2(__n: i32) -> __iom_t5 { __iom_t5::new_2(__n) }

// setw

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __iom_t6 {
    pub __n: i32,
}

impl __iom_t6 {
    #[inline]
    pub unsafe fn new(__n: i32) -> Self { Self { __n } }
}

#[inline]
pub unsafe fn print___iom_t6(__os: *mut basic_ostream, __x: __iom_t6) -> *mut basic_ostream {
    ios_base::width_with_wide(rt::virtual_base::<basic_ostream, ios_base>(__os, -3), __x.__n as isize);
    __os
}

impl PrintIomT5<__iom_t6, i8, CharTraitsI8> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print___iom_t5(__os: Self, __x: __iom_t6) -> Self { print___iom_t6(__os, __x) }
}

#[inline]
pub unsafe fn setw(__n: i32) -> __iom_t6 { __iom_t6::new(__n) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __quoted_output_proxy<_Traits> {
    pub __first: *const i8,
    pub __last: *const i8,
    pub __delim: i8,
    pub __escape: i8,
    pub _of: std::marker::PhantomData<_Traits>,
}

impl<_Traits: Copy> __quoted_output_proxy<_Traits> {
    #[inline]
    pub unsafe fn new(__f: *const i8, __l: *const i8, __d: i8, __e: i8) -> Self {
        Self { __first: __f, __last: __l, __delim: __d, __escape: __e, _of: std::marker::PhantomData }
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn print_i8_quoted_output_proxy<_Traits: Copy>(
    __os: *mut basic_ostream,
    __p: *const __quoted_output_proxy<_Traits>,
) -> *mut basic_ostream {
    __quoted_output(__os, (*__p).__first, (*__p).__last, (*__p).__delim, (*__p).__escape)
}
