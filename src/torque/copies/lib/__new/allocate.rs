//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__new/allocate.h

use crate::lib::__new::allocate::__Cr___is_overaligned_for_new_usize_d9a6f;
use crate::src::torque::declarable::ExternMacro;

#[inline]
pub unsafe fn __libcpp_deallocate_unsized_const_ExternMacro_ptr(__ptr: *mut *const ExternMacro, __align: usize) {
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}
