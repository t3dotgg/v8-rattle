//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/vector.h

use crate::lib::vector::VectorLabelInfo;

impl rt::Destroy for VectorLabelInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorLabelInfo) { VectorLabelInfo::destroy_2(this) }
}
