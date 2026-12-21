//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/vector.h

use crate::lib::memory::allocator;
use crate::lib::variant::VariantI8I32;
use crate::lib::vector::vector;
use rt::{Place as _, Ptr, Text as _};

impl rt::Destroy for vector<VariantI8I32, allocator<VariantI8I32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<VariantI8I32, allocator<VariantI8I32>>) {
        vector::<VariantI8I32, allocator<VariantI8I32>>::destroy_2(&*this)
    }
}
