//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__optional/optional.h

use crate::lib::optional::{OptionalCopyBaseStringBasicString, OptionalStorageBaseStringBasicString};
use crate::lib::string::basic_string;

impl OptionalStorageBaseStringBasicString {
    #[inline]
    pub unsafe fn __construct_from_string___optional_copy_base(
        this: *mut Self,
        __opt: *const OptionalCopyBaseStringBasicString,
    ) {
        if Self::has_value_2(__opt as *const Self) {
            Self::__construct_string::<*const basic_string<i8>>(this, Self::__get_const_2(__opt as *const Self));
        }
    }
}
