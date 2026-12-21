//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__optional/optional.h

use crate::lib::optional::optional_2;
use rt::{Place as _, Ptr, Text as _};

impl optional_2<usize> {
    #[inline]
    pub unsafe fn value_or_move_u32(&self, __v: Ptr<u32>) -> usize {
        if self.has_value() { *self.__get_mut() } else { *__v as usize }
    }
}
