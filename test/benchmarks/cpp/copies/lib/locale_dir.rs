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

impl num_get {
    #[inline]
    pub unsafe fn get(
        this: *const Self,
        __b: istreambuf_iterator,
        __e: istreambuf_iterator,
        __iob: *mut ios_base,
        __err: *mut u32,
        __v: *mut isize,
    ) -> istreambuf_iterator {
        rt::same_bytes(((**(this as *const *const NumGetVtable)).do_get_2)(
            this,
            rt::same_bytes(__b),
            rt::same_bytes(__e),
            __iob,
            __err,
            __v,
        ))
    }
}
