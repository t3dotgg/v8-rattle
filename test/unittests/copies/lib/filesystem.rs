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

use crate::lib::filesystem::PathCVT;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __is_pathable_string {
    pub _empty: u8,
}

impl __is_pathable_string {
    #[inline]
    pub unsafe fn __range_begin(__s: basic_string_view<i8, CharTraitsI8>) -> *const i8 { __s.data() }

    #[inline]
    pub unsafe fn __range_end(__s: basic_string_view<i8, CharTraitsI8>) -> *const i8 { __s.data().add(__s.length()) }
}

impl PathCVT {
    #[inline]
    pub unsafe fn __append_source_string_view(__dest: *mut basic_string<i8>, __s: basic_string_view<i8, CharTraitsI8>) {
        Self::__append_range(__dest, __is_pathable_string::__range_begin(__s), __is_pathable_string::__range_end(__s));
    }
}
