//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/pair.h

use crate::lib::string::string;
use crate::lib::utility::pair;
use crate::lib::vector::VectorObjectProperty;
use rt::{Place as _, Ptr, Text as _};

impl rt::Destroy for pair<string, VectorObjectProperty> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<string, VectorObjectProperty>) {
        pair::<string, VectorObjectProperty>::destroy_5(&*this)
    }
}
