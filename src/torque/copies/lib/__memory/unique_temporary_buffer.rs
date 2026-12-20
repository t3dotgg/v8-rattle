// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/unique_temporary_buffer.h

use crate::lib::__memory::unique_ptr::unique_ptr_40bb;
use crate::lib::__memory::unique_temporary_buffer::__temporary_buffer_deleter;
use crate::lib::__new::align_val_t::align_val_t;
use crate::lib::__new::allocate::__Cr___is_overaligned_for_new_usize_d9a6f;
use crate::src::torque::copies::lib::__new::allocate::__libcpp_deallocate_unsized_const_ExternMacro_ptr;
use crate::src::torque::declarable::ExternMacro;

impl __temporary_buffer_deleter<*const ExternMacro> {
    #[inline]
    pub unsafe fn call_ExternMacro_ptr_ptr(this: *mut Self, __ptr: *mut *const ExternMacro) {
        __libcpp_deallocate_unsized_const_ExternMacro_ptr(__ptr, align_of::<*const ExternMacro>());
    }
}

#[inline]
pub unsafe fn __allocate_unique_temporary_buffer_const_ExternMacro_ptr(mut __count: isize) -> unique_ptr_40bb {
    let mut ptr: *mut *const ExternMacro = std::ptr::null_mut::<*const ExternMacro>();
    let max_count =
        ((!0isize ^ (1 << (size_of::<isize>() * 8 - 1))) as usize / size_of::<*const ExternMacro>()) as isize;
    if __count > max_count {
        __count = max_count;
    }
    while __count > 0 {
        if __Cr___is_overaligned_for_new_usize_d9a6f(align_of::<*const ExternMacro>()) {
            let al: align_val_t = align_of::<*const ExternMacro>();
            ptr = rt::operator_new_aligned_nothrow((__count as usize).wrapping_mul(size_of::<*const ExternMacro>()), al)
                as *mut *const ExternMacro;
        } else {
            ptr = rt::operator_new_nothrow((__count as usize).wrapping_mul(size_of::<*const ExternMacro>()))
                as *mut *const ExternMacro;
        }
        if !ptr.is_null() {
            break;
        }
        __count = __count / 2;
    }
    unique_ptr_40bb::new_T_T_176(ptr, __temporary_buffer_deleter::<*const ExternMacro>::new_isize(__count))
}
