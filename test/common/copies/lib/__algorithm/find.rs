// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/find.h

use crate::lib::__algorithm::find::__find_generic_const_string_ptr_6678_Lambda;
use crate::lib::__algorithm::unwrap_iter::{__Cr___rewrap_iter_T_T_75_4682f, __Cr___unwrap_iter_T_62_94129};
use crate::lib::__functional::identity::__identity;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::string::{basic_string, op_eq_i8_char_traits_i8_allocator_i8_string_ref};
use crate::test_::common::copies::lib::__algorithm::find_if::__find_if_const_string_ptr_d895;

/// generic implementation
#[inline]
pub unsafe fn __find_generic_const_string_ptr_6678(
    __first: *const basic_string<i8>,
    __last: *const basic_string<i8>,
    __value: *const basic_string<i8>,
    __proj: __identity,
) -> *const basic_string<i8> {
    __find_if_const_string_ptr_d895(
        __first,
        __last,
        &mut __find_generic_const_string_ptr_6678_Lambda { __value, _of: std::marker::PhantomData },
        __proj,
    )
}

impl __find_generic_const_string_ptr_6678_Lambda {
    #[inline]
    pub unsafe fn __Cr_call_string_ref_string_ref_const_55_5e54d(
        this: *const Self,
        __val: *const basic_string<i8>,
    ) -> bool {
        op_eq_i8_char_traits_i8_allocator_i8_string_ref(__val, (*this).__value)
    }
}

#[inline]
pub unsafe fn __find_const_string_ptr_30fa(
    __first: *const basic_string<i8>,
    __last: *const basic_string<i8>,
    __value: *const basic_string<i8>,
    __proj: __identity,
) -> *const basic_string<i8> {
    __find_generic_const_string_ptr_6678(__first, __last, __value, __proj)
}

/// public API
#[inline]
pub unsafe fn find_583e(
    __first: __wrap_iter<*const basic_string<i8>>,
    __last: __wrap_iter<*const basic_string<i8>>,
    __value: *const basic_string<i8>,
) -> __wrap_iter<*const basic_string<i8>> {
    let proj = rt::room!(__identity);
    __Cr___rewrap_iter_T_T_75_4682f::<basic_string<i8>>(
        __first,
        __find_const_string_ptr_30fa(
            __Cr___unwrap_iter_T_62_94129::<*const basic_string<i8>>(__first),
            __Cr___unwrap_iter_T_62_94129::<*const basic_string<i8>>(__last),
            __value,
            proj,
        ),
    )
}
