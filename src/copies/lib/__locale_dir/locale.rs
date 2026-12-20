//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__locale_dir/locale.h

use crate::imports::{__Cr_id_f5978, use_facet};
use crate::lib::__locale_dir::collate::collate_i8;
use crate::lib::__locale_dir::locale::locale;

#[inline]
pub unsafe fn use_facet_collate_i8(__l: *const locale) -> *const collate_i8 {
    use_facet(__l, __Cr_id_f5978.p()) as *const collate_i8
}
