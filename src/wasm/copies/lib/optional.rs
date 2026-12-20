//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__optional/optional.h

use crate::lib::optional::{OptionalDestructBaseTrue, __optional_storage_base, optional};

impl optional<usize> {
    #[inline]
    pub unsafe fn value_or_move_usize(this: *mut Self, __v: *const u32) -> usize {
        if (*this).base.base.base.base.base.has_value() {
            *__optional_storage_base::<usize, OptionalDestructBaseTrue<usize>>::__get_mut(
                &raw mut (*this).base.base.base.base.base,
            )
        } else {
            *__v as usize
        }
    }
}
