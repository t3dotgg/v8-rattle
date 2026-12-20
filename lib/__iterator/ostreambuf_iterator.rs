// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/ostreambuf_iterator.h

use crate::copies::lib::__ostream::basic_ostream::ostream;
use crate::lib::__algorithm::in_out_result::__in_out_result;
use crate::lib::ios::ios;
use crate::lib::streambuf::streambuf;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ostreambuf_iterator_i8 {
    pub __sbuf_: *mut streambuf,
}

impl ostreambuf_iterator_i8 {
    #[inline]
    pub unsafe fn new(__s: *mut ostream) -> Self {
        Self { __sbuf_: ios::rdbuf(rt::virtual_base_const::<ostream, ios>(__s, -3)) }
    }

    #[inline]
    pub unsafe fn failed(self) -> bool { self.__sbuf_.is_null() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __specialized_algorithm___copy_4c53 {
    pub _empty: u8,
}

impl __specialized_algorithm___copy_4c53 {
    #[inline]
    pub unsafe fn call(
        __first: *const i8,
        __last: *const i8,
        mut __result: ostreambuf_iterator_i8,
    ) -> __in_out_result<*const i8, ostreambuf_iterator_i8> {
        let size: isize = rt::ptr_diff(__last, __first);
        if !__result.__sbuf_.is_null() && size > 0 {
            if streambuf::sputn(__result.__sbuf_, __first, rt::ptr_diff(__last, __first)) != size {
                __result.__sbuf_ = std::ptr::null_mut::<streambuf>();
            }
        }
        __in_out_result::<*const i8, ostreambuf_iterator_i8> { __in_: __last, __out_: __result }
    }
}
