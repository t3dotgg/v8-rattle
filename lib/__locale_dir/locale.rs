//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__locale_dir/locale.h

use crate::copies::lib::__locale_dir::num::num_put_i8;
use crate::imports::{__Cr_dtor_6aa4e, __Cr_id_1da5b, __Cr_id_81c23, __Cr_id_c2e2e, has_facet, use_facet};
use crate::lib::__locale_dir::codecvt::codecvt_i8_i8___mbstate_t;
use crate::lib::__locale_dir::ctype::ctype_i8;
use crate::lib::__memory::shared_count::__shared_count;
use crate::lib::__mutex::once_flag::once_flag;
use crate::lib::__utility::private_constructor_tag::__private_constructor_tag;
use crate::opaque::locale___imp;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct locale {
    pub __locale_: *mut locale___imp,
}

impl rt::Destroy for locale {
    #[inline(always)]
    unsafe fn destroy(this: *mut locale) { __Cr_dtor_6aa4e(this) }
}

impl locale {
    #[inline]
    pub unsafe fn new(p1: __private_constructor_tag, __loc: *mut locale___imp) -> Self { Self { __locale_: __loc } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct locale_facet {
    pub base: __shared_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct locale_id {
    pub __flag_: once_flag,
    pub __id_: i32,
}

#[inline]
pub unsafe fn has_facet_codecvt_i8_i8___mbstate_t(__l: *const locale) -> bool { has_facet(__l, __Cr_id_81c23.p()) }

#[inline]
pub unsafe fn use_facet_codecvt_i8_i8___mbstate_t(__l: *const locale) -> *const codecvt_i8_i8___mbstate_t {
    use_facet(__l, __Cr_id_81c23.p()) as *const codecvt_i8_i8___mbstate_t
}

#[inline]
pub unsafe fn use_facet_ctype_i8(__l: *const locale) -> *const ctype_i8 {
    use_facet(__l, __Cr_id_c2e2e.p()) as *const ctype_i8
}

#[inline]
pub unsafe fn use_facet_num_put_i8(__l: *const locale) -> *const num_put_i8 {
    use_facet(__l, __Cr_id_1da5b.p()) as *const num_put_i8
}
