//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__locale_dir/collate.h, third_party/libc++/src/include/__locale_dir/locale.h

use crate::imports;
use crate::imports::id_2;
use crate::lib::locale_dir::{locale, locale_facet};
use crate::lib::string::basic_string;

// template <class _CharT> class collate;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct collate {
    pub base: locale_facet,
}

impl collate {
    /// FIXME(EricWF): The _LIBCPP_ALWAYS_INLINE is needed on Windows to work
    /// around a dllimport bug that expects an external instantiation.
    #[inline(always)]
    pub unsafe fn transform(ret: *mut basic_string<i8>, this: *const Self, __lo: *const i8, __hi: *const i8) {
        ((**(this as *const *const CollateVtable)).do_transform)(ret, this, __lo, __hi);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollateVtable {
    pub destroy: unsafe extern "C" fn(*mut collate),
    pub delete: unsafe extern "C" fn(*mut collate),
    pub __on_zero_shared: unsafe extern "C" fn(*mut collate),
    pub do_compare: unsafe extern "C" fn(*const collate, *const i8, *const i8, *const i8, *const i8) -> i32,
    pub do_transform: unsafe extern "C" fn(*mut basic_string<i8>, *const collate, *const i8, *const i8),
    pub do_hash: unsafe extern "C" fn(*const collate, *const i8, *const i8) -> isize,
}

#[inline]
pub unsafe fn use_facet(__l: *const locale) -> *const collate { imports::use_facet(__l, id_2.p()) as *const collate }
