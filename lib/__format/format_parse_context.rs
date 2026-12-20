// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__format/format_parse_context.h

use crate::lib::__format::format_error::__throw_format_error;
use crate::lib::__iterator::wrap_iter::__wrap_iter_const_i8_ptr;
use crate::lib::string_view::string_view;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct format_parse_context {
    pub __begin_: __wrap_iter_const_i8_ptr,
    pub __end_: __wrap_iter_const_i8_ptr,
    pub __indexing_: format_parse_context__Indexing,
    pub __next_arg_id_: usize,
    pub __num_args_: usize,
}

impl format_parse_context {
    #[inline]
    pub unsafe fn new(__fmt: string_view, __num_args: usize) -> Self {
        Self {
            __begin_: __fmt.__Cr_begin_const_61e5c(),
            __end_: __fmt.__Cr_end_const_25be7(),
            __indexing_: Self::__unknown,
            __next_arg_id_: 0,
            __num_args_: __num_args,
        }
    }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> __wrap_iter_const_i8_ptr { (*this).__begin_ }

    #[inline]
    pub unsafe fn end(this: *const Self) -> __wrap_iter_const_i8_ptr { (*this).__end_ }

    #[inline]
    pub unsafe fn advance_to(this: *mut Self, __it: __wrap_iter_const_i8_ptr) { (*this).__begin_ = __it; }

    #[inline]
    pub unsafe fn next_arg_id(this: *mut Self) -> usize {
        if (*this).__indexing_ as i32 == Self::__manual as i32 {
            __throw_format_error(c"Using automatic argument numbering in manual argument numbering mode".as_ptr());
        }
        if (*this).__indexing_ as i32 == Self::__unknown as i32 {
            (*this).__indexing_ = Self::__automatic;
        }
        // Throws an exception to make the expression a non core constant
        // expression as required by:
        // [format.parse.ctx]/8
        //   Remarks: Let cur-arg-id be the value of next_arg_id_ prior to this
        //   call. Call expressions where cur-arg-id >= num_args_ is true are not
        //   core constant expressions (7.7 [expr.const]).
        // Note: the Throws clause [format.parse.ctx]/9 doesn't specify the
        // behavior when id >= num_args_.
        let v_1 = (*this).__next_arg_id_;
        (*this).__next_arg_id_ = v_1.wrapping_add(1);
        v_1
    }

    #[inline]
    pub unsafe fn check_arg_id(this: *mut Self, __id: usize) {
        if (*this).__indexing_ as i32 == Self::__automatic as i32 {
            __throw_format_error(c"Using manual argument numbering in automatic argument numbering mode".as_ptr());
        }
        if (*this).__indexing_ as i32 == Self::__unknown as i32 {
            (*this).__indexing_ = Self::__manual;
        }
        // Throws an exception to make the expression a non core constant
        // expression as required by:
        // [format.parse.ctx]/11
        //   Remarks: Call expressions where id >= num_args_ are not core constant
        //   expressions ([expr.const]).
        // Note: the Throws clause [format.parse.ctx]/10 doesn't specify the
        // behavior when id >= num_args_.
    }
}

pub type format_parse_context__Indexing = u32;
impl format_parse_context {
    pub const __unknown: format_parse_context__Indexing = 0;
    pub const __manual: format_parse_context__Indexing = 1;
    pub const __automatic: format_parse_context__Indexing = 2;
}
