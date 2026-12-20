// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__format/format_context.h

use crate::imports::{__Cr_ctor_07354, ctor_locale_ref};
use crate::lib::__format::format_arg::basic_format_arg_format_context;
use crate::lib::__format::format_args::basic_format_args_format_context;
use crate::lib::__locale_dir::locale::locale;
use crate::test_::shared::copies::lib::__iterator::back_insert_iterator::back_insert_iterator___output_buffer_i8;
use crate::test_::shared::copies::lib::__optional::optional::optional_locale;

// *
// Helper to create a basic_format_context.
//
// This is needed since the constructor is private.
pub unsafe fn __format_context_create_63bd(
    ret: *mut format_context,
    __out_it: back_insert_iterator___output_buffer_i8,
    __args: basic_format_args_format_context,
    __loc: *mut optional_locale,
) {
    format_context::ctor(ret, __out_it, __args, __loc);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct format_context {
    pub __out_it_: back_insert_iterator___output_buffer_i8,
    pub __args_: basic_format_args_format_context,
    // The Standard doesn't specify how the locale is stored.
    // [format.context]/6
    // std::locale locale();
    //   Returns: The locale passed to the formatting function if the latter
    //   takes one, and std::locale() otherwise.
    // This is done by storing the locale of the constructor in this optional. If
    // locale() is called and the optional has no value the value will be created.
    // This allows the implementation to lazily create the locale.
    // TODO FMT Validate whether lazy creation is the best solution.
    pub __loc_: optional_locale,
}

impl rt::Destroy for format_context {
    #[inline(always)]
    unsafe fn destroy(this: *mut format_context) { format_context::dtor(this) }
}

impl format_context {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { optional_locale::dtor(&raw mut (*this).__loc_); }

    #[inline]
    pub unsafe fn arg(this: *const Self, __id: usize) -> basic_format_arg_format_context {
        basic_format_args_format_context::get(&raw const (*this).__args_, __id)
    }

    #[inline]
    pub unsafe fn locale(ret: *mut locale, this: *mut Self) {
        if !optional_locale::to_bool(&raw const (*this).__loc_) {
            {
                rt::temp!(t_1, locale);
                __Cr_ctor_07354(t_1.p());
                optional_locale::op_assign_locale_0(&raw mut (*this).__loc_, t_1.live());
            }
        }
        ctor_locale_ref(ret, optional_locale::op_deref(&raw mut (*this).__loc_));
    }

    #[inline]
    pub unsafe fn out(this: *mut Self) -> back_insert_iterator___output_buffer_i8 { (*this).__out_it_ }

    #[inline]
    pub unsafe fn advance_to(this: *mut Self, __it: back_insert_iterator___output_buffer_i8) {
        (*this).__out_it_ = __it;
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        __out_it: back_insert_iterator___output_buffer_i8,
        __args: basic_format_args_format_context,
        __loc: *mut optional_locale,
    ) {
        (*this).__out_it_ = __out_it;
        (*this).__args_ = __args;
        optional_locale::ctor(&raw mut (*this).__loc_, __loc);
    }
}
