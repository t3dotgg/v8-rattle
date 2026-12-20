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

use crate::lib::__algorithm::in_out_result::__in_out_result_const_i8_ptr_fb73;
use crate::lib::__ostream::basic_ostream::ostream;
use crate::lib::ios::ios;
use crate::lib::streambuf::streambuf;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ostreambuf_iterator_i8 {
    pub __sbuf_: *mut streambuf,
}

impl ostreambuf_iterator_i8 {
    #[inline]
    pub unsafe fn __Cr_new_ostream_ref_ad9a7(__s: *mut ostream) -> Self {
        Self { __sbuf_: ios::rdbuf(rt::virtual_base_const::<ostream, ios>(__s, -3)) }
    }

    #[inline]
    pub unsafe fn __Cr_new_ostream_ref_13bf8(__s: *mut ostream) -> Self {
        Self { __sbuf_: ios::rdbuf(rt::virtual_base_const::<ostream, ios>(__s, -3)) }
    }

    #[inline]
    pub unsafe fn __Cr_failed_const_ac658(self) -> bool { self.__sbuf_.is_null() }

    #[inline]
    pub unsafe fn __Cr_failed_const_2c0d6(self) -> bool { self.__sbuf_.is_null() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __specialized_algorithm___copy_4c53 {
    pub _empty: u8,
}

impl __specialized_algorithm___copy_4c53 {
    #[inline]
    pub unsafe fn __Cr_call_i8_ptr_i8_ptr_ostreambuf_iterator_i8_3b3ef(
        __first: *const i8,
        __last: *const i8,
        mut __result: ostreambuf_iterator_i8,
    ) -> __in_out_result_const_i8_ptr_fb73 {
        let size: isize = rt::ptr_diff(__last, __first);
        if !__result.__sbuf_.is_null() && size > 0 {
            if streambuf::sputn(__result.__sbuf_, __first, rt::ptr_diff(__last, __first)) != size {
                __result.__sbuf_ = std::ptr::null_mut::<streambuf>();
            }
        }
        __in_out_result_const_i8_ptr_fb73 { __in_: __last, __out_: __result }
    }

    #[inline]
    pub unsafe fn __Cr_call_i8_ptr_i8_ptr_ostreambuf_iterator_i8_bf37e(
        __first: *const i8,
        __last: *const i8,
        mut __result: ostreambuf_iterator_i8,
    ) -> __in_out_result_const_i8_ptr_fb73 {
        let size: isize = rt::ptr_diff(__last, __first);
        if !__result.__sbuf_.is_null() && size > 0 {
            if streambuf::sputn(__result.__sbuf_, __first, rt::ptr_diff(__last, __first)) != size {
                __result.__sbuf_ = std::ptr::null_mut::<streambuf>();
            }
        }
        __in_out_result_const_i8_ptr_fb73 { __in_: __last, __out_: __result }
    }
}
