//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__new/allocate.h

use crate::lib::new::__is_overaligned_for_new;
use crate::src::torque::declarable::ExternMacro;
use rt::{Place as _, Ptr, Text as _};

#[inline]
pub unsafe fn __libcpp_deallocate_unsized(__ptr: Ptr<Ptr<ExternMacro>>, __align: usize) {
    if __is_overaligned_for_new(__align) {
        rt::operator_delete_aligned(__ptr.cast::<rt::c_void>(), __align);
        return;
    }
    rt::operator_delete(__ptr.cast::<rt::c_void>());
}
