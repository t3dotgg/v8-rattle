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
use crate::lib::vector::vector;
use crate::src::snapshot::embedded::embedded_file_writer_interface::LabelInfo;
use rt::{Place as _, Ptr, Text as _};

impl rt::Destroy for vector<LabelInfo, allocator<LabelInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<LabelInfo, allocator<LabelInfo>>) {
        vector::<LabelInfo, allocator<LabelInfo>>::destroy_2(&*this)
    }
}
