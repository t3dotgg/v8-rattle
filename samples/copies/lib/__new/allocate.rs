//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__new/allocate.h

use crate::lib::__new::allocate::__Cr___is_overaligned_for_new_usize_e19b5;
use crate::lib::__utility::element_count::__element_count;
use crate::samples::copies::lib::__memory::shared_ptr::__shared_ptr_emplace_DefaultPlatform_7fc4;

#[inline]
pub unsafe fn __libcpp_allocate_a652(
    __n: __element_count,
    __align: usize,
) -> *mut __shared_ptr_emplace_DefaultPlatform_7fc4 {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_DefaultPlatform_7fc4>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_DefaultPlatform_7fc4;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_DefaultPlatform_7fc4
}

#[inline]
pub unsafe fn __libcpp_deallocate_c011(
    __ptr: *mut __shared_ptr_emplace_DefaultPlatform_7fc4,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_DefaultPlatform_7fc4>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}
