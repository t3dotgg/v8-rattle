//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/pair.h

use crate::lib::string::basic_string;
use crate::lib::utility::PairStringBasicStringConstStringBasicStringConst;

impl PairStringBasicStringConstStringBasicStringConst {
    #[inline]
    pub unsafe fn construct_from_string(this: *mut Self, __p: *const PairStringBasicStringConstStringBasicStringConst) {
        <basic_string<i8>>::construct_copy(&raw mut (*this).first, &raw const (*__p).first);
        <basic_string<i8>>::construct_copy(&raw mut (*this).second, &raw const (*__p).second);
    }
}
