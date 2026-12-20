// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__format/format_args.h

use crate::lib::__format::format_arg::{
    __basic_format_arg_value_format_context, __get_packed_type, __use_packed_format_arg_store,
    basic_format_arg_format_context,
};
use crate::lib::__format::format_arg_store::{__format_arg_store, __format_arg_store_format_context_const_i8_array};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct basic_format_args_format_context {
    pub __size_: usize,
    pub __values_: *const __basic_format_arg_value_format_context,
    pub __types_: usize,
}

impl basic_format_args_format_context {
    #[inline(always)]
    pub unsafe fn __args_(&self) -> *mut *const basic_format_arg_format_context {
        (&raw const *self as *mut u8).add(8) as *mut *const basic_format_arg_format_context
    }
}

impl basic_format_args_format_context {
    #[inline]
    pub unsafe fn new<_Args0: Copy, _Args1: Copy>(__store: *const __format_arg_store<_Args0, _Args1>) -> Self {
        let mut this =
            Self { __size_: 2, __values_: std::ptr::null::<__basic_format_arg_value_format_context>(), __types_: 0 };
        this.__values_ = &raw const (*__store).__storage.__values_ as *const __basic_format_arg_value_format_context;
        this.__types_ = (*__store).__storage.__types_;
        this
    }

    #[inline]
    pub unsafe fn new_const_i8_array(__store: *const __format_arg_store_format_context_const_i8_array) -> Self {
        let mut this =
            Self { __size_: 1, __values_: std::ptr::null::<__basic_format_arg_value_format_context>(), __types_: 0 };
        this.__values_ = &raw const (*__store).__storage.__values_ as *const __basic_format_arg_value_format_context;
        this.__types_ = (*__store).__storage.__types_;
        this
    }

    #[inline]
    pub unsafe fn get(this: *const Self, __id: usize) -> basic_format_arg_format_context {
        if __id >= (*this).__size_ {
            return basic_format_arg_format_context::new();
        }
        if __use_packed_format_arg_store((*this).__size_) {
            return basic_format_arg_format_context::new___arg_t(
                __get_packed_type((*this).__types_, __id),
                *(*this).__values_.add(__id),
            );
        }
        *(*(*this).__args_()).add(__id)
    }

    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}
