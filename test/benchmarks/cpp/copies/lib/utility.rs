//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/pair.h

use crate::lib::utility::{PairStringBasicStringConstF64, PairStringBasicStringIsize};

impl rt::Destroy for PairStringBasicStringConstF64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairStringBasicStringConstF64) { PairStringBasicStringConstF64::destroy_4(this) }
}

impl rt::Destroy for PairStringBasicStringIsize {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairStringBasicStringIsize) { PairStringBasicStringIsize::destroy_4(this) }
}
