// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__format/format_functions.h

use crate::lib::__format::format_arg_store::{
    __format_arg_store, __format_arg_store_format_context_de11, __format_arg_store_format_context_string_string,
};
use crate::lib::__format::format_args::basic_format_args_format_context;
use crate::lib::__format::format_functions::{
    basic_format_string, basic_format_string_i8_0841, basic_format_string_i8_string_ref_string_ref, vformat_void,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;

pub unsafe fn make_format_args_format_context_6f38(
    __args: *mut *const i8,
    __args_2: *mut *const i8,
) -> __format_arg_store<*const i8, *const i8> {
    rt::local!(v_1, __format_arg_store<*const i8, *const i8>);
    __format_arg_store::<*const i8, *const i8>::ctor(v_1, __args, __args_2);
    *v_1
}

pub unsafe fn make_format_args_format_context_string_string(
    __args: *mut basic_string<i8>,
    __args_2: *mut basic_string<i8>,
) -> __format_arg_store_format_context_string_string {
    rt::local!(v_1, __format_arg_store_format_context_string_string);
    __format_arg_store_format_context_string_string::ctor_string_ref(v_1, __args, __args_2);
    *v_1
}

pub unsafe fn make_format_args_format_context_2cd1(
    __args: *mut basic_string_view<i8, char_traits_i8>,
    __args_2: *mut basic_string_view<i8, char_traits_i8>,
) -> __format_arg_store_format_context_de11 {
    rt::local!(v_1, __format_arg_store_format_context_de11);
    __format_arg_store_format_context_de11::ctor_string_view_ref_string_view_ref(v_1, __args, __args_2);
    *v_1
}

#[inline(always)]
pub unsafe fn format_const_i8_ptr_i8_ptr_ref(
    ret: *mut basic_string<i8>,
    __fmt: basic_format_string<*const i8, *mut *const i8>,
    __args: *mut *const i8,
    __args_3: *mut *const i8,
) {
    vformat_void(
        ret,
        __fmt.get(),
        basic_format_args_format_context::new::<*const i8, *const i8>(&make_format_args_format_context_6f38(
            __args, __args_3,
        )),
    );
}

#[inline(always)]
pub unsafe fn format_string_ref_string_ref(
    ret: *mut basic_string<i8>,
    __fmt: basic_format_string_i8_string_ref_string_ref,
    __args: *mut basic_string<i8>,
    __args_3: *mut basic_string<i8>,
) {
    vformat_void(
        ret,
        __fmt.get(),
        basic_format_args_format_context::new::<basic_string<i8>, basic_string<i8>>(
            &make_format_args_format_context_string_string(__args, __args_3),
        ),
    );
}

#[inline(always)]
pub unsafe fn format_string_view_ref_string_view_ref(
    ret: *mut basic_string<i8>,
    __fmt: basic_format_string_i8_0841,
    __args: *mut basic_string_view<i8, char_traits_i8>,
    __args_3: *mut basic_string_view<i8, char_traits_i8>,
) {
    vformat_void(
        ret,
        __fmt.get(),
        basic_format_args_format_context::new::<
            basic_string_view<i8, char_traits_i8>,
            basic_string_view<i8, char_traits_i8>,
        >(&make_format_args_format_context_2cd1(__args, __args_3)),
    );
}
