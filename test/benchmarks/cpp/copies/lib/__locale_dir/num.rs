//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__locale_dir/num.h

use crate::lib::__iterator::istreambuf_iterator::istreambuf_iterator_i8;
use crate::lib::ios::ios_base;
use crate::test_::common::copies::lib::__locale_dir::num::{num_get_i8, num_get_i8_vtable};

impl num_get_i8 {
    #[inline]
    pub unsafe fn get(
        this: *const Self,
        __b: istreambuf_iterator_i8,
        __e: istreambuf_iterator_i8,
        __iob: *mut ios_base,
        __err: *mut u32,
        __v: *mut isize,
    ) -> istreambuf_iterator_i8 {
        rt::same_bytes(((**(this as *const *const num_get_i8_vtable)).do_get_2)(
            this,
            rt::same_bytes(__b),
            rt::same_bytes(__e),
            __iob,
            __err,
            __v,
        ))
    }
}
