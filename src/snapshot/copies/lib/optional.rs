//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__optional/optional.h

use crate::lib::optional::OptionalStorageBaseCodeCommentsIterator;
use crate::src::snapshot::copies::lib::memory::__construct_at_code_comments_iterator;

impl OptionalStorageBaseCodeCommentsIterator {
    #[inline]
    pub unsafe fn __construct_usize(this: *mut Self, __args: usize, __args_2: u32) {
        __construct_at_code_comments_iterator(&raw mut (*this).base.__val, __args, __args_2);
        (*this).base.__engaged = true;
    }
}
