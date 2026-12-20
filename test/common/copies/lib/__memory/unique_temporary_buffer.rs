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

use crate::lib::__new::align_val_t::align_val_t;
use crate::lib::__new::allocate::__Cr___is_overaligned_for_new_usize_e19b5;
use crate::test_::common::copies::lib::__memory::unique_ptr::unique_ptr_TestInfo_ptr_da0a;
use crate::test_::common::copies::lib::__new::allocate::__libcpp_deallocate_unsized_TestInfo_ptr;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::TestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __temporary_buffer_deleter_TestInfo_ptr {
    pub __count_: isize,
}

impl __temporary_buffer_deleter_TestInfo_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __count_: 0 } }

    #[inline]
    pub unsafe fn new_isize(__count: isize) -> Self { Self { __count_: __count } }

    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut *mut TestInfo) {
        __libcpp_deallocate_unsized_TestInfo_ptr(__ptr, align_of::<*mut TestInfo>());
    }
}

#[inline]
pub unsafe fn __allocate_unique_temporary_buffer_TestInfo_ptr(mut __count: isize) -> unique_ptr_TestInfo_ptr_da0a {
    let mut ptr: *mut *mut TestInfo = std::ptr::null_mut::<*mut TestInfo>();
    let max_count = ((!0isize ^ (1 << (size_of::<isize>() * 8 - 1))) as usize / size_of::<*mut TestInfo>()) as isize;
    if __count > max_count {
        __count = max_count;
    }
    while __count > 0 {
        if __Cr___is_overaligned_for_new_usize_e19b5(align_of::<*mut TestInfo>()) {
            let al: align_val_t = align_of::<*mut TestInfo>();
            ptr = rt::operator_new_aligned_nothrow((__count as usize).wrapping_mul(size_of::<*mut TestInfo>()), al)
                as *mut *mut TestInfo;
        } else {
            ptr = rt::operator_new_nothrow((__count as usize).wrapping_mul(size_of::<*mut TestInfo>()))
                as *mut *mut TestInfo;
        }
        if !ptr.is_null() {
            break;
        }
        __count = __count / 2;
    }
    unique_ptr_TestInfo_ptr_da0a::new_0e84(ptr, __temporary_buffer_deleter_TestInfo_ptr::new_isize(__count))
}
