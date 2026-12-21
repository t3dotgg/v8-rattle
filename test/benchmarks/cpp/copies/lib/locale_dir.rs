//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__locale_dir/num.h

use crate::lib::ios::ios_base;
use crate::lib::iterator::istreambuf_iterator;
use crate::test_::common::copies::lib::locale_dir::{NumGetVtable, num_get};
use rt::{Place as _, Ptr, Text as _};

impl num_get {
    #[inline]
    pub unsafe fn get(
        &self,
        __b: istreambuf_iterator,
        __e: istreambuf_iterator,
        __iob: Ptr<ios_base>,
        __err: Ptr<u32>,
        __v: Ptr<isize>,
    ) -> istreambuf_iterator {
        rt::same_bytes(((*self.p().cast::<Ptr<NumGetVtable>>()).do_get_2)(
            self.p().raw(),
            rt::same_bytes(__b),
            rt::same_bytes(__e),
            __iob.raw(),
            __err.raw(),
            __v.raw(),
        ))
    }
}
