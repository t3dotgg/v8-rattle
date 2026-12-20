//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__locale_dir/locale.h

use crate::imports;
use crate::imports::id_4;
use crate::lib::locale_dir::{locale, numpunct};

#[inline]
pub unsafe fn use_facet(__l: *const locale) -> *const numpunct { imports::use_facet(__l, id_4.p()) as *const numpunct }
