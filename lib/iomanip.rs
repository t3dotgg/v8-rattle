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

use crate::lib::ios::{ios, ios_base};
use crate::lib::ostream::ostream;
use crate::lib::string::CharTraitsI8;
use crate::src::maglev::maglev_tracer::PrintIomT5;
#[cfg(feature = "v8")]
use crate::src::copies::lib::iomanip::__quoted_output;

// setfill

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IomT4 {
    pub __fill: i8,
}

impl IomT4 {
    #[inline]
    pub unsafe fn new(__c: i8) -> Self { Self { __fill: __c } }
}

#[inline]
pub unsafe fn print_i8(__os: *mut ostream, __x: IomT4) -> *mut ostream {
    ios::fill_with_ch(rt::virtual_base::<ostream, ios>(__os, -3), __x.__fill);
    __os
}

#[inline]
pub unsafe fn setfill(__c: i8) -> IomT4 { IomT4::new(__c) }

// setprecision

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IomT5 {
    pub __n: i32,
}

impl IomT5 {
    #[inline]
    pub unsafe fn new_2(__n: i32) -> Self { Self { __n } }

    #[inline]
    pub unsafe fn new(__n: i32) -> Self { Self { __n } }
}

#[inline]
pub unsafe fn print___iom_t5(__os: *mut ostream, __x: IomT5) -> *mut ostream {
    ios_base::precision_with_prec(rt::virtual_base::<ostream, ios_base>(__os, -3), __x.__n as isize);
    __os
}

impl PrintIomT5<IomT5, i8, CharTraitsI8> for *mut ostream {
    #[inline(always)]
    unsafe fn print___iom_t5(__os: Self, __x: IomT5) -> Self { print___iom_t5(__os, __x) }
}

#[inline]
pub unsafe fn setprecision(__n: i32) -> IomT5 { IomT5::new(__n) }

#[inline]
pub unsafe fn setprecision_2(__n: i32) -> IomT5 { IomT5::new_2(__n) }

// setw

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IomT6 {
    pub __n: i32,
}

impl IomT6 {
    #[inline]
    pub unsafe fn new(__n: i32) -> Self { Self { __n } }
}

#[inline]
pub unsafe fn print___iom_t6(__os: *mut ostream, __x: IomT6) -> *mut ostream {
    ios_base::width_with_wide(rt::virtual_base::<ostream, ios_base>(__os, -3), __x.__n as isize);
    __os
}

rt::forward!(*mut ostream as PrintIomT5<IomT6, i8, CharTraitsI8>: print___iom_t5(__os: Self, __x: IomT6) -> Self = print___iom_t6);

#[inline]
pub unsafe fn setw(__n: i32) -> IomT6 { IomT6::new(__n) }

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
    __os: *mut ostream,
    __p: *const __quoted_output_proxy<_Traits>,
) -> *mut ostream {
    __quoted_output(__os, (*__p).__first, (*__p).__last, (*__p).__delim, (*__p).__escape)
}
