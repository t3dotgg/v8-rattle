//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/vector.h

use crate::lib::vector::{VectorObjectProperty, VectorStructProperty};
use rt::{Place as _, Ptr, Text as _};

impl rt::Destroy for VectorObjectProperty {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorObjectProperty) { VectorObjectProperty::destroy_2(&*this) }
}

impl rt::Destroy for VectorStructProperty {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStructProperty) { VectorStructProperty::destroy_2(&*this) }
}
