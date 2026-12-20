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

use crate::lib::__format::format_args::basic_format_args_format_context;
use crate::lib::__format::format_functions::vformat_void;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::test_::cctest::copies::lib::__format::format_arg_store::{
    __format_arg_store_format_context_de11, __format_arg_store_format_context_f656,
    __format_arg_store_format_context_string_string,
};

pub unsafe fn make_format_args_format_context_6f38(
    __args: *mut *const i8,
    __args_2: *mut *const i8,
) -> __format_arg_store_format_context_f656 {
    let mut v_1 = rt::room!(__format_arg_store_format_context_f656);
    __format_arg_store_format_context_f656::ctor(&raw mut v_1, __args, __args_2);
    v_1
}

pub unsafe fn make_format_args_format_context_string_string(
    __args: *mut string,
    __args_2: *mut string,
) -> __format_arg_store_format_context_string_string {
    let mut v_1 = rt::room!(__format_arg_store_format_context_string_string);
    __format_arg_store_format_context_string_string::ctor(&raw mut v_1, __args, __args_2);
    v_1
}

pub unsafe fn make_format_args_format_context_2cd1(
    __args: *mut string_view,
    __args_2: *mut string_view,
) -> __format_arg_store_format_context_de11 {
    let mut v_1 = rt::room!(__format_arg_store_format_context_de11);
    __format_arg_store_format_context_de11::ctor(&raw mut v_1, __args, __args_2);
    v_1
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct basic_format_string_i8_const_i8_ptr_i8_ptr_ref {
    pub __str_: string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct basic_format_string_i8_string_ref_string_ref {
    pub __str_: string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct basic_format_string_i8_0841 {
    pub __str_: string_view,
}

impl basic_format_string_i8_const_i8_ptr_i8_ptr_ref {
    #[inline]
    pub unsafe fn get(self) -> string_view { self.__str_ }
}

impl basic_format_string_i8_string_ref_string_ref {
    #[inline]
    pub unsafe fn get(self) -> string_view { self.__str_ }
}

impl basic_format_string_i8_0841 {
    #[inline]
    pub unsafe fn get(self) -> string_view { self.__str_ }
}

#[inline(always)]
pub unsafe fn format_const_i8_ptr_i8_ptr_ref(
    ret: *mut string,
    __fmt: basic_format_string_i8_const_i8_ptr_i8_ptr_ref,
    __args: *mut *const i8,
    __args_3: *mut *const i8,
) {
    vformat_void(
        ret,
        __fmt.get(),
        basic_format_args_format_context::new_const_i8_ptr_const_i8_ptr(&make_format_args_format_context_6f38(
            __args, __args_3,
        )),
    );
}

#[inline(always)]
pub unsafe fn format_string_ref_string_ref(
    ret: *mut string,
    __fmt: basic_format_string_i8_string_ref_string_ref,
    __args: *mut string,
    __args_3: *mut string,
) {
    vformat_void(
        ret,
        __fmt.get(),
        basic_format_args_format_context::new_string_string(&make_format_args_format_context_string_string(
            __args, __args_3,
        )),
    );
}

#[inline(always)]
pub unsafe fn format_string_view_ref_string_view_ref(
    ret: *mut string,
    __fmt: basic_format_string_i8_0841,
    __args: *mut string_view,
    __args_3: *mut string_view,
) {
    vformat_void(
        ret,
        __fmt.get(),
        basic_format_args_format_context::new_string_view_string_view(&make_format_args_format_context_2cd1(
            __args, __args_3,
        )),
    );
}
