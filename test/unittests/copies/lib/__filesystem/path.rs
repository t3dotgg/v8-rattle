// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__filesystem/path.h

use crate::lib::__filesystem::path::{_PathCVT_i8, path, path_format};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __is_pathable_string_string_view {
    pub _empty: u8,
}

impl __is_pathable_string_string_view {
    #[inline]
    pub unsafe fn __range_begin(__s: basic_string_view<i8, char_traits_i8>) -> *const i8 { __s.data() }

    #[inline]
    pub unsafe fn __range_end(__s: basic_string_view<i8, char_traits_i8>) -> *const i8 { __s.data().add(__s.length()) }
}

impl _PathCVT_i8 {
    #[inline]
    pub unsafe fn __append_source_string_view(
        __dest: *mut basic_string<i8>,
        __s: basic_string_view<i8, char_traits_i8>,
    ) {
        Self::__append_range_const_i8_ptr(
            __dest,
            __is_pathable_string_string_view::__range_begin(__s),
            __is_pathable_string_string_view::__range_end(__s),
        );
    }
}

impl path {
    #[inline]
    pub unsafe fn ctor_string_view_void(
        this: *mut Self,
        __src: basic_string_view<i8, char_traits_i8>,
        p2: path_format,
    ) {
        <basic_string<i8>>::ctor(&raw mut (*this).__pn_);
        _PathCVT_i8::__append_source_string_view(&raw mut (*this).__pn_, __src);
    }

    #[inline]
    pub unsafe fn op_assign_i8_ptr(this: *mut Self, __src: *const *mut i8) -> *mut Self {
        Self::assign_i8_ptr(this, __src)
    }

    #[inline]
    pub unsafe fn op_assign_string_view(
        this: *mut Self,
        __src: *const basic_string_view<i8, char_traits_i8>,
    ) -> *mut Self {
        Self::assign_string_view(this, __src)
    }

    #[inline]
    pub unsafe fn assign_i8_ptr(this: *mut Self, __src: *const *mut i8) -> *mut Self {
        <basic_string<i8>>::clear(&raw mut (*this).__pn_);
        _PathCVT_i8::__append_source_i8_ptr(&raw mut (*this).__pn_, *__src);
        this
    }

    #[inline]
    pub unsafe fn assign_string_view(
        this: *mut Self,
        __src: *const basic_string_view<i8, char_traits_i8>,
    ) -> *mut Self {
        <basic_string<i8>>::clear(&raw mut (*this).__pn_);
        _PathCVT_i8::__append_source_string_view(&raw mut (*this).__pn_, *__src);
        this
    }
}
