//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__locale_dir/locale.h

use crate::imports::{__Cr_id_05f96, use_facet};
use crate::lib::__locale_dir::locale::locale;
use crate::test_::common::copies::lib::__locale_dir::num::num_get_i8;

#[inline]
pub unsafe fn use_facet_num_get_i8(__l: *const locale) -> *const num_get_i8 {
    use_facet(__l, __Cr_id_05f96.p()) as *const num_get_i8
}
